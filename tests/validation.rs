use f1_halo_telemetry::intelligence::{
    analysis::Config,
    model::Frame,
    recording::{DEFAULT_CAPTURE_LIMIT, Recorder},
    synthetic,
    validation::{self, Annotations, Calibration, Confusion, EventLabel, Split},
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Capture(PathBuf);
impl Capture {
    fn new(frames: &[Frame]) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "rie-validation-{}-{}-{}.f1rie",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut recorder = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
        for frame in frames {
            recorder.frame(frame).unwrap();
        }
        recorder.finish(0, None).unwrap();
        Self(path)
    }
    fn reviewed(&self) -> Annotations {
        let mut labels = validation::prepare(&self.0).unwrap();
        labels.session_group = "synthetic-session-only".into();
        labels.split = Split::Evaluation;
        labels.reviewer = "fixture author".into();
        labels.evidence = "Known synthetic construction; not real-session validation".into();
        for lap in &mut labels.laps {
            lap.reviewed = true;
        }
        labels
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn unreviewed_templates_never_invent_accuracy_or_ground_truth() {
    let capture = Capture::new(&synthetic::session());
    let labels = validation::prepare(&capture.0).unwrap();
    assert_eq!(labels.laps.len(), 4);
    assert!(labels.laps.iter().all(|l| !l.reviewed
        && l.expected_eligible.is_none()
        && l.expected_total_ms.is_none()
        && l.events.is_empty()));
    let report = validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    assert_eq!(report.reviewed_laps, 0);
    assert!(report.contains_synthetic);
    assert_eq!(report.lap_rejection.precision, None);
    assert_eq!(report.lap_rejection.recall, None);
    assert_eq!(report.lap_rejection.f1, None);
    assert_eq!(report.lap_time_error.mean_absolute_ms, None);
    assert_eq!(report.event_detection_offset.mean_signed_ms, None);
}

#[test]
fn classification_errors_and_first_latch_offsets_have_independent_known_answers() {
    let mut frames = synthetic::session();
    frames[80].lap.as_mut().unwrap().value.invalid = true;
    frames[280].lap.as_mut().unwrap().value.pit = true;
    let capture = Capture::new(&frames);
    let mut labels = capture.reviewed();
    labels.reviewed_reasons = vec!["invalid_lap".into(), "pit_lap".into()];
    for (lap, (eligible, time)) in labels.laps.iter_mut().zip([
        (false, 20_001),
        (true, 21_000),
        (false, 19_501),
        (true, 20_500),
    ]) {
        lap.expected_eligible = Some(eligible);
        lap.expected_total_ms = Some(time);
    }
    for (lap_index, frame_index, early_us) in [(0, 80, 3_000), (2, 480, 0)] {
        labels.laps[lap_index].events.push(EventLabel {
            reason: "invalid_lap".into(),
            onset_us: frames[frame_index].captured_us - early_us,
            distance_m: Some(400.0),
            corner: Some("fixture turn".into()),
            evidence: "Explicit fixture label".into(),
        });
    }
    let result = validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    assert_eq!(
        result.lap_rejection.counts,
        Confusion {
            true_positive: 1,
            false_positive: 1,
            false_negative: 1,
            true_negative: 1
        }
    );
    assert_eq!(result.lap_rejection.precision, Some(0.5));
    assert_eq!(result.lap_rejection.recall, Some(0.5));
    assert_eq!(result.lap_rejection.f1, Some(0.5));
    assert_eq!(result.lap_rejection.false_positive_rate, Some(0.5));
    assert_eq!(result.lap_rejection.false_negative_rate, Some(0.5));
    let invalid = &result.events_by_reason["invalid_lap"];
    assert_eq!(invalid.precision, Some(1.0));
    assert_eq!(invalid.recall, Some(0.5));
    assert!((invalid.f1.unwrap() - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(result.events_by_reason["pit_lap"].counts.false_positive, 1);
    assert_eq!(result.lap_time_error.mean_absolute_ms, Some(0.5));
    assert_eq!(result.lap_time_error.mean_signed_ms, Some(-0.5));
    assert_eq!(result.event_detection_offset.mean_signed_ms, Some(3.0));
}

#[test]
fn evaluation_rejects_leakage_by_session_group_and_uid_and_requires_review_provenance() {
    let capture = Capture::new(&synthetic::session());
    let labels = capture.reviewed();
    for by_uid in [false, true] {
        let mut calibration = Calibration::default();
        if by_uid {
            calibration.calibration_session_uids = vec![1];
        } else {
            calibration.calibration_session_groups = vec![labels.session_group.clone()];
        }
        assert!(
            validation::evaluate(&capture.0, &labels, calibration)
                .unwrap_err()
                .to_string()
                .contains("used for calibration")
        );
    }
    let mut missing = labels;
    missing.evidence.clear();
    assert!(validation::evaluate(&capture.0, &missing, Calibration::default()).is_err());
}

#[test]
fn labels_cannot_silently_change_capture_identity_time_anchors_or_event_opportunities() {
    let capture = Capture::new(&synthetic::session());
    let labels = capture.reviewed();
    for scenario in 0..7 {
        let mut bad = labels.clone();
        match scenario {
            0 => bad.capture.fnv1a64 = "0000000000000000".into(),
            1 => bad.laps.push(bad.laps[0].clone()),
            2 => bad.laps[0].start_us += 1,
            3 => bad.reviewed_reasons = vec!["wheelspin".into()],
            4 => bad.reviewed_reasons = vec!["caution".into(), "caution".into()],
            5 => bad.laps[0].expected_total_ms = Some(0),
            _ => bad.laps[0].events.push(EventLabel {
                reason: "caution".into(),
                onset_us: 0,
                distance_m: None,
                corner: None,
                evidence: "independent observation".into(),
            }),
        }
        assert!(
            validation::evaluate(&capture.0, &bad, Calibration::default()).is_err(),
            "scenario {scenario}"
        );
    }
}

#[test]
fn profiles_are_explicit_scoped_reversible_and_comparisons_bind_the_same_labels() {
    let capture = Capture::new(&synthetic::session());
    let mut labels = capture.reviewed();
    for lap in &mut labels.laps {
        lap.expected_eligible = Some(true);
    }
    let before = validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    let changed = Calibration {
        revision: 2,
        rationale: "Synthetic sample-limit regression only".into(),
        config: Config {
            max_samples: 3,
            ..Config::default()
        },
        ..Calibration::default()
    };
    let after = validation::evaluate(&capture.0, &labels, changed).unwrap();
    let diff = validation::compare(&before, &after).unwrap();
    assert_eq!(diff["changed_laps"].as_array().unwrap().len(), 4);
    let restored = validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    assert!(
        validation::compare(&before, &restored).unwrap()["changed_laps"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    labels.laps[0].expected_eligible = Some(false);
    let different_labels =
        validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    assert!(validation::compare(&before, &different_labels).is_err());
    let mut wrong_scope = Calibration::default();
    wrong_scope.scope.team_id = Some(100);
    assert!(validation::analyze(&capture.0, wrong_scope).is_err());
    assert!(
        Config {
            max_alignment_us: 250_001,
            ..Config::default()
        }
        .validate()
        .is_err()
    );
    let json = serde_json::to_string(&Calibration::default())
        .unwrap()
        .replace("\"sample_step_m\"", "\"sample_stpe_m\"");
    assert!(serde_json::from_str::<Calibration>(&json).is_err());
}

#[test]
fn old_observations_default_to_no_missing_source_marker() {
    let mut value = serde_json::to_value(&synthetic::session()[0]).unwrap();
    value
        .as_object_mut()
        .unwrap()
        .remove("missing_source_context");
    let frame: Frame = serde_json::from_value(value).unwrap();
    assert!(!frame.missing_source_context);
}

#[test]
fn driver_observations_are_retained_without_claiming_an_existing_error_detector() {
    let capture = Capture::new(&synthetic::session());
    let mut labels = capture.reviewed();
    labels.laps[0].manual_observations.push(EventLabel {
        reason: "braking_late".into(),
        onset_us: 8_000_000,
        distance_m: Some(400.0),
        corner: Some("fixture turn".into()),
        evidence: "Independent fixture annotation, not a RIE detection".into(),
    });
    let result = validation::evaluate(&capture.0, &labels, Calibration::default()).unwrap();
    assert!(result.events_by_reason.is_empty());
    assert_eq!(result.lap_rejection.precision, None);
    assert_eq!(result.event_detection_offset.samples, 0);
}

#[test]
fn timeline_exports_recorded_time_and_provenance_without_filling_missing_cells_or_overwriting() {
    let mut frames = synthetic::session();
    frames[0].inputs = None;
    frames[0].position_m = None;
    let capture = Capture::new(&frames);
    let csv = capture.0.with_extension("csv");
    let (rows, complete) = validation::timeline(&capture.0, &csv).unwrap();
    assert_eq!(rows, 801);
    assert!(complete);
    let content = fs::read_to_string(&csv).unwrap();
    assert_eq!(content.lines().count(), 802);
    let first: Vec<_> = content.lines().nth(1).unwrap().split(',').collect();
    assert_eq!(first.len(), 50);
    assert_eq!(first[0], "0");
    assert_eq!(first[1], "Synthetic");
    assert_eq!(first[3], "1");
    assert_eq!(first[7], "1");
    assert_eq!(first[9], "0");
    assert_eq!(&first[14..18], &["", "", "", ""]);
    assert!(first[20..].iter().all(|cell| cell.is_empty()));
    let columns: Vec<_> = content.lines().next().unwrap().split(',').collect();
    assert_eq!(columns.len(), first.len());
    assert_eq!(columns[41], "hud_source");
    assert_eq!(columns[49], "telemetry_permissions");
    assert_eq!(
        &columns[20..25],
        &[
            "input_source",
            "position_source",
            "speed_mps",
            "throttle",
            "brake"
        ]
    );
    assert!(validation::timeline(&capture.0, &csv).is_err());
    assert_eq!(fs::read_to_string(&csv).unwrap(), content);
    fs::remove_file(csv).unwrap();
}

#[test]
fn zero_denominators_are_unavailable_even_when_all_reviewed_opportunities_are_negative() {
    let empty = Confusion::default().metrics();
    assert!(
        empty.precision.is_none()
            && empty.recall.is_none()
            && empty.f1.is_none()
            && empty.false_positive_rate.is_none()
            && empty.false_negative_rate.is_none()
    );
    let negative = Confusion {
        true_negative: 10,
        ..Confusion::default()
    }
    .metrics();
    assert_eq!(negative.false_positive_rate, Some(0.0));
    assert_eq!(negative.recall, None);
    assert_eq!(negative.f1, None);
}

#[test]
fn evidence_latches_once_and_unaligned_channels_remain_unavailable() {
    let mut frames = synthetic::session();
    for frame in &mut frames[80..90] {
        frame.lap.as_mut().unwrap().value.invalid = true;
    }
    for frame in &mut frames {
        frame.inputs.as_mut().unwrap().frame += 1;
        frame.position_m = None;
    }
    let capture = Capture::new(&frames);
    let report = validation::analyze(&capture.0, Calibration::default()).unwrap();
    assert_eq!(
        report.analysis.sessions[0].laps[0]
            .rejection_events
            .iter()
            .filter(|e| e.reason == "invalid_lap")
            .count(),
        1
    );
    assert_eq!(
        report.analysis.sessions[0].laps[0].rejection_events[0].detected_us,
        frames[80].captured_us
    );
    assert_eq!(report.analysis.diagnostics.aligned_input_observations, 0);
    assert_eq!(report.analysis.diagnostics.aligned_position_observations, 0);
    assert!(
        report.analysis.sessions[0]
            .laps
            .iter()
            .filter_map(|l| l.comparison.as_ref())
            .flat_map(|c| &c.trace)
            .all(|p| p.speed_delta_mps.is_none())
    );
}

#[test]
fn track_support_counts_only_laps_that_contribute_to_reconstructed_points() {
    let mut frames = synthetic::session();
    for frame in &mut frames {
        if frame.lap.unwrap().value.number == 4 {
            frame.position_m = None;
        }
    }
    let capture = Capture::new(&frames);
    let report = validation::analyze(&capture.0, Calibration::default()).unwrap();
    assert_eq!(report.analysis.diagnostics.eligible_laps, 4);
    let track = report.analysis.sessions[0].track.as_ref().unwrap();
    assert_eq!(track.supporting_laps, 3);
    assert!(track.points.iter().all(|point| point.supporting_laps == 3));
}

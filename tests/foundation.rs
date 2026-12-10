use f1_halo_telemetry::{
    intelligence::{
        adapter,
        analysis::{Config, Engine, LapConfirmation},
        bundle,
        model::{Channel, Frame, HistoryLap, Source},
        raw_replay,
        recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
        segmented::{
            RecordingOptions, SessionRecorder, capture_files, manifest_path, read_manifest,
        },
        synthetic, validation,
    },
    telemetry::{
        self, CarTelemetry, Header, Packet, Snapshot, Timed,
        sources::{ActiveSource, swofty},
        state::LapClock,
    },
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "f1-foundation-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn capture(&self) -> PathBuf {
        self.0.join("capture.f1rie")
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn ingest(frames: &[Frame]) -> Engine {
    let mut e = Engine::default();
    for f in frames {
        e.ingest(f).unwrap();
    }
    e
}
fn options() -> RecordingOptions {
    RecordingOptions {
        segment_bytes: 16_384,
        session_bytes: 8 * 1024 * 1024,
        min_free_bytes: 0,
        raw_udp: true,
        normalized_frames: true,
    }
}
fn history_frame(frames: &[Frame], times: &[u32], invalid: Option<usize>, tick: u32) -> Frame {
    let mut frame = frames.last().unwrap().clone();
    frame.captured_us += u64::from(tick) * 1_000;
    frame.lap.as_mut().unwrap().age_us += u64::from(tick) * 1_000;
    frame.inputs = None;
    frame.position_m = None;
    frame.driving = false;
    frame.extra.history = Some(Channel {
        value: times
            .iter()
            .enumerate()
            .map(|(i, &total_ms)| HistoryLap {
                number: i as u8 + 1,
                total_ms,
                valid: Some(i) != invalid,
            })
            .collect(),
        source: Source::Synthetic,
        frame: tick,
        age_us: 0,
    });
    frame
}

#[test]
fn mixed_adapter_recovers_the_existing_udp_copy_without_equating_live_frames() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let stamp = |value| Timed {
        value,
        overall_frame: 10,
        received: now,
    };
    let mut snapshot = Snapshot {
        header: Some(Header {
            format: 2026,
            session_uid: 123,
            player: 0,
            ..Default::default()
        }),
        lap_clock: Some(Timed {
            value: LapClock {
                number: 1,
                pit_status: 0,
                timing: telemetry::LapTiming {
                    distance_m: 0.0,
                    ..Default::default()
                },
            },
            received: now,
            overall_frame: 10,
        }),
        telemetry: Some(stamp(CarTelemetry {
            throttle: 0.9,
            ..Default::default()
        })),
        udp_temperatures: Some(stamp(CarTelemetry {
            throttle: 0.4,
            steering: Some(-0.2),
            ..Default::default()
        })),
        ..Default::default()
    };
    snapshot.sources.active = ActiveSource::Mixed;
    let frame = adapter::normalize(&snapshot, start, now).unwrap();
    assert_eq!(frame.inputs.unwrap().source, Source::Udp);
    assert!((frame.inputs.unwrap().value.throttle - 0.4).abs() < 1e-6);
    assert_eq!(frame.extra.steering.unwrap().source, Source::Udp);
    snapshot.udp_temperatures = None;
    assert_eq!(
        adapter::normalize(&snapshot, start, now)
            .unwrap()
            .inputs
            .unwrap()
            .source,
        Source::Swofty
    );
}

#[test]
fn delayed_same_source_frame_is_associated_but_skew_and_other_domains_are_rejected() {
    for mode in 0..3 {
        let mut frames = synthetic::session();
        let original = frames[100].inputs.take().unwrap();
        let delay = frames[101].captured_us - frames[100].captured_us;
        frames[101].inputs = Some(Channel {
            source: if mode == 1 {
                Source::Swofty
            } else {
                original.source
            },
            age_us: if mode == 2 { 0 } else { delay },
            ..original
        });
        let report = ingest(&frames).report();
        let point = report.sessions[0].laps[0]
            .comparison
            .as_ref()
            .unwrap()
            .trace
            .iter()
            .find(|p| p.distance_m == 500.0)
            .unwrap();
        assert_eq!(point.brake_delta.is_some(), mode == 0);
        assert_eq!(report.diagnostics.late_input_associations > 0, mode == 0);
        let quality = &report.quality.channels[1].counts;
        assert_eq!(quality.late_associated_unique_lap_samples > 0, mode == 0);
    }
}

#[test]
fn snapshot_publications_do_not_become_independent_source_samples() {
    let frame = synthetic::session()[50].clone();
    let mut engine = Engine::default();
    for delay in [0, 100, 200] {
        let mut copy = frame.clone();
        copy.captured_us += delay;
        copy.lap.as_mut().unwrap().age_us += delay;
        copy.inputs.as_mut().unwrap().age_us += delay;
        copy.position_m.as_mut().unwrap().age_us += delay;
        engine.ingest(&copy).unwrap();
    }
    let report = engine.report();
    for q in &report.quality.channels[..3] {
        assert_eq!(q.counts.unique_source_samples, 1);
        assert_eq!(q.counts.duplicate_observations, 2);
    }
    assert_eq!(
        report.quality.channels[1]
            .counts
            .associated_unique_lap_samples,
        1
    );
}

#[test]
fn alternating_source_publications_do_not_count_the_same_sample_twice() {
    let frame = synthetic::session()[50].clone();
    let mut engine = Engine::default();
    for (i, delay) in [0, 100, 200].into_iter().enumerate() {
        let mut copy = frame.clone();
        copy.captured_us += delay;
        copy.lap.as_mut().unwrap().age_us += delay;
        copy.inputs.as_mut().unwrap().age_us += delay;
        copy.position_m.as_mut().unwrap().age_us += delay;
        if i == 1 {
            copy.inputs.as_mut().unwrap().source = Source::Swofty;
        }
        engine.ingest(&copy).unwrap();
    }
    let counts = engine.report().quality.channels[1].counts;
    assert_eq!(counts.unique_source_samples, 2);
    assert_eq!(counts.duplicate_observations, 1);
}

#[test]
fn late_history_revokes_the_reference_statistics_geometry_and_dependent_comparisons() {
    let frames = synthetic::session();
    let mut engine = ingest(&frames);
    let times = [20_000, 21_000, 19_500, 20_500];
    engine
        .ingest(&history_frame(&frames, &times, None, 1))
        .unwrap();
    let before = engine.report();
    assert_eq!(before.sessions[0].reference_sequence, Some(3));
    assert!(
        before.sessions[0]
            .laps
            .iter()
            .all(|l| l.confirmation == LapConfirmation::Confirmed)
    );
    let directory = Directory::new();
    let path = directory.capture();
    let mut recorder = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
    for frame in &frames {
        recorder.frame(frame).unwrap();
    }
    let confirmed = history_frame(&frames, &times, None, 1);
    let invalidated = history_frame(&frames, &times, Some(2), 2);
    recorder.frame(&confirmed).unwrap();
    recorder.frame(&invalidated).unwrap();
    recorder.finish(0, None).unwrap();
    engine.ingest(&invalidated).unwrap();
    let after = engine.report();
    assert_eq!(after.diagnostics.eligible_laps, 3);
    assert_eq!(after.diagnostics.history_invalidations, 1);
    assert_eq!(after.sessions[0].reference_sequence, Some(1));
    assert_eq!(after.sessions[0].pace.unwrap().count, 3);
    assert_eq!(after.sessions[0].track.as_ref().unwrap().supporting_laps, 3);
    assert_eq!(
        after.sessions[0].laps[2].confirmation,
        LapConfirmation::Invalidated
    );
    assert!(after.sessions[0].laps[2].comparison.is_none());
    assert!(
        after.sessions[0]
            .laps
            .iter()
            .filter_map(|l| l.comparison.as_ref())
            .all(|c| c.reference_sequence == 1)
    );
    let mut replay = Replay::open(&path).unwrap();
    let mut replayed = Engine::default();
    while let Some(frame) = replay.next_frame().unwrap() {
        replayed.ingest(&frame).unwrap();
    }
    assert_eq!(
        serde_json::to_value(after).unwrap(),
        serde_json::to_value(replayed.report()).unwrap()
    );
    engine
        .ingest(&history_frame(&frames, &times, None, 3))
        .unwrap();
    assert_eq!(engine.diagnostics().eligible_laps, 3);
}

#[test]
fn history_confirms_missing_final_time_and_does_not_guess_ambiguous_tt_laps() {
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.context.session_type = Some(15);
    }
    frames[200].lap.as_mut().unwrap().value.previous_ms = 0;
    let mut engine = ingest(&frames);
    assert_eq!(engine.diagnostics().eligible_laps, 3);
    engine
        .ingest(&history_frame(
            &frames,
            &[20_000, 21_000, 19_500, 20_500],
            None,
            1,
        ))
        .unwrap();
    assert_eq!(engine.diagnostics().eligible_laps, 4);
    assert_eq!(engine.report().sessions[0].laps[0].total_ms, Some(20_000));
    let frames = synthetic::session();
    let mut engine = ingest(&frames);
    engine
        .ingest(&history_frame(
            &frames,
            &[20_000, 20_000, 19_500, 20_500],
            Some(0),
            1,
        ))
        .unwrap();
    assert_eq!(
        engine.report().sessions[0].laps[0].confirmation,
        LapConfirmation::Provisional
    );
    assert_eq!(engine.diagnostics().history_invalidations, 0);
}

#[test]
fn independent_late_history_labels_may_follow_the_lap_but_not_the_recorded_session() {
    let frames = synthetic::session();
    let times = [20_000, 21_000, 19_500, 20_500];
    let directory = Directory::new();
    let path = directory.capture();
    let mut writer = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
    for frame in &frames {
        writer.frame(frame).unwrap();
    }
    let late = history_frame(&frames, &times, Some(2), 1);
    writer.frame(&late).unwrap();
    writer.finish(0, None).unwrap();
    let mut labels = validation::prepare(&path).unwrap();
    labels.session_group = "controlled-synthetic-history".into();
    labels.split = validation::Split::Evaluation;
    labels.reviewer = "fixture author".into();
    labels.evidence = "Known injected synthetic History event, not real validation".into();
    labels.reviewed_reasons = vec!["history_invalidated".into()];
    let label = labels.laps.iter_mut().find(|l| l.sequence == 3).unwrap();
    label.reviewed = true;
    label.expected_eligible = Some(false);
    assert!(late.captured_us > label.end_us);
    label.events.push(validation::EventLabel {
        reason: "history_invalidated".into(),
        onset_us: late.captured_us,
        distance_m: None,
        corner: None,
        evidence: "Known injection timestamp".into(),
    });
    let evaluated =
        validation::evaluate(&path, &labels, validation::Calibration::default()).unwrap();
    assert_eq!(
        evaluated.events_by_reason["history_invalidated"]
            .counts
            .true_positive,
        1
    );
    labels
        .laps
        .iter_mut()
        .find(|l| l.sequence == 3)
        .unwrap()
        .events[0]
        .onset_us += 1;
    assert!(validation::evaluate(&path, &labels, validation::Calibration::default()).is_err());
}

#[test]
fn history_from_another_source_or_timeline_cannot_revoke_an_old_session() {
    let frames = synthetic::session();
    let mut engine = ingest(&frames);
    let mut history = history_frame(&frames, &[20_000, 21_000, 19_500, 20_500], Some(2), 1);
    history.extra.history.as_mut().unwrap().source = Source::Udp;
    engine.ingest(&history).unwrap();
    assert_eq!(engine.diagnostics().eligible_laps, 4);
    history.captured_us += 1000;
    history.context.identity.timeline += 1;
    history.extra.history.as_mut().unwrap().source = Source::Synthetic;
    engine.ingest(&history).unwrap();
    assert_eq!(engine.report().sessions[0].reference_sequence, Some(3));
    assert_eq!(engine.diagnostics().history_invalidations, 0);
}

#[test]
fn geometry_has_periodic_curvature_without_inventing_points_in_missing_intervals() {
    let frames = synthetic::session();
    let track = ingest(&frames).report().sessions[0].track.take().unwrap();
    assert!(track.periodic);
    assert!(
        track
            .points
            .first()
            .unwrap()
            .signed_curvature_per_m
            .is_some()
    );
    assert!(
        track
            .points
            .last()
            .unwrap()
            .signed_curvature_per_m
            .is_some()
    );
    let expected = std::f64::consts::TAU / 1000.0;
    assert!(track.points.iter().all(|p| {
        p.signed_curvature_per_m
            .is_none_or(|k| (k - expected).abs() < 1e-9)
    }));
    let mut frames = frames;
    for frame in &mut frames {
        if (400.0..450.0).contains(&frame.lap.unwrap().value.distance_m) {
            frame.position_m = None;
        }
    }
    let track = ingest(&frames).report().sessions[0].track.take().unwrap();
    assert!(
        !track
            .points
            .iter()
            .any(|p| (400.0..450.0).contains(&p.distance_m))
    );
    assert!(
        track
            .points
            .iter()
            .filter(|p| [395.0, 450.0].contains(&p.distance_m))
            .all(|p| p.signed_curvature_per_m.is_none())
    );
}

fn record_segments(directory: &Directory, count: usize) -> Vec<Frame> {
    let frames: Vec<_> = synthetic::session().into_iter().take(count).collect();
    let mut recorder =
        SessionRecorder::create(&directory.capture(), options(), Config::default()).unwrap();
    for frame in &frames {
        recorder.frame(frame).unwrap();
    }
    assert!(recorder.finish(0, None).unwrap().complete);
    frames
}

#[test]
fn legacy_v1_capture_keeps_its_identity_channels_and_bytes_without_a_manifest() {
    let directory = Directory::new();
    let original = include_bytes!("fixtures/recording-v1.bin");
    fs::write(directory.capture(), original).unwrap();
    let mut replay = Replay::open(&directory.capture()).unwrap();
    assert_eq!(replay.header.schema_version, 1);
    assert_eq!(replay.header.recording_id, None);
    assert_eq!(replay.header.segment_index, None);
    assert!(replay.session_manifest().is_none());
    for index in 0..2u32 {
        let frame = replay.next_frame().unwrap().unwrap();
        assert_eq!(frame.captured_us, u64::from(index) * 100_000);
        let identity = &frame.context.identity;
        assert_eq!(identity.source, Source::Synthetic);
        assert_eq!(identity.source_epoch, 0);
        assert_eq!(identity.session_uid, 1);
        assert_eq!(identity.generation, 1);
        assert_eq!(identity.timeline, 0);
        assert_eq!(identity.car, 0);
        let lap = frame.lap.unwrap();
        assert_eq!(lap.frame, index);
        assert_eq!(lap.age_us, 0);
        assert_eq!(lap.source, Source::Synthetic);
        assert_eq!(lap.value.distance_m, f64::from(index) * 5.0);
        assert_eq!(lap.value.elapsed_ms, index * 100);
        let inputs = frame.inputs.unwrap();
        assert_eq!(inputs.frame, index);
        assert_eq!(inputs.age_us, 0);
        assert_eq!(inputs.source, Source::Synthetic);
        assert_eq!(inputs.value.speed_mps, 50.0);
        assert_eq!(frame.extra, Default::default());
        assert!(!frame.discontinuity);
        assert!(!frame.missing_source_context);
    }
    assert!(replay.next_frame().unwrap().is_none());
    assert!(replay.complete());
    assert!(!replay.recovery.missing_manifest);
    assert_eq!(
        capture_files(&directory.capture()).unwrap(),
        [directory.capture()]
    );
    assert_eq!(fs::read(directory.capture()).unwrap(), original.as_slice());
    assert!(!manifest_path(&directory.capture()).exists());
}

#[test]
fn legacy_v1_truncated_footer_recovers_frames_without_claiming_completeness() {
    let directory = Directory::new();
    let original = include_bytes!("fixtures/recording-v1.bin");
    let truncated = &original[..original.len() - 7];
    fs::write(directory.capture(), truncated).unwrap();
    let mut replay = Replay::open(&directory.capture()).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert_eq!(replay.recovery.frames, 2);
    assert!(replay.recovery.truncated_tail);
    assert!(replay.recovery.footer.is_none());
    assert!(!replay.recovery.missing_manifest);
    assert!(!replay.complete());
    assert_eq!(fs::read(directory.capture()).unwrap(), truncated);
}

#[test]
fn standalone_v2_remains_readable_without_a_manifest_or_channel_backfill() {
    let directory = Directory::new();
    let mut frame = synthetic::session()[1].clone();
    frame.lap.as_mut().unwrap().age_us = 5_678;
    frame.inputs.as_mut().unwrap().age_us = 1_234;
    frame.position_m = None;
    let mut recorder = Recorder::create(&directory.capture(), DEFAULT_CAPTURE_LIMIT).unwrap();
    recorder.frame(&frame).unwrap();
    recorder.finish(0, None).unwrap();
    let original = fs::read(directory.capture()).unwrap();
    let mut replay = Replay::open(&directory.capture()).unwrap();
    assert_eq!(replay.header.schema_version, 2);
    assert_eq!(replay.header.recording_id, None);
    assert_eq!(replay.next_frame().unwrap().unwrap(), frame);
    assert!(replay.next_frame().unwrap().is_none());
    assert!(replay.complete());
    assert!(!replay.recovery.missing_manifest);
    assert_eq!(fs::read(directory.capture()).unwrap(), original);
    assert!(!manifest_path(&directory.capture()).exists());
}

#[test]
fn segmented_capture_with_queue_losses_is_finalized_but_stays_incomplete() {
    let directory = Directory::new();
    let frames: Vec<_> = synthetic::session().into_iter().take(100).collect();
    let mut recorder =
        SessionRecorder::create(&directory.capture(), options(), Config::default()).unwrap();
    for frame in &frames {
        recorder.frame(frame).unwrap();
        recorder.datagram(frame.captured_us, &[1, 2, 3]).unwrap();
    }
    let stats = recorder.finish(105, None).unwrap();
    assert!(!stats.complete);
    assert_eq!(stats.dropped_inputs, 105);
    assert_eq!(stats.error, None);
    let sidecar = manifest_path(&directory.capture());
    let manifest = read_manifest(&sidecar).unwrap();
    assert!(manifest.segments.len() > 2);
    assert_eq!(manifest.stats, stats);
    for segment in &manifest.segments {
        assert!(segment.end_us.is_some());
        assert!(segment.bytes.is_some());
        assert!(segment.fnv1a64.is_some());
        let footer = segment.stats.as_ref().unwrap();
        let last = segment.index == manifest.segments.len() - 1;
        assert_eq!(footer.complete, !last);
        assert_eq!(footer.dropped_inputs, if last { 105 } else { 0 });
        assert_eq!(footer.error, None);
    }
    let original: Vec<_> = capture_files(&directory.capture())
        .unwrap()
        .into_iter()
        .map(|path| {
            let bytes = fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect();
    for path in [directory.capture(), sidecar] {
        let mut replay = Replay::open(&path).unwrap();
        let mut actual = Vec::new();
        while let Some(frame) = replay.next_frame().unwrap() {
            actual.push(frame);
        }
        assert_eq!(actual, frames);
        assert!(!replay.complete());
        assert!(!replay.recovery.truncated_tail);
        assert!(!replay.recovery.missing_manifest);
        assert!(replay.recovery.missing_segments.is_empty());
        assert!(replay.recovery.unfinished_segments.is_empty());
        assert_eq!(replay.recovery.datagrams, 100);
        assert_eq!(replay.recovery.footer, Some(stats.clone()));
    }
    for (path, bytes) in original {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn segmented_recordings_rotate_replay_and_seek_without_changing_the_stream() {
    let directory = Directory::new();
    let frames = record_segments(&directory, 100);
    let manifest = read_manifest(&manifest_path(&directory.capture())).unwrap();
    assert!(manifest.segments.len() > 2);
    for segment in &manifest.segments {
        assert!(segment.bytes.unwrap() <= options().segment_bytes);
    }
    let mut replay = Replay::open(&directory.capture()).unwrap();
    let mut actual = Vec::new();
    while let Some(frame) = replay.next_frame().unwrap() {
        actual.push(frame);
    }
    assert!(replay.complete());
    assert_eq!(actual, frames);
    assert_eq!(
        serde_json::to_value(ingest(&actual).report()).unwrap(),
        serde_json::to_value(ingest(&frames).report()).unwrap()
    );
    replay.seek_to_us(frames[80].captured_us).unwrap();
    assert_eq!(replay.next_frame().unwrap().unwrap(), frames[80]);
    assert!(!replay.complete());
    replay.rewind().unwrap();
    assert_eq!(replay.next_frame().unwrap().unwrap(), frames[0]);
}

#[test]
fn missing_segments_are_incomplete_and_introduce_a_replay_discontinuity() {
    let directory = Directory::new();
    record_segments(&directory, 100);
    let before = validation::fingerprint(&directory.capture()).unwrap();
    let manifest = read_manifest(&manifest_path(&directory.capture())).unwrap();
    fs::remove_file(directory.0.join(&manifest.segments[1].file)).unwrap();
    assert_ne!(
        before,
        validation::fingerprint(&directory.capture()).unwrap()
    );
    let mut replay = Replay::open(&directory.capture()).unwrap();
    let mut marked = 0;
    while let Some(frame) = replay.next_frame().unwrap() {
        marked += usize::from(frame.discontinuity);
    }
    assert!(!replay.complete());
    assert_eq!(replay.recovery.missing_segments, [1]);
    assert_eq!(marked, 1);
    let bundle = bundle::export(&directory.capture(), &directory.0.join("bundle"), None).unwrap();
    assert!(!bundle.capture_complete);
    assert_eq!(bundle.missing_files.len(), 1);
}

#[test]
fn segment_integrity_and_manifest_paths_are_verified() {
    let directory = Directory::new();
    record_segments(&directory, 50);
    let path = manifest_path(&directory.capture());
    let mut manifest = read_manifest(&path).unwrap();
    let segment = directory.0.join(&manifest.segments[1].file);
    let mut bytes = fs::read(&segment).unwrap();
    // Locate the first frame after the variable-length capture/build header.
    let header_bytes = u32::from_le_bytes(bytes[9..13].try_into().unwrap()) as usize;
    let first_frame = 8 + 17 + header_bytes;
    assert_eq!(bytes[first_frame], 1);
    bytes[first_frame + 17] ^= 1;
    fs::write(&segment, bytes).unwrap();
    let mut replay = Replay::open(&directory.capture()).unwrap();
    let mut error = None;
    loop {
        match replay.next_frame() {
            Ok(Some(_)) => (),
            Ok(None) => break,
            Err(e) => {
                error = Some(e);
                break;
            }
        }
    }
    assert!(error.unwrap().to_string().contains("integrity"));
    manifest.segments[1].file = "..\\outside.f1rie".into();
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(Replay::open(&directory.capture()).is_err());
}

#[test]
fn a_closed_segment_without_its_manifest_is_never_a_complete_session() {
    let directory = Directory::new();
    record_segments(&directory, 100);
    let sidecar = manifest_path(&directory.capture());
    let manifest = read_manifest(&sidecar).unwrap();
    fs::remove_file(sidecar).unwrap();
    let mut replay = Replay::open(&directory.capture()).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert!(replay.recovery.missing_manifest);
    assert!(!replay.complete());
    assert!(replay.recovery.frames < 100);
    let mut part = Replay::open(&directory.0.join(&manifest.segments[1].file)).unwrap();
    assert!(part.next_frame().unwrap().unwrap().discontinuity);
    assert!(!part.complete());
}

#[test]
fn interrupted_and_budget_limited_sessions_recover_prefixes_and_keep_all_files() {
    let directory = Directory::new();
    let frames = synthetic::session();
    let mut recorder =
        SessionRecorder::create(&directory.capture(), options(), Config::default()).unwrap();
    for frame in &frames[..35] {
        recorder.frame(frame).unwrap();
    }
    drop(recorder);
    let mut replay = Replay::open(&directory.capture()).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert_eq!(replay.recovery.frames, 35);
    assert!(!replay.complete());
    assert!(!replay.recovery.unfinished_segments.is_empty());
    let directory = Directory::new();
    let limits = RecordingOptions {
        session_bytes: 32_768,
        ..options()
    };
    let mut recorder =
        SessionRecorder::create(&directory.capture(), limits.clone(), Config::default()).unwrap();
    let mut failed = None;
    for frame in &frames {
        if let Err(e) = recorder.frame(frame) {
            failed = Some(e.to_string());
            break;
        }
    }
    assert!(failed.as_ref().unwrap().contains("budget"));
    assert!(!recorder.finish(0, failed).unwrap().complete);
    let bytes: u64 = capture_files(&directory.capture())
        .unwrap()
        .iter()
        .skip(1)
        .map(|p| fs::metadata(p).unwrap().len())
        .sum();
    assert!(bytes <= limits.session_bytes);
    let mut replay = Replay::open(&directory.capture()).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert!(!replay.complete());
}

#[test]
fn recorder_creation_never_replaces_existing_capture_or_temporary_files() {
    let directory = Directory::new();
    fs::write(directory.capture(), b"original").unwrap();
    assert!(SessionRecorder::create(&directory.capture(), options(), Config::default()).is_err());
    assert_eq!(fs::read(directory.capture()).unwrap(), b"original");
    assert!(!manifest_path(&directory.capture()).exists());
    let directory = Directory::new();
    let temporary = manifest_path(&directory.capture()).with_extension("json.tmp");
    fs::write(&temporary, b"other writer").unwrap();
    assert!(SessionRecorder::create(&directory.capture(), options(), Config::default()).is_err());
    assert_eq!(fs::read(&temporary).unwrap(), b"other writer");
    let directory = Directory::new();
    let limits = RecordingOptions {
        min_free_bytes: u64::MAX,
        ..options()
    };
    assert!(SessionRecorder::create(&directory.capture(), limits, Config::default()).is_err());
}

#[test]
fn compatible_references_do_not_cross_observed_weather_or_assist_changes() {
    use f1_halo_telemetry::intelligence::model::Conditions;
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.extra.conditions = Some(Channel {
            value: Conditions {
                weather: Some(if frame.lap.unwrap().value.number <= 2 {
                    0
                } else {
                    3
                }),
                track_temperature_c: None,
                air_temperature_c: None,
                paused: false,
                spectating: false,
            },
            source: Source::Synthetic,
            frame: frame.lap.unwrap().frame,
            age_us: 0,
        });
    }
    let report = ingest(&frames).report();
    assert_eq!(
        report.sessions[0].laps[1]
            .comparison
            .as_ref()
            .unwrap()
            .reference_sequence,
        1
    );
    assert_eq!(
        report.sessions[0].laps[3]
            .comparison
            .as_ref()
            .unwrap()
            .reference_sequence,
        3
    );
    assert!(report.sessions[0].track.is_none());
}

#[test]
fn preparation_conditions_before_the_timing_line_do_not_invalidate_the_timed_lap() {
    use f1_halo_telemetry::intelligence::model::Resources;
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.captured_us += 200_000;
        frame.extra.resources = Some(Channel {
            value: Resources {
                abs: Some(true),
                ..Default::default()
            },
            source: Source::Synthetic,
            frame: frame.lap.unwrap().frame,
            age_us: 0,
        });
    }
    let mut preparation = frames[0].clone();
    preparation.captured_us = 0;
    preparation.game_time_s = Some(0.0);
    preparation.lap.as_mut().unwrap().value.distance_m = -100.0;
    preparation.extra.resources.as_mut().unwrap().value.abs = Some(false);
    let mut next = preparation.clone();
    next.captured_us = 100_000;
    next.lap.as_mut().unwrap().value.distance_m = -50.0;
    next.extra.resources.as_mut().unwrap().value.abs = Some(true);
    let mut observed = vec![preparation, next];
    observed.extend(frames);
    assert_eq!(ingest(&observed).diagnostics().eligible_laps, 4);
}

#[test]
fn public_swofty_detail_and_world_masks_control_clock_validity_and_coordinates() {
    let mut bytes = include_bytes!("fixtures/swofty-live-v1.bin").to_vec();
    let car = 480 + 544;
    let detail = car + 208;
    let have = u64::from_le_bytes(bytes[car + 8..car + 16].try_into().unwrap())
        | (1 << 30)
        | (1 << 23)
        | (1 << 5)
        | (1 << 26);
    bytes[car + 8..car + 16].copy_from_slice(&have.to_le_bytes());
    bytes[detail..detail + 4].copy_from_slice(&7u32.to_le_bytes());
    bytes[detail + 4..detail + 8].copy_from_slice(&160u32.to_le_bytes());
    bytes[detail + 8..detail + 16].copy_from_slice(&have.to_le_bytes());
    bytes[detail + 16..detail + 20].copy_from_slice(&1u32.to_le_bytes());
    bytes[detail + 23] = 3;
    bytes[detail + 44..detail + 48].copy_from_slice(&4000u32.to_le_bytes());
    bytes[detail + 56..detail + 60].copy_from_slice(&90000u32.to_le_bytes());
    bytes[car + 56..car + 60].copy_from_slice(&0.25f32.to_le_bytes());
    for (i, value) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        bytes[car + 68 + i * 4..car + 72 + i * 4].copy_from_slice(&value.to_le_bytes());
    }
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut snapshot = swofty::parse_live(&bytes).unwrap().snapshot(now);
    snapshot.sources.active = ActiveSource::Swofty;
    let frame = adapter::normalize(&snapshot, start, now).unwrap();
    assert_eq!(frame.context.identity.car, 1);
    assert_eq!(frame.context.track_id, None);
    assert!(frame.context.mod_track.is_none());
    assert_eq!(frame.lap.unwrap().value.elapsed_ms, 4000);
    assert!(!frame.lap.unwrap().value.invalid);
    assert_eq!(frame.lap.unwrap().source, Source::Swofty);
    assert_eq!(frame.position_m.unwrap().value, [1.0, 2.0, 3.0]);
    assert!(snapshot.motion.is_none());
    assert_eq!(frame.extra.steering.unwrap().value, 0.25);
    assert_eq!(frame.inputs.unwrap().value.speed_mps, 50.0);
    assert!(frame.extra.conditions.is_some());
    let session_have = u64::from_le_bytes(bytes[48..56].try_into().unwrap());
    for missing in [1u64 << 20, 1 << 3] {
        let mut partial = bytes.clone();
        let partial_have = have & !((1 << 7) | (1 << 9) | (1 << 15));
        partial[car + 8..car + 16].copy_from_slice(&partial_have.to_le_bytes());
        partial[detail + 8..detail + 16].copy_from_slice(&(have & !(1 << 31)).to_le_bytes());
        partial[48..56].copy_from_slice(&(session_have & !missing).to_le_bytes());
        let mut partial_snapshot = swofty::parse_live(&partial).unwrap().snapshot(now);
        partial_snapshot.sources.active = ActiveSource::Swofty;
        assert!(partial_snapshot.session.is_some());
        let partial_frame = adapter::normalize(&partial_snapshot, start, now).unwrap();
        assert!(partial_frame.inputs.is_some());
        assert!(partial_frame.extra.tyre_state.is_none());
        assert!(partial_frame.extra.resources.is_none());
        assert!(partial_frame.extra.conditions.is_none());
    }
    bytes[detail + 23] = 2;
    assert!(
        swofty::parse_live(&bytes)
            .unwrap()
            .snapshot(now)
            .lap_clock
            .unwrap()
            .value
            .timing
            .invalid
    );
    bytes[detail + 8..detail + 16].copy_from_slice(&(have & !(1 << 30)).to_le_bytes());
    assert!(
        swofty::parse_live(&bytes)
            .unwrap()
            .snapshot(now)
            .lap_clock
            .is_none()
    );
    bytes[detail + 16..detail + 20].copy_from_slice(&2u32.to_le_bytes());
    assert!(swofty::parse_live(&bytes).is_err());
}

#[test]
fn raw_input_recovery_requires_exact_ea_identity_frame_and_receive_clock() {
    for mismatch in 0..4 {
        let directory = Directory::new();
        let path = directory.capture();
        let mut writer = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
        let header = Header {
            format: 2026,
            game_year: 25,
            major: 1,
            packet_id: 6,
            session_uid: 123,
            player: 0,
            overall_frame: 10,
            ..Default::default()
        };
        let mut bytes = [0; 2048];
        let size = telemetry::demo::encode(
            Packet::Telemetry(
                header,
                CarTelemetry {
                    throttle: 0.75,
                    brake: 0.2,
                    gear: 5,
                    speed_kmh: 180,
                    ..Default::default()
                },
            ),
            &mut bytes,
        );
        writer.datagram(1_000_000, &bytes[..size]).unwrap();
        let mut frame = synthetic::session()[0].clone();
        frame.context.identity.source = Source::Mixed;
        frame.context.identity.session_uid = if mismatch == 1 { 321 } else { 123 };
        frame.captured_us = 1_000_100;
        frame.game_time_s = None;
        frame.position_m = None;
        frame.lap.as_mut().unwrap().source = Source::Udp;
        frame.lap.as_mut().unwrap().frame = if mismatch == 2 { 11 } else { 10 };
        frame.lap.as_mut().unwrap().age_us = if mismatch == 3 { 100_100 } else { 100 };
        frame.inputs.as_mut().unwrap().source = Source::Swofty;
        frame.inputs.as_mut().unwrap().frame = 10;
        writer.frame(&frame).unwrap();
        writer.finish(0, None).unwrap();
        let report = raw_replay::analyze(&path, true).unwrap();
        assert_eq!(report.restored_input_observations, u64::from(mismatch == 0));
        assert_eq!(
            report.analysis.quality.channels[1]
                .counts
                .aligned_observations,
            u64::from(mismatch == 0)
        );
    }
}

#[test]
fn raw_udp_replay_runs_the_parser_state_and_adapter_on_a_simulated_clock() {
    let directory = Directory::new();
    let mut writer = Recorder::create(&directory.capture(), DEFAULT_CAPTURE_LIMIT).unwrap();
    let mut bytes = [0; 4096];
    for packet in telemetry::demo::sample(1.0, 1) {
        let size = telemetry::demo::encode(packet, &mut bytes);
        assert!(size > 0);
        writer.datagram(1_000_000, &bytes[..size]).unwrap();
    }
    writer.finish(0, None).unwrap();
    let report = raw_replay::analyze(&directory.capture(), false).unwrap();
    assert_eq!(report.raw_packets, 9);
    assert!(report.rejected_packets.is_empty());
    assert!(report.analysis.diagnostics.frames > 0);
    assert!(report.capture_complete);
    assert!(report.analysis.quality.channels[3].counts.available > 0);
    assert_eq!(report.mode, "raw_udp_parser_state_adapter");
}

#[test]
fn raw_reprocessing_cannot_erase_recorded_loss_or_context_markers_even_with_all_packets_present() {
    use f1_halo_telemetry::telemetry::{CarStatus, LapData, LapTiming, SessionData};
    for marker in 0..4 {
        let directory = Directory::new();
        let path = directory.capture();
        let mut writer = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
        let mut bytes = [0; 4096];
        let frames = synthetic::session();
        let order: Vec<_> = if marker == 3 {
            (0..150).chain(80..frames.len()).collect()
        } else {
            (0..frames.len()).collect()
        };
        for (ordinal, &index) in order.iter().enumerate() {
            let frame = &frames[index];
            let captured_us = ordinal as u64 * 100_000 + 10_000;
            let restoring = marker == 3 && ordinal == 150;
            if restoring {
                let mut event = [0; 45];
                event[..2].copy_from_slice(&2026u16.to_le_bytes());
                event[2] = 25;
                event[3] = 1;
                event[5] = 1;
                event[6] = 3;
                event[7..15].copy_from_slice(&7u64.to_le_bytes());
                event[15..19]
                    .copy_from_slice(&(frames[149].game_time_s.unwrap() as f32).to_le_bytes());
                event[19..23].copy_from_slice(&150u32.to_le_bytes());
                event[23..27].copy_from_slice(&150u32.to_le_bytes());
                event[28] = 255;
                event[29..33].copy_from_slice(b"FLBK");
                event[33..37].copy_from_slice(&81u32.to_le_bytes());
                event[37..41]
                    .copy_from_slice(&(frames[80].game_time_s.unwrap() as f32).to_le_bytes());
                writer.datagram(captured_us - 1, &event).unwrap();
            }
            let progress = frame.lap.unwrap().value;
            let inputs = frame.inputs.unwrap().value;
            let header = Header {
                format: 2026,
                game_year: 25,
                major: 1,
                session_uid: 7,
                player: 0,
                session_time: frame.game_time_s.unwrap() as f32,
                frame: index as u32 + 1,
                overall_frame: ordinal as u32 + 1,
                ..Default::default()
            };
            for (packet_index, packet) in [
                Packet::Session(
                    Header {
                        packet_id: 1,
                        ..header
                    },
                    SessionData {
                        track_id: 0,
                        track_length_m: 1000,
                        session_type: 18,
                        safety_car: Some(0),
                        ..Default::default()
                    },
                ),
                Packet::Status(
                    Header {
                        packet_id: 7,
                        ..header
                    },
                    CarStatus {
                        visual_compounds: [16; 24],
                        fia_flag: Some(1),
                        ..Default::default()
                    },
                ),
                Packet::Telemetry(
                    Header {
                        packet_id: 6,
                        ..header
                    },
                    CarTelemetry {
                        speed_kmh: (inputs.speed_mps * 3.6) as u16,
                        throttle: inputs.throttle as f32,
                        gear: 6,
                        rpm: 11000,
                        ..Default::default()
                    },
                ),
                Packet::Lap(
                    Header {
                        packet_id: 2,
                        ..header
                    },
                    LapData {
                        current_lap: progress.number,
                        result_status: 2,
                        driver_status: 1,
                        distance_m: Some(progress.distance_m as f32),
                        timing: Some(LapTiming {
                            current_ms: progress.elapsed_ms,
                            last_ms: progress.previous_ms,
                            distance_m: progress.distance_m as f32,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let size = telemetry::demo::encode(packet, &mut bytes);
                assert!(size > 0);
                writer
                    .datagram(
                        captured_us + if restoring && packet_index > 0 { 2 } else { 0 },
                        &bytes[..size],
                    )
                    .unwrap();
                if restoring && packet_index == 0 {
                    let mut loss = frame.clone();
                    loss.captured_us = captured_us + 1;
                    loss.discontinuity = true;
                    writer.frame(&loss).unwrap();
                }
            }
            if (marker == 1 || marker == 2) && index == 80 {
                let mut loss = frame.clone();
                loss.captured_us = captured_us + 1;
                loss.discontinuity = marker == 1;
                loss.missing_source_context = marker == 2;
                writer.frame(&loss).unwrap();
            }
        }
        writer
            .finish(u64::from(marker == 1 || marker == 3), None)
            .unwrap();
        let report = raw_replay::analyze(&path, false).unwrap();
        assert_eq!(
            report.raw_packets,
            order.len() as u64 * 4 + u64::from(marker == 3)
        );
        assert_eq!(
            report.analysis.diagnostics.eligible_laps,
            if marker == 0 { 4 } else { 3 }
        );
        assert_eq!(
            report.recorded_loss_markers,
            u64::from(marker == 1 || marker == 3)
        );
        assert_eq!(report.recorded_context_markers, u64::from(marker == 2));
        if marker > 0 {
            assert!(
                report.analysis.sessions[0].laps[0]
                    .rejection_reasons
                    .iter()
                    .any(|r| r
                        == if marker != 2 {
                            "queue_loss"
                        } else {
                            "missing_source_context"
                        })
            );
        }
        if marker == 3 {
            assert_eq!(report.analysis.diagnostics.supported_rollbacks, 1);
        }
    }
}

#[test]
fn bundle_contains_reviewable_artifacts_without_creating_ground_truth() {
    let directory = Directory::new();
    let path = directory.capture();
    let mut recorder = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
    for frame in synthetic::session() {
        recorder.frame(&frame).unwrap();
    }
    recorder.finish(0, None).unwrap();
    let output = directory.0.join("bundle");
    let summary = bundle::export(&path, &output, None).unwrap();
    assert!(summary.capture_complete);
    assert_eq!(summary.frames, 801);
    assert_eq!(summary.independently_reviewed_laps, 0);
    for name in [
        "capture.f1rie",
        "analysis.json",
        "annotations.json",
        "timeline.csv",
        "quality.csv",
        "laps.csv",
        "REPORT.md",
        "bundle.json",
    ] {
        assert!(output.join(name).exists(), "missing {name}");
    }
    let labels: validation::Annotations =
        validation::read_json(&output.join("annotations.json")).unwrap();
    assert!(
        labels
            .laps
            .iter()
            .all(|l| !l.reviewed && l.expected_eligible.is_none())
    );
    assert!(bundle::export(&path, &output, None).is_err());
}

#[test]
fn extended_channels_reject_non_finite_values_and_old_frames_default_to_unavailable() {
    let original = synthetic::session()[0].clone();
    let mut json = serde_json::to_value(&original).unwrap();
    json.as_object_mut().unwrap().remove("extra");
    let old: Frame = serde_json::from_value(json).unwrap();
    assert_eq!(old.extra, Default::default());
    let mut frame = original;
    frame.extra.dynamics = Some(Channel {
        value: f1_halo_telemetry::intelligence::model::Dynamics {
            velocity_world_mps: Some([f64::NAN, 0.0, 0.0]),
            ..Default::default()
        },
        source: Source::Synthetic,
        frame: 0,
        age_us: 0,
    });
    assert!(frame.validate().is_err());
}

#[test]
fn extended_udp_packets_use_independent_documented_2025_and_2026_offsets() {
    fn wire(format: u16, id: u8, size: usize, player: u8) -> Vec<u8> {
        let mut b = vec![0; size];
        b[..2].copy_from_slice(&format.to_le_bytes());
        b[2] = 25;
        b[5] = 1;
        b[6] = id;
        b[27] = player;
        b
    }
    fn float(b: &mut [u8], at: usize, v: f32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (format, cars) in [(2025u16, 22), (2026, 24)] {
        let player = cars - 1;
        let mut setup = wire(format, 5, 29 + 50 * cars as usize + 4, player);
        let at = 29 + 50 * player as usize;
        setup[at] = 25;
        setup[at + 1] = 30;
        setup[at + 26] = 90;
        setup[at + 27] = 55;
        setup[at + 28] = 65;
        float(&mut setup, at + 4, -2.5);
        float(&mut setup, at + 12, 0.1);
        float(&mut setup, at + 46, 10.0);
        for i in 0..4 {
            float(&mut setup, at + 29 + i * 4, 23.0 + i as f32);
        }
        let Packet::Setup(_, data) = telemetry::parse(&setup).unwrap() else {
            panic!("setup not decoded")
        };
        assert_eq!(data.wings, [25, 30]);
        assert_eq!(data.camber_deg[0], -2.5);
        assert_eq!(data.brake_bias_pct, 55);
        assert_eq!(data.tyre_pressure_psi, [23.0, 24.0, 25.0, 26.0]);
        assert_eq!(data.fuel_load_kg, 10.0);
        for cut in 0..setup.len() {
            assert!(telemetry::parse(&setup[..cut]).is_err());
        }
        setup[5] = 2;
        assert!(telemetry::parse(&setup).is_err());
        let mut motion_ex = wire(format, 13, 273, player);
        for i in 0..4 {
            float(&mut motion_ex, 29 + 48 + i * 4, 70.0 + i as f32);
            float(&mut motion_ex, 29 + 64 + i * 4, 0.01 * i as f32);
        }
        float(&mut motion_ex, 29 + 144, 0.2);
        let Packet::MotionEx(_, data) = telemetry::parse(&motion_ex).unwrap() else {
            panic!("MotionEx not decoded")
        };
        assert_eq!(data.wheel_speed_native, [70.0, 71.0, 72.0, 73.0]);
        assert!((data.angular_velocity_rad_s[0] - 0.2).abs() < 1e-6);
        for cut in 0..motion_ex.len() {
            assert!(telemetry::parse(&motion_ex[..cut]).is_err());
        }
        float(&mut motion_ex, 29 + 64, f32::NAN);
        assert!(telemetry::parse(&motion_ex).is_err());
        let stride = if format == 2025 { 60 } else { 54 };
        let at = 29 + stride * player as usize;
        let mut motion = wire(format, 0, 29 + stride * cars as usize, player);
        motion[at + 24..at + 26].copy_from_slice(&32767i16.to_le_bytes());
        motion[at + 30..at + 32].copy_from_slice(&32767i16.to_le_bytes());
        float(&mut motion, at + 12, 50.0);
        if format == 2025 {
            float(&mut motion, at + 36, 1.2);
            float(&mut motion, at + 40, -2.5);
            float(&mut motion, at + 44, 1.0);
            float(&mut motion, at + 48, 0.5);
        } else {
            for (i, v) in [123i16, -456, 789].iter().enumerate() {
                motion[at + 36 + i * 2..at + 38 + i * 2].copy_from_slice(&v.to_le_bytes());
            }
            float(&mut motion, at + 42, 0.5);
        }
        let Packet::Motion(_, data) = telemetry::parse(&motion).unwrap() else {
            panic!("motion not decoded")
        };
        let data = data.player_dynamics.unwrap();
        assert_eq!(data.velocity_mps[0], 50.0);
        assert_eq!(data.orientation_rad[0], 0.5);
        if format == 2025 {
            assert_eq!(data.acceleration_g.unwrap(), [1.2, 1.0, -2.5]);
        } else {
            assert!(data.acceleration_g.is_none());
            assert_eq!(data.acceleration_quantized_native, Some([123, -456, 789]));
        }
    }
}

#[test]
fn rejected_oversized_records_are_latched_even_if_finish_has_no_explicit_error() {
    let directory = Directory::new();
    let mut recorder = SessionRecorder::create(
        &directory.capture(),
        RecordingOptions {
            segment_bytes: 8192,
            ..options()
        },
        Config::default(),
    )
    .unwrap();
    let frames = synthetic::session();
    let mut frame = history_frame(&frames, &[20_000; 100], None, 1);
    frame.context.identity.source = Source::Synthetic;
    assert!(recorder.frame(&frame).is_err());
    assert!(recorder.frame(&frames[0]).is_err());
    assert!(!recorder.finish(0, None).unwrap().complete);
    let mut replay = Replay::open(&directory.capture()).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert!(!replay.complete());
    assert_eq!(replay.recovery.frames, 0);
}

#[test]
fn missing_history_times_stay_provisional_and_midlap_condition_changes_are_excluded() {
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.context.session_type = Some(15);
    }
    let mut engine = ingest(&frames);
    engine
        .ingest(&history_frame(&frames, &[0, 0, 0, 0], Some(0), 1))
        .unwrap();
    assert_eq!(engine.diagnostics().eligible_laps, 4);
    assert_eq!(engine.diagnostics().history_invalidations, 0);
    for frame in &mut frames {
        let changed =
            frame.lap.unwrap().value.number == 1 && frame.lap.unwrap().value.distance_m >= 500.0;
        frame.extra.resources = Some(Channel {
            value: f1_halo_telemetry::intelligence::model::Resources {
                abs: Some(changed),
                ..Default::default()
            },
            source: Source::Synthetic,
            frame: frame.lap.unwrap().frame,
            age_us: 0,
        });
    }
    let report = ingest(&frames).report();
    assert!(!report.sessions[0].laps[0].eligible);
    assert!(
        report.sessions[0].laps[0]
            .rejection_reasons
            .iter()
            .any(|v| v == "comparison_conditions_changed")
    );
}

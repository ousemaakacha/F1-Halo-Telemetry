use f1_halo_telemetry::intelligence::{
    analysis::{Engine, LapConfirmation, PauseEvidence, TelemetryIntegrity},
    model::{Channel, Conditions, Flashback, Frame, HistoryLap, Source},
    recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
    synthetic,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Scenario {
    base: Vec<Frame>,
    frames: Vec<Frame>,
    clock: u64,
    overall: u32,
    timeline: u64,
}
impl Scenario {
    fn new() -> Self {
        Self {
            base: synthetic::session(),
            frames: Vec::new(),
            clock: 0,
            overall: 0,
            timeline: 0,
        }
    }
    fn push(&mut self, index: usize) {
        let mut frame = self.base[index].clone();
        self.clock += 100_000;
        self.overall += 1;
        frame.captured_us = self.clock;
        frame.context.identity.timeline = self.timeline;
        frame.extra.lap_game_frame = Some(index as u32);
        for value in [
            &mut frame.lap.as_mut().unwrap().frame,
            &mut frame.inputs.as_mut().unwrap().frame,
            &mut frame.position_m.as_mut().unwrap().frame,
        ] {
            *value = self.overall;
        }
        self.frames.push(frame);
    }
    fn range(&mut self, range: std::ops::Range<usize>) {
        for index in range {
            self.push(index);
        }
    }
    fn pause(&mut self, duration_us: u64, missing_channels: bool) {
        let mut frame = self.frames.last().unwrap().clone();
        self.clock += duration_us;
        self.overall += 1;
        frame.captured_us = self.clock;
        frame.driving = false;
        for age in [
            &mut frame.lap.as_mut().unwrap().age_us,
            &mut frame.inputs.as_mut().unwrap().age_us,
            &mut frame.position_m.as_mut().unwrap().age_us,
        ] {
            *age += duration_us;
        }
        frame.extra.pause = Some(Channel {
            value: true,
            source: Source::Synthetic,
            frame: self.overall,
            age_us: 0,
        });
        if missing_channels {
            frame.lap = None;
            frame.inputs = None;
            frame.position_m = None;
        }
        self.frames.push(frame);
    }
    fn rewind(&mut self, index: usize, target: bool) {
        self.timeline += 1;
        self.push(index);
        let frame = self.frames.last_mut().unwrap();
        if target {
            frame.extra.flashback = Some(Channel {
                value: Flashback {
                    frame: index as u32,
                    game_time_s: frame.game_time_s.unwrap(),
                },
                source: Source::Synthetic,
                frame: self.overall,
                age_us: 0,
            });
        }
    }
    fn finish(mut self, from: usize) -> Vec<Frame> {
        self.range(from..self.base.len());
        self.frames
    }
}

fn analyze(frames: &[Frame]) -> Engine {
    let mut engine = Engine::default();
    for frame in frames {
        engine.ingest(frame).unwrap();
    }
    engine
}

fn assert_replay(frames: &[Frame]) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path: PathBuf = std::env::temp_dir().join(format!(
        "rie-lifecycle-{}-{}.f1rie",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut writer = Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap();
    let mut live = Engine::default();
    for frame in frames {
        writer.frame(frame).unwrap();
        live.ingest(frame).unwrap();
    }
    assert!(writer.finish(0, None).unwrap().complete);
    let mut replay = Replay::open(&path).unwrap();
    let mut engine = Engine::default();
    let mut count = 0;
    while let Some(frame) = replay.next_frame().unwrap() {
        assert_eq!(frame, frames[count]);
        engine.ingest(&frame).unwrap();
        count += 1;
    }
    assert!(replay.complete());
    assert_eq!(count, frames.len());
    assert_eq!(
        serde_json::to_value(engine.report()).unwrap(),
        serde_json::to_value(live.report()).unwrap()
    );
    drop(replay);
    fs::remove_file(path).unwrap();
}

#[test]
fn short_long_and_repeated_explicit_pauses_preserve_the_lap_and_reference() {
    for duration in [100_000, 2_000_000, 180_000_000] {
        let mut s = Scenario::new();
        s.range(0..80);
        s.pause(duration, true);
        s.range(80..120);
        s.pause(duration, false);
        let frames = s.finish(120);
        let report = analyze(&frames).report();
        assert_eq!(report.diagnostics.eligible_laps, 4);
        assert_eq!(report.sessions[0].reference_sequence, Some(3));
        let lap = &report.sessions[0].laps[0];
        assert_eq!(lap.total_ms, Some(20_000));
        assert_eq!(lap.samples, 200);
        assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
        assert_eq!(lap.pauses.len(), 2);
        assert!(lap.pauses.iter().all(|p| p.continuity_verified));
        assert!(lap.performance_reference_eligible);
        assert!(!lap.flashbacks_present);
        assert_replay(&frames);
    }
}

#[test]
fn pause_immediately_before_the_finish_keeps_one_official_lap() {
    let mut s = Scenario::new();
    s.range(0..200);
    s.pause(60_000_000, true);
    let frames = s.finish(200);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.sessions[0].laps.len(), 4);
    assert_eq!(report.sessions[0].laps[0].pauses.len(), 1);
    assert_eq!(report.sessions[0].laps[1].pauses.len(), 0);
    assert_replay(&frames);
}

#[test]
fn frozen_offline_clocks_can_explain_wall_silence_without_widening_driving_limits() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.clock += 60_000_000;
    let frames = s.finish(80);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(
        report.sessions[0].laps[0].pauses[0].evidence,
        PauseEvidence::FrozenGameClock
    );
    assert_replay(&frames);
}

#[test]
fn delayed_udp_reacquisition_during_a_frozen_clock_is_verified_on_fresh_lap_data() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.clock += 30_000_000;
    let mut stale = s.frames.last().unwrap().clone();
    stale.captured_us = s.clock;
    stale.driving = false;
    stale.lap = None;
    stale.inputs = None;
    stale.position_m = None;
    s.frames.push(stale);
    let frames = s.finish(80);
    assert_eq!(analyze(&frames).diagnostics().eligible_laps, 4);
    assert_replay(&frames);
}

#[test]
fn moving_game_clock_disconnections_remain_real_gaps() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.clock += 1_000_000;
    s.range(90..801);
    let report = analyze(&s.frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert!(!lap.pauses_present);
    assert!(lap.rejection_reasons.iter().any(|r| r == "sample_gap"));
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Discontinuous);
    assert_eq!(lap.descriptive_segments.len(), 2);
    assert_replay(&s.frames);
}

#[test]
fn missing_clock_cannot_turn_a_disconnect_into_a_pause() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.clock += 30_000_000;
    s.range(80..801);
    s.frames[80].game_time_s = None;
    let report = analyze(&s.frames).report();
    assert!(!report.sessions[0].laps[0].eligible);
    assert!(!report.sessions[0].laps[0].pauses_present);
}

#[test]
fn pause_does_not_hide_motion_invalidity_or_queue_loss() {
    for failure in 0..4 {
        let mut s = Scenario::new();
        s.range(0..80);
        s.pause(20_000_000, true);
        let mut frames = s.finish(80);
        match failure {
            0 => {
                frames[81].lap.as_mut().unwrap().value.distance_m += 100.0;
            }
            1 => {
                frames[81].lap.as_mut().unwrap().value.invalid = true;
            }
            2 => {
                frames[80].discontinuity = true;
            }
            _ => {
                frames[81].game_time_s = Some(99.0);
            }
        }
        let report = analyze(&frames).report();
        let lap = &report.sessions[0].laps[0];
        assert!(!lap.eligible, "{failure}");
        if failure == 1 {
            assert_eq!(lap.official_game_validity, LapConfirmation::Invalidated);
        } else {
            assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Discontinuous);
        }
        assert_replay(&frames);
    }
}

#[test]
fn new_session_during_pause_does_not_resume_the_old_lap() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.pause(20_000_000, true);
    let mut frames = s.finish(80);
    for frame in &mut frames[81..] {
        frame.context.identity.session_uid += 1;
    }
    let report = analyze(&frames).report();
    assert_eq!(report.sessions.len(), 2);
    assert!(!report.sessions[0].laps[0].eligible);
    assert!(!report.sessions[1].laps[0].eligible);
    assert_replay(&frames);
}

#[test]
fn single_flashback_replaces_only_the_abandoned_analytical_suffix() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    let session = &report.sessions[0];
    let lap = &session.laps[0];
    assert_eq!(report.sessions.len(), 1);
    assert_eq!(session.laps.len(), 4);
    assert_eq!(lap.samples, 200);
    assert_eq!(lap.total_ms, Some(20_000));
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
    assert!(lap.descriptive_analysis_eligible);
    assert!(!lap.performance_reference_eligible);
    assert_eq!(lap.descriptive_segments.len(), 1);
    assert_eq!(lap.flashbacks, 1);
    assert_eq!(session.flashbacks[0].discarded_samples, 69);
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert_eq!(report.diagnostics.supported_rollbacks, 1);
    assert_eq!(session.pace.unwrap().count, 3);
    assert_eq!(session.reference_sequence, Some(3));
    assert_replay(&frames);
}

#[test]
fn repeated_flashbacks_do_not_duplicate_samples_lap_times_or_statistics() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    s.range(81..120);
    s.rewind(90, true);
    let frames = s.finish(91);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(lap.samples, 200);
    assert_eq!(lap.flashbacks, 2);
    assert_eq!(report.diagnostics.supported_rollbacks, 2);
    assert_eq!(report.sessions[0].laps.len(), 4);
    assert_eq!(report.sessions[0].pace.unwrap().count, 3);
    assert_replay(&frames);
}

#[test]
fn rollback_across_the_finish_revokes_the_abandoned_completed_lap() {
    let mut s = Scenario::new();
    s.range(0..250);
    s.rewind(160, true);
    let frames = s.finish(161);
    let report = analyze(&frames).report();
    let session = &report.sessions[0];
    assert_eq!(
        session
            .laps
            .iter()
            .map(|l| l.observed_number)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
    assert_eq!(session.laps[0].samples, 200);
    assert!(!session.laps[0].eligible);
    assert!(session.laps[1].eligible);
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert_eq!(report.diagnostics.rejected_laps, 1);
    assert_eq!(
        session
            .laps
            .iter()
            .filter(|l| l.total_ms == Some(20_000))
            .count(),
        1
    );
    assert_replay(&frames);
}

#[test]
fn rollback_removes_abandoned_invalidations_but_preserves_earlier_game_invalidity() {
    for before_target in [false, true] {
        let mut s = Scenario::new();
        s.range(0..150);
        s.frames[if before_target { 50 } else { 120 }]
            .lap
            .as_mut()
            .unwrap()
            .value
            .invalid = true;
        s.rewind(80, true);
        let frames = s.finish(81);
        let report = analyze(&frames).report();
        let lap = &report.sessions[0].laps[0];
        assert_eq!(
            lap.rejection_reasons.iter().any(|r| r == "invalid_lap"),
            before_target
        );
        assert_eq!(
            lap.official_game_validity == LapConfirmation::Invalidated,
            before_target
        );
        assert!(!lap.eligible);
        assert_replay(&frames);
    }
}

#[test]
fn official_history_invalidates_a_reconstructed_flashback_lap_independently() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    let mut frames = s.finish(81);
    // History numbers are observable outside Time Trial's frequently fixed lap counter.
    for frame in &mut frames {
        frame.context.session_type = Some(15);
    }
    let mut history = frames.last().unwrap().clone();
    history.captured_us += 1000;
    history.extra.history = Some(Channel {
        value: vec![HistoryLap {
            number: 1,
            total_ms: 20_000,
            valid: false,
        }],
        source: Source::Synthetic,
        frame: 9000,
        age_us: 0,
    });
    frames.push(history);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(lap.official_game_validity, LapConfirmation::Invalidated);
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
    assert!(lap.descriptive_analysis_eligible);
    assert!(!lap.eligible);
    assert_replay(&frames);
}

#[test]
fn missing_restore_target_keeps_legacy_normalized_replay_conservative() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, false);
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(lap.flashbacks_present);
    assert!(!lap.eligible);
    assert!(
        lap.rejection_reasons
            .iter()
            .any(|r| r == "flashback_unresolved")
    );
    assert_eq!(report.diagnostics.unresolved_rollbacks, 1);
    assert_eq!(report.sessions[0].laps.len(), 4);
    assert_replay(&frames);
}

#[test]
fn restore_before_the_recorded_prefix_cannot_invent_missing_samples() {
    let mut s = Scenario::new();
    s.range(100..150);
    s.rewind(80, true);
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert_eq!(lap.samples, 120);
    assert_eq!(report.diagnostics.supported_rollbacks, 0);
    assert_replay(&frames);
}

#[test]
fn flashback_reacquisition_gap_remains_split_descriptive_coverage() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    let target = s.frames.last().unwrap().extra.flashback;
    s.frames.pop();
    s.range(86..801);
    s.frames[150].extra.flashback = target;
    let report = analyze(&s.frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(report.diagnostics.supported_rollbacks, 1);
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Discontinuous);
    assert_eq!(lap.descriptive_segments.len(), 2);
    assert!(!lap.eligible);
    assert_replay(&s.frames);
}

#[test]
fn queue_loss_at_a_flashback_is_not_erased_by_analytical_rollback() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    let index = s.frames.len() - 1;
    s.frames[index].discontinuity = true;
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    assert!(
        report.sessions[0].laps[0]
            .rejection_reasons
            .iter()
            .any(|r| r == "queue_loss")
    );
    assert_replay(&frames);
}

#[test]
fn additive_lifecycle_fields_do_not_prevent_reading_old_v2_normalized_frames() {
    let mut value = serde_json::to_value(&synthetic::session()[0]).unwrap();
    let extra = value["extra"].as_object_mut().unwrap();
    for key in ["pause", "flashback", "lap_game_frame"] {
        extra.remove(key);
    }
    let frame: Frame = serde_json::from_value(value).unwrap();
    assert!(frame.extra.pause.is_none());
    assert!(frame.extra.flashback.is_none());
    frame.validate().unwrap();
}

#[test]
fn existing_conditions_pause_is_supported_without_the_new_explicit_channel() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.pause(60_000_000, true);
    let p = &mut s.frames[80];
    p.extra.pause = None;
    p.extra.conditions = Some(Channel {
        value: Conditions {
            weather: None,
            track_temperature_c: None,
            air_temperature_c: None,
            paused: true,
            spectating: false,
        },
        source: Source::Synthetic,
        frame: 1,
        age_us: 0,
    });
    let frames = s.finish(80);
    assert_eq!(analyze(&frames).diagnostics().eligible_laps, 4);
    assert_replay(&frames);
}

#[test]
fn official_flashback_event_excludes_performance_use_even_without_a_detectable_clock_rollback() {
    let mut s = Scenario::new();
    s.range(0..81);
    s.frames[80].extra.flashback = Some(Channel {
        value: Flashback {
            frame: 79,
            game_time_s: s.base[79].game_time_s.unwrap(),
        },
        source: Source::Synthetic,
        frame: 81,
        age_us: 0,
    });
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(lap.flashbacks_present);
    assert_eq!(lap.flashbacks, 1);
    assert!(!lap.eligible);
    assert_eq!(report.diagnostics.flashback_events, 1);
    assert_replay(&frames);
}

#[test]
fn late_flashback_event_can_supply_a_target_while_the_original_branch_is_still_retained() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, false);
    s.frames.last_mut().unwrap().driving = false;
    s.push(81);
    s.frames.last_mut().unwrap().extra.flashback = Some(Channel {
        value: Flashback {
            frame: 80,
            game_time_s: s.base[80].game_time_s.unwrap(),
        },
        source: Source::Synthetic,
        frame: 150,
        age_us: 0,
    });
    let frames = s.finish(82);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.supported_rollbacks, 1);
    assert_eq!(report.sessions[0].laps[0].samples, 200);
    assert_eq!(report.sessions[0].laps[0].flashbacks, 1);
    assert_replay(&frames);
}

#[test]
fn late_event_does_not_apply_a_second_rollback_or_double_count_the_flashback() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, false);
    s.range(81..85);
    s.frames.last_mut().unwrap().extra.flashback = Some(Channel {
        value: Flashback {
            frame: 80,
            game_time_s: s.base[80].game_time_s.unwrap(),
        },
        source: Source::Synthetic,
        frame: 150,
        age_us: 0,
    });
    let frames = s.finish(85);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.flashbacks, 1);
    assert_eq!(report.diagnostics.unresolved_rollbacks, 1);
    assert_eq!(report.sessions[0].laps[0].flashbacks, 1);
    assert_eq!(report.sessions[0].flashbacks.len(), 1);
    assert!(!report.sessions[0].flashbacks[0].rollback_supported);
    assert_replay(&frames);
}

#[test]
fn restore_targets_from_another_source_cannot_trim_the_authoritative_timeline() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    s.frames
        .last_mut()
        .unwrap()
        .extra
        .flashback
        .as_mut()
        .unwrap()
        .source = Source::Swofty;
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.supported_rollbacks, 0);
    assert_eq!(report.diagnostics.unresolved_rollbacks, 1);
    assert!(!report.sessions[0].laps[0].eligible);
    assert_replay(&frames);
}

#[test]
fn restored_lap_activity_keeps_available_samples_while_slow_context_channels_reacquire() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.rewind(80, true);
    let mut frames = s.finish(81);
    for frame in &mut frames[150..155] {
        frame.driving = false;
        frame.context.track_length_m = None;
        frame.context.mod_track = None;
        frame.context.session_type = None;
        frame.context.team_id = None;
        frame.context.compound = None;
        let lap = frame.lap.unwrap();
        frame.extra.lap_activity = Some(Channel {
            value: f1_halo_telemetry::intelligence::model::LapActivity {
                driver_status: 4,
                result_status: 2,
            },
            source: lap.source,
            frame: lap.frame,
            age_us: 0,
        });
    }
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(report.diagnostics.supported_rollbacks, 1);
    assert_eq!(lap.samples, 200);
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
    assert_eq!(lap.descriptive_segments.len(), 1);
    assert!(
        !lap.rejection_reasons
            .iter()
            .any(|r| r == "not_driving" || r == "sample_gap")
    );
    assert_replay(&frames);
}

#[test]
fn first_restored_packet_before_the_overall_header_advances_is_not_analyzed_twice() {
    let mut s = Scenario::new();
    s.range(0..150);
    s.frames.last_mut().unwrap().extra.flashback = Some(Channel {
        value: Flashback {
            frame: 80,
            game_time_s: s.base[80].game_time_s.unwrap(),
        },
        source: Source::Synthetic,
        frame: 150,
        age_us: 0,
    });
    s.push(80);
    s.timeline = 1;
    s.push(81);
    let frames = s.finish(82);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(report.diagnostics.supported_rollbacks, 1);
    assert_eq!(report.diagnostics.pauses, 0);
    assert_eq!(lap.samples, 200);
    assert_eq!(lap.flashbacks, 1);
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
    assert_replay(&frames);
}

#[test]
fn official_lap_invalidity_observed_during_pause_is_not_lost_on_resume() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.pause(1_000_000, false);
    let paused = &mut s.frames[80];
    let lap = paused.lap.as_mut().unwrap();
    lap.age_us = 0;
    lap.frame = s.overall;
    lap.value.invalid = true;
    let frames = s.finish(80);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert_eq!(lap.official_game_validity, LapConfirmation::Invalidated);
    assert!(lap.pauses[0].continuity_verified);
    assert_replay(&frames);
}

#[test]
fn official_history_can_revoke_a_completed_reference_while_driving_analysis_is_paused() {
    let mut s = Scenario::new();
    s.range(0..250);
    s.pause(1_000_000, true);
    let pause = s.frames.last_mut().unwrap();
    pause.extra.history = Some(Channel {
        value: vec![HistoryLap {
            number: 1,
            total_ms: 20_000,
            valid: false,
        }],
        source: Source::Synthetic,
        frame: 251,
        age_us: 0,
    });
    let engine = analyze(&s.frames);
    let report = engine.report();
    assert_eq!(report.sessions[0].reference_sequence, None);
    assert_eq!(
        report.sessions[0].laps[0].official_game_validity,
        LapConfirmation::Invalidated
    );
    let frames = s.finish(250);
    assert_replay(&frames);
}

fn expired_context_with_fresh_lap_activity(frame: &mut Frame) {
    frame.driving = false;
    frame.context.track_length_m = None;
    frame.context.track_id = None;
    frame.context.mod_track = None;
    frame.context.session_type = None;
    frame.context.team_id = None;
    frame.context.compound = None;
    let lap = frame.lap.unwrap();
    frame.extra.lap_activity = Some(Channel {
        value: f1_halo_telemetry::intelligence::model::LapActivity {
            driver_status: 4,
            result_status: 2,
        },
        source: lap.source,
        frame: lap.frame,
        age_us: 0,
    });
}

#[test]
fn long_pause_near_finish_defers_admission_until_expired_context_is_reconfirmed() {
    let mut s = Scenario::new();
    s.range(0..200);
    s.pause(60_000_000, true);
    let mut frames = s.finish(200);
    for frame in &mut frames[201..206] {
        expired_context_with_fresh_lap_activity(frame);
    }
    let pending = analyze(&frames[..206]).report();
    let lap = &pending.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert!(
        lap.rejection_reasons
            .iter()
            .any(|r| r == "resume_context_pending")
    );
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.diagnostics.rejected_laps, 0);
    assert_eq!(report.diagnostics.last_rejection, None);
    assert_eq!(report.sessions[0].laps[0].samples, 200);
    assert!(report.sessions[0].laps[0].pauses[0].continuity_verified);
    assert_replay(&frames);
}

#[test]
fn metadata_changed_after_a_long_pause_cannot_confirm_the_previous_context() {
    let mut s = Scenario::new();
    s.range(0..200);
    s.pause(60_000_000, true);
    let mut frames = s.finish(200);
    for frame in &mut frames[201..206] {
        expired_context_with_fresh_lap_activity(frame);
    }
    for frame in &mut frames[206..] {
        frame.context.session_type = Some(15);
    }
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert!(
        lap.rejection_reasons
            .iter()
            .any(|r| r == "pause_resume_context_unverified")
    );
    assert_replay(&frames);
}

#[test]
fn caution_reconfirmed_after_pause_reacquisition_still_excludes_the_completed_lap() {
    let mut s = Scenario::new();
    s.range(0..200);
    s.pause(60_000_000, true);
    let mut frames = s.finish(200);
    for frame in &mut frames {
        frame.context.session_type = Some(15);
    }
    for frame in &mut frames[201..206] {
        expired_context_with_fresh_lap_activity(frame);
    }
    frames[206].caution = Some(true);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert!(lap.rejection_reasons.iter().any(|r| r == "caution"));
    assert_eq!(lap.telemetry_integrity, TelemetryIntegrity::Coherent);
    assert_eq!(report.diagnostics.eligible_laps, 2);
    assert_replay(&frames);
}

#[test]
fn unconfirmed_context_after_pause_never_promotes_a_provisional_finished_lap() {
    let mut s = Scenario::new();
    s.range(0..200);
    s.pause(60_000_000, true);
    let mut frames = s.finish(200);
    for frame in &mut frames[201..] {
        expired_context_with_fresh_lap_activity(frame);
    }
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(!lap.eligible);
    assert!(
        lap.rejection_reasons
            .iter()
            .any(|r| r == "pause_resume_context_unverified")
    );
    assert_replay(&frames);
}

#[test]
fn mixed_udp_clock_accepts_documented_swofty_pause_evidence_and_keeps_provenance() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.pause(60_000_000, true);
    let mut frames = s.finish(80);
    for frame in &mut frames {
        frame.context.identity.source = Source::Mixed;
        if let Some(lap) = &mut frame.lap {
            lap.source = Source::Udp;
        }
        if let Some(inputs) = &mut frame.inputs {
            inputs.source = Source::Udp;
        }
        if let Some(position) = &mut frame.position_m {
            position.source = Source::Udp;
        }
        if let Some(pause) = &mut frame.extra.pause {
            pause.source = Source::Swofty;
        }
    }
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(
        report.sessions[0].laps[0].pauses[0].evidence,
        PauseEvidence::GameSignal
    );
    assert_replay(&frames);
}

#[test]
fn another_long_pause_while_metadata_reacquires_does_not_consume_driving_time() {
    let mut s = Scenario::new();
    s.range(0..80);
    s.pause(60_000_000, true);
    s.push(80);
    expired_context_with_fresh_lap_activity(s.frames.last_mut().unwrap());
    s.pause(120_000_000, true);
    let frames = s.finish(81);
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.sessions[0].laps[0].pauses.len(), 2);
    assert_replay(&frames);
}

#[test]
fn flashback_before_the_first_observable_lap_cannot_create_a_performance_reference() {
    let mut s = Scenario::new();
    s.rewind(0, true);
    let frames = s.finish(1);
    let report = analyze(&frames).report();
    let lap = &report.sessions[0].laps[0];
    assert!(lap.flashbacks_present);
    assert!(!lap.eligible);
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert_replay(&frames);
}

#[test]
fn rewind_across_compound_contexts_revokes_abandoned_completions_conservatively() {
    let mut s = Scenario::new();
    s.range(0..250);
    for frame in &mut s.frames[205..] {
        frame.context.compound = Some(17);
    }
    s.rewind(0, true);
    let frames = s.finish(1);
    let report = analyze(&frames).report();
    assert_eq!(report.sessions.len(), 3);
    assert!(
        report.sessions[..2]
            .iter()
            .all(|s| s.reference_sequence.is_none() && s.pace.is_none() && s.laps.is_empty())
    );
    let lap = &report.sessions[2].laps[0];
    assert!(lap.flashbacks_present);
    assert!(!lap.eligible);
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert_replay(&frames);
}

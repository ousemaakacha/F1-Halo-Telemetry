use f1_halo_telemetry::{
    intelligence::{
        Worker, adapter,
        analysis::{Config, Engine, robust_stats},
        model::{Frame, Source},
        recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
        synthetic,
        track::curvature,
    },
    telemetry::{
        CarTelemetry, Header, LapData, LapTiming, Packet, SessionData, Snapshot, TelemetryState,
        Timed, sources::ActiveSource,
    },
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

struct FilePath(PathBuf);
impl FilePath {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "f1-rie-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        Self(directory.join("synthetic.f1rie"))
    }
}
impl Drop for FilePath {
    fn drop(&mut self) {
        let directory = fs::canonicalize(self.0.parent().unwrap()).unwrap();
        assert_eq!(
            directory.parent().unwrap(),
            fs::canonicalize(std::env::temp_dir()).unwrap()
        );
        let _ = fs::remove_dir_all(directory);
    }
}

fn analyze(frames: &[Frame]) -> Engine {
    let mut engine = Engine::default();
    for frame in frames {
        engine.ingest(frame).unwrap();
    }
    engine
}

#[test]
fn repeated_snapshots_of_one_udp_lap_sample_keep_a_stable_receive_clock() {
    use f1_halo_telemetry::telemetry::{CarStatus, Connection, state::LapClock};

    let start = Instant::now();
    let mut engine = Engine::default();
    for frame in synthetic::session() {
        let progress = frame.lap.unwrap();
        let received = start + Duration::from_micros(frame.captured_us) + Duration::from_nanos(500);
        let stamp = |value| Timed {
            value,
            received,
            overall_frame: progress.frame,
        };
        let snapshot = Snapshot {
            source: Connection::Live,
            header: Some(Header {
                format: 2026,
                game_year: 25,
                session_uid: 123,
                overall_frame: progress.frame,
                player: 0,
                session_time: frame.game_time_s.unwrap() as f32,
                ..Header::default()
            }),
            session: Some(Timed {
                value: SessionData {
                    track_id: 0,
                    track_length_m: 1000,
                    session_type: 18,
                    safety_car: Some(0),
                    ..SessionData::default()
                },
                received,
                overall_frame: progress.frame,
            }),
            telemetry: Some(Timed {
                value: CarTelemetry {
                    speed_kmh: 180,
                    throttle: 0.8,
                    gear: 6,
                    rpm: 11000,
                    ..CarTelemetry::default()
                },
                received,
                overall_frame: progress.frame,
            }),
            status: Some(Timed {
                value: CarStatus {
                    visual_compounds: [16; 24],
                    fia_flag: Some(1),
                    ..CarStatus::default()
                },
                received,
                overall_frame: progress.frame,
            }),
            lap_status: Some(stamp(2)),
            driver_status: Some(stamp(1)),
            lap_clock: Some(Timed {
                value: LapClock {
                    number: progress.value.number,
                    pit_status: 0,
                    timing: LapTiming {
                        current_ms: progress.value.elapsed_ms,
                        last_ms: progress.value.previous_ms,
                        distance_m: progress.value.distance_m as f32,
                        ..LapTiming::default()
                    },
                },
                received,
                overall_frame: progress.frame,
            }),
            ..Snapshot::default()
        };
        for delay_ns in [400, 600, 1400] {
            let normalized =
                adapter::normalize(&snapshot, start, received + Duration::from_nanos(delay_ns))
                    .unwrap();
            engine.ingest(&normalized).unwrap();
        }
    }
    let report = engine.report();
    let reasons: Vec<_> = report
        .sessions
        .iter()
        .flat_map(|session| session.laps.iter().map(|lap| &lap.rejection_reasons))
        .collect();
    assert_eq!(
        report.diagnostics.eligible_laps, 4,
        "unexpected rejections: {reasons:?}"
    );
}

#[test]
fn quantized_distance_can_repeat_while_a_valid_lap_clock_advances() {
    let mut frames = Vec::new();
    for frame in synthetic::session() {
        frames.push(frame.clone());
        if frame.lap.unwrap().value.distance_m == 500.0 {
            let mut repeated = frame;
            repeated.captured_us += 10_000;
            repeated.game_time_s = repeated.game_time_s.map(|time| time + 0.01);
            repeated.lap.as_mut().unwrap().value.elapsed_ms += 10;
            frames.push(repeated);
        }
    }
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    let point = report.sessions[0].laps[1]
        .comparison
        .as_ref()
        .unwrap()
        .trace
        .iter()
        .find(|point| point.distance_m == 500.0)
        .unwrap();
    assert_eq!(point.cumulative_delta_ms, 750.0);
}

#[test]
fn missing_metadata_does_not_create_new_sessions_or_erase_completed_laps() {
    let mut frames = synthetic::session();
    for frame in &mut frames[..3] {
        frame.context.team_id = None;
        frame.context.compound = None;
    }
    let paused = &mut frames[250];
    paused.driving = false;
    paused.context.team_id = None;
    paused.context.compound = None;
    paused.context.track_id = None;
    paused.context.track_length_m = None;
    paused.context.session_type = None;
    let report = analyze(&frames).report();
    assert_eq!(report.sessions.len(), 1);
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert!(report.sessions[0].laps[0].eligible);
    assert!(!report.sessions[0].laps[1].eligible);
    assert_eq!(report.sessions[0].context.compound, Some(16));
}

#[test]
fn mixed_and_udp_publications_keep_the_same_ea_lap_domain() {
    let mut frames = synthetic::session();
    for (index, frame) in frames.iter_mut().enumerate() {
        frame.context.session_type = Some(1);
        frame.context.identity.source = if index % 200 == 0 || index % 200 == 199 {
            Source::Udp
        } else {
            Source::Mixed
        };
        frame.lap.as_mut().unwrap().source = Source::Udp;
        frame.position_m.as_mut().unwrap().source = Source::Udp;
        frame.inputs.as_mut().unwrap().source = if frame.context.identity.source == Source::Mixed {
            Source::Swofty
        } else {
            Source::Udp
        };
    }
    let report = analyze(&frames).report();
    assert_eq!(report.sessions.len(), 1);
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.diagnostics.aligned_input_observations, 9);
    assert_eq!(report.diagnostics.aligned_position_observations, 801);
}

#[test]
fn mixed_publications_still_separate_real_identity_and_metadata_changes() {
    for scenario in 0..10 {
        let mut frames = synthetic::session();
        for frame in &mut frames {
            frame.context.identity.source = Source::Udp;
        }
        for frame in &mut frames[250..] {
            frame.context.identity.source = Source::Mixed;
            match scenario {
                0 => frame.context.identity.source = Source::Swofty,
                1 => frame.context.identity.session_uid += 1,
                2 => frame.context.identity.generation += 1,
                3 => frame.context.identity.timeline += 1,
                4 => frame.context.identity.car += 1,
                5 => frame.context.identity.source_epoch += 1,
                6 => frame.context.format = None,
                7 => frame.context.mod_track = Some("synthetic/other-track".into()),
                8 => frame.context.compound = Some(17),
                _ => frame.context.format = Some(2025),
            }
        }
        let report = analyze(&frames).report();
        if scenario == 3 {
            assert_eq!(report.sessions.len(), 1);
            assert!(!report.sessions[0].laps[1].eligible);
            assert!(report.sessions[0].laps[1].flashbacks_present);
            continue;
        }
        assert_eq!(report.sessions.len(), 2, "scenario {scenario}");
        assert!(!report.sessions[1].laps[0].eligible, "scenario {scenario}");
    }
}

#[test]
fn missing_car_metadata_while_driving_excludes_the_lap_without_reusing_stale_values() {
    let mut frames = synthetic::session();
    frames[250].context.compound = None;
    let report = analyze(&frames).report();
    assert_eq!(report.sessions.len(), 1);
    assert!(!report.sessions[0].laps[1].eligible);
    assert!(
        report.sessions[0].laps[1]
            .rejection_reasons
            .iter()
            .any(|reason| reason == "missing_comparison_metadata")
    );
}

#[test]
fn flying_lap_can_start_with_a_zero_clock_before_distance_wraps() {
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.captured_us += 100_000;
        frame.game_time_s = frame.game_time_s.map(|time| time + 0.1);
    }
    let mut preparing = frames[0].clone();
    preparing.captured_us = 0;
    preparing.game_time_s = Some(0.0);
    preparing.lap.as_mut().unwrap().value.distance_m = 995.0;
    frames.insert(0, preparing);
    assert_eq!(analyze(&frames).diagnostics().eligible_laps, 4);
}

#[test]
fn confirmed_finish_trims_samples_that_lag_beyond_the_official_lap_time() {
    let mut frames = synthetic::session();
    frames[199].lap.as_mut().unwrap().value.elapsed_ms = 20_010;
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.sessions[0].laps[0].total_ms, Some(20_000));
    assert_eq!(report.sessions[0].laps[0].observed_end_m, Some(990.0));
}

#[test]
fn spatial_deltas_microsectors_and_geometry_have_known_answers() {
    let report = analyze(&synthetic::session()).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    let session = &report.sessions[0];
    assert_eq!(session.reference_sequence, Some(3));
    let comparison = session.laps[1].comparison.as_ref().unwrap();
    assert_eq!(comparison.total_delta_ms, 1500);
    let point = comparison
        .trace
        .iter()
        .find(|p| p.distance_m == 500.0)
        .unwrap();
    assert!((point.cumulative_delta_ms - 750.0).abs() < 0.001);
    assert!(point.speed_delta_mps.unwrap() < 0.0);
    assert!(point.line_separation_m.unwrap() < 1e-6);
    assert!(
        comparison
            .microsectors
            .iter()
            .all(|s| (s.delta_ms - 150.0).abs() < 0.001)
    );
    assert!(comparison.trace.iter().all(|p| p.distance_m <= 995.0));
    assert!(comparison.microsectors.iter().all(|s| s.end_m <= 995.0));
    let track = session.track.as_ref().unwrap();
    assert_eq!(track.supporting_laps, 4);
    assert!(!track.curves.is_empty());
    assert!(
        track
            .points
            .iter()
            .filter_map(|p| p.signed_curvature_per_m)
            .all(|k| (k - std::f64::consts::TAU / 1000.0).abs() < 1e-9)
    );
}

#[test]
fn interpolation_is_spatial_with_different_sample_positions_and_missing_inputs() {
    let frames: Vec<_> = synthetic::session()
        .into_iter()
        .filter(|frame| {
            let lap = frame.lap.unwrap().value;
            lap.number != 2 || lap.distance_m % 10.0 == 5.0
        })
        .map(|mut frame| {
            if frame.lap.unwrap().value.number == 2 {
                frame.inputs = None;
            }
            frame
        })
        .collect();
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    let comparison = report.sessions[0].laps[1].comparison.as_ref().unwrap();
    let point = comparison
        .trace
        .iter()
        .find(|p| p.distance_m == 500.0)
        .unwrap();
    assert!((point.cumulative_delta_ms - 750.0).abs() < 0.001);
    assert_eq!(point.speed_delta_mps, None);
    assert_eq!(point.brake_delta, None);
    assert!(comparison.trace.iter().all(|p| p.distance_m >= 5.0));
}

#[test]
fn median_and_mad_resist_outliers_and_stddev_requires_two_laps() {
    let stats = robust_stats(&[100.0, 101.0, 102.0, 103.0, 1000.0]).unwrap();
    assert_eq!(stats.median_ms, 102.0);
    assert_eq!(stats.mad_ms, 1.0);
    assert!(stats.mean_ms > 200.0);
    assert_eq!(robust_stats(&[12.0]).unwrap().sample_stddev_ms, None);
    assert!(robust_stats(&[]).is_none());
    assert!(robust_stats(&[f64::NAN]).is_none());
    assert!(robust_stats(&[f64::MAX, f64::MAX]).is_none());
}

#[test]
fn sample_variance_signed_curvature_and_nonlinear_segment_deltas_have_known_answers() {
    let stats = robust_stats(&[100.0, 102.0]).unwrap();
    assert_eq!(stats.mean_ms, 101.0);
    assert_eq!(stats.mad_ms, 1.0);
    assert!((stats.sample_stddev_ms.unwrap() - 2.0_f64.sqrt()).abs() < 1e-12);
    let a = [1.0, 9.0, 0.0];
    let b = [0.0, 3.0, 1.0];
    let c = [-1.0, -2.0, 0.0];
    assert!((curvature(a, b, c).unwrap() - 1.0).abs() < 1e-12);
    assert!((curvature(c, b, a).unwrap() + 1.0).abs() < 1e-12);
    let translate_scale = |v: [f64; 3]| [100.0 + 2.0 * v[0], v[1], -50.0 + 2.0 * v[2]];
    assert!(
        (curvature(translate_scale(a), translate_scale(b), translate_scale(c)).unwrap() - 0.5)
            .abs()
            < 1e-12
    );
    assert_eq!(
        curvature([0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
        Some(0.0)
    );
    let mut frames = synthetic::session();
    for frame in &mut frames {
        let progress = &mut frame.lap.as_mut().unwrap().value;
        if progress.number == 2 {
            let extra = (100.0 * (progress.distance_m / 1000.0 * std::f64::consts::TAU).sin())
                .round() as i32;
            progress.elapsed_ms = (progress.elapsed_ms as i32 + extra) as u32;
        }
    }
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    let comparison = report.sessions[0].laps[1].comparison.as_ref().unwrap();
    assert_eq!(
        comparison
            .trace
            .iter()
            .find(|p| p.distance_m == 250.0)
            .unwrap()
            .cumulative_delta_ms,
        475.0
    );
    assert_eq!(
        comparison
            .microsectors
            .iter()
            .find(|p| p.start_m == 300.0)
            .unwrap()
            .delta_ms,
        114.0
    );
}

#[test]
fn an_older_receive_clock_at_the_timing_line_cannot_confirm_the_previous_lap() {
    let mut frames = synthetic::session();
    frames[200].lap.as_mut().unwrap().age_us = 200_000;
    let report = analyze(&frames).report();
    assert!(
        !report.sessions[0]
            .laps
            .iter()
            .any(|lap| lap.eligible && lap.total_ms == Some(20_000))
    );
    assert!(
        report.sessions[0].laps[0]
            .rejection_reasons
            .iter()
            .any(|reason| reason == "sample_gap")
    );
}

#[test]
fn invalid_pit_inactivity_caution_missing_clock_and_queue_loss_are_latched() {
    for scenario in 0..6 {
        let mut frames = synthetic::session();
        let frame = &mut frames[80];
        match scenario {
            0 => frame.lap.as_mut().unwrap().value.invalid = true,
            1 => frame.lap.as_mut().unwrap().value.pit = true,
            2 => frame.driving = false,
            3 => frame.caution = Some(true),
            4 => frame.lap = None,
            _ => frame.discontinuity = true,
        }
        let report = analyze(&frames).report();
        assert_eq!(report.diagnostics.eligible_laps, 3, "scenario {scenario}");
        let first = &report.sessions[0].laps[0];
        assert!(!first.eligible);
        assert!(!first.rejection_reasons.is_empty());
        assert!(first.comparison.is_none());
        assert_eq!(
            report.diagnostics.last_rejection,
            first.rejection_reasons.first().map(String::as_str)
        );
    }
}

#[test]
fn partial_start_gaps_reversed_progress_and_unknown_flags_are_not_references() {
    for scenario in 0..4 {
        let mut frames = synthetic::session();
        match scenario {
            0 => {
                frames.drain(..30);
            }
            1 => {
                frames.drain(80..90);
            }
            2 => {
                frames[80].lap.as_mut().unwrap().value.distance_m -= 50.0;
            }
            _ => {
                for frame in &mut frames {
                    frame.caution = None;
                    frame.context.session_type = Some(10);
                }
            }
        }
        let report = analyze(&frames).report();
        assert!(!report.sessions[0].laps[0].eligible, "scenario {scenario}");
    }
}

#[test]
fn unchanged_tt_counter_can_cross_the_timing_line() {
    let mut frames = synthetic::session();
    for frame in &mut frames {
        frame.lap.as_mut().unwrap().value.number = 1;
    }
    assert_eq!(analyze(&frames).diagnostics().eligible_laps, 4);
}

#[test]
fn rewind_affects_only_its_lap_while_source_track_and_car_changes_separate_references() {
    for scenario in 0..4 {
        let mut frames = synthetic::session();
        for frame in &mut frames[250..] {
            match scenario {
                0 => frame.context.identity.timeline += 1,
                1 => frame.context.identity.source = Source::Demo,
                2 => frame.context.mod_track = Some("synthetic/other-track".into()),
                _ => frame.context.identity.car = 1,
            }
        }
        let report = analyze(&frames).report();
        if scenario == 0 {
            assert_eq!(report.sessions.len(), 1);
            assert!(report.sessions[0].laps[0].eligible);
            assert!(!report.sessions[0].laps[1].eligible);
            assert!(report.sessions[0].laps[1].flashbacks_present);
            continue;
        }
        assert_eq!(report.sessions.len(), 2);
        assert!(
            report.sessions[0]
                .laps
                .iter()
                .filter_map(|lap| lap.comparison.as_ref())
                .all(|comparison| comparison.reference_sequence == 1)
        );
        assert!(!report.sessions[1].laps[0].eligible);
    }
}

#[test]
fn frame_validation_and_retention_limits_are_enforced() {
    let mut engine = Engine::new(Config {
        max_laps: 2,
        min_track_laps: 2,
        max_sessions: 1,
        ..Config::default()
    })
    .unwrap();
    for frame in synthetic::session() {
        engine.ingest(&frame).unwrap();
    }
    let report = engine.report();
    assert_eq!(report.sessions[0].laps.len(), 2);
    assert_eq!(report.sessions[0].omitted_laps, 2);
    let mut invalid = synthetic::session()[0].clone();
    invalid.captured_us = 100_000_000;
    invalid.inputs.as_mut().unwrap().value.throttle = f64::NAN;
    assert!(engine.ingest(&invalid).is_err());
    invalid.inputs.as_mut().unwrap().value.throttle = 0.5;
    invalid.captured_us = 1;
    assert!(engine.ingest(&invalid).is_err());
    assert!(
        Engine::new(Config {
            sample_step_m: 0.0,
            ..Config::default()
        })
        .is_err()
    );
    assert_eq!(curvature([0.0; 3], [0.0; 3], [1.0; 3]), None);
}

#[test]
fn capture_replay_matches_live_analysis_and_seek_is_repeatable() {
    let path = FilePath::new();
    let frames = synthetic::session();
    let mut recorder = Recorder::create(&path.0, DEFAULT_CAPTURE_LIMIT).unwrap();
    recorder.datagram(0, &[1, 2, 3, 4]).unwrap();
    for frame in &frames {
        recorder.frame(frame).unwrap();
    }
    let stats = recorder.finish(0, None).unwrap();
    assert!(stats.complete);
    assert!(Recorder::create(&path.0, DEFAULT_CAPTURE_LIMIT).is_err());
    let mut replay = Replay::open(&path.0).unwrap();
    let mut engine = Engine::default();
    while let Some(frame) = replay.next_frame().unwrap() {
        engine.ingest(&frame).unwrap();
    }
    assert!(replay.complete());
    assert_eq!(replay.recovery.datagrams, 1);
    assert!(
        serde_json::to_value(engine.report()).unwrap()
            == serde_json::to_value(analyze(&frames).report()).unwrap(),
        "live and replay reports differ"
    );
    replay.seek_to_us(40_000_000).unwrap();
    assert!(replay.next_frame().unwrap().unwrap().captured_us >= 40_000_000);
    replay.rewind().unwrap();
    assert_eq!(replay.next_frame().unwrap().unwrap(), frames[0]);
}

#[test]
fn recovery_accepts_only_a_truncated_tail_and_rejects_corruption_or_unknown_version() {
    let path = FilePath::new();
    let mut recorder = Recorder::create(&path.0, DEFAULT_CAPTURE_LIMIT).unwrap();
    let frames = synthetic::session();
    for frame in &frames[..10] {
        recorder.frame(frame).unwrap();
    }
    recorder.finish(0, None).unwrap();
    let original = fs::read(&path.0).unwrap();
    fs::write(&path.0, &original[..original.len() - 3]).unwrap();
    let mut replay = Replay::open(&path.0).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert_eq!(replay.recovery.frames, 10);
    assert!(replay.recovery.truncated_tail);
    assert!(!replay.complete());
    let mut corrupted = original.clone();
    corrupted[190] ^= 0x80;
    fs::write(&path.0, corrupted).unwrap();
    let failed = match Replay::open(&path.0) {
        Err(_) => true,
        Ok(mut replay) => loop {
            match replay.next_frame() {
                Err(_) => break true,
                Ok(None) => break false,
                _ => (),
            }
        },
    };
    assert!(failed);
    let mut unsupported = original;
    unsupported[6] = 9;
    fs::write(&path.0, unsupported).unwrap();
    assert!(Replay::open(&path.0).is_err());
}

#[test]
fn recorder_stops_at_its_space_limit_and_marks_an_incomplete_capture() {
    let path = FilePath::new();
    let mut recorder = Recorder::create(&path.0, 8192).unwrap();
    let mut failed = false;
    for frame in synthetic::session() {
        if recorder.frame(&frame).is_err() {
            failed = true;
            break;
        }
    }
    assert!(failed);
    recorder
        .finish(1, Some("capture size limit reached".into()))
        .unwrap();
    assert!(fs::metadata(&path.0).unwrap().len() <= 8192);
    let mut replay = Replay::open(&path.0).unwrap();
    while replay.next_frame().unwrap().is_some() {}
    assert!(!replay.complete());
    assert_eq!(replay.recovery.footer.as_ref().unwrap().dropped_inputs, 1);
}

#[test]
fn adapter_preserves_ea_lap_clock_in_mixed_mode_and_never_uses_a_swofty_placeholder() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    for format in [2025, 2026] {
        let mut state = TelemetryState::default();
        let header = Header {
            format,
            game_year: 25,
            session_uid: 123,
            overall_frame: 10,
            player: 0,
            ..Header::default()
        };
        state.apply(
            Packet::Session(
                Header {
                    packet_id: 1,
                    ..header
                },
                SessionData {
                    track_id: 0,
                    track_length_m: 1000,
                    session_type: 18,
                    ..SessionData::default()
                },
            ),
            now,
        );
        state.apply(
            Packet::Telemetry(
                Header {
                    packet_id: 6,
                    ..header
                },
                CarTelemetry::default(),
            ),
            now,
        );
        state.apply(
            Packet::Lap(
                Header {
                    packet_id: 2,
                    ..header
                },
                LapData {
                    current_lap: 2,
                    result_status: 2,
                    driver_status: 1,
                    timing: Some(LapTiming {
                        current_ms: 1000,
                        distance_m: 50.0,
                        ..LapTiming::default()
                    }),
                    ..LapData::default()
                },
            ),
            now,
        );
        state.snapshot.sources.active = ActiveSource::Mixed;
        state.snapshot.current_lap = Some(Timed {
            value: 2,
            received: now,
            overall_frame: 999,
        });
        let frame = adapter::normalize(&state.snapshot, start, now).unwrap();
        assert_eq!(frame.context.format, Some(format));
        assert_eq!(frame.lap.unwrap().frame, 10);
        assert_eq!(frame.inputs.unwrap().source, Source::Swofty);
        assert!(frame.validate().is_ok());
    }
    let mut snapshot = f1_halo_telemetry::telemetry::sources::swofty::parse_live(include_bytes!(
        "fixtures/swofty-live-v1.bin"
    ))
    .unwrap()
    .snapshot(now);
    snapshot.sources.active = ActiveSource::Swofty;
    snapshot.live_context.as_mut().unwrap().value.vehicle = 31;
    let frame = adapter::normalize(&snapshot, start, now).unwrap();
    assert_eq!(frame.context.identity.car, 31);
    assert_eq!(frame.game_time_s, None);
    assert_eq!(frame.lap, None);
    assert_eq!(frame.context.format, None);
    snapshot.live_context = None;
    assert!(adapter::normalize(&snapshot, start, now).is_none());
}

#[test]
fn worker_stops_with_outstanding_producer_clones() {
    let mut worker = Worker::start(Config::default(), None).unwrap();
    let feed = worker.feed();
    feed.snapshot(Snapshot::default(), Instant::now());
    let report = worker.finish().unwrap();
    assert_eq!(report.analysis.diagnostics.frames, 0);
    drop(feed);
}

fn observable_snapshot(now: Instant, frame: u32) -> Snapshot {
    use f1_halo_telemetry::telemetry::{Connection, state::LapClock};
    Snapshot {
        source: Connection::Live,
        header: Some(Header {
            format: 2026,
            game_year: 25,
            session_uid: 123,
            overall_frame: frame,
            player: 0,
            ..Header::default()
        }),
        session: Some(Timed {
            value: SessionData {
                track_id: 0,
                track_length_m: 1000,
                session_type: 18,
                ..SessionData::default()
            },
            received: now,
            overall_frame: frame,
        }),
        telemetry: Some(Timed {
            value: CarTelemetry {
                speed_kmh: 180,
                throttle: 0.8,
                gear: 6,
                rpm: 11000,
                ..CarTelemetry::default()
            },
            received: now,
            overall_frame: frame,
        }),
        lap_status: Some(Timed {
            value: 2,
            received: now,
            overall_frame: frame,
        }),
        driver_status: Some(Timed {
            value: 1,
            received: now,
            overall_frame: frame,
        }),
        lap_clock: Some(Timed {
            value: LapClock {
                number: 1,
                pit_status: 0,
                timing: LapTiming {
                    distance_m: 0.0,
                    current_ms: 0,
                    ..LapTiming::default()
                },
            },
            received: now,
            overall_frame: frame,
        }),
        ..Snapshot::default()
    }
}

#[test]
fn unobservable_source_interruptions_survive_recording_and_replay() {
    let path = FilePath::new();
    let mut worker = Worker::start(Config::default(), Some(path.0.clone())).unwrap();
    let feed = worker.feed();
    let now = Instant::now();
    feed.snapshot(observable_snapshot(now, 1), now);
    feed.snapshot(Snapshot::default(), now + Duration::from_millis(1));
    let later = now + Duration::from_millis(2);
    feed.snapshot(observable_snapshot(later, 2), later);
    let live = worker.finish().unwrap();
    assert_eq!(live.analysis.diagnostics.discontinuities, 1);
    assert!(live.capture.unwrap().complete);
    let mut replay = Replay::open(&path.0).unwrap();
    let mut engine = Engine::default();
    let mut marked = 0;
    while let Some(frame) = replay.next_frame().unwrap() {
        marked += usize::from(frame.missing_source_context);
        engine.ingest(&frame).unwrap();
    }
    assert_eq!(marked, 1);
    assert_eq!(
        serde_json::to_value(live.analysis).unwrap(),
        serde_json::to_value(engine.report()).unwrap()
    );
}

#[test]
fn invalid_normalized_inputs_cannot_leave_a_recording_marked_complete() {
    let path = FilePath::new();
    let mut worker = Worker::start(Config::default(), Some(path.0.clone())).unwrap();
    let now = Instant::now();
    let mut snapshot = observable_snapshot(now, 1);
    snapshot.telemetry.as_mut().unwrap().value.throttle = f32::NAN;
    worker.feed().snapshot(snapshot, now);
    let report = worker.finish().unwrap();
    assert_eq!(report.analysis.diagnostics.invalid_frames, 1);
    assert!(report.analysis_error.is_some());
    assert!(report.recording_error.unwrap().contains("unrecordable"));
    assert!(!report.capture.unwrap().complete);
    let mut replay = Replay::open(&path.0).unwrap();
    assert!(replay.next_frame().unwrap().is_none());
    assert!(!replay.complete());
}

#[test]
fn nominal_track_length_roundoff_does_not_stop_recording_or_change_the_measurement() {
    let path = FilePath::new();
    let mut worker = Worker::start(Config::default(), Some(path.0.clone())).unwrap();
    let now = Instant::now();
    let mut snapshot = observable_snapshot(now, 20_001);
    snapshot.sources.active = ActiveSource::Mixed;
    snapshot.session.as_mut().unwrap().value.track_length_m = 4323;
    let clock = &mut snapshot.lap_clock.as_mut().unwrap().value;
    clock.number = 4;
    clock.timing.distance_m = 4323.0684;
    clock.timing.current_ms = 67_376;
    clock.timing.last_ms = 67_708;
    worker.feed().snapshot(snapshot, now);
    let report = worker.finish().unwrap();
    assert_eq!(report.analysis_error, None);
    assert_eq!(report.recording_error, None);
    assert_eq!(report.analysis.diagnostics.invalid_frames, 0);
    assert!(report.capture.unwrap().complete);
    let mut replay = Replay::open(&path.0).unwrap();
    let mut frame = replay.next_frame().unwrap().unwrap();
    assert_eq!(frame.lap.unwrap().value.distance_m, 4323.068359375);
    frame.lap.as_mut().unwrap().value.distance_m = 4324.0;
    assert_eq!(frame.validate(), Err("invalid normalized lap"));
    assert!(replay.next_frame().unwrap().is_none());
    assert!(replay.complete());
}

#[test]
fn worker_reports_exclusive_recorder_creation_errors_without_overwriting() {
    let path = FilePath::new();
    fs::write(&path.0, b"preserve this capture").unwrap();
    assert!(Worker::start(Config::default(), Some(path.0.clone())).is_err());
    assert_eq!(fs::read(&path.0).unwrap(), b"preserve this capture");
}

#[test]
fn a_missing_finish_time_rejects_that_lap_without_poisoning_later_laps() {
    let mut frames = synthetic::session();
    frames[200].lap.as_mut().unwrap().value.previous_ms = 0;
    let report = analyze(&frames).report();
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert!(!report.sessions[0].laps[0].eligible);
    assert!(report.sessions[0].laps[1].eligible);
}

#[test]
fn actual_udp_records_raw_and_normalized_data_and_matches_offline_analysis() {
    use f1_halo_telemetry::{settings::Settings, telemetry::demo, udp::Receiver};
    use std::net::UdpSocket;

    let path = FilePath::new();
    let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let mut receiver = Receiver::start_with_intelligence(
        &Settings {
            port,
            ..Settings::default()
        },
        false,
        None,
        Some(path.0.clone()),
        || (),
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while receiver.shared.read().unwrap().source
        == f1_halo_telemetry::telemetry::Connection::Waiting
    {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut buffer = [0; 1470];
    for frame_id in 1..=12 {
        for mut packet in demo::sample(frame_id as f32 * 0.02, frame_id) {
            if let Packet::Lap(_, ref mut lap) = packet {
                lap.timing = Some(LapTiming {
                    current_ms: frame_id * 20,
                    distance_m: frame_id as f32 * 2.0,
                    ..LapTiming::default()
                });
            }
            let size = demo::encode(packet, &mut buffer);
            socket
                .send_to(&buffer[..size], ("127.0.0.1", port))
                .unwrap();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    while receiver.shared.read().unwrap().counters.received < 108 {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
    let live = receiver.finish().unwrap();
    assert!(live.recording_error.is_none());
    assert_eq!(live.dropped_inputs, 0);
    assert_eq!(live.capture.as_ref().unwrap().datagrams, 108);
    let mut replay = Replay::open(&path.0).unwrap();
    let mut engine = Engine::default();
    let mut has_clock = false;
    while let Some(frame) = replay.next_frame().unwrap() {
        has_clock |= frame.lap.is_some();
        engine.ingest(&frame).unwrap();
    }
    assert!(has_clock);
    assert!(replay.complete());
    assert!(
        serde_json::to_value(engine.report()).unwrap()
            == serde_json::to_value(live.analysis).unwrap(),
        "UDP live and replay reports differ"
    );
}

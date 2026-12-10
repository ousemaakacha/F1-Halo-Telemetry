//! Synthetic regression inputs. None of these tests is an in-game validation.
use f1_halo_telemetry::{
    intelligence::{
        adapter,
        analysis::{Engine, LapConfirmation},
        model::{Channel, Source},
        recording::{Recorder, Replay},
        synthetic,
    },
    telemetry::{
        self, CarStatus, CarTelemetry, Header, LapData, LapTiming, Packet, SessionData, Snapshot,
        TelemetryState, Timed,
        sources::{ActiveSource, AnalysisSourceReason, FusionRejection, SourceManager, swofty},
        state::LapClock,
    },
};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LIVE: &[u8] = include_bytes!("fixtures/swofty-live-v1.bin");

fn live(frame: u64, paused: bool) -> swofty::LiveFrame {
    let mut bytes = LIVE.to_vec();
    bytes[16..24].copy_from_slice(&frame.to_le_bytes());
    bytes[472] = u8::from(!paused);
    bytes[473] = if paused { 16 } else { 0 };
    swofty::parse_live(&bytes).unwrap()
}

fn udp(now: Instant, game_time_s: f32, frame: u32) -> Snapshot {
    let mut snapshot = swofty::parse_live(LIVE).unwrap().snapshot(now);
    snapshot.live_context = None;
    snapshot.last_packet = Some(now);
    snapshot.udp_local = true;
    snapshot.header = Some(Header {
        format: 2026,
        game_year: 25,
        session_uid: 456,
        session_time: game_time_s,
        frame,
        overall_frame: frame,
        player: 0,
        ..Default::default()
    });
    snapshot.session.as_mut().unwrap().value.track_id = 14;
    snapshot.lap_status = Some(Timed {
        value: 2,
        received: now,
        overall_frame: frame,
    });
    snapshot.driver_status = Some(Timed {
        value: 4,
        received: now,
        overall_frame: frame,
    });
    snapshot.lap_clock = Some(Timed {
        value: LapClock {
            number: 1,
            pit_status: 0,
            timing: LapTiming {
                current_ms: 1000,
                distance_m: 50.0,
                ..Default::default()
            },
        },
        received: now,
        overall_frame: frame,
    });
    snapshot
}

#[test]
fn live_polling_during_a_long_pause_keeps_ea_identity_without_stale_analytical_frames() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut manager = SourceManager::new(now);
    manager.accept(live(1, false), now);
    let original = udp(now, 10.0, 100);
    let (_, analytical, analyze) = manager.snapshots(&original, now);
    assert!(analyze);
    assert_eq!(
        adapter::normalize(&analytical, start, now)
            .unwrap()
            .context
            .identity
            .source,
        Source::Mixed
    );
    for (index, seconds) in [2, 60, 120].into_iter().enumerate() {
        let paused = now + Duration::from_secs(seconds);
        manager.accept(live(index as u64 + 2, true), paused);
        let (hud, analytical, analyze) = manager.snapshots(&original, paused);
        assert_eq!(hud.sources.active, ActiveSource::Swofty);
        assert_eq!(analytical.sources.analysis_active, Some(ActiveSource::Udp));
        assert_eq!(
            analytical.sources.analysis_reason,
            AnalysisSourceReason::EaContextRetained
        );
        assert_eq!(analytical.header.unwrap().session_uid, 456);
        assert!(!analyze, "a Live poll is not a new EA timing observation");
        assert!(
            adapter::normalize(&analytical, start, paused)
                .unwrap()
                .lap
                .is_none()
        );
    }
    let resumed = now + Duration::from_secs(121);
    let current = udp(resumed, 10.05, 101);
    let (_, analytical, analyze) = manager.snapshots(&current, resumed);
    assert!(analyze);
    assert_eq!(analytical.header.unwrap().session_uid, 456);
    assert_eq!(analytical.sources.analysis_switches, 2);
}

#[test]
fn malformed_ea_updates_are_observed_even_when_no_packet_is_accepted() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    let mut input = udp(now, 10.0, 100);
    assert!(manager.snapshots(&input, now).2);
    assert!(!manager.snapshots(&input, now).2);
    input.counters.malformed += 1;
    input.lap_clock = None;
    let (_, analytical, analyze) = manager.snapshots(&input, now);
    assert!(
        analyze,
        "a parser invalidation must reach the analytical worker"
    );
    assert!(
        adapter::normalize(&analytical, now, now)
            .unwrap()
            .lap
            .is_none()
    );
    assert!(!manager.snapshots(&input, now).2);
}

#[test]
fn accepted_ea_flashback_target_survives_the_hud_switch_to_live() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut manager = SourceManager::new(now);
    manager.accept(live(1, false), now);
    manager.snapshots(&udp(now, 10.0, 100), now);
    let pause_at = now + Duration::from_millis(100);
    manager.accept(live(2, true), pause_at);
    let mut packet = udp(pause_at, 10.1, 101);
    packet.session.as_mut().unwrap().value.paused = true;
    packet.flashback = Some(Timed {
        value: telemetry::protocol::Flashback {
            frame: 90,
            session_time: 9.0,
        },
        received: pause_at,
        overall_frame: 101,
    });
    let (hud, analytical, analyze) = manager.snapshots(&packet, pause_at);
    assert_eq!(hud.sources.active, ActiveSource::Swofty);
    assert!(hud.flashback.is_none());
    assert!(analyze);
    let frame = adapter::normalize(&analytical, start, pause_at).unwrap();
    assert_eq!(frame.extra.flashback.unwrap().source, Source::Udp);
    assert_eq!(frame.extra.flashback.unwrap().value.frame, 90);
    assert_eq!(
        frame.extra.routing.unwrap().hud_source,
        Some(Source::Swofty)
    );
}

#[test]
fn explicit_ea_identity_boundary_releases_authority_for_swofty_only() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(live(1, false), now);
    let initial = udp(now, 10.0, 1);
    manager.snapshots(&initial, now);
    let boundary = Snapshot {
        session_generation: initial.session_generation + 1,
        header: Some(Header {
            format: 2026,
            session_uid: 0,
            ..Default::default()
        }),
        ..Default::default()
    };
    let (_, analytical, analyze) = manager.snapshots(&boundary, now);
    assert!(analyze);
    assert_eq!(
        analytical.sources.analysis_active,
        Some(ActiveSource::Swofty)
    );
    let route = adapter::normalize(&analytical, now, now)
        .unwrap()
        .extra
        .routing
        .unwrap();
    assert!(!route.game_clock_supported && !route.stable_track_identity_supported);
    assert!(!route.lap_history_supported && !route.flashback_target_supported);
}

#[test]
fn explicit_acquisition_reset_releases_the_retained_ea_domain_without_joining_uids() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(live(1, false), now);
    let original = udp(now, 10.0, 100);
    manager.snapshots(&original, now);
    let later = now + Duration::from_secs(3);
    manager.accept(live(2, false), later);
    let (_, retained, analyze) = manager.snapshots(&original, later);
    assert!(!analyze);
    assert_eq!(
        retained.sources.analysis_state,
        telemetry::sources::AnalysisState::SourceTransitionPending
    );
    // Receiver::source creates a new manager and clears the UDP state on the new epoch.
    manager = SourceManager::new(later);
    manager.accept(live(3, false), later);
    let (_, fresh, analyze) = manager.snapshots(
        &Snapshot {
            source_epoch: original.source_epoch + 1,
            ..Default::default()
        },
        later,
    );
    assert!(analyze);
    assert_eq!(fresh.sources.analysis_active, Some(ActiveSource::Swofty));
    assert_ne!(
        fresh.header.unwrap().session_uid,
        original.header.unwrap().session_uid
    );
    assert_eq!(fresh.source_epoch, original.source_epoch + 1);
}

#[test]
fn fusion_failures_expose_the_predicate_without_relaxing_it() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(live(1, false), now);
    let mut input = udp(now, 1.0, 1);
    input.udp_local = false;
    let hud = manager.fuse(&input, now);
    assert_eq!(hud.sources.active, ActiveSource::Udp);
    assert_eq!(
        hud.sources.last_fusion_rejection,
        Some(FusionRejection::NonLocalUdp)
    );
    let json = serde_json::to_value(hud.sources).unwrap();
    assert_eq!(json["fusion_rejection_counts"]["NonLocalUdp"], 1);
}

#[test]
fn live_driver_activity_is_tagged_as_swofty_not_as_ea() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut bytes = LIVE.to_vec();
    let car = 480 + 544;
    let detail = car + 208;
    let have =
        u64::from_le_bytes(bytes[car + 8..car + 16].try_into().unwrap()) | (1 << 14) | (1 << 35);
    bytes[car + 8..car + 16].copy_from_slice(&have.to_le_bytes());
    bytes[car + 148] = 2;
    bytes[detail..detail + 4].copy_from_slice(&7u32.to_le_bytes());
    bytes[detail + 4..detail + 8].copy_from_slice(&160u32.to_le_bytes());
    bytes[detail + 8..detail + 16].copy_from_slice(&have.to_le_bytes());
    bytes[detail + 16..detail + 20].copy_from_slice(&1u32.to_le_bytes());
    bytes[detail + 95] = 4;
    let mut manager = SourceManager::new(now);
    manager.accept(swofty::parse_live(&bytes).unwrap(), now);
    let (_, analytical, _) = manager.snapshots(&Snapshot::default(), now);
    let frame = adapter::normalize(&analytical, start, now).unwrap();
    assert_eq!(frame.extra.lap_activity.unwrap().source, Source::Swofty);
    assert_eq!(frame.extra.lap_activity.unwrap().value.driver_status, 4);
}

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "f1-stabilization-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(fs::canonicalize(p).unwrap())
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        assert_eq!(
            self.0.parent().unwrap(),
            fs::canonicalize(std::env::temp_dir()).unwrap()
        );
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn udp_parser_fusion_adapter_pause_engine_and_recorded_replay_keep_one_branch() {
    let directory = Directory::new();
    let path = directory.0.join("synthetic.f1rie");
    let mut recorder = Recorder::create(&path, 32 * 1024 * 1024).unwrap();
    let start = Instant::now();
    let mut manager = SourceManager::new(start);
    let mut state = TelemetryState::default();
    let mut engine = Engine::default();
    let mut wall_pause_us = 0;
    for (index, f) in synthetic::session().into_iter().enumerate() {
        if index == 101 {
            for seconds in 1..=60 {
                let at = start + Duration::from_micros(f.captured_us + seconds * 1_000_000);
                manager.accept(live(index as u64 + seconds, true), at);
                let (hud, _, analyze) = manager.snapshots(&state.snapshot, at);
                assert_eq!(hud.sources.active, ActiveSource::Swofty);
                assert!(!analyze);
            }
            wall_pause_us += 60_000_000;
        }
        let at_us = f.captured_us + wall_pause_us;
        let now = start + Duration::from_micros(at_us);
        manager.accept(live(index as u64 + 1000, false), now);
        let h = Header {
            format: 2026,
            game_year: 25,
            session_uid: 42,
            session_time: f.game_time_s.unwrap() as f32,
            frame: index as u32,
            overall_frame: index as u32,
            player: 0,
            ..Default::default()
        };
        let lap = f.lap.unwrap().value;
        let inputs = f.inputs.unwrap().value;
        let packets = [
            Packet::Session(
                Header { packet_id: 1, ..h },
                SessionData {
                    track_id: 14,
                    track_length_m: 1000,
                    session_type: 18,
                    network_game: Some(false),
                    safety_car: Some(0),
                    ..Default::default()
                },
            ),
            Packet::Lap(
                Header { packet_id: 2, ..h },
                LapData {
                    result_status: 2,
                    driver_status: 4,
                    current_lap: lap.number,
                    distance_m: Some(lap.distance_m as f32),
                    timing: Some(LapTiming {
                        distance_m: lap.distance_m as f32,
                        current_ms: lap.elapsed_ms,
                        last_ms: lap.previous_ms,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            ),
            Packet::Telemetry(
                Header { packet_id: 6, ..h },
                CarTelemetry {
                    speed_kmh: (inputs.speed_mps * 3.6) as u16,
                    throttle: inputs.throttle as f32,
                    brake: inputs.brake as f32,
                    gear: inputs.gear,
                    rpm: inputs.rpm,
                    ..Default::default()
                },
            ),
            Packet::Status(
                Header { packet_id: 7, ..h },
                CarStatus {
                    visual_compounds: [16; 24],
                    actual_compound: Some(16),
                    fia_flag: Some(0),
                    ..Default::default()
                },
            ),
        ];
        for packet in packets {
            let mut wire = [0; 2048];
            let size = telemetry::demo::encode(packet, &mut wire);
            assert!(size > 0);
            recorder.datagram(at_us, &wire[..size]).unwrap();
            assert!(state.apply(telemetry::parse(&wire[..size]).unwrap(), now));
        }
        let (_, analytical, analyze) = manager.snapshots(&state.snapshot, now);
        assert!(analyze);
        let normalized = adapter::normalize(&analytical, start, now).unwrap();
        engine.ingest(&normalized).unwrap();
        recorder.frame(&normalized).unwrap();
    }
    recorder.finish(0, None).unwrap();
    let report = engine.report();
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.diagnostics.context_changes, 1);
    assert_eq!(report.diagnostics.verified_pause_resumes, 1);
    assert_eq!(report.diagnostics.discontinuities, 0);
    let mut replay = Replay::open(&path).unwrap();
    let mut offline = Engine::default();
    while let Some(frame) = replay.next_frame().unwrap() {
        offline.ingest(&frame).unwrap();
    }
    assert!(replay.complete());
    assert_eq!(
        serde_json::to_value(report).unwrap(),
        serde_json::to_value(offline.report()).unwrap()
    );
}

#[test]
fn coherent_swofty_laps_without_track_key_or_history_keep_missing_evidence() {
    let mut engine = Engine::default();
    for mut f in synthetic::session() {
        f.context.identity.source = Source::Swofty;
        f.context.track_id = None;
        f.context.mod_track = None;
        f.game_time_s = None;
        f.lap.as_mut().unwrap().source = Source::Swofty;
        f.inputs.as_mut().unwrap().source = Source::Swofty;
        f.position_m.as_mut().unwrap().source = Source::Swofty;
        engine.ingest(&f).unwrap();
    }
    let report = engine.report();
    assert_eq!(report.diagnostics.eligible_laps, 0);
    let session = &report.sessions[0];
    assert!(session.confirmed_reference_sequence.is_none());
    assert!(!session.source_readiness.game_clock_observed);
    assert!(!session.source_readiness.lap_history_observed);
    for lap in &session.laps {
        assert_eq!(lap.official_game_validity, LapConfirmation::Provisional);
        assert_eq!(
            lap.telemetry_integrity,
            f1_halo_telemetry::intelligence::analysis::TelemetryIntegrity::Coherent
        );
        assert_eq!(lap.rejection_reasons, ["unknown_track_identity"]);
        assert!(!lap.confirmed_reference_eligible);
        let event = &lap.rejection_events[0];
        assert!(event.requirement.contains("stable track"));
        assert!(event.evidence.as_ref().unwrap().game_time_s.is_none());
    }
}

#[test]
fn provisional_performance_reference_is_never_reported_as_confirmed() {
    let mut engine = Engine::default();
    for frame in synthetic::session() {
        engine.ingest(&frame).unwrap();
    }
    let report = engine.report();
    let session = &report.sessions[0];
    assert!(session.reference_sequence.is_some());
    assert!(session.confirmed_reference_sequence.is_none());
    assert!(
        session
            .laps
            .iter()
            .all(|l| l.performance_reference_eligible && !l.confirmed_reference_eligible)
    );
}

#[test]
fn network_privacy_is_separate_from_local_channel_availability_and_expires() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut snapshot = udp(now, 1.0, 1);
    snapshot.sources.active = ActiveSource::Udp;
    snapshot.session.as_mut().unwrap().value.network_game = Some(true);
    let names = &mut snapshot.driver_names.as_mut().unwrap().value;
    names.telemetry_public = [None; 24];
    names.telemetry_public[0] = Some(false);
    names.telemetry_public[1] = Some(false);
    names.telemetry_public[2] = Some(true);
    let mut frame = adapter::normalize(&snapshot, start, now).unwrap();
    assert!(frame.inputs.is_some());
    assert_eq!(frame.private_telemetry_restricted(0), Some(false));
    assert_eq!(frame.private_telemetry_restricted(1), Some(true));
    assert_eq!(frame.private_telemetry_restricted(2), Some(false));
    assert_eq!(frame.private_telemetry_restricted(3), None);
    frame.extra.telemetry_public.as_mut().unwrap().age_us = 10_000_001;
    assert_eq!(frame.private_telemetry_restricted(1), None);
    frame.extra.network_game.as_mut().unwrap().value = false;
    assert_eq!(frame.private_telemetry_restricted(1), Some(false));
    frame.context.identity.source = Source::Swofty;
    assert_eq!(frame.private_telemetry_restricted(0), None);
    frame.extra.network_game = Some(Channel {
        value: true,
        source: Source::Udp,
        frame: 1,
        age_us: frame.captured_us + 1,
    });
    assert!(frame.validate().is_err());
}

#[test]
fn privacy_fields_use_independent_2025_and_2026_wire_offsets() {
    for (format, size, stride, privacy) in [(2025u16, 1284, 57, 39), (2026, 1470, 60, 42)] {
        let mut b = vec![0; size];
        b[..2].copy_from_slice(&format.to_le_bytes());
        b[2] = 25;
        b[5] = 1;
        b[6] = 4;
        b[7..15].copy_from_slice(&1u64.to_le_bytes());
        b[27] = 1;
        b[28] = 255;
        b[29] = 3;
        b[30 + privacy] = 0;
        b[30 + stride + privacy] = 1;
        b[30 + 2 * stride + privacy] = 2;
        let Packet::Participants(_, p) = telemetry::parse(&b).unwrap() else {
            panic!("participants");
        };
        assert_eq!(
            &p.telemetry_public[..4],
            &[Some(false), Some(true), None, None]
        );
    }
}

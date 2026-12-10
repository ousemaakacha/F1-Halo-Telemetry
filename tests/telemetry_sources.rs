use f1_halo_telemetry::telemetry::{
    sources::{
        ActiveSource, SourceManager,
        swofty::{self, FeedError, parse_live, parse_official},
    },
    state::FAST_TTL,
    *,
};
use std::time::{Duration, Instant};

const LIVE: &[u8] = include_bytes!("fixtures/swofty-live-v1.bin");
const OFFICIAL: &[u8] = include_bytes!("fixtures/swofty-v2.bin");

#[test]
fn live_sdk7_9_10_keep_the_verified_legacy_layout_and_local_player() {
    for fixture in [
        LIVE,
        include_bytes!("fixtures/swofty-live-v1-sdk9.bin"),
        include_bytes!("fixtures/swofty-live-v1-sdk10.bin"),
    ] {
        let frame = parse_live(fixture)
            .expect("Independent public SDK fixtures have the verified legacy ABI");
        assert_eq!(frame.player(), Some(1));
        assert_eq!(frame.name(1), Some("Local Driver"));
        assert_eq!(
            frame
                .snapshot(Instant::now())
                .telemetry
                .unwrap()
                .value
                .speed_kmh,
            180
        );
    }
    assert_eq!(swofty::SUPPORTED_LIVE_VERSION_MAX, 10);
}

#[test]
fn live_unreviewed_version_size_and_vehicle_stay_rejected() {
    let fixture = include_bytes!("fixtures/swofty-live-v1-sdk9.bin");
    for (offset, value) in [
        (40, 11),
        (44, 448),
        (480 + 544 + 16, 31),
        (480 + 544 + 208 + 4, 168),
    ] {
        let mut bytes = fixture.to_vec();
        if offset == 480 + 544 + 208 + 4 {
            // Detail.version=0 means explicitly unavailable in the independent SDK fixture.
            set32(&mut bytes, 480 + 544 + 208, 9);
        }
        set32(&mut bytes, offset, value);
        assert!(parse_live(&bytes).is_err(), "offset {offset}");
    }
}

#[test]
fn sdk10_rejects_future_group_versions_and_the_unimplemented_wide_view() {
    let fixture = include_bytes!("fixtures/swofty-live-v1-sdk10.bin");
    for (offset, value) in [
        (40, 11),
        (480, 11),
        (480 + 208, 11),
        (480 + 368, 11),
        (60, 64),
        (68, 32),
        (44, 448),
        (480 + 208 + 4, 168),
    ] {
        let mut bytes = *fixture;
        set32(&mut bytes, offset, value);
        assert!(parse_live(&bytes).is_err(), "SDK10 boundary at {offset}");
    }
    let frame = parse_live(fixture).unwrap().snapshot(Instant::now());
    assert_eq!(frame.time_trial.unwrap().value.current_ms, 27000);
}

fn set32(b: &mut [u8], at: usize, value: u32) {
    b[at..at + 4].copy_from_slice(&value.to_le_bytes());
}
fn set64(b: &mut [u8], at: usize, value: u64) {
    b[at..at + 8].copy_from_slice(&value.to_le_bytes());
}
fn setf(b: &mut [u8], at: usize, value: f32) {
    set32(b, at, value.to_bits());
}

fn udp(now: Instant) -> Snapshot {
    let mut snapshot = parse_live(LIVE).unwrap().snapshot(now);
    snapshot.live_context = None;
    snapshot.udp_local = true;
    let header = snapshot.header.as_mut().unwrap();
    header.format = 2026;
    header.session_uid = 456;
    header.player = 23; // Deliberately different from Swofty's vehicle 1.
    snapshot.driver_status = Some(Timed {
        value: 4,
        received: now,
        overall_frame: 900,
    });
    let names = &mut snapshot.driver_names.as_mut().unwrap().value;
    names.active_cars = 24; // Slot 23 belongs to the active EA range in this fixture.
    names.names[23] = names.names[0];
    names.names[0] = [0; 32];
    let tel = &mut snapshot.telemetry.as_mut().unwrap().value;
    tel.speed_kmh = 200;
    tel.surface_c = [91, 92, 93, 94];
    tel.inner_c = [81, 82, 83, 84];
    snapshot.status.as_mut().unwrap().value.fuel_remaining_laps = -0.5;
    snapshot
}

#[test]
fn inactive_tt_ghost_names_do_not_make_the_active_local_player_ambiguous() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(LIVE).unwrap(), now);
    let mut input = udp(now);
    input.header.as_mut().unwrap().player = 0;
    let names = &mut input.driver_names.as_mut().unwrap().value;
    names.names[0] = names.names[23];
    names.active_cars = 1;
    for slot in 1..24 {
        names.names[slot] = names.names[0];
    }
    assert_eq!(
        manager.snapshots(&input, now).0.sources.active,
        ActiveSource::Mixed
    );
    manager.snapshots(&input, now);
    let diagnostics = manager.diagnostics;
    assert_eq!(diagnostics.fusion_attempts, 2);
    assert_eq!(diagnostics.fusion_succeeded, 2);
    assert_eq!(diagnostics.fusion_unique_decisions, 1);
    assert_eq!(diagnostics.fusion_repeated_decisions, 1);
    assert_eq!(
        diagnostics
            .last_fusion_evidence
            .unwrap()
            .exact_active_name_matches,
        Some(1)
    );
    input.driver_names.as_mut().unwrap().value.active_cars = 2;
    assert_eq!(
        manager.snapshots(&input, now).0.sources.active,
        ActiveSource::Udp
    );
    assert_eq!(
        manager.diagnostics.last_fusion_rejection,
        Some(f1_halo_telemetry::telemetry::sources::FusionRejection::AmbiguousPlayerName)
    );
}

#[test]
fn parses_independent_c_abi_fixtures_and_normalizes_units() {
    assert_eq!(LIVE.len(), swofty::BRIDGE_SIZE);
    assert_eq!(OFFICIAL.len(), swofty::OFFICIAL_SIZE);
    assert_eq!(parse_official(OFFICIAL).unwrap().player, 1);
    let frame = parse_live(LIVE).unwrap();
    assert_eq!(frame.identity(), (123, 7, 3));
    assert_eq!(frame.name(1), Some("Local Driver"));
    assert_eq!(frame.name(99), None);
    let now = Instant::now();
    let snapshot = frame.snapshot(now);
    assert!(snapshot.on_track(now));
    assert_eq!(snapshot.telemetry.unwrap().value.speed_kmh, 180);
    assert_eq!(snapshot.telemetry.unwrap().value.gear, 5);
    assert_eq!(snapshot.telemetry.unwrap().value.rpm, 9000);
    assert_eq!(snapshot.telemetry.unwrap().value.throttle, 0.75);
    assert_eq!(snapshot.status.unwrap().value.ers_joules, 2_000_000.0);
    assert_eq!(
        snapshot.ers_capacity.unwrap().source,
        CapacitySource::Swofty
    );
    assert_eq!(snapshot.lap_counter(now), Some(5));
    assert_eq!(snapshot.current_corner(now), Some((3, None)));
    assert_eq!(snapshot.participant_name(0, now), Some("Local Driver"));
    assert_eq!(snapshot.race_gaps(now)[0].unwrap().millis, 1234);
    assert!(snapshot.radar_contacts(now, 10.0).is_none());
    assert!(snapshot.tyre_temperature(0, false, now).is_none());
    assert!(snapshot.status.unwrap().value.fuel_remaining_laps.is_nan());
    assert!(snapshot.visual_tyre_compound(0, now).is_none());
    let mut large_grid = LIVE.to_vec();
    let own = large_grid[480 + 544..480 + 2 * 544].to_vec();
    large_grid[480 + 31 * 544..480 + 32 * 544].copy_from_slice(&own);
    large_grid[480 + 544..480 + 2 * 544].fill(0);
    set32(&mut large_grid, 480 + 31 * 544 + 16, 31);
    set32(&mut large_grid, 40 + 28, 31);
    set32(&mut large_grid, 40 + 20, 32);
    set32(&mut large_grid, 40 + 24, 32);
    let frame = parse_live(&large_grid).unwrap();
    assert_eq!(frame.player(), Some(31));
    assert_eq!(frame.snapshot(now).header.unwrap().player, 0);
    assert_eq!(frame.snapshot(now).telemetry.unwrap().value.speed_kmh, 180);
}

#[test]
fn validates_size_version_sequence_indices_and_all_truncated_inputs() {
    for length in 0..LIVE.len() {
        assert!(parse_live(&LIVE[..length]).is_err());
    }
    for length in 0..OFFICIAL.len() {
        assert!(parse_official(&OFFICIAL[..length]).is_err());
    }
    let mut b = LIVE.to_vec();
    set32(&mut b, 0, 9);
    assert!(matches!(parse_live(&b), Err(FeedError::Version)));
    b.copy_from_slice(LIVE);
    set64(&mut b, 8, 3);
    assert!(matches!(parse_live(&b), Err(FeedError::Busy)));
    b.copy_from_slice(LIVE);
    set32(&mut b, 4, 8);
    assert!(matches!(parse_live(&b), Err(FeedError::Size)));
    b.copy_from_slice(LIVE);
    set32(&mut b, 68, 32);
    assert!(parse_live(&b).is_err());
    b.copy_from_slice(LIVE);
    set32(&mut b, 480 + 544 + 16, 20);
    assert!(parse_live(&b).is_err());
    let mut official = OFFICIAL.to_vec();
    set32(&mut official, 52, 24);
    assert!(parse_official(&official).is_err());
}

#[test]
fn missing_bits_invalid_values_and_unknown_turns_do_not_invent_data() {
    let now = Instant::now();
    let mut b = LIVE.to_vec();
    let car = 480 + 544;
    set64(&mut b, car + 8, 0);
    let snapshot = parse_live(&b).unwrap().snapshot(now);
    assert!(snapshot.telemetry.is_none());
    assert!(snapshot.status.unwrap().value.ers_joules.is_nan());
    assert!(snapshot.current_lap.is_none());
    b.copy_from_slice(LIVE);
    setf(&mut b, car + 32, f32::NAN);
    assert!(parse_live(&b).unwrap().snapshot(now).telemetry.is_none());
    setf(&mut b, car + 32, f32::INFINITY);
    assert!(parse_live(&b).unwrap().snapshot(now).telemetry.is_none());
    set32(&mut b, car + 132, i32::MAX as u32);
    assert!(parse_live(&b).unwrap().snapshot(now).current_lap.is_none());
    b.copy_from_slice(LIVE);
    b[car + 368 + 14] = 2; // Learned is explicitly not an official corner table.
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(&b).unwrap(), now);
    assert_eq!(
        manager.fuse(&Snapshot::default(), now).current_corner(now),
        None
    );
}

#[test]
fn live_ers_power_is_not_a_lap_energy_limit() {
    let now = Instant::now();
    let car = 480 + 544;
    for watts in [126_300.0, 350_000.0] {
        let mut bytes = LIVE.to_vec();
        let have = u64::from_le_bytes(bytes[car + 8..car + 16].try_into().unwrap());
        set64(&mut bytes, car + 8, have | (1 << 8) | (1 << 9));
        setf(&mut bytes, car + 112, watts);
        setf(&mut bytes, car + 116, 800_000.0);
        setf(&mut bytes, car + 120, 500_000.0);
        setf(&mut bytes, car + 124, 2_000_000.0);
        let snapshot = parse_live(&bytes).unwrap().snapshot(now);
        let status = snapshot.status.unwrap().value;
        assert_eq!(status.harvested_mguk_joules, 800_000.0);
        assert_eq!(status.deployed_joules, 500_000.0);
        assert_eq!(status.harvest_limit_joules, 2_000_000.0);
        assert!(snapshot.ers_deploy_limit_joules.is_none());
    }
}

#[test]
fn mixed_ers_lap_budget_keeps_energy_limit_across_finish_line() {
    let now = Instant::now();
    let car = 480 + 544;
    for (watts, limit) in [(126_300.0, 4_000_000.0), (350_000.0, 13_000_000.0)] {
        let mut manager = SourceManager::new(now);
        for (index, (lap, distance, deployed)) in [
            (5, 4990.0, limit - 400_000.0),
            (6, 4.0, 0.0),
            (6, 24.0, 500_000.0),
            (6, 1000.0, 3_000_000.0),
        ]
        .into_iter()
        .enumerate()
        {
            let at = now + Duration::from_millis(index as u64 * 20);
            let mut bytes = LIVE.to_vec();
            let frame = 900 + index as u64;
            let have = u64::from_le_bytes(bytes[car + 8..car + 16].try_into().unwrap());
            set64(&mut bytes, car + 8, have | (1 << 8) | (1 << 9));
            set64(&mut bytes, 16, frame);
            setf(&mut bytes, car + 112, watts);
            setf(&mut bytes, car + 120, deployed);
            set32(&mut bytes, car + 132, lap - 1);
            setf(&mut bytes, car + 136, distance);
            assert!(manager.accept(parse_live(&bytes).unwrap(), at));

            let mut udp = udp(at);
            udp.ers_deploy_limit_joules = Some(limit);
            udp.status.as_mut().unwrap().value.deployed_joules = f32::NAN;
            udp.current_lap.as_mut().unwrap().value = lap as u8;
            udp.lap_distance_m.as_mut().unwrap().value = distance;
            let mixed = manager.fuse(&udp, at);
            assert_eq!(mixed.sources.active, ActiveSource::Mixed);
            assert_eq!(mixed.status.unwrap().received, at);
            assert_eq!(mixed.status.unwrap().overall_frame, frame as u32);
            assert_eq!(mixed.ers_deploy_limit_joules, Some(limit));
            assert_eq!(mixed.status.unwrap().value.deployed_joules, deployed);
        }
    }
}

#[test]
fn compatible_mixed_analysis_keeps_ea_identity_and_source_ages() {
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(LIVE).unwrap(), now);
    let mut input = udp(now);
    input.driver_status.as_mut().unwrap().overall_frame = 123;
    input.lap_status.as_mut().unwrap().overall_frame = 123;
    let (hud, analytical, analyze) = manager.snapshots(&input, now);
    assert!(analyze);
    assert_eq!(hud.sources.active, ActiveSource::Mixed);
    assert_eq!(
        analytical.sources.analysis_active,
        Some(ActiveSource::Mixed)
    );
    let frame =
        f1_halo_telemetry::intelligence::adapter::normalize(&analytical, start, now).unwrap();
    assert_eq!(
        frame.context.identity.source,
        f1_halo_telemetry::intelligence::model::Source::Mixed
    );
    assert_eq!(frame.context.identity.session_uid, 456);
    assert_eq!(
        frame.inputs.unwrap().source,
        f1_halo_telemetry::intelligence::model::Source::Udp
    );
    assert_eq!(frame.inputs.unwrap().age_us, 0);
    assert_eq!(frame.extra.lap_activity.unwrap().frame, 123);
    assert_eq!(
        frame.extra.lap_activity.unwrap().source,
        f1_halo_telemetry::intelligence::model::Source::Udp
    );
    assert!(!manager.snapshots(&input, now).2);
}

#[test]
fn detects_sources_fuses_local_fields_and_preserves_udp_temperature_age() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    let udp = udp(now);
    assert_eq!(manager.fuse(&udp, now).sources.active, ActiveSource::Udp);
    manager.accept(parse_live(LIVE).unwrap(), now);
    let mixed = manager.fuse(&udp, now);
    assert_eq!(mixed.sources.active, ActiveSource::Mixed);
    assert_eq!(mixed.header.unwrap().player, 23);
    assert_eq!(mixed.telemetry.unwrap().value.speed_kmh, 180);
    assert_eq!(mixed.status.unwrap().value.fuel_remaining_laps, -0.5);
    assert_eq!(mixed.tyre_temperature(0, false, now), Some(91));
    assert_eq!(mixed.tyre_temperature(0, true, now), Some(81));
    assert_eq!(mixed.udp_temperatures.unwrap().received, now);
    let later = now + FAST_TTL + Duration::from_millis(1);
    let mut bytes = LIVE.to_vec();
    set64(&mut bytes, 16, 901);
    manager.accept(parse_live(&bytes).unwrap(), later);
    let only = manager.fuse(&udp, later);
    assert_eq!(only.sources.active, ActiveSource::Swofty);
    assert_eq!(only.tyre_temperature(0, false, later), None);
    assert!(only.status.unwrap().value.fuel_remaining_laps.is_nan());
    assert!(only.aero.is_none());
    assert!(only.on_track(later));
    let mut partial = LIVE.to_vec();
    let at = 480 + 544 + 8;
    let bits = u64::from_le_bytes(partial[at..at + 8].try_into().unwrap());
    set64(&mut partial, at, bits & !0x1e);
    set64(&mut partial, 16, 902);
    let mut partial_manager = SourceManager::new(now);
    partial_manager.accept(parse_live(&partial).unwrap(), now);
    let complement = partial_manager.fuse(&udp, now);
    assert_eq!(complement.sources.active, ActiveSource::Mixed);
    assert_eq!(complement.telemetry.unwrap().value.speed_kmh, 200);
    assert_eq!(complement.status.unwrap().value.ers_joules, 2_000_000.0);
    let standalone = partial_manager.fuse(&Snapshot::default(), now);
    assert!(standalone.on_track(now));
    assert!(standalone.telemetry.is_none());
    assert_eq!(standalone.status.unwrap().value.ers_joules, 2_000_000.0);
    let session_bits = u64::from_le_bytes(partial[48..56].try_into().unwrap());
    set64(&mut partial, 48, session_bits & !(1 << 20));
    set64(&mut partial, 16, 903);
    partial_manager.accept(parse_live(&partial).unwrap(), now);
    let visibility_fallback = partial_manager.fuse(&udp, now);
    assert_eq!(visibility_fallback.sources.active, ActiveSource::Mixed);
    assert!(visibility_fallback.on_track(now));
    assert_eq!(
        visibility_fallback.tyre_temperature(0, false, now),
        Some(91)
    );
}

#[test]
fn fallback_frozen_feed_restart_and_session_changes_are_explicit() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(LIVE).unwrap(), now);
    let generation = manager.fuse(&Snapshot::default(), now).session_generation;
    assert_eq!(
        manager.fuse(&Snapshot::default(), now).sources.active,
        ActiveSource::Swofty
    );
    assert!(!manager.accept(parse_live(LIVE).unwrap(), now + FAST_TTL));
    let later = now + FAST_TTL + Duration::from_millis(1);
    assert_eq!(
        manager.fuse(&udp(later), later).sources.active,
        ActiveSource::Udp
    );
    assert_eq!(
        manager.fuse(&Snapshot::default(), later).sources.active,
        ActiveSource::Waiting
    );
    let mut bytes = LIVE.to_vec();
    set64(&mut bytes, 24, 321); // New process can reuse the same frame counter.
    assert!(manager.accept(parse_live(&bytes).unwrap(), later));
    assert_ne!(
        manager.fuse(&Snapshot::default(), later).session_generation,
        generation
    );
    assert_eq!(
        manager.fuse(&udp(later), later).sources.active,
        ActiveSource::Mixed
    );
    set64(&mut bytes, 32, 8);
    assert!(manager.accept(parse_live(&bytes).unwrap(), later));
    assert_eq!(
        manager.fuse(&udp(later), later).sources.active,
        ActiveSource::Udp
    );
    let mut next = udp(later);
    next.header.as_mut().unwrap().session_uid += 1;
    assert_eq!(
        manager.fuse(&next, later).sources.active,
        ActiveSource::Mixed
    );
}

#[test]
fn mismatched_identity_context_duplicate_name_or_lap_cannot_fuse() {
    let now = Instant::now();
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(LIVE).unwrap(), now);
    for change in 0..5 {
        let mut other = udp(now);
        match change {
            0 => other.session.as_mut().unwrap().value.session_type = 18,
            1 => other.session.as_mut().unwrap().value.track_length_m = 4000,
            2 => other.current_lap.as_mut().unwrap().value = 1,
            3 => {
                other.driver_names.as_mut().unwrap().value.names[0] =
                    other.driver_names.unwrap().value.names[23]
            }
            _ => other.udp_local = false,
        }
        assert_eq!(manager.fuse(&other, now).sources.active, ActiveSource::Udp);
    }
}

#[test]
fn pause_menu_spectator_and_missing_visibility_hide_all_live_huds() {
    let now = Instant::now();
    for state in 0..4 {
        let mut bytes = LIVE.to_vec();
        match state {
            0 => {
                bytes[40 + 432] = 0;
                bytes[40 + 433] = 16;
            }
            1 => bytes[40 + 432] = 0,
            2 => set32(&mut bytes, 40 + 32, 0),
            _ => set64(&mut bytes, 40 + 8, 0),
        }
        let snapshot = parse_live(&bytes).unwrap().snapshot(now);
        assert!(!snapshot.on_track(now));
        assert!(snapshot.current_corner(now).is_none());
        assert!(snapshot.radar_contacts(now, 10.0).is_none());
    }
}

#[test]
fn live_alerts_do_not_repeat_and_a_new_session_clears_the_baseline() {
    let now = Instant::now();
    let mut bytes = LIVE.to_vec();
    let car = 480 + 544;
    let mut manager = SourceManager::new(now);
    manager.accept(parse_live(&bytes).unwrap(), now);
    let first = manager.fuse(&Snapshot::default(), now);
    assert!(first.race_alert(now).is_none());
    set64(&mut bytes, 16, 901);
    setf(&mut bytes, car + 152, 5.0);
    let later = now + Duration::from_millis(100);
    manager.accept(parse_live(&bytes).unwrap(), later);
    let penalized = manager.fuse(&Snapshot::default(), later);
    assert_eq!(
        penalized.race_alert(later).unwrap().value,
        RaceAlert::TimePenalty(5)
    );
    assert_eq!(
        penalized.pending_penalties(later).unwrap().penalty_seconds,
        5
    );
    let still = manager.fuse(&Snapshot::default(), later + Duration::from_millis(10));
    assert_eq!(still.race_alert(later).unwrap().received, later);
    set64(&mut bytes, 32, 8);
    manager.accept(parse_live(&bytes).unwrap(), later);
    assert!(
        manager
            .fuse(&Snapshot::default(), later)
            .race_alert(later)
            .is_none()
    );
    set64(&mut bytes, 16, 902);
    setf(&mut bytes, car + 152, f32::NAN);
    manager.accept(parse_live(&bytes).unwrap(), later);
    assert!(
        !manager
            .fuse(&Snapshot::default(), later)
            .live_context
            .unwrap()
            .value
            .penalties_available
    );
}

#[test]
fn malformed_payloads_cannot_panic_or_expose_non_finite_inputs() {
    let now = Instant::now();
    let mut seed = 0x7f4a7c15u32;
    for _ in 0..2000 {
        let mut bytes = LIVE.to_vec();
        for _ in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let at = 16 + seed as usize % (bytes.len() - 20);
            set32(&mut bytes, at, seed);
        }
        if let Ok(frame) = parse_live(&bytes) {
            let snapshot = frame.snapshot(now);
            if let Some(tel) = snapshot.telemetry {
                assert!(tel.value.throttle.is_finite() && tel.value.brake.is_finite());
            }
        }
    }
}

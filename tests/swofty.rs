use f1_halo_telemetry::{
    settings::Settings,
    telemetry::{state::FAST_TTL, *},
    udp::Receiver,
};
use std::{
    net::UdpSocket,
    time::{Duration, Instant},
};

// Independent wire fixtures from EA's F1 25 structures and Swofty's packet 200.
fn wire(id: u8, player: u8, frame: u32) -> Vec<u8> {
    let size = match id {
        1 => 753,
        2 => 1285,
        3 => 45,
        4 => 1284,
        6 => 1352,
        7 => 1239,
        10 => 1041,
        11 => 1460,
        200 => 98,
        _ => 29,
    };
    let mut b = vec![0; size];
    b[..2].copy_from_slice(&2025u16.to_le_bytes());
    b[2] = 25;
    b[5] = 1;
    b[6] = id;
    b[7..15].copy_from_slice(&42u64.to_le_bytes());
    b[15..19].copy_from_slice(&(frame as f32 / 60.0).to_le_bytes());
    b[19..23].copy_from_slice(&frame.to_le_bytes());
    b[23..27].copy_from_slice(&frame.to_le_bytes());
    b[27] = player;
    b[28] = 255;
    if id == 200 {
        b[29..33].copy_from_slice(&2_297_057_032u32.to_le_bytes());
        b[33] = 250;
        let key = b"mod.sokol/sokol_gp";
        b[34..34 + key.len()].copy_from_slice(key);
    }
    b
}

fn race_packets(player: u8, frame: u32) -> Vec<Vec<u8>> {
    let mut telemetry = wire(6, player, frame);
    let offset = 29 + 60 * usize::from(player);
    telemetry[offset..offset + 2].copy_from_slice(&287u16.to_le_bytes());
    telemetry[offset + 15] = 7;
    let mut session = wire(1, player, frame);
    session[32] = 12;
    session[33..35].copy_from_slice(&5000u16.to_le_bytes());
    session[35] = 15;
    session[36] = 255; // An unlisted added track.
    let mut lap = wire(2, player, frame);
    for (index, position) in [(usize::from(player), 2), (0, 1), (1, 3)] {
        let offset = 29 + 57 * index;
        lap[offset + 32] = position;
        lap[offset + 33] = 3;
        lap[offset + 44] = 4;
        lap[offset + 45] = 2;
        lap[offset + 14..offset + 16].copy_from_slice(&825u16.to_le_bytes());
    }
    vec![telemetry, session, wire(200, player, frame), lap]
}

#[test]
fn f1_25_reads_the_last_of_22_cars_without_using_2026_strides() {
    for player in [0, 21] {
        let mut b = wire(6, player, 60);
        let offset = 29 + 60 * usize::from(player);
        b[offset..offset + 2].copy_from_slice(&315u16.to_le_bytes());
        b[offset + 2..offset + 6].copy_from_slice(&0.75f32.to_le_bytes());
        b[offset + 10..offset + 14].copy_from_slice(&0.25f32.to_le_bytes());
        b[offset + 15] = 8;
        b[offset + 16..offset + 18].copy_from_slice(&11500u16.to_le_bytes());
        b[offset + 19] = 70;
        b[offset + 20..offset + 22].copy_from_slice(&0x3ffu16.to_le_bytes());
        b[offset + 30..offset + 38].copy_from_slice(&[92, 93, 94, 95, 82, 83, 84, 85]);
        let Packet::Telemetry(header, car) = parse(&b).unwrap() else {
            panic!()
        };
        assert_eq!(header.format, 2025);
        assert_eq!(car.speed_kmh, 315);
        assert_eq!(car.gear, 8);
        assert_eq!(car.rpm, 11500);
        assert_eq!(car.throttle, 0.75);
        assert_eq!(car.brake, 0.25);
        assert_eq!(car.rev_percent, 70);
        assert_eq!(car.rev_bits, 0x3ff);
        assert_eq!(car.surface_c, [92, 93, 94, 95]);
        assert_eq!(car.inner_c, [82, 83, 84, 85]);

        let mut b = wire(7, player, 60);
        for index in 0..22 {
            b[29 + 55 * index + 26] = 16 + (index % 3) as u8;
        }
        let offset = 29 + 55 * usize::from(player);
        for (field, value) in [
            (13, -0.8f32),
            (37, 2_500_000.0),
            (42, 1_200_000.0),
            (46, 3_000_000.0),
            (50, 2_200_000.0),
        ] {
            b[offset + field..offset + field + 4].copy_from_slice(&value.to_le_bytes());
        }
        b[offset + 17..offset + 19].copy_from_slice(&15000u16.to_le_bytes());
        b[offset + 28] = 3;
        b[offset + 41] = 3;
        b[offset + 54] = 1;
        let Packet::Status(_, status) = parse(&b).unwrap() else {
            panic!()
        };
        assert_eq!(status.fuel_remaining_laps, -0.8);
        assert_eq!(status.max_rpm, 15000);
        assert_eq!(status.ers_joules, 2_500_000.0);
        assert_eq!(status.harvested_mguk_joules, 1_200_000.0);
        assert_eq!(status.deployed_joules, 2_200_000.0);
        assert_eq!(status.harvest_limit_joules, 0.0);
        assert_eq!(status.deploy_mode, 3);
        assert_eq!(status.fia_flag, Some(3));
        assert!(status.paused);
        assert_eq!(status.visual_compounds[21], 16);
        assert_eq!(&status.visual_compounds[22..], &[0, 0]);
        b[offset + 54] = 2;
        assert!(parse(&b).is_err());
        b[offset + 54] = 0;
        b[offset + 50..offset + 54].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse(&b).is_err());

        let mut b = wire(10, player, 60);
        for (i, wear) in [11f32, 22.0, 33.0, 44.0].into_iter().enumerate() {
            let offset = 29 + 46 * usize::from(player) + i * 4;
            b[offset..offset + 4].copy_from_slice(&wear.to_le_bytes());
        }
        let Packet::Damage(_, damage) = parse(&b).unwrap() else {
            panic!()
        };
        assert_eq!(damage.wear, [11.0, 22.0, 33.0, 44.0]);
    }
}

#[test]
fn modded_driver_ids_do_not_replace_names_and_unused_slots_stay_empty() {
    let mut b = wire(4, 21, 60);
    b[29] = 22;
    let offset = 30 + 57 * 21;
    b[offset + 1] = 255;
    b[offset + 3] = 251;
    let name = "PILOTA MOD È".as_bytes();
    b[offset + 7..offset + 7 + name.len()].copy_from_slice(name);
    let Packet::Participants(_, participants) = parse(&b).unwrap() else {
        panic!()
    };
    assert_eq!(participants.name(21), Some("PILOTA MOD È"));
    assert_eq!(participants.name(22), None);
    assert_eq!(participants.name(23), None);
    b[29] = 23;
    assert!(parse(&b).is_err());
}

#[test]
fn f1_25_laps_history_and_overtakes_respect_the_22_car_boundary() {
    let mut b = race_packets(21, 60).pop().unwrap();
    let offset = 29 + 57 * 21;
    b[offset + 4..offset + 8].copy_from_slice(&45000u32.to_le_bytes());
    b[offset + 20..offset + 24].copy_from_slice(&1234.5f32.to_le_bytes());
    let Packet::Lap(_, lap) = parse(&b).unwrap() else {
        panic!()
    };
    assert_eq!(lap.position, 2);
    assert_eq!(lap.gap_behind_ms, Some(825));
    assert_eq!(lap.race_gaps[0].unwrap().car_index, 0);
    assert_eq!(lap.race_gaps[1].unwrap().car_index, 1);
    assert_eq!(lap.timing.unwrap().current_ms, 45000);
    assert_eq!(lap.distance_m, Some(1234.5));
    assert_eq!(&lap.race_positions[22..], &[0, 0]);
    assert_eq!(&lap.race_laps[22..], &[0, 0]);
    b[offset + 32] = 23;
    assert!(parse(&b).is_err());

    let mut b = wire(11, 21, 60);
    b[29] = 21;
    b[30] = 3;
    for (i, millis) in [90_000u32, 89_500].into_iter().enumerate() {
        let offset = 36 + 14 * i;
        b[offset..offset + 4].copy_from_slice(&millis.to_le_bytes());
        b[offset + 13] = 15;
    }
    let Packet::HistoryRecords(_, history, _) = parse(&b).unwrap() else {
        panic!()
    };
    assert_eq!(history.delta_ms(), Some(-500));
    b[29] = 22;
    assert!(parse(&b).is_err());

    let mut b = wire(3, 21, 60);
    b[29..33].copy_from_slice(b"OVTK");
    b[33] = 21;
    b[34] = 20;
    assert!(matches!(parse(&b), Ok(Packet::Overtake(_, 21, 20))));
    b[34] = 22;
    assert!(parse(&b).is_err());
}

#[test]
fn exact_layouts_versions_and_all_truncations_are_checked_for_f1_25_and_swofty() {
    for id in [1, 2, 3, 4, 6, 7, 10, 11, 200] {
        let b = wire(id, 21, 60);
        assert!(parse(&b).is_ok(), "id={id}");
        for len in 0..b.len() {
            assert!(parse(&b[..len]).is_err(), "id={id}, len={len}");
        }
        let mut wrong = b.clone();
        wrong.push(0);
        assert!(parse(&wrong).is_err());
        wrong = b.clone();
        wrong[5] = 2;
        assert_eq!(parse(&wrong), Err(ParseError::Version(2)));
        wrong = b.clone();
        wrong[27] = 22;
        assert_eq!(parse(&wrong), Err(ParseError::Player(22)));
        wrong[27] = 255;
        assert!(matches!(parse(&wrong), Ok(Packet::Ignored(_))));
    }
    let mut wrong_layout = wire(6, 21, 60);
    wrong_layout[..2].copy_from_slice(&2026u16.to_le_bytes());
    assert!(matches!(
        parse(&wrong_layout),
        Err(ParseError::Length { .. })
    ));
    assert!(matches!(parse(&wire(16, 21, 60)), Ok(Packet::Ignored(_))));
    assert!(matches!(parse(&wire(201, 21, 60)), Ok(Packet::Ignored(_))));
}

#[test]
fn swofty_track_requires_a_stable_id_and_a_valid_terminated_key() {
    let b = wire(200, 21, 60);
    let Packet::SwoftyTrack(_, track) = parse(&b).unwrap() else {
        panic!()
    };
    assert_eq!(track.id, 2_297_057_032);
    assert_eq!(track.game_id, 250);
    assert_eq!(track.key(), Some("mod.sokol/sokol_gp"));
    let mut padding = b.clone();
    padding[53..].fill(0xff);
    assert_eq!(parse(&padding), parse(&b));
    let mut invalid = b.clone();
    invalid[29..33].copy_from_slice(&255u32.to_le_bytes());
    assert!(parse(&invalid).is_err());
    for key in [
        b"".as_slice(),
        b"no-slash",
        b"/track",
        b"addon/",
        b"addon/\ntrack",
        b"addon/\xfftrack",
    ] {
        invalid = b.clone();
        invalid[34..].fill(0);
        invalid[34..34 + key.len()].copy_from_slice(key);
        assert!(parse(&invalid).is_err());
    }
    invalid[34..].fill(b'A');
    assert!(parse(&invalid).is_err());
}

#[test]
fn mod_session_runs_live_and_format_switch_clears_swofty_and_2026_data() {
    let now = Instant::now();
    let mut state = TelemetryState::default();
    for b in race_packets(21, 60) {
        assert!(state.apply(parse(&b).unwrap(), now));
    }
    assert!(state.snapshot.on_track(now));
    assert_eq!(
        state.snapshot.swofty_track.unwrap().key(),
        Some("mod.sokol/sokol_gp")
    );
    assert_eq!(state.snapshot.counters.per_packet[17], 1);
    assert_eq!(state.snapshot.gap_behind_ms(now), Some(825));
    assert_eq!(state.snapshot.current_turn(now), None);
    assert_eq!(state.snapshot.current_corner(now), None);
    assert!(
        !state
            .snapshot
            .on_track(now + FAST_TTL + Duration::from_millis(1))
    );
    assert!(!state.apply(parse(&wire(200, 21, 60)).unwrap(), now));

    let old = wire(200, 21, 59);
    assert!(!state.apply(parse(&old).unwrap(), now));
    let mut packet = demo::sample(2.0, 120)[3];
    let Packet::Aero(header, _) = &mut packet else {
        panic!()
    };
    header.session_uid = 42;
    header.player = 21;
    assert!(state.apply(packet, now));
    assert!(state.snapshot.aero.is_some());
    assert!(state.snapshot.swofty_track.is_none());
    assert!(state.snapshot.telemetry.is_none());
    assert!(state.apply(parse(&wire(6, 21, 121)).unwrap(), now));
    assert!(state.snapshot.aero.is_none());
    assert!(state.snapshot.session.is_none());
    assert_eq!(state.snapshot.header.unwrap().format, 2025);
}

#[test]
fn repeated_track_metadata_keeps_lap_data_and_changed_identity_clears_it() {
    let now = Instant::now();
    let mut state = TelemetryState::default();
    for b in race_packets(21, 60) {
        state.apply(parse(&b).unwrap(), now);
    }
    assert!(state.snapshot.lap_distance_m.is_some());
    assert!(state.apply(parse(&wire(200, 21, 61)).unwrap(), now));
    assert!(state.snapshot.lap_distance_m.is_some());
    let mut changed = wire(200, 21, 62);
    changed[29..33].copy_from_slice(&256u32.to_le_bytes());
    assert!(state.apply(parse(&changed).unwrap(), now));
    assert!(state.snapshot.lap_distance_m.is_none());
    let mut stock_session = wire(1, 21, 63);
    stock_session[36] = 11;
    state.apply(parse(&stock_session).unwrap(), now);
    assert!(state.snapshot.swofty_track.is_none());
    assert!(!state.apply(parse(&changed).unwrap(), now));
    let mut new_session = wire(6, 21, 1);
    new_session[7..15].copy_from_slice(&43u64.to_le_bytes());
    state.apply(parse(&new_session).unwrap(), now);
    assert!(state.snapshot.swofty_track.is_none());
}

#[test]
fn actual_udp_accepts_a_mod_session_and_recovers_after_bad_extension_packets() {
    let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let settings = Settings {
        port,
        ..Settings::default()
    };
    let receiver = Receiver::start(&settings, false, || ()).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let start = Instant::now();
    let mut frame = 60;
    loop {
        assert!(start.elapsed() < Duration::from_secs(3));
        for b in race_packets(21, frame) {
            sender.send_to(&b, ("127.0.0.1", port)).unwrap();
        }
        let bad = wire(200, 21, frame);
        sender.send_to(&bad[..97], ("127.0.0.1", port)).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        let snapshot = *receiver.shared.read().unwrap();
        if snapshot.on_track(Instant::now()) && snapshot.counters.malformed > 0 {
            assert_eq!(snapshot.header.unwrap().format, 2025);
            assert_eq!(snapshot.telemetry.unwrap().value.speed_kmh, 287);
            assert_eq!(snapshot.swofty_track.unwrap().id, 2_297_057_032);
            assert_eq!(snapshot.counters.unsupported, 0);
            break;
        }
        frame += 1;
    }
    receiver.source(&settings, false).unwrap();
    assert!(receiver.shared.read().unwrap().swofty_track.is_none());
}

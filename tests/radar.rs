use f1_halo_telemetry::{
    settings::Settings,
    telemetry::{
        demo, parse,
        protocol::CAR_COUNT,
        radar::{Contact, ProximityAlert},
        *,
    },
};
use std::time::{Duration, Instant};

fn motion_wire(format: u16) -> Vec<u8> {
    let (count, stride) = if format == 2025 { (22, 60) } else { (24, 54) };
    let mut b = vec![0; 29 + count * stride];
    b[..2].copy_from_slice(&format.to_le_bytes());
    b[2] = 25;
    b[5] = 1;
    b[7..15].copy_from_slice(&1u64.to_le_bytes());
    b[15..19].copy_from_slice(&2.0f32.to_le_bytes());
    b[19..23].copy_from_slice(&120u32.to_le_bytes());
    b[23..27].copy_from_slice(&120u32.to_le_bytes());
    b[27] = (count - 1) as u8;
    b[28] = 255;
    for i in 0..count {
        let offset = 29 + stride * i;
        for (axis, value) in [100.0 + i as f32, 10.0, -200.0].into_iter().enumerate() {
            b[offset + axis * 4..offset + axis * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        b[offset + 28..offset + 30].copy_from_slice(&32767i16.to_le_bytes());
        b[offset + 30..offset + 32].copy_from_slice(&32767i16.to_le_bytes());
    }
    b
}

fn snapshot(now: Instant) -> Snapshot {
    let mut state = TelemetryState::default();
    for packet in demo::sample(2.0, 120) {
        state.apply(packet, now);
    }
    state.snapshot.source = Connection::Demo;
    state.snapshot
}

#[test]
fn motion_decodes_both_wire_layouts_and_rejects_bad_packets() {
    for format in [2025, 2026] {
        let mut b = motion_wire(format);
        let Packet::Motion(h, data) = parse(&b).unwrap() else {
            panic!("not motion");
        };
        let car = data.cars[usize::from(h.player)].unwrap();
        assert_eq!(car.position, [100.0 + f32::from(h.player), 10.0, -200.0]);
        assert_eq!(car.forward, [0.0, 0.0, 1.0]);
        assert_eq!(car.right, [1.0, 0.0, 0.0]);
        if format == 2025 {
            assert!(data.cars[22..].iter().all(Option::is_none));
        }
        assert!(parse(&b[..b.len() - 1]).is_err());
        b[5] = 2;
        assert!(parse(&b).is_err());
        b[5] = 1;
        let local = 29 + usize::from(h.player) * if format == 2025 { 60 } else { 54 };
        b[local..local + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse(&b).is_err());
        b[local..local + 4].copy_from_slice(&123.0f32.to_le_bytes());
        b[29..33].copy_from_slice(&f32::INFINITY.to_le_bytes());
        let Packet::Motion(_, data) = parse(&b).unwrap() else {
            panic!();
        };
        assert!(data.cars[0].is_none());
    }
}

#[test]
fn participants_decode_team_width_and_livery_without_changing_names() {
    for format in [2025u16, 2026] {
        let (count, stride, team_offset, name_offset, colour_offset) = if format == 2025 {
            (22, 57, 3, 7, 44)
        } else {
            (24, 60, 5, 10, 47)
        };
        let mut b = vec![0; 30 + count * stride];
        b[..2].copy_from_slice(&format.to_le_bytes());
        b[5] = 1;
        b[6] = 4;
        b[29] = count as u8;
        let team = if format == 2025 { 8 } else { 484u16 };
        b[30 + team_offset] = team as u8;
        if format == 2026 {
            b[30 + team_offset + 1] = (team >> 8) as u8;
        }
        b[30 + name_offset..33 + name_offset].copy_from_slice(b"NOR");
        b[30 + colour_offset] = 1;
        b[31 + colour_offset..34 + colour_offset].copy_from_slice(&[255, 145, 40]);
        let Packet::Participants(_, p) = parse(&b).unwrap() else {
            panic!();
        };
        assert_eq!(p.team_ids[0], team);
        assert_eq!(p.livery_colours[0], Some([255, 145, 40]));
        assert_eq!(p.name(0), Some("NOR"));
    }
}

#[test]
fn radar_rotates_with_car_and_filters_distance_height_and_inactive_slots() {
    let now = Instant::now();
    let mut s = snapshot(now);
    let motion = &mut s.motion.as_mut().unwrap().value;
    motion.cars[23] = Some(CarMotion {
        position: [100.0, 10.0, 200.0],
        forward: [1.0, 0.0, 0.0],
        right: [0.0, 0.0, -1.0],
    });
    motion.cars[0] = Some(CarMotion {
        position: [106.0, 10.0, 197.0],
        forward: [0.0, 0.0, -1.0],
        right: [-1.0, 0.0, 0.0],
    });
    motion.cars[1] = Some(CarMotion {
        position: [80.0, 10.0, 200.0],
        ..motion.cars[23].unwrap()
    });
    let contacts = s.radar_contacts(now, 20.0).unwrap();
    assert!(contacts[23].is_none());
    let car = contacts[0].unwrap();
    assert_eq!(
        (car.right_m, car.forward_m, car.heading_deg),
        (3.0, 6.0, 90.0)
    );
    assert_eq!(contacts[1].unwrap().forward_m, -20.0);
    let close = s
        .radar_contacts(now, Settings::default().radar_radius_m)
        .unwrap();
    assert!(close[0].is_some());
    assert!(close[1].is_none());
    assert!(s.radar_contacts(now, 19.0).unwrap()[1].is_none());
    assert_eq!(car.colour, [35, 190, 151]);
    s.radar_active.as_mut().unwrap().value[0] = false;
    assert!(s.radar_contacts(now, 20.0).unwrap()[0].is_none());
    s.motion.as_mut().unwrap().value.cars[1]
        .as_mut()
        .unwrap()
        .position[1] = 16.0;
    assert!(
        s.radar_contacts(now, 20.0)
            .unwrap()
            .iter()
            .all(Option::is_none)
    );
    s.motion.as_mut().unwrap().value.cars[23]
        .as_mut()
        .unwrap()
        .forward = [0.0; 3];
    assert!(s.radar_contacts(now, 20.0).is_none());
}

#[test]
fn stale_or_unavailable_data_never_leaves_contacts() {
    let now = Instant::now();
    let original = snapshot(now);
    assert!(original.radar_contacts(now, 20.0).is_some());
    for unavailable in 0..7 {
        let mut s = original;
        match unavailable {
            0 => s.motion.as_mut().unwrap().received = now - Duration::from_millis(501),
            1 => s.radar_active.as_mut().unwrap().received = now - Duration::from_millis(501),
            2 => s.session.as_mut().unwrap().value.paused = true,
            3 => s.session.as_mut().unwrap().value.spectating = true,
            4 => s.driver_status.as_mut().unwrap().value = 0,
            5 => s.source = Connection::Unsupported,
            _ => s.motion = None,
        }
        assert!(s.radar_contacts(now, 20.0).is_none(), "case {unavailable}");
    }
    let mut s = original;
    s.driver_names = None;
    let colour = s.radar_contacts(now, 20.0).unwrap()[0].unwrap().colour;
    assert_eq!(
        s.radar_contacts(now, 20.0).unwrap()[0].unwrap().colour,
        colour
    );
    assert_ne!(colour, [0; 3]);
}

#[test]
fn session_rewind_and_end_clear_motion_and_active_slots() {
    let now = Instant::now();
    for change in 0..3 {
        let mut state = TelemetryState::default();
        for packet in demo::sample(2.0, 120) {
            state.apply(packet, now);
        }
        assert!(state.snapshot.motion.is_some());
        let h = Header {
            packet_id: 3,
            overall_frame: 121,
            frame: 121,
            ..state.snapshot.header.unwrap()
        };
        let packet = match change {
            0 => Packet::Event(h, *b"SEND"),
            1 => Packet::Event(
                Header {
                    session_uid: h.session_uid + 1,
                    ..h
                },
                *b"SSTA",
            ),
            _ => Packet::Event(
                Header {
                    session_time: 1.0,
                    frame: 60,
                    ..h
                },
                *b"FLBK",
            ),
        };
        assert!(state.apply(packet, now));
        assert!(state.snapshot.motion.is_none());
        assert!(state.snapshot.radar_active.is_none());
    }
}

#[test]
fn chime_uses_entry_hysteresis_cooldown_and_resets_when_hidden() {
    let now = Instant::now();
    let mut alert = ProximityAlert::default();
    let mut cars = [None; CAR_COUNT];
    let mut step = |distance, millis| {
        cars[0] = Some(Contact {
            right_m: distance,
            forward_m: 0.0,
            distance_m: distance,
            heading_deg: 0.0,
            colour: [255; 3],
        });
        alert.update(Some(&cars), 20.0, now + Duration::from_millis(millis))
    };
    assert!(!step(9.0, 0));
    assert!(step(8.0, 100));
    assert!(!step(8.1, 200));
    assert!(!step(7.9, 300));
    assert!(!step(3.0, 400));
    assert!(step(3.0, 2100));
    assert!(!step(3.0, 4500));
    assert!(!step(11.0, 4600));
    assert!(step(7.0, 4700));
    assert!(!alert.update(None, 20.0, now));
    assert!(alert.update(Some(&cars), 20.0, now));
}

#[test]
fn old_settings_load_radar_defaults_and_preserve_new_preferences() {
    let mut s: Settings =
        serde_json::from_str(r#"{"schema_version":1,"halo":{"x":123},"tyres":{"visible":false}}"#)
            .unwrap();
    s.validate().unwrap();
    assert_eq!(s.halo.x, 123);
    assert!(!s.tyres.visible);
    assert_eq!((s.radar_radius_m, s.radar_volume_percent), (10.0, 15.0));
    s.radar.x = -320;
    s.radar.scale = 0.75;
    s.radar_volume_percent = 0.0;
    let loaded: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(
        (
            loaded.radar.x,
            loaded.radar.scale,
            loaded.radar_volume_percent
        ),
        (-320, 0.75, 0.0)
    );
    assert_eq!(
        loaded
            .effective_layouts(false, false, false)
            .map(|l| l.visible),
        [false; 4]
    );
    assert!(loaded.effective_layouts(true, true, true)[2].visible);
    for bad in [f32::NAN, 0.0, 51.0] {
        s.radar_radius_m = bad;
        assert!(s.validate().is_err());
    }
    s.radar_radius_m = 20.0;
    s.radar_volume_percent = 101.0;
    assert!(s.validate().is_err());
}

#[test]
fn live_udp_publishes_motion_invalidates_bad_motion_and_clears_on_source_change() {
    use f1_halo_telemetry::udp::Receiver;
    use std::net::UdpSocket;

    let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
    let settings = Settings {
        port: probe.local_addr().unwrap().port(),
        ..Settings::default()
    };
    drop(probe);
    let receiver = Receiver::start(&settings, false, || ()).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut bytes = [0; protocol::PARTICIPANTS_SIZE];
    let mut frame = 120;
    let mut feed = || {
        frame += 1;
        for packet in demo::sample(frame as f32 / 60.0, frame) {
            let size = demo::encode(packet, &mut bytes);
            sender
                .send_to(&bytes[..size], ("127.0.0.1", settings.port))
                .unwrap();
        }
    };
    let start = Instant::now();
    loop {
        feed();
        std::thread::sleep(Duration::from_millis(15));
        if receiver
            .shared
            .read()
            .unwrap()
            .radar_contacts(Instant::now(), 20.0)
            .is_some_and(|cars| cars.iter().flatten().count() == 2)
        {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "no live radar contacts"
        );
    }
    let mut bad = [0; protocol::MOTION_SIZE];
    demo::encode(demo::sample(2.0, 120)[8], &mut bad);
    let local = 29 + 54 * 23;
    bad[local..local + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    sender.send_to(&bad, ("127.0.0.1", settings.port)).unwrap();
    let start = Instant::now();
    loop {
        let s = *receiver.shared.read().unwrap();
        if s.counters.malformed > 0 {
            assert!(s.motion.is_none());
            assert!(s.radar_contacts(Instant::now(), 20.0).is_none());
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(5));
    }
    let start = Instant::now();
    loop {
        feed();
        std::thread::sleep(Duration::from_millis(15));
        if receiver
            .shared
            .read()
            .unwrap()
            .radar_contacts(Instant::now(), 20.0)
            .is_some()
        {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(2));
    }
    receiver.source(&settings, false).unwrap();
    let s = *receiver.shared.read().unwrap();
    assert!(s.motion.is_none() && s.radar_active.is_none());
}

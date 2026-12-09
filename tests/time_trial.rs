use f1_halo_telemetry::telemetry::{state::FAST_TTL, *};
use std::{
    net::UdpSocket,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

struct ReferenceDirectory(PathBuf);

impl ReferenceDirectory {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "f1-tt-references-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        )))
    }

    fn files(&self) -> Vec<PathBuf> {
        std::fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .map(|entry| entry.unwrap().path())
            .collect()
    }
}

impl Drop for ReferenceDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Session {
    state: TelemetryState,
    start: Instant,
    frame: u32,
    rewound_frames: u32,
    lap: u8,
    last_ms: u32,
    session_data: SessionData,
    bad_rear_interval: bool,
}

impl Session {
    fn new() -> Self {
        Self {
            state: TelemetryState::default(),
            start: Instant::now(),
            frame: 0,
            rewound_frames: 0,
            lap: 1,
            last_ms: 0,
            session_data: SessionData {
                session_type: 18,
                track_length_m: 300,
                ..SessionData::default()
            },
            bad_rear_interval: false,
        }
    }

    fn with_references(directory: &ReferenceDirectory) -> Self {
        let mut session = Self::new();
        session.state = TelemetryState::with_time_trial_references(directory.0.clone());
        session.metadata(7, 16);
        session
    }

    fn metadata(&mut self, team: u16, compound: u8) {
        self.apply(Packet::Participants(
            self.header(4),
            Participants {
                active_cars: 24,
                names: [[0; 32]; 24],
                team_ids: [team; 24],
                livery_colours: [None; 24],
                telemetry_public: [None; 24],
            },
        ));
        self.apply(Packet::Status(
            self.header(7),
            CarStatus {
                visual_compounds: [compound; 24],
                ..CarStatus::default()
            },
        ));
    }

    fn confirm(&mut self, history: LapHistory) {
        self.apply(Packet::History(self.header(11), history));
        assert!(!self.state.snapshot.time_trial_reference_error);
    }

    fn header(&self, id: u8) -> Header {
        let frame = self.frame - self.rewound_frames;
        Header {
            format: 2026,
            packet_id: id,
            session_uid: 42,
            player: 23,
            session_time: frame as f32 / 10.0,
            frame,
            overall_frame: self.frame,
            ..Header::default()
        }
    }

    fn now(&self) -> Instant {
        self.start + Duration::from_millis(u64::from(self.frame) * 100)
    }

    fn apply(&mut self, packet: Packet) {
        let mut bytes = [0; 1470];
        let len = demo::encode(packet, &mut bytes);
        assert!(len > 0);
        if self.bad_rear_interval && packet.header().packet_id == 2 {
            bytes[29 + 32] = 2;
            bytes[29 + 44] = 4;
            bytes[29 + 45] = 2;
            bytes[29 + 14..29 + 16].copy_from_slice(&u16::MAX.to_le_bytes());
        }
        assert!(self.state.apply(parse(&bytes[..len]).unwrap(), self.now()));
    }

    fn rewind(&mut self) {
        self.frame += 1;
        self.rewound_frames += 2;
        self.apply(Packet::Telemetry(self.header(6), CarTelemetry::default()));
    }

    fn sample(
        &mut self,
        millis: u32,
        distance: f32,
        sector: u8,
        sectors: [Option<u32>; 2],
        invalid: bool,
    ) -> TimeTrialReading {
        self.frame += 1;
        self.apply(Packet::Session(self.header(1), self.session_data));
        self.apply(Packet::Telemetry(self.header(6), CarTelemetry::default()));
        self.apply(Packet::Lap(
            self.header(2),
            LapData {
                current_lap: self.lap,
                position: 1,
                result_status: 2,
                driver_status: 1,
                timing: Some(LapTiming {
                    last_ms: self.last_ms,
                    current_ms: millis,
                    distance_m: distance,
                    sector,
                    sectors_ms: sectors,
                    invalid,
                }),
                ..LapData::default()
            },
        ));
        self.state.snapshot.time_trial(self.now()).unwrap()
    }

    fn finish_lap(&mut self, total: u32, invalid: bool) -> TimeTrialReading {
        let sector = total / 3;
        self.sample(0, 0.0, 0, [None; 2], false);
        self.sample(sector, 100.0, 1, [Some(sector), None], invalid);
        self.sample(2 * sector, 200.0, 2, [Some(sector); 2], false);
        self.sample(total - 100, 299.0, 2, [Some(sector); 2], false);
        self.lap += 1;
        self.last_ms = total;
        self.sample(0, 0.0, 0, [None; 2], false)
    }
}

#[test]
fn local_udp_timing_uses_milliseconds_minutes_and_keeps_race_data_when_timing_is_bad() {
    for player in [0, 23] {
        let packet = Packet::Lap(
            Header {
                format: 2026,
                packet_id: 2,
                player,
                ..Header::default()
            },
            LapData {
                current_lap: 3,
                radar_active: std::array::from_fn(|index| index == usize::from(player)),
                distance_m: Some(2345.5),
                position: 1,
                race_positions: std::array::from_fn(|index| u8::from(index == usize::from(player))),
                race_laps: std::array::from_fn(
                    |index| if index == usize::from(player) { 3 } else { 0 },
                ),
                result_status: 2,
                driver_status: 1,
                timing: Some(LapTiming {
                    last_ms: 180_789,
                    current_ms: 100_123,
                    distance_m: 2345.5,
                    sector: 2,
                    sectors_ms: [Some(61_234), Some(32_567)],
                    invalid: true,
                }),
                ..LapData::default()
            },
        );
        let mut bytes = [0; 1470];
        let len = demo::encode(packet, &mut bytes);
        assert_eq!(parse(&bytes[..len]).unwrap(), packet);
        let local = 29 + 57 * usize::from(player);
        for (offset, value) in [(36, 3), (37, 2), (8, 255)] {
            let mut invalid = bytes;
            invalid[local + offset] = value;
            if offset == 8 {
                invalid[local + 9] = 255;
            }
            let Packet::Lap(_, data) = parse(&invalid[..len]).unwrap() else {
                panic!()
            };
            assert!(data.timing.is_none());
            assert_eq!(
                (data.position, data.current_lap, data.result_status),
                (1, 3, 2)
            );
        }
        for distance in [f32::NAN, f32::INFINITY] {
            bytes[local + 20..local + 24].copy_from_slice(&distance.to_le_bytes());
            let Packet::Lap(_, data) = parse(&bytes[..len]).unwrap() else {
                panic!()
            };
            assert!(data.timing.is_none());
        }
    }
}

#[test]
fn delta_waits_for_a_complete_valid_lap_and_compares_equal_distances() {
    let mut session = Session::new();
    let reading = session.sample(0, 0.0, 0, [None; 2], false);
    assert_eq!((reading.delta_ms, reading.reference_ms), (None, None));
    assert_eq!(session.finish_lap(30_000, false).reference_ms, Some(30_000));
    let reading = session.sample(4_500, 50.0, 0, [None; 2], false);
    assert_eq!(reading.delta_ms, Some(-500));
    assert_eq!(reading.current_ms, 4_500);
    assert_eq!(reading.sectors_ms, [Some(4_500), None, None]);
    let reading = session.sample(18_200, 200.0, 2, [Some(9_000), Some(9_200)], false);
    assert_eq!(reading.delta_ms, Some(-1_800));
    assert_eq!(reading.sectors_ms, [Some(9_000), Some(9_200), Some(0)]);
    assert_eq!(reading.sector_deltas_ms, [Some(-1_000), Some(-800), None]);
}

#[test]
fn bad_opponent_intervals_cannot_interrupt_a_valid_tt_reference() {
    let mut session = Session::new();
    session.bad_rear_interval = true;
    assert_eq!(session.finish_lap(30_000, false).reference_ms, Some(30_000));
    let reading = session.sample(4_500, 50.0, 0, [None; 2], false);
    assert_eq!(reading.delta_ms, Some(-500));
    assert!(session.state.snapshot.on_track(session.now()));
}

#[test]
fn old_records_do_not_supply_the_delta_and_the_first_valid_lap_becomes_the_session_reference() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.bad_rear_interval = true;
    session.finish_lap(30_000, false);
    assert!(
        directory.files().is_empty(),
        "wait for history to confirm lap validity"
    );
    session.confirm(LapHistory {
        completed_laps: 1,
        last_lap_ms: Some(30_000),
        best_before_last_ms: None,
    });
    assert_eq!(directory.files().len(), 1);
    drop(session);

    let mut next = Session::with_references(&directory);
    let reading = next.sample(4_500, 50.0, 0, [None; 2], false);
    assert_eq!((reading.reference_ms, reading.delta_ms), (None, None));
    next.confirm(LapHistory::default());
    let reading = next.sample(9_000, 100.0, 1, [Some(9_000), None], false);
    assert_eq!((reading.reference_ms, reading.delta_ms), (None, None));
    assert_eq!(next.finish_lap(33_000, false).reference_ms, Some(33_000));
    assert_eq!(
        next.sample(5_000, 50.0, 0, [None; 2], false).delta_ms,
        Some(-500)
    );
    next.frame += 1;
    assert!(
        next.state
            .apply(Packet::Event(next.header(3), *b"SSTA"), next.now())
    );
    next.metadata(7, 16);
    assert_eq!(next.sample(0, 0.0, 0, [None; 2], false).reference_ms, None);
}

#[test]
fn slower_and_invalid_laps_do_not_overwrite_a_saved_best_but_faster_laps_do() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.finish_lap(30_000, false);
    session.confirm(LapHistory {
        completed_laps: 1,
        last_lap_ms: Some(30_000),
        best_before_last_ms: None,
    });
    let path = directory.files().pop().unwrap();
    let original = std::fs::read(&path).unwrap();
    assert_eq!(session.finish_lap(33_000, false).reference_ms, Some(30_000));
    session.confirm(LapHistory {
        completed_laps: 2,
        last_lap_ms: Some(33_000),
        best_before_last_ms: Some(30_000),
    });
    assert_eq!(session.finish_lap(27_000, true).reference_ms, Some(30_000));
    session.confirm(LapHistory {
        completed_laps: 3,
        last_lap_ms: None,
        best_before_last_ms: Some(30_000),
    });
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(session.finish_lap(24_000, false).reference_ms, Some(24_000));
    session.confirm(LapHistory {
        completed_laps: 4,
        last_lap_ms: Some(24_000),
        best_before_last_ms: Some(30_000),
    });
    let mut next = Session::with_references(&directory);
    assert_eq!(next.sample(0, 0.0, 0, [None; 2], false).reference_ms, None);
    assert_eq!(directory.files().len(), 1);
}

#[test]
fn invalidation_in_history_never_persists_an_unconfirmed_best() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.finish_lap(30_000, false);
    session.confirm(LapHistory {
        completed_laps: 1,
        last_lap_ms: None,
        best_before_last_ms: None,
    });
    assert!(directory.files().is_empty());
    assert_eq!(
        session
            .sample(4_500, 50.0, 0, [None; 2], false)
            .reference_ms,
        None
    );
}

#[test]
fn corrected_history_removes_or_rolls_back_a_reference_already_saved_this_session() {
    for previous_reference in [false, true] {
        let directory = ReferenceDirectory::new();
        if previous_reference {
            let mut previous = Session::with_references(&directory);
            previous.finish_lap(33_000, false);
            previous.confirm(LapHistory {
                completed_laps: 1,
                last_lap_ms: Some(33_000),
                best_before_last_ms: None,
            });
        }
        let mut session = Session::with_references(&directory);
        session.finish_lap(30_000, false);
        session.confirm(LapHistory {
            completed_laps: 1,
            last_lap_ms: Some(30_000),
            best_before_last_ms: None,
        });
        assert_eq!(directory.files().len(), 1);
        session.frame += 1;
        session.confirm(LapHistory {
            completed_laps: 1,
            last_lap_ms: None,
            best_before_last_ms: None,
        });
        let mut next = Session::with_references(&directory);
        assert_eq!(next.sample(0, 0.0, 0, [None; 2], false).reference_ms, None);
        assert_eq!(directory.files().len(), usize::from(previous_reference));
    }
}

#[test]
fn saved_references_are_scoped_to_track_car_formula_and_tyres() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.finish_lap(30_000, false);
    session.confirm(LapHistory {
        completed_laps: 1,
        last_lap_ms: Some(30_000),
        best_before_last_ms: None,
    });
    for mismatch in 0..6 {
        let mut next = Session::with_references(&directory);
        match mismatch {
            0 => next.session_data.track_id = 1,
            1 => next.session_data.track_length_m = 301,
            2 => next.session_data.formula = 1,
            3 => {
                next.frame += 1;
                next.metadata(8, 16);
            }
            4 => {
                next.frame += 1;
                next.metadata(7, 7);
            }
            5 => next.session_data.session_type = 15,
            _ => unreachable!(),
        }
        assert_eq!(
            next.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            None,
            "case {mismatch}"
        );
        assert!(!next.state.snapshot.time_trial_reference_error);
    }
}

#[test]
fn malformed_or_inconsistent_saved_traces_are_ignored() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.finish_lap(30_000, false);
    session.confirm(LapHistory {
        completed_laps: 1,
        last_lap_ms: Some(30_000),
        best_before_last_ms: None,
    });
    let path = directory.files().pop().unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for failure in 0..9 {
        let mut json = saved.clone();
        match failure {
            0 => json["version"] = 2.into(),
            1 => json["key"]["format"] = 2025.into(),
            2 => json["lap"]["invalid"] = true.into(),
            3 => json["lap"]["samples"][0]["millis"] = 10.into(),
            4 => json["lap"]["samples"][2]["distance_m"] = (-1).into(),
            5 => json["lap"]["sectors_ms"][0] = u32::MAX.into(),
            6 => json["lap"]["samples"] = serde_json::json!([]),
            7 => json["lap"]["total_ms"] = 31_000.into(),
            8 => json = serde_json::json!("not a reference"),
            _ => unreachable!(),
        }
        std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
        let mut next = Session::with_references(&directory);
        assert_eq!(
            next.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            None,
            "case {failure}"
        );
        assert!(
            next.state.snapshot.time_trial_reference_error,
            "case {failure}"
        );
    }
}

#[test]
fn reference_write_failure_preserves_live_delta_and_can_retry() {
    let directory = ReferenceDirectory::new();
    let mut session = Session::with_references(&directory);
    session.finish_lap(30_000, false);
    std::fs::write(&directory.0, b"path occupied by a file").unwrap();
    let history = LapHistory {
        completed_laps: 1,
        last_lap_ms: Some(30_000),
        best_before_last_ms: None,
    };
    session.apply(Packet::History(session.header(11), history));
    assert!(session.state.snapshot.time_trial_reference_error);
    assert_eq!(
        session.sample(4_500, 50.0, 0, [None; 2], false).delta_ms,
        Some(-500)
    );
    std::fs::remove_file(&directory.0).unwrap();
    session.confirm(history);
    assert_eq!(directory.files().len(), 1);
}

#[test]
fn actual_udp_keeps_the_delta_scoped_to_the_current_session_across_source_and_demo_changes() {
    use f1_halo_telemetry::{settings::Settings, udp::Receiver};
    let directory = ReferenceDirectory::new();
    let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
    let endpoint = probe.local_addr().unwrap();
    drop(probe);
    let settings = Settings {
        port: endpoint.port(),
        ..Settings::default()
    };
    let receiver =
        Receiver::start_with_references(&settings, false, Some(directory.0.clone()), || ())
            .unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let wait = |ready: &dyn Fn(Snapshot) -> bool| {
        let start = Instant::now();
        loop {
            let snapshot = *receiver.shared.read().unwrap();
            if ready(snapshot) {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "UDP state: {snapshot:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let send = |packet: Packet| {
        let mut bytes = [0; 1470];
        let length = demo::encode(packet, &mut bytes);
        assert!(length > 0);
        if matches!(packet, Packet::Lap(..)) {
            bytes[29 + 32] = 2;
            bytes[29 + 44] = 4;
            bytes[29 + 45] = 2;
            bytes[29 + 14..29 + 16].copy_from_slice(&u16::MAX.to_le_bytes());
        }
        sender.send_to(&bytes[..length], endpoint).unwrap();
    };
    wait(&|snapshot| snapshot.source == Connection::Listening);
    let mut session = Session::new();
    let metadata = |session: &Session| {
        send(Packet::Session(session.header(1), session.session_data));
        send(Packet::Participants(
            session.header(4),
            Participants {
                active_cars: 24,
                names: [[0; 32]; 24],
                team_ids: [7; 24],
                livery_colours: [None; 24],
                telemetry_public: [None; 24],
            },
        ));
        send(Packet::Status(
            session.header(7),
            CarStatus {
                visual_compounds: [16; 24],
                ..CarStatus::default()
            },
        ));
    };
    metadata(&session);
    wait(&|snapshot| snapshot.status.is_some() && snapshot.driver_names.is_some());
    for (frame, (millis, distance, sector, sectors)) in [
        (0, 0.0, 0, [None; 2]),
        (10_000, 100.0, 1, [Some(10_000), None]),
        (20_000, 200.0, 2, [Some(10_000); 2]),
        (29_900, 299.0, 2, [Some(10_000); 2]),
        (0, 0.0, 0, [None; 2]),
    ]
    .into_iter()
    .enumerate()
    {
        session.frame = frame as u32 + 1;
        if frame == 4 {
            session.lap = 2;
            session.last_ms = 30_000;
        }
        send(Packet::Telemetry(
            session.header(6),
            CarTelemetry::default(),
        ));
        send(Packet::Lap(
            session.header(2),
            LapData {
                current_lap: session.lap,
                position: 1,
                result_status: 2,
                driver_status: 1,
                timing: Some(LapTiming {
                    last_ms: session.last_ms,
                    current_ms: millis,
                    distance_m: distance,
                    sector,
                    sectors_ms: sectors,
                    invalid: false,
                }),
                ..LapData::default()
            },
        ));
        wait(&|snapshot| {
            snapshot
                .time_trial
                .is_some_and(|reading| reading.overall_frame == session.frame)
        });
    }
    send(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 1,
            last_lap_ms: Some(30_000),
            best_before_last_ms: None,
        },
    ));
    wait(&|snapshot| snapshot.lap_history.is_some());
    let path = directory.files().pop().unwrap();
    let saved = std::fs::read(&path).unwrap();
    receiver.source(&settings, true).unwrap();
    wait(&|snapshot| snapshot.source == Connection::Demo);
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    receiver.source(&settings, false).unwrap();
    wait(&|snapshot| snapshot.source == Connection::Listening);
    session.frame += 1;
    metadata(&session);
    send(Packet::Telemetry(
        session.header(6),
        CarTelemetry::default(),
    ));
    send(Packet::Lap(
        session.header(2),
        LapData {
            current_lap: 1,
            position: 1,
            result_status: 2,
            driver_status: 1,
            timing: Some(LapTiming {
                current_ms: 4_500,
                distance_m: 50.0,
                ..LapTiming::default()
            }),
            ..LapData::default()
        },
    ));
    wait(&|snapshot| {
        snapshot.time_trial(Instant::now()).is_some_and(|reading| {
            reading.current_ms == 4_500
                && reading.reference_ms.is_none()
                && reading.delta_ms.is_none()
        })
    });
    let snapshot = *receiver.shared.read().unwrap();
    assert_eq!(snapshot.counters.malformed, 0);
    assert!(!snapshot.time_trial_reference_error);
}

#[test]
fn custom_track_identity_preserves_repeated_metadata_and_resets_the_lap_reference_on_change() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    let mut key = [0; 64];
    key[..11].copy_from_slice(b"addon/track");
    let mut track = SwoftyTrack {
        id: 256,
        game_id: 250,
        key,
    };
    let metadata = Packet::SwoftyTrack(session.header(200), track);
    assert!(session.state.apply(metadata, session.now()));
    assert_eq!(session.finish_lap(30_000, false).reference_ms, Some(30_000));
    let reading = session.sample(9_500, 100.0, 1, [Some(9_500), None], false);
    assert_eq!(reading.reference_ms, Some(30_000));
    let metadata = Packet::SwoftyTrack(session.header(200), track);
    assert!(session.state.apply(metadata, session.now()));
    assert_eq!(
        session.state.snapshot.time_trial(session.now()),
        Some(reading)
    );
    session.rewind();
    assert_eq!(session.state.snapshot.swofty_track, Some(track));
    assert_eq!(
        session
            .sample(10_000, 100.0, 1, [Some(10_000), None], false)
            .reference_ms,
        Some(30_000)
    );
    let metadata = Packet::SwoftyTrack(session.header(200), track);
    assert!(session.state.apply(metadata, session.now()));
    assert_eq!(
        session
            .state
            .snapshot
            .time_trial(session.now())
            .unwrap()
            .reference_ms,
        Some(30_000)
    );
    track.id = 257;
    let mut header = session.header(200);
    header.overall_frame += 1;
    assert!(
        session
            .state
            .apply(Packet::SwoftyTrack(header, track), session.now())
    );
    assert!(session.state.snapshot.time_trial.is_none());
    assert_eq!(
        session
            .sample(10_000, 100.0, 1, [Some(10_000), None], false)
            .reference_ms,
        None
    );
}

#[test]
fn reference_changes_only_at_lap_boundary_and_invalid_or_slower_laps_never_replace_it() {
    let mut session = Session::new();
    session.finish_lap(30_000, false);
    let reading = session.sample(9_000, 100.0, 1, [Some(9_000), None], false);
    assert_eq!(
        (reading.reference_ms, reading.delta_ms),
        (Some(30_000), Some(-1_000))
    );
    session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
    let reading = session.sample(26_900, 299.0, 2, [Some(9_000); 2], false);
    assert_eq!(reading.reference_ms, Some(30_000));
    session.lap += 1;
    session.last_ms = 27_000;
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        Some(27_000)
    );
    assert_eq!(session.finish_lap(33_000, false).reference_ms, Some(27_000));
    assert_eq!(session.finish_lap(24_000, true).reference_ms, Some(27_000));
}

#[test]
fn invalidity_is_latched_and_an_invalid_first_lap_leaves_delta_unavailable() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    assert!(
        session
            .sample(10_000, 100.0, 1, [Some(10_000), None], true)
            .invalid
    );
    assert!(
        session
            .sample(20_000, 200.0, 2, [Some(10_000); 2], false)
            .invalid
    );
    session.lap += 1;
    session.last_ms = 30_000;
    let reading = session.sample(0, 0.0, 0, [None; 2], false);
    assert!(!reading.invalid);
    assert_eq!((reading.delta_ms, reading.reference_ms), (None, None));
}

#[test]
fn history_without_a_trace_does_not_suppress_the_recorded_session_best() {
    let mut session = Session::new();
    session.finish_lap(30_000, false);
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 2,
            best_before_last_ms: Some(29_000),
            last_lap_ms: None,
        },
    ));
    assert_eq!(
        session
            .sample(10_100, 100.0, 1, [Some(10_100), None], false)
            .reference_ms,
        Some(30_000)
    );
    session.sample(20_200, 200.0, 2, [Some(10_100); 2], false);
    session.lap += 1;
    session.last_ms = 30_300;
    let reading = session.sample(0, 0.0, 0, [None; 2], false);
    assert_eq!(
        (reading.delta_ms, reading.reference_ms),
        (Some(0), Some(30_000))
    );
    assert_eq!(reading.session_best_ms, Some(29_000));
}

#[test]
fn official_history_rejects_a_lost_final_invalidation_without_switching_reference_mid_lap() {
    for history_best in [30_000, 26_000] {
        let mut session = Session::new();
        session.finish_lap(30_000, false);
        assert_eq!(session.finish_lap(27_000, false).reference_ms, Some(27_000));
        session.apply(Packet::History(
            session.header(11),
            LapHistory {
                completed_laps: 2,
                best_before_last_ms: Some(history_best),
                last_lap_ms: None,
            },
        ));
        let reading = session.sample(9_000, 100.0, 1, [Some(9_000), None], false);
        assert_eq!((reading.reference_ms, reading.delta_ms), (None, None));
        assert_eq!(reading.session_best_ms, Some(history_best));
        session.sample(22_000, 200.0, 2, [Some(11_000); 2], false);
        session.lap += 1;
        session.last_ms = 33_000;
        assert_eq!(
            session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            Some(30_000)
        );
    }
}

#[test]
fn time_trial_can_cross_the_line_without_advancing_the_lap_number_and_never_extrapolates() {
    let mut session = Session::new();
    session.sample(0, -10.0, 0, [None; 2], false);
    session.sample(30, 0.3, 0, [None; 2], false);
    session.sample(10_000, 100.0, 1, [Some(10_000), None], false);
    session.sample(29_900, 299.0, 2, [Some(10_000); 2], false);
    session.last_ms = 30_000;
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        Some(30_000)
    );
    let reading = session.sample(31_000, 301.0, 2, [Some(10_000); 2], false);
    assert_eq!(reading.delta_ms, None);
    assert_eq!(reading.reference_ms, Some(30_000));
}

#[test]
fn unchanged_tt_lap_number_does_not_apply_previous_laps_history_to_a_new_best() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    session.sample(29_900, 299.0, 2, [Some(10_000); 2], false);
    session.last_ms = 30_000;
    session.sample(0, 0.0, 0, [None; 2], false);
    session.sample(26_900, 299.0, 2, [Some(9_000); 2], false);
    session.last_ms = 27_000;
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        Some(27_000)
    );
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 1,
            last_lap_ms: Some(30_000),
            best_before_last_ms: None,
        },
    ));
    assert_eq!(
        session.sample(100, 1.0, 0, [None; 2], false).reference_ms,
        Some(27_000)
    );
}

#[test]
fn joining_tt_after_six_laps_keeps_new_best_when_history_catches_up() {
    for history_at in 0..4 {
        let mut session = Session::new();
        session.last_ms = 33_000;
        let history = LapHistory {
            completed_laps: 6,
            best_before_last_ms: Some(33_000),
            last_lap_ms: Some(33_000),
        };
        if history_at == 3 {
            session.apply(Packet::History(session.header(11), LapHistory::default()));
        }
        if history_at == 0 {
            session.apply(Packet::History(session.header(11), history));
        }
        session.sample(0, 0.0, 0, [None; 2], false);
        if history_at == 1 || history_at == 3 {
            session.apply(Packet::History(session.header(11), history));
        }
        session.sample(10_000, 100.0, 1, [Some(10_000), None], false);
        session.sample(29_900, 299.0, 2, [Some(10_000); 2], false);
        session.last_ms = 30_000;
        assert_eq!(
            session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            Some(30_000)
        );
        session.frame += 1;
        session.apply(Packet::History(session.header(11), history));
        let reading = session.sample(9_500, 100.0, 1, [Some(9_500), None], false);
        assert_eq!(
            (reading.reference_ms, reading.delta_ms),
            (Some(30_000), Some(-500))
        );
        session.apply(Packet::History(
            session.header(11),
            LapHistory {
                completed_laps: 7,
                last_lap_ms: Some(30_000),
                ..history
            },
        ));
        assert_eq!(
            session
                .sample(19_000, 200.0, 2, [Some(9_500); 2], false)
                .reference_ms,
            Some(30_000)
        );
    }
}

#[test]
fn thirty_tt_laps_keep_the_session_best_through_late_history_and_invalid_laps() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    let mut history = LapHistory::default();
    let mut best = None;
    for completed in 1..=30 {
        let total = 30_000 - u32::from(completed / 4) * 300;
        let sector = total / 3;
        let invalid = completed % 7 == 0;
        session.sample(sector, 100.0, 1, [Some(sector), None], invalid);
        session.sample(2 * sector, 200.0, 2, [Some(sector); 2], false);
        session.sample(total - 100, 299.0, 2, [Some(sector); 2], false);
        session.last_ms = total;
        let previous_best = best;
        if !invalid {
            best = Some(best.map_or(total, |old: u32| old.min(total)));
        }
        assert_eq!(
            session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            best
        );
        session.apply(Packet::History(session.header(11), history));
        let reading = session.sample(1_000, 5.0, 0, [None; 2], false);
        assert_eq!(reading.reference_ms, best, "lap {completed}: late history");
        assert!(reading.delta_ms.is_some(), "lap {completed}: missing delta");
        history = LapHistory {
            completed_laps: completed,
            best_before_last_ms: previous_best,
            last_lap_ms: (!invalid).then_some(total),
        };
        session.apply(Packet::History(session.header(11), history));
        assert_eq!(
            session.sample(1_100, 6.0, 0, [None; 2], false).reference_ms,
            best
        );
    }
}

#[test]
fn session_delta_starts_after_the_first_valid_trace_even_with_a_faster_unrecorded_time() {
    let mut session = Session::new();
    session.last_ms = 24_000;
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 6,
            best_before_last_ms: Some(24_000),
            last_lap_ms: Some(24_000),
        },
    ));
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        None
    );
    assert_eq!(session.finish_lap(30_000, false).reference_ms, Some(30_000));
    for lap in 1..=13 {
        let total = 30_000 - lap * 300;
        let reading = session.finish_lap(total, false);
        assert_eq!(reading.reference_ms, Some(total), "completed lap {lap}");
        assert_eq!(
            session
                .sample(total / 6, 50.0, 0, [None; 2], false)
                .delta_ms,
            Some(0)
        );
    }
}

#[test]
fn lap_counter_updates_on_either_side_of_the_line_do_not_discard_valid_tt_laps() {
    for early_counter in [false, true] {
        let mut session = Session::new();
        session.sample(0, 0.0, 0, [None; 2], false);
        session.sample(10_000, 100.0, 1, [Some(10_000), None], false);
        session.sample(20_000, 200.0, 2, [Some(10_000); 2], false);
        if early_counter {
            session.lap = 2;
        }
        session.sample(29_900, 299.0, 2, [Some(10_000); 2], false);
        session.last_ms = 30_000;
        assert_eq!(
            session.sample(50, 0.5, 0, [None; 2], false).reference_ms,
            Some(30_000)
        );
        session.lap = 2;
        session.sample(100, 1.0, 0, [None; 2], false);
        session.sample(9_000, 100.0, 1, [Some(9_000), None], false);
        session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
        session.sample(26_900, 299.0, 2, [Some(9_000); 2], false);
        session.last_ms = 27_000;
        assert_eq!(
            session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            Some(27_000)
        );
    }
}

#[test]
fn duplicate_reordered_and_flashback_packets_preserve_the_completed_reference() {
    let mut session = Session::new();
    session.finish_lap(30_000, false);
    let reading = session.sample(9_500, 100.0, 1, [Some(9_500), None], false);
    let old_generation = session.state.snapshot.session_generation;
    let mut header = session.header(2);
    let packet = |header| {
        Packet::Lap(
            header,
            LapData {
                current_lap: 99,
                ..LapData::default()
            },
        )
    };
    assert!(!session.state.apply(packet(header), session.now()));
    header.overall_frame -= 1;
    assert!(!session.state.apply(packet(header), session.now()));
    assert_eq!(
        session.state.snapshot.time_trial(session.now()),
        Some(reading)
    );
    session.rewind();
    assert!(session.state.snapshot.time_trial.is_none());
    assert_eq!(session.state.snapshot.session_generation, old_generation);
    assert_eq!(session.state.snapshot.counters.flashbacks, 1);
    assert_eq!(
        session
            .sample(10_000, 100.0, 1, [Some(10_000), None], false)
            .reference_ms,
        Some(30_000)
    );
}

#[test]
fn flashback_keeps_the_reference_and_later_valid_laps_can_improve_it() {
    let mut session = Session::new();
    session.finish_lap(30_000, false);
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 1,
            last_lap_ms: Some(30_000),
            best_before_last_ms: None,
        },
    ));
    session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
    session.rewind();
    assert!(session.state.snapshot.time_trial.is_none());
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 1,
            last_lap_ms: Some(30_000),
            best_before_last_ms: None,
        },
    ));
    let reading = session.sample(10_500, 100.0, 1, [Some(10_500), None], false);
    assert_eq!(
        (reading.reference_ms, reading.delta_ms),
        (Some(30_000), Some(500))
    );
    assert_eq!(reading.sector_deltas_ms, [Some(500), None, None]);
    session.sample(22_000, 200.0, 2, [Some(11_000); 2], false);
    session.sample(32_900, 299.0, 2, [Some(11_000); 2], false);
    session.lap += 1;
    session.last_ms = 33_000;
    let reading = session.sample(0, 0.0, 0, [None; 2], false);
    assert_eq!(
        (reading.reference_ms, reading.delta_ms),
        (Some(30_000), Some(0))
    );
    session.apply(Packet::History(
        session.header(11),
        LapHistory {
            completed_laps: 2,
            last_lap_ms: Some(33_000),
            best_before_last_ms: Some(30_000),
        },
    ));
    assert_eq!(session.finish_lap(33_000, false).reference_ms, Some(30_000));
    assert_eq!(session.finish_lap(27_000, false).reference_ms, Some(27_000));
    let reading = session.sample(8_500, 100.0, 1, [Some(8_500), None], false);
    assert_eq!(
        (reading.delta_ms, reading.session_best_ms),
        (Some(-500), Some(27_000))
    );
}

#[test]
fn flashback_discards_the_interrupted_trace_and_can_record_a_new_reference() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
    session.rewind();
    session.sample(9_000, 100.0, 1, [Some(9_000), None], false);
    session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
    session.sample(26_900, 299.0, 2, [Some(9_000); 2], false);
    session.lap += 1;
    session.last_ms = 27_000;
    let reading = session.sample(0, 0.0, 0, [None; 2], false);
    assert_eq!((reading.reference_ms, reading.delta_ms), (None, None));
    assert_eq!(session.finish_lap(30_000, false).reference_ms, Some(30_000));
    let reading = session.sample(9_500, 100.0, 1, [Some(9_500), None], false);
    assert_eq!(reading.delta_ms, Some(-500));
}

#[test]
fn flashback_with_unchanged_lap_number_does_not_let_late_history_reject_a_new_best() {
    let mut session = Session::new();
    session.sample(0, 0.0, 0, [None; 2], false);
    session.sample(29_900, 299.0, 2, [Some(10_000); 2], false);
    session.last_ms = 30_000;
    session.sample(0, 0.0, 0, [None; 2], false);
    session.sample(18_000, 200.0, 2, [Some(9_000); 2], false);
    session.rewind();
    session.sample(9_000, 100.0, 1, [Some(9_000), None], false);
    session.sample(32_900, 299.0, 2, [Some(11_000); 2], false);
    session.last_ms = 33_000;
    session.sample(0, 0.0, 0, [None; 2], false);
    let history = LapHistory {
        completed_laps: 2,
        last_lap_ms: Some(33_000),
        best_before_last_ms: Some(30_000),
    };
    session.apply(Packet::History(session.header(11), history));
    session.sample(26_900, 299.0, 2, [Some(9_000); 2], false);
    session.last_ms = 27_000;
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        Some(27_000)
    );
    session.apply(Packet::History(session.header(11), history));
    assert_eq!(
        session.sample(100, 1.0, 0, [None; 2], false).reference_ms,
        Some(27_000)
    );
}

#[test]
fn partial_discontinuous_missing_or_reversed_traces_cannot_become_a_reference() {
    for failure in 0..5 {
        let mut session = Session::new();
        session.sample(
            if failure == 0 { 100 } else { 0 },
            if failure == 0 { 1.0 } else { 0.0 },
            0,
            [None; 2],
            false,
        );
        session.sample(10_000, 100.0, 1, [Some(10_000), None], false);
        match failure {
            1 => session.frame += 6,
            2 => session.state.invalidate_time_trial(),
            3 => {
                session.sample(11_000, 99.0, 1, [Some(10_000), None], false);
            }
            _ => (),
        }
        session.sample(
            20_000,
            200.0,
            2,
            if failure == 4 {
                [None; 2]
            } else {
                [Some(10_000); 2]
            },
            false,
        );
        session.lap += 1;
        session.last_ms = 30_000;
        assert_eq!(
            session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
            None,
            "case {failure}"
        );
    }
}

#[test]
fn stale_paused_spectating_and_session_changes_hide_timing_and_clear_references() {
    let mut session = Session::new();
    session.finish_lap(30_000, false);
    let now = session.now();
    let snapshot = session.state.snapshot;
    let expired = now + FAST_TTL + Duration::from_millis(1);
    assert!(snapshot.time_trial(expired).is_none());
    assert_ne!(
        snapshot.freshness_mask(now),
        snapshot.freshness_mask(expired)
    );
    for spectating in [false, true] {
        let mut inactive = snapshot;
        let data = &mut inactive.session.as_mut().unwrap().value;
        data.paused = !spectating;
        data.spectating = spectating;
        assert!(inactive.time_trial(now).is_none());
    }
    let generation = snapshot.session_generation;
    session.frame += 1;
    session
        .state
        .apply(Packet::Event(session.header(3), *b"SSTA"), session.now());
    assert!(session.state.snapshot.time_trial.is_none());
    assert_ne!(generation, session.state.snapshot.session_generation);
    assert_eq!(
        session.sample(0, 0.0, 0, [None; 2], false).reference_ms,
        None
    );
    session.finish_lap(30_000, false);
    let mut next = session.header(6);
    next.session_uid = 99;
    assert!(session.state.apply(
        Packet::Telemetry(next, CarTelemetry::default()),
        session.now()
    ));
    assert!(session.state.snapshot.time_trial.is_none());
}

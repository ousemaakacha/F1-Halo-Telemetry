use f1_halo_telemetry::telemetry::*;
use std::time::{Duration, Instant};

fn feed(state: &mut TelemetryState, start: Instant, tick: u32, control: RaceControl) -> Instant {
    let now = start + Duration::from_millis(u64::from(tick) * 100);
    for mut packet in demo::sample(tick as f32 / 10.0, 100 + tick * 6) {
        match &mut packet {
            Packet::Lap(_, lap) => lap.race_control = control,
            Packet::Session(_, session) => session.session_type = 15,
            _ => (),
        }
        state.apply(packet, now);
    }
    now
}

#[test]
fn totals_persist_beyond_alert_timeout_and_follow_partial_and_full_service() {
    let mut state = TelemetryState::default();
    let start = Instant::now();
    let zero = RaceControl::default();
    let now = feed(&mut state, start, 0, zero);
    assert_eq!(state.snapshot.pending_penalties(now), None);
    for (tick, seconds) in [(1, 5), (2, 10), (3, 10), (4, 5), (5, 0)] {
        let control = RaceControl {
            penalty_seconds: seconds,
            ..zero
        };
        let now = feed(&mut state, start, tick, control);
        assert_eq!(
            state.snapshot.pending_penalties(now),
            (seconds > 0).then_some(control)
        );
    }
    let control = RaceControl {
        penalty_seconds: 5,
        ..zero
    };
    for tick in 6..=100 {
        let now = feed(&mut state, start, tick, control);
        assert_eq!(state.snapshot.pending_penalties(now), Some(control));
    }
    assert!(
        state
            .snapshot
            .race_alert(start + Duration::from_secs(10))
            .is_none()
    );
}

#[test]
fn drive_through_and_stop_go_remain_independent_of_seconds_and_warnings() {
    let mut state = TelemetryState::default();
    let start = Instant::now();
    for (tick, (seconds, drive_through, stop_go)) in
        [(0, 1, 0), (0, 0, 1), (10, 2, 3), (5, 1, 2), (0, 0, 0)]
            .into_iter()
            .enumerate()
    {
        let control = RaceControl {
            penalty_seconds: seconds,
            drive_through,
            stop_go,
            warnings: 7,
        };
        let now = feed(&mut state, start, tick as u32, control);
        assert_eq!(
            state.snapshot.pending_penalties(now),
            (tick != 4).then_some(control)
        );
    }
}

#[test]
fn safety_car_does_not_clear_penalties_until_lap_data_confirms_service() {
    let mut state = TelemetryState::default();
    let start = Instant::now();
    let control = RaceControl {
        penalty_seconds: 10,
        ..RaceControl::default()
    };
    let now = feed(&mut state, start, 0, control);
    for safety in [1, 2, 0] {
        state.snapshot.session.as_mut().unwrap().value.safety_car = Some(safety);
        assert_eq!(state.snapshot.pending_penalties(now), Some(control));
    }
    // A warning/SC alert or invalidated transient notices must not erase the running total.
    state.invalidate_race_alerts(2);
    assert_eq!(state.snapshot.pending_penalties(now), Some(control));
    let now = feed(&mut state, start, 1, RaceControl::default());
    assert_eq!(state.snapshot.pending_penalties(now), None);
}

#[test]
fn pauses_pits_and_missing_lap_packets_do_not_forget_a_pending_penalty() {
    let mut state = TelemetryState::default();
    let start = Instant::now();
    let control = RaceControl {
        penalty_seconds: 5,
        ..RaceControl::default()
    };
    let now = feed(&mut state, start, 0, control);
    state.snapshot.session.as_mut().unwrap().value.paused = true;
    assert_eq!(state.snapshot.pending_penalties(now), None);
    assert_eq!(state.snapshot.race_penalties, control);
    state.snapshot.session.as_mut().unwrap().value.paused = false;
    state.snapshot.driver_status.as_mut().unwrap().value = 2;
    assert_eq!(state.snapshot.pending_penalties(now), Some(control));
    for tick in 1..=10 {
        let now = start + Duration::from_millis(u64::from(tick) * 100);
        for packet in demo::sample(tick as f32 / 10.0, 100 + tick * 6) {
            if matches!(packet, Packet::Telemetry(..)) {
                state.apply(packet, now);
            }
        }
    }
    assert_eq!(state.snapshot.race_penalties, control);
    let now = feed(&mut state, start, 11, control);
    assert_eq!(state.snapshot.pending_penalties(now), Some(control));
    assert!(!state.apply(demo::sample(0.0, 100)[5], now));
    assert_eq!(state.snapshot.pending_penalties(now), Some(control));
}

#[test]
fn finish_session_change_and_flashback_reset_penalties_and_time_trial_hides_them() {
    let start = Instant::now();
    let control = RaceControl {
        penalty_seconds: 5,
        ..RaceControl::default()
    };
    for scenario in 0..5 {
        let mut state = TelemetryState::default();
        let now = feed(&mut state, start, 10, control);
        match scenario {
            0 => {
                state.snapshot.lap_status.as_mut().unwrap().value = 3;
                assert_eq!(state.snapshot.pending_penalties(now), None);
            }
            1 => {
                let header = Header {
                    packet_id: 3,
                    overall_frame: 161,
                    ..state.snapshot.header.unwrap()
                };
                state.apply(Packet::Event(header, *b"SEND"), now);
                assert_eq!(state.snapshot.race_penalties, RaceControl::default());
            }
            2 => {
                let Packet::Telemetry(mut header, value) = demo::sample(1.0, 166)[0] else {
                    panic!()
                };
                header.session_uid += 1;
                state.apply(Packet::Telemetry(header, value), now);
                assert_eq!(state.snapshot.race_penalties, RaceControl::default());
            }
            3 => {
                let Packet::Telemetry(mut header, value) = demo::sample(0.0, 166)[0] else {
                    panic!()
                };
                header.frame = 1;
                state.apply(Packet::Telemetry(header, value), now);
                assert_eq!(state.snapshot.race_penalties, RaceControl::default());
            }
            _ => {
                state.snapshot.session.as_mut().unwrap().value.session_type = 18;
                assert_eq!(state.snapshot.pending_penalties(now), None);
            }
        }
    }
}

use f1_halo_telemetry::{
    settings::Settings,
    telemetry::{
        Snapshot, TelemetryState, demo,
        state::{DAMAGE_TTL, FAST_TTL},
    },
};
use std::time::{Duration, Instant};

fn in_monza(now: Instant) -> Snapshot {
    let mut state = TelemetryState::default();
    for packet in demo::sample(14.0, 840) {
        assert!(state.apply(packet, now));
    }
    state.snapshot.lap_distance_m.as_mut().unwrap().value = 900.0;
    state.snapshot
}

#[test]
fn corner_overlay_clears_on_long_straights_stale_data_pits_and_session_changes() {
    let now = Instant::now();
    let original = in_monza(now);
    assert_eq!(
        original.current_corner(now),
        Some((1, Some("Variante del Rettifilo")))
    );
    assert_eq!(
        original.current_corner(now + FAST_TTL + Duration::from_millis(1)),
        None
    );
    let mut straight = original;
    straight.lap_distance_m.as_mut().unwrap().value = 4500.0;
    assert!(straight.on_track(now));
    assert_eq!(straight.current_corner(now), None);
    let mut stale_distance = original;
    stale_distance.lap_distance_m.as_mut().unwrap().received =
        now - FAST_TTL - Duration::from_millis(1);
    assert_ne!(
        original.freshness_mask(now),
        stale_distance.freshness_mask(now)
    );
    for case in 0..8 {
        let mut snapshot = original;
        match case {
            0 => {
                snapshot.lap_distance_m.as_mut().unwrap().received =
                    now - FAST_TTL - Duration::from_millis(1)
            }
            1 => {
                snapshot.session.as_mut().unwrap().received =
                    now - DAMAGE_TTL - Duration::from_millis(1)
            }
            2 => snapshot.session.as_mut().unwrap().value.paused = true,
            3 => snapshot.session.as_mut().unwrap().value.spectating = true,
            4 => snapshot.driver_status.as_mut().unwrap().value = 0,
            5 => snapshot.lap_distance_m = None,
            6 => snapshot.session.as_mut().unwrap().value.track_id = 39,
            _ => snapshot.session.as_mut().unwrap().value.track_length_m = 100,
        }
        assert_eq!(snapshot.current_corner(now), None, "case {case}");
    }
}

#[test]
fn live_distance_keeps_the_last_corner_through_a_short_link_without_a_blank_frame() {
    let now = Instant::now();
    let mut snapshot = in_monza(now);
    snapshot.session.as_mut().unwrap().value.track_length_m = 5765;
    for (distance, expected) in [
        (2639.0, 6),
        (2640.0, 6),
        (2700.0, 6),
        (2785.9, 6),
        (2786.0, 7),
    ] {
        snapshot.lap_distance_m.as_mut().unwrap().value = distance;
        assert_eq!(
            snapshot.current_corner(now).map(|corner| corner.0),
            Some(expected)
        );
    }
    assert_eq!(
        snapshot.current_corner(now + FAST_TTL + Duration::from_millis(1)),
        None
    );
    snapshot.lap_distance_m.as_mut().unwrap().value = 3400.0;
    assert_eq!(snapshot.current_corner(now), None);
}

#[test]
fn corner_layout_migrates_saves_and_toggles_independently_in_race_and_time_trial() {
    let mut settings: Settings =
        serde_json::from_str(r#"{"halo":{"x":123,"visible":false},"tyres":{"visible":false}}"#)
            .unwrap();
    assert!(settings.turns.visible);
    assert_eq!(settings.turns.opacity, 0.0);
    settings.turns.x = -320;
    settings.turns.y = 90;
    settings.turns.scale = 0.75;
    for visible in [false, true] {
        settings.turns.visible = visible;
        let restored: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        restored.validate().unwrap();
        assert_eq!(
            (restored.turns.x, restored.turns.y, restored.turns.scale),
            (-320, 90, 0.75)
        );
        for global in [false, true] {
            for tt in [false, true] {
                let layouts = restored.effective_layouts(global, true, tt);
                assert!(!layouts[0].visible && !layouts[1].visible);
                assert_eq!(layouts[2].visible, global);
                assert_eq!(layouts[3].visible, global && visible);
            }
        }
    }
    settings.turns.scale = f32::NAN;
    assert!(settings.validate().is_err());
}

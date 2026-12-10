//! Synthetic negative and positive regressions; no in-game validation is implied.
use f1_halo_telemetry::intelligence::{
    analysis::{Engine, LapConfirmation, TelemetryIntegrity},
    model::{Frame, Source},
    synthetic,
};

fn live_fixture() -> Vec<Frame> {
    synthetic::session()
        .into_iter()
        .map(|mut frame| {
            frame.context.identity.source = Source::Swofty;
            frame.context.mod_track = None;
            frame.context.format = None;
            frame.context.game_year = None;
            frame.game_time_s = None;
            frame.lap.as_mut().unwrap().source = Source::Swofty;
            frame.inputs.as_mut().unwrap().source = Source::Swofty;
            frame.position_m.as_mut().unwrap().source = Source::Swofty;
            frame
        })
        .collect()
}

fn analyze(frames: impl IntoIterator<Item = Frame>) -> Engine {
    let mut engine = Engine::default();
    for frame in frames {
        engine.ingest(&frame).unwrap();
    }
    engine
}

#[test]
fn negative_flying_preparation_does_not_contaminate_the_first_timed_lap() {
    let base = synthetic::session();
    let mut frames = Vec::new();
    for (index, distance) in [-1305.0, -4507.0, -50.0, -1.0].into_iter().enumerate() {
        let mut frame = base[0].clone();
        frame.captured_us = index as u64 * 100_000;
        frame.lap.as_mut().unwrap().value.distance_m = distance;
        frames.push(frame);
    }
    frames.extend(base.into_iter().map(|mut frame| {
        frame.captured_us += 400_000;
        frame
    }));
    let report = analyze(frames).report();
    assert_eq!(report.diagnostics.prestart_observations, 4);
    assert_eq!(report.diagnostics.eligible_laps, 4);
    assert_eq!(report.diagnostics.rejected_laps, 0);
}

#[test]
fn a_genuinely_partial_first_lap_remains_excluded() {
    let report = analyze(synthetic::session().into_iter().skip(50)).report();
    assert_eq!(report.diagnostics.eligible_laps, 3);
    assert!(
        report.sessions[0].laps[0]
            .rejection_reasons
            .iter()
            .any(|r| r == "partial_start")
    );
}

#[test]
fn negative_preparation_followed_by_a_missed_start_keeps_the_partial_lap_completion() {
    let base = synthetic::session();
    let mut preparation = base[0].clone();
    preparation.lap.as_mut().unwrap().value.distance_m = -500.0;
    let mut frames = vec![preparation];
    frames.extend(base.into_iter().skip(50));
    let report = analyze(frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(lap.total_ms, Some(20_000));
    assert!(!lap.performance_reference_eligible);
    assert!(lap.rejection_reasons.iter().any(|r| r == "partial_start"));
    assert_eq!(report.diagnostics.eligible_laps, 3);
}

fn asynchronous_live_boundary(kind: &str, delay_us: u64) -> Vec<Frame> {
    let base = live_fixture();
    let mut output = Vec::new();
    let mut offset = 0;
    for (index, original) in base.iter().enumerate() {
        let mut frame = original.clone();
        frame.captured_us += offset;
        if index == 200 {
            let mut candidate = frame.clone();
            match kind {
                "distance_first" => {
                    candidate.lap.as_mut().unwrap().value.elapsed_ms =
                        base[index - 1].lap.unwrap().value.elapsed_ms;
                    candidate.lap.as_mut().unwrap().value.previous_ms = 0;
                }
                "timer_first" => {
                    candidate.lap.as_mut().unwrap().value.distance_m =
                        base[index - 1].lap.unwrap().value.distance_m;
                }
                "previous_time_late" => candidate.lap.as_mut().unwrap().value.previous_ms = 0,
                _ => panic!("unknown fixture"),
            }
            output.push(candidate);
            offset += delay_us;
            frame.captured_us += delay_us;
        }
        output.push(frame);
    }
    output
}

#[test]
fn swofty_distance_first_timer_first_and_late_previous_time_reconcile_without_confirmation() {
    for kind in ["distance_first", "timer_first", "previous_time_late"] {
        let report = analyze(asynchronous_live_boundary(kind, 80_000)).report();
        assert_eq!(report.sessions[0].laps.len(), 4, "{kind}");
        assert_eq!(report.diagnostics.boundaries_reconciled, 1, "{kind}");
        assert_eq!(report.diagnostics.boundaries_unresolved, 0, "{kind}");
        assert_eq!(report.sessions[0].laps[0].total_ms, Some(20_000));
        assert_eq!(
            report.sessions[0].laps[0].official_game_validity,
            LapConfirmation::Provisional
        );
        assert_eq!(
            report.sessions[0].laps[0].telemetry_integrity,
            TelemetryIntegrity::Coherent
        );
        assert_eq!(
            report.sessions[0].laps[0].rejection_reasons,
            ["unknown_track_identity"]
        );
        assert!(!report.sessions[0].laps[0].confirmed_reference_eligible);
        let event = &report.sessions[0].lap_boundary_events[0];
        assert_eq!(event.result, "reconciled_from_observed_groups");
        assert_eq!(event.resolved_us.unwrap() - event.detected_us, 80_000);
    }
}

#[test]
fn an_expired_live_boundary_does_not_erase_a_real_gap() {
    let report = analyze(asynchronous_live_boundary("distance_first", 300_000)).report();
    assert_eq!(report.diagnostics.boundaries_unresolved, 1);
    assert!(report.sessions[0].laps.iter().any(|lap| {
        lap.rejection_reasons
            .iter()
            .any(|r| r == "lap_boundary_unresolved")
    }));
    assert!(
        report.sessions[0]
            .laps
            .iter()
            .all(|lap| !lap.confirmed_reference_eligible)
    );
}

#[test]
fn queue_loss_during_boundary_reconciliation_remains_authoritative() {
    let mut frames = asynchronous_live_boundary("distance_first", 80_000);
    frames[201].discontinuity = true;
    let report = analyze(frames).report();
    assert!(
        report.sessions[0]
            .laps
            .iter()
            .any(|lap| lap.rejection_reasons.iter().any(|r| r == "queue_loss"))
    );
    assert_eq!(report.diagnostics.boundaries_reconciled, 0);
}

#[test]
fn invalidity_and_pit_observed_while_waiting_are_not_erased_by_later_groups() {
    let mut frames = asynchronous_live_boundary("distance_first", 80_000);
    frames[200].lap.as_mut().unwrap().value.invalid = true;
    frames[200].lap.as_mut().unwrap().value.pit = true;
    let report = analyze(frames).report();
    let lap = &report.sessions[0].laps[0];
    assert_eq!(lap.total_ms, Some(20_000));
    assert_eq!(lap.official_game_validity, LapConfirmation::Invalidated);
    assert!(lap.rejection_reasons.iter().any(|r| r == "pit_lap"));
    assert!(!lap.performance_reference_eligible);
}

#[test]
fn repeated_inactive_observations_form_one_episode_without_changing_old_call_count() {
    let mut frames = synthetic::session();
    let pause = frames[50].clone();
    let mut observed = frames.drain(..50).collect::<Vec<_>>();
    for i in 0..154 {
        let mut frame = pause.clone();
        frame.driving = false;
        frame.captured_us += i * 1000;
        observed.push(frame);
    }
    let end = observed.last().unwrap().captured_us;
    observed.extend(frames.into_iter().map(|mut frame| {
        frame.captured_us += 154_000;
        frame
    }));
    let report = analyze(observed).report();
    assert_eq!(report.diagnostics.discontinuities, 154);
    assert_eq!(report.diagnostics.inactive_observations, 154);
    assert_eq!(report.diagnostics.interruption_episodes, 1);
    let episodes = &report.sessions[0].interruption_episodes;
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].interrupt_calls, 154);
    assert!(episodes[0].end_us.unwrap() > end);
    assert!(report.sessions[0].unfinished_current_lap.is_some());
}

#[test]
fn history_attempts_distinguish_repeated_updates_late_match_and_late_invalidation() {
    use f1_halo_telemetry::intelligence::model::{Channel, HistoryLap};
    let frames = synthetic::session();
    let mut engine = analyze(frames[..201].to_vec());
    let mut update = frames[200].clone();
    update.captured_us += 1000;
    update.extra.history = Some(Channel {
        source: Source::Synthetic,
        frame: 4000,
        age_us: 0,
        value: vec![
            HistoryLap {
                number: 1,
                total_ms: 20_000,
                valid: true,
            },
            HistoryLap {
                number: 2,
                total_ms: 99_000,
                valid: true,
            },
        ],
    });
    engine.ingest(&update).unwrap();
    let first = engine.report();
    assert_eq!(first.diagnostics.history_unique_updates, 1);
    assert_eq!(first.diagnostics.history_late_first_matches, 1);
    assert_eq!(
        first.sessions[0].laps[0].confirmation,
        LapConfirmation::Confirmed
    );
    update.captured_us += 1000;
    update.extra.history.as_mut().unwrap().age_us += 1000;
    engine.ingest(&update).unwrap();
    let duplicate = engine.report();
    assert_eq!(duplicate.diagnostics.history_duplicate_observations, 1);
    assert_eq!(
        duplicate.diagnostics.history_match_attempts,
        first.diagnostics.history_match_attempts
    );
    assert_eq!(
        duplicate.sessions[0].official_records_without_retained_analytical_match[0].number,
        2
    );
    update.captured_us += 1000;
    let history = update.extra.history.as_mut().unwrap();
    history.frame += 1;
    history.age_us = 0;
    history.value[0].valid = false;
    engine.ingest(&update).unwrap();
    let invalidated = engine.report();
    assert_eq!(invalidated.diagnostics.history_unique_updates, 2);
    assert_eq!(invalidated.diagnostics.history_invalidations, 1);
    assert_eq!(invalidated.sessions[0].reference_sequence, None);
    assert_eq!(
        invalidated.sessions[0].laps[0].history_matched_record_observations,
        2
    );
}

#[test]
fn field_matrix_does_not_promote_resource_group_or_zero_to_missing_fields() {
    use f1_halo_telemetry::intelligence::model::{Channel, Resources};
    let mut frames = live_fixture();
    frames.truncate(3);
    for frame in &mut frames {
        frame.extra.resources = Some(Channel {
            value: Resources {
                ers_store_j: Some(0.0),
                ..Default::default()
            },
            source: Source::Swofty,
            frame: frame.lap.unwrap().frame,
            age_us: 0,
        });
    }
    frames[2].extra.resources = None;
    let report = analyze(frames).report();
    let fields = &report.sessions[0].field_capabilities;
    let energy = fields
        .iter()
        .find(|f| f.field == "resources.ers_store_j")
        .unwrap();
    assert!(energy.observed);
    assert!(!energy.currently_available);
    assert_eq!(energy.observations_by_source[1], 2);
    assert_eq!(
        energy.last_channel_observation.unwrap().source,
        Source::Swofty
    );
    let fuel = fields
        .iter()
        .find(|f| f.field == "resources.fuel_kg")
        .unwrap();
    assert!(!fuel.observed);
    assert_eq!(fuel.swofty_live_adapter, "unsupported_in_current_adapter");
    assert_eq!(fuel.capture_declaration, "unknown_legacy_or_custom_adapter");
}

#[test]
fn missing_comparison_field_then_same_value_is_not_a_condition_change() {
    use f1_halo_telemetry::intelligence::model::{Channel, Resources};
    let mut frames = synthetic::session();
    for (index, frame) in frames.iter_mut().enumerate() {
        if index != 50 {
            frame.extra.resources = Some(Channel {
                value: Resources {
                    traction_control: Some(if index >= 100 { 1 } else { 0 }),
                    ..Default::default()
                },
                source: Source::Synthetic,
                frame: frame.lap.unwrap().frame,
                age_us: 0,
            });
        }
    }
    let report = analyze(frames).report();
    let event = report.sessions[0].laps[0]
        .rejection_events
        .iter()
        .find(|e| e.reason == "comparison_conditions_changed")
        .unwrap();
    assert_eq!(event.detected_us, 10_000_000);
    assert_eq!(event.metadata_changes.len(), 1);
    let change = &event.metadata_changes[0];
    assert_eq!(change.field, "traction_control");
    assert_eq!(change.previous_value, 0);
    assert_eq!(change.current_value, 1);
    assert_eq!(change.previous_observation.unwrap().frame, 99);
    assert_eq!(change.current_observation.unwrap().frame, 100);
}

#[test]
fn missing_clock_and_counter_jump_cannot_complete_a_pending_boundary() {
    for missing_clock in [false, true] {
        let mut frames = asynchronous_live_boundary("distance_first", 80_000);
        if missing_clock {
            frames[201].lap = None;
        } else {
            frames[201].lap.as_mut().unwrap().value.number += 2;
        }
        let report = analyze(frames).report();
        assert_eq!(report.diagnostics.boundaries_reconciled, 0);
        assert!(
            report.sessions[0]
                .laps
                .iter()
                .all(|l| !l.confirmed_reference_eligible)
        );
        assert!(
            report.sessions[0].laps[0]
                .rejection_reasons
                .iter()
                .any(|r| r
                    == if missing_clock {
                        "missing_lap_clock"
                    } else {
                        "lap_boundary_unresolved"
                    })
        );
    }
}

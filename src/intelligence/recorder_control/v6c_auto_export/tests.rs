use super::*;

fn key() -> Value {
    json!({"source_epoch":0,"session_uid":12303570368559060834u64,"session_generation":2,"live_source":false})
}
fn packet(received: u64, accepted: u64) -> Value {
    json!({"received":{"monotonic_us":received,"unix_ms":null},"accepted_observed":{"monotonic_us":received+2,"unix_ms":1797615000000u64},
        "format":2026,"frame":accepted,"overall_frame":accepted,"packet_id":1,"session_time_s":12.0,
        "session_uid":key()["session_uid"],"source_epoch":0,"session_generation":2,"parser_received":accepted+3,"parser_accepted":accepted})
}
fn journal() -> Value {
    json!({"omitted_events":0,"events":[{"capture_id":"synthetic-only","mode":"Automatic","stage":"completed", "phase":"Saved", "detail":"Saved · verified","timestamp_us":900000}]})
}
fn fresh(now: u64, received: u64, count: u64, events: Vec<Value>) -> Value {
    json!({"schema_version":1,"observed":{"monotonic_us":now,"unix_ms":1797615000000u64},
        "recorder":{"applied_mode":"Automatic","phase":"Saved","verified":true,"recording":false,"finalizing":false,
            "automatic_suspended":true,"explicit_block":true,"active_capture_key":null,"selected_capture_id":"synthetic-only",
            "blocked_key":key(),"explicit_block_key":key(),"captures_opened":1,"lifecycle_start_attempts":1,
            "current_signal":{"key":key(),"observation_sequence":count,"observation_kind":"NewEaPacket","new_ea_receipt":true,
                "republished_snapshot":false,"policy_received_uses_observation_fallback":false,"valid_at_observation":true,"valid_at_export":true,
                "ea_fresh_at_observation":true,"ea_fresh_at_export":true,"session_fresh_at_export":true,"session_age_us":10000,
                "ea_original_received_monotonic_us":received,"policy_received_monotonic_us":received,"ea_age_us":now-received,
                "ea_accepted_at_observation":count},
            "last_lifecycle_evaluation":{"sequence":count+100,"observation_sequence":count,"key":key(),"blocked_key_before":key(),
                "explicit_block_before":true,"valid_at_observation":true,"signal_age_us":now-100-received,"evaluated":{"monotonic_us":now-100}}},
        "udp":{"state":"Ready","source_epoch":0,"last_accepted":packet(received,count),"last_accepted_age_us":now-received,
            "publication_age_us":10,"session_reset_count":0,"event_count":events.last().map(|e|e["sequence"].clone()).unwrap_or(json!(2)),
            "evicted_events":0,"events":events}})
}
fn stale_event() -> Value {
    json!({"sequence":3,"from":"Ready","to":"Stale","reason":"SilenceObserved","source_epoch":0,
        "observed":{"monotonic_us":1600000,"unix_ms":1797615000600u64}})
}
fn stale() -> Value {
    let mut value = fresh(2000000, 1990000, 30, vec![stale_event()]);
    value["udp"]["state"] = json!("Stale");
    value["recorder"]["current_signal"]["ea_fresh_at_export"] = json!(false);
    value
}
fn ready() -> Value {
    let ready = json!({"sequence":4,"from":"Stale","to":"Ready","reason":"AcceptedPacket","source_epoch":0,
        "observed":{"monotonic_us":2990002,"unix_ms":1797615001990u64},
        "gap":{"same_session":true,"stale_observed":stale_event()["observed"],
            "last_accepted_before":packet(990000,30),"first_accepted_after":packet(2990000,31)}});
    fresh(3000000, 2995000, 32, vec![stale_event(), ready])
}
fn armed() -> Gate {
    let mut gate = Gate::default();
    assert_eq!(
        gate.observe(&fresh(1000000, 990000, 30, vec![]), &journal()),
        Err("f0_captured_waiting_for_real_stale")
    );
    assert_eq!(
        gate.observe(&stale(), &journal()),
        Err("f1_captured_waiting_for_real_ready")
    );
    gate
}

#[test]
fn real_gap_new_packet_and_actual_fresh_evaluation_produce_evidence_without_verdict() {
    let mut gate = armed();
    assert_eq!(gate.observe(&ready(), &journal()), Ok(()));
    let evidence = gate.evidence();
    assert_eq!(
        evidence["certification_verdict"],
        "not_assigned_requires_audit"
    );
    assert_eq!(
        evidence["f0_runtime"]["recorder"]["blocked_key"]["session_uid"].as_u64(),
        Some(12303570368559060834)
    );
    assert_eq!(evidence["stale_event"]["sequence"], 3);
    assert_eq!(evidence["ready_event"]["sequence"], 4);
}

#[test]
fn cached_stale_fallback_delayed_or_unmatched_observations_never_trigger() {
    for (path, bad) in [
        ("/udp/state", json!("Stale")),
        (
            "/recorder/current_signal/observation_kind",
            json!("CachedSignal"),
        ),
        ("/recorder/current_signal/new_ea_receipt", json!(false)),
        ("/recorder/current_signal/republished_snapshot", json!(true)),
        (
            "/recorder/current_signal/policy_received_uses_observation_fallback",
            json!(true),
        ),
        ("/recorder/current_signal/ea_fresh_at_export", json!(false)),
        ("/recorder/current_signal/session_age_us", json!(2000001)),
        (
            "/recorder/last_lifecycle_evaluation/signal_age_us",
            json!(500001),
        ),
        (
            "/recorder/last_lifecycle_evaluation/observation_sequence",
            json!(31),
        ),
        (
            "/recorder/last_lifecycle_evaluation/valid_at_observation",
            json!(false),
        ),
        (
            "/recorder/last_lifecycle_evaluation/blocked_key_before/session_uid",
            json!(2),
        ),
        (
            "/recorder/current_signal/ea_accepted_at_observation",
            json!(30),
        ),
        ("/udp/last_accepted/received/monotonic_us", json!(2990000)),
        ("/udp/events/1/gap/same_session", json!(false)),
        (
            "/udp/events/1/gap/stale_observed/monotonic_us",
            json!(1599999),
        ),
    ] {
        let mut gate = armed();
        let mut value = ready();
        *value.pointer_mut(path).unwrap() = bad;
        assert!(gate.observe(&value, &journal()).is_err(), "{path}");
        assert!(gate.ready_event.is_none(), "{path}");
    }
}

#[test]
fn old_gap_or_fresh_export_without_observed_f1_cannot_close_test() {
    let mut gate = Gate::default();
    assert!(gate.observe(&ready(), &journal()).is_err());
    assert_eq!(
        gate.observe(&ready(), &journal()),
        Err("waiting_for_observed_stale_after_f0")
    );
    let mut old = stale();
    old["udp"]["events"][0]["sequence"] = json!(1);
    assert_eq!(
        gate.observe(&old, &journal()),
        Err("waiting_for_observed_stale_after_f0")
    );
}

#[test]
fn capture_mode_key_or_event_loss_changes_abort_without_rearming() {
    for (path, bad) in [
        ("/recorder/captures_opened", json!(2)),
        ("/recorder/lifecycle_start_attempts", json!(2)),
        ("/recorder/applied_mode", json!("Manual")),
        ("/recorder/automatic_suspended", json!(false)),
        ("/recorder/verified", json!(false)),
        ("/recorder/recording", json!(true)),
        ("/recorder/selected_capture_id", json!("second")),
        ("/recorder/blocked_key/session_generation", json!(3)),
        ("/udp/session_reset_count", json!(1)),
        ("/udp/evicted_events", json!(1)),
    ] {
        let mut gate = armed();
        let mut value = ready();
        *value.pointer_mut(path).unwrap() = bad;
        assert_eq!(
            gate.observe(&value, &journal()),
            Err("aborted_context_or_capture_counters_changed"),
            "{path}"
        );
        assert!(gate.terminal);
        assert!(gate.observe(&ready(), &journal()).is_err());
    }
}

#[test]
fn complete_unchanged_journal_prefix_and_saved_anchor_are_required() {
    let mut incomplete = journal();
    incomplete["omitted_events"] = json!(1);
    assert_eq!(
        armed().observe(&ready(), &incomplete),
        Err("journal_incomplete")
    );
    let mut altered = journal();
    altered["events"][0]["timestamp_us"] = json!(900001);
    assert_eq!(
        armed().observe(&ready(), &altered),
        Err("aborted_journal_prefix_changed")
    );
    let empty = json!({"omitted_events":0,"events":[]});
    assert_eq!(
        Gate::default().observe(&ready(), &empty),
        Err("missing_saved_verified_journal_anchor")
    );
}

#[test]
fn freshness_is_rechecked_when_preparing_export_after_disk_work() {
    let mut gate = armed();
    assert!(gate.observe(&ready(), &journal()).is_ok());
    let mut delayed = ready();
    delayed["observed"]["monotonic_us"] = json!(4000000);
    // Even inconsistent positive booleans cannot replace original receipt and actual age.
    assert_eq!(
        gate.observe(&delayed, &journal()),
        Err("lifecycle_or_export_age_not_fresh")
    );
    let mut boundary = ready();
    boundary["recorder"]["last_lifecycle_evaluation"]["signal_age_us"] = json!(500000);
    boundary["recorder"]["last_lifecycle_evaluation"]["evaluated"]["monotonic_us"] = json!(3495000);
    boundary["observed"]["monotonic_us"] = json!(3495000);
    boundary["recorder"]["current_signal"]["ea_age_us"] = json!(500000);
    boundary["udp"]["last_accepted_age_us"] = json!(500000);
    assert!(gate.observe(&boundary, &journal()).is_ok());
}

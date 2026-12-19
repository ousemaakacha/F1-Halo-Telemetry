//! Opt-in evidence observer. It never evaluates lifecycle or sends recorder commands.
use crate::telemetry::state::{DAMAGE_TTL, FAST_TTL};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

pub const CAPABILITY: &str = "v6c_foreground_auto_export_v1";
const MAX_LOG_ENTRIES: u32 = 128;

#[cfg(test)]
mod tests;

fn number(value: &Value, path: &str) -> Result<u64, &'static str> {
    value
        .pointer(path)
        .and_then(Value::as_u64)
        .ok_or("missing_numeric_evidence")
}
fn flag(value: &Value, path: &str) -> bool {
    value.pointer(path).and_then(Value::as_bool) == Some(true)
}
fn key_complete(key: &Value) -> bool {
    key["source_epoch"].as_u64().is_some()
        && key["session_generation"].as_u64().is_some()
        && key["session_uid"].as_u64().is_some_and(|uid| uid != 0)
        && key["live_source"] == false
}
fn packet_key_matches(packet: &Value, key: &Value) -> bool {
    ["source_epoch", "session_uid", "session_generation"]
        .iter()
        .all(|field| packet[field] == key[field])
}

#[derive(Default)]
pub(super) struct Gate {
    baseline: Option<Value>,
    baseline_journal: Option<Value>,
    saved: Option<Value>,
    stale: Option<Value>,
    stale_event: Option<Value>,
    ready_event: Option<Value>,
    pub(super) terminal: bool,
}

impl Gate {
    fn saved_state(runtime: &Value) -> bool {
        let r = &runtime["recorder"];
        r["applied_mode"] == "Automatic"
            && r["phase"] == "Saved"
            && r["verified"] == true
            && r["recording"] == false
            && r["finalizing"] == false
            && r["automatic_suspended"] == true
            && r["explicit_block"] == true
            && r["active_capture_key"].is_null()
            && r["selected_capture_id"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
    }

    fn fresh(runtime: &Value) -> Result<(), &'static str> {
        let r = &runtime["recorder"];
        let s = &r["current_signal"];
        let l = &r["last_lifecycle_evaluation"];
        let udp = &runtime["udp"];
        let key = &r["blocked_key"];
        if !key_complete(key)
            || s["key"] != *key
            || r["explicit_block_key"] != *key
            || l["key"] != *key
            || l["blocked_key_before"] != *key
            || l["explicit_block_before"] != true
        {
            return Err("session_keys_not_complete_and_equal");
        }
        if udp["state"] != "Ready" {
            return Err("udp_not_ready");
        }
        if s["observation_kind"] != "NewEaPacket"
            || !flag(s, "/new_ea_receipt")
            || s["republished_snapshot"] != false
            || s["policy_received_uses_observation_fallback"] != false
        {
            return Err("cached_or_fallback_observation");
        }
        if !flag(s, "/valid_at_observation")
            || !flag(s, "/valid_at_export")
            || !flag(s, "/ea_fresh_at_observation")
            || !flag(s, "/ea_fresh_at_export")
            || !flag(s, "/session_fresh_at_export")
            || !flag(l, "/valid_at_observation")
        {
            return Err("signal_not_fresh_and_valid");
        }
        let ttl = FAST_TTL.as_micros() as u64;
        let now = number(runtime, "/observed/monotonic_us")?;
        let received = number(s, "/ea_original_received_monotonic_us")?;
        let evaluated = number(l, "/evaluated/monotonic_us")?;
        let age = number(l, "/signal_age_us")?;
        if now < received
            || evaluated < received
            || evaluated > now
            || age > ttl
            || evaluated.saturating_sub(age).abs_diff(received) > 1
            || number(s, "/policy_received_monotonic_us")?.abs_diff(received) > 1
            || number(s, "/ea_age_us")? > ttl
            || now - received > ttl
            || number(s, "/ea_age_us")?.abs_diff(now - received) > 1
            || number(s, "/session_age_us")? > DAMAGE_TTL.as_micros() as u64
        {
            return Err("lifecycle_or_export_age_not_fresh");
        }
        if number(l, "/observation_sequence")? != number(s, "/observation_sequence")? {
            return Err("lifecycle_has_not_evaluated_current_observation");
        }
        let p = &udp["last_accepted"];
        if !packet_key_matches(p, key)
            || udp["source_epoch"] != key["source_epoch"]
            || !matches!(p["format"].as_u64(), Some(2025 | 2026))
            || number(p, "/received/monotonic_us")?.abs_diff(received) > 1
            || number(p, "/parser_accepted")? != number(s, "/ea_accepted_at_observation")?
            || number(udp, "/last_accepted_age_us")? > ttl
            || number(udp, "/publication_age_us")? > ttl
        {
            return Err("accepted_ea_and_lifecycle_not_yet_correlated");
        }
        Ok(())
    }

    pub(super) fn observe(&mut self, runtime: &Value, journal: &Value) -> Result<(), &'static str> {
        if self.terminal {
            return Err("observer_finished");
        }
        let r = &runtime["recorder"];
        if self.baseline.is_some()
            && (!Self::saved_state(runtime)
                || r["selected_capture_id"]
                    != self.baseline.as_ref().unwrap()["recorder"]["selected_capture_id"]
                || r["blocked_key"] != self.baseline.as_ref().unwrap()["recorder"]["blocked_key"]
                || r["captures_opened"] != 1
                || r["lifecycle_start_attempts"] != 1
                || runtime["udp"]["session_reset_count"]
                    != self.baseline.as_ref().unwrap()["udp"]["session_reset_count"]
                || runtime["udp"]["evicted_events"]
                    != self.baseline.as_ref().unwrap()["udp"]["evicted_events"])
        {
            self.terminal = true;
            return Err("aborted_context_or_capture_counters_changed");
        }
        if !Self::saved_state(runtime) {
            return Err("waiting_for_automatic_saved_verified_and_suspended");
        }
        if r["captures_opened"] != 1 || r["lifecycle_start_attempts"] != 1 {
            return Err("requires_isolated_process_with_one_capture_and_one_start");
        }
        let events = journal["events"].as_array().ok_or("missing_journal")?;
        if journal["omitted_events"] != 0 {
            return Err("journal_incomplete");
        }
        if let Some(baseline) = &self.baseline_journal {
            let prefix = baseline["events"]
                .as_array()
                .ok_or("missing_baseline_journal")?;
            if !events.starts_with(prefix) {
                self.terminal = true;
                return Err("aborted_journal_prefix_changed");
            }
        }
        if self.baseline.is_none() {
            Self::fresh(runtime)?;
            let saved = events
                .iter()
                .rev()
                .find(|e| {
                    e["capture_id"] == r["selected_capture_id"]
                        && e["mode"] == "Automatic"
                        && e["stage"] == "completed"
                        && e["phase"] == "Saved"
                        && e["detail"] == "Saved · verified"
                })
                .ok_or("missing_saved_verified_journal_anchor")?;
            if number(
                runtime,
                "/recorder/last_lifecycle_evaluation/evaluated/monotonic_us",
            )? < number(saved, "/timestamp_us")?
            {
                return Err("waiting_for_lifecycle_after_saved");
            }
            self.saved = Some(saved.clone());
            self.baseline = Some(runtime.clone());
            self.baseline_journal = Some(journal.clone());
            return Err("f0_captured_waiting_for_real_stale");
        }
        let base = self.baseline.as_ref().unwrap();
        let udp_events = runtime["udp"]["events"]
            .as_array()
            .ok_or("missing_udp_events")?;
        if runtime["udp"]["state"] == "Stale" {
            if let Some(event) = udp_events.iter().rev().find(|e| {
                e["from"] == "Ready"
                    && e["to"] == "Stale"
                    && e["reason"] == "SilenceObserved"
                    && e["source_epoch"] == base["recorder"]["blocked_key"]["source_epoch"]
                    && e["sequence"].as_u64() > base["udp"]["event_count"].as_u64()
                    && e["observed"]["monotonic_us"].as_u64()
                        > base["observed"]["monotonic_us"].as_u64()
            }) {
                self.stale = Some(runtime.clone());
                self.stale_event = Some(event.clone());
                self.ready_event = None;
                return Err("f1_captured_waiting_for_real_ready");
            }
        }
        let stale = self
            .stale_event
            .as_ref()
            .ok_or("waiting_for_observed_stale_after_f0")?;
        Self::fresh(runtime)?;
        let key = &base["recorder"]["blocked_key"];
        let ready = udp_events
            .iter()
            .rev()
            .find(|e| {
                e["from"] == "Stale"
                    && e["to"] == "Ready"
                    && e["reason"] == "AcceptedPacket"
                    && e["gap"]["same_session"] == true
                    && e["sequence"].as_u64() > stale["sequence"].as_u64()
                    && e["gap"]["stale_observed"] == stale["observed"]
                    && packet_key_matches(&e["gap"]["last_accepted_before"], key)
                    && packet_key_matches(&e["gap"]["first_accepted_after"], key)
            })
            .ok_or("missing_matching_stale_ready_gap")?;
        let first = &ready["gap"]["first_accepted_after"];
        let s = &r["current_signal"];
        let l = &r["last_lifecycle_evaluation"];
        if number(s, "/ea_accepted_at_observation")?
            <= number(base, "/recorder/current_signal/ea_accepted_at_observation")?
            || number(s, "/ea_accepted_at_observation")? < number(first, "/parser_accepted")?
            || number(s, "/ea_original_received_monotonic_us")?
                < number(first, "/received/monotonic_us")?
            || number(l, "/sequence")?
                <= number(base, "/recorder/last_lifecycle_evaluation/sequence")?
            || number(l, "/evaluated/monotonic_us")? < number(ready, "/observed/monotonic_us")?
            || number(first, "/received/monotonic_us")? <= number(stale, "/observed/monotonic_us")?
        {
            return Err("waiting_for_new_accepted_ea_and_post_return_lifecycle");
        }
        self.ready_event = Some(ready.clone());
        Ok(())
    }

    fn evidence(&self) -> Value {
        json!({
            "schema_version": 1, "capability": CAPABILITY,
            "origin": "opt_in_recorder_worker_observer_no_command",
            "phase": "F2", "certification_verdict": "not_assigned_requires_audit",
            "conditions_observed": "saved_suspended_same_key_new_accepted_ea_fresh_lifecycle_and_export",
            "max_ea_age_us": FAST_TTL.as_micros() as u64,
            "f0_runtime": self.baseline, "f0_journal": self.baseline_journal,
            "saved_verified_event": self.saved, "f1_runtime": self.stale,
            "stale_event": self.stale_event, "ready_event": self.ready_event,
            "f2_runtime_location": "/runtime_diagnostics",
            "journal_location": "/recorder_commands"
        })
    }
}

pub(super) struct Observer {
    pub(super) gate: Gate,
    log: File,
    last_reason: String,
    entries: u32,
    omitted: u64,
}
impl Observer {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let log = File::options().write(true).create_new(true).open(path)?;
        Ok(Self {
            gate: Gate::default(),
            log,
            last_reason: String::new(),
            entries: 0,
            omitted: 0,
        })
    }
    pub(super) fn note(&mut self, reason: &str, runtime: &Value) -> io::Result<()> {
        if reason == self.last_reason {
            return Ok(());
        }
        self.last_reason = reason.into();
        if self.entries >= MAX_LOG_ENTRIES && !self.gate.terminal {
            self.omitted += 1;
            return Ok(());
        }
        serde_json::to_writer(
            &mut self.log,
            &json!({"schema_version":1,"capability":CAPABILITY,
            "reason":reason,"terminal":self.gate.terminal,"omitted_reason_changes":self.omitted,
            "runtime_diagnostics":runtime}),
        )?;
        self.log.write_all(b"\n")?;
        self.log.flush()?;
        self.entries += 1;
        Ok(())
    }
    pub(super) fn poll(&mut self, runtime: &Value, journal: &Value) -> io::Result<bool> {
        match self.gate.observe(runtime, journal) {
            Ok(()) => Ok(true),
            Err(reason) => {
                self.note(reason, runtime)?;
                Ok(false)
            }
        }
    }
    pub(super) fn prepare(
        &mut self,
        runtime: &Value,
        journal: &Value,
    ) -> io::Result<Option<Value>> {
        Ok(self.poll(runtime, journal)?.then(|| self.gate.evidence()))
    }
    pub(super) fn completed(&mut self, path: &Path, runtime: &Value) -> io::Result<()> {
        self.gate.terminal = true;
        self.note(&format!("export_written:{}", path.display()), runtime)
    }
}

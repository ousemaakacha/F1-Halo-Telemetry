use crate::telemetry::{Snapshot, sources::SourceDiagnostics, state::NetworkCounters};
use serde::Serialize;
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct AcquisitionDiagnostics {
    pub counter_reset: Option<CounterResetObservation>,
    pub scope: &'static str,
    pub source_epoch: u64,
    pub observed_us: u64,
    pub network: NetworkCounters,
    pub sources: SourceDiagnostics,
    pub last_parse_error: Option<String>,
    pub last_error_packet_id: Option<u8>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct CounterResetObservation {
    pub evidence: crate::telemetry::state::CounterResetEvidence,
    pub observed_us: u64,
    pub overall_frame: u32,
}

impl AcquisitionDiagnostics {
    pub fn observe(snapshot: &Snapshot, clock: Instant, now: Instant) -> Self {
        Self {
            counter_reset: snapshot.counter_reset.map(|v| CounterResetObservation {
                evidence: v.value,
                observed_us: micros(clock, v.received),
                overall_frame: v.overall_frame,
            }),
            scope: "application_source_epoch",
            source_epoch: snapshot.source_epoch,
            observed_us: micros(clock, now),
            network: snapshot.counters,
            sources: snapshot.sources,
            last_parse_error: snapshot.last_parse_error.map(|e| e.to_string()),
            last_error_packet_id: snapshot.last_error_packet_id,
        }
    }
}

pub(super) fn micros(clock: Instant, now: Instant) -> u64 {
    now.saturating_duration_since(clock)
        .as_micros()
        .min(u128::from(u64::MAX)) as u64
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceCounterDelta {
    pub official_frames: u64,
    pub live_frames: u64,
    pub rejected: u64,
    pub busy_reads: u64,
    pub switches: u64,
    pub analysis_switches: u64,
    pub fusion_rejected: u64,
    pub fusion_attempts: u64,
    pub fusion_succeeded: u64,
    pub fusion_unique_decisions: u64,
    pub fusion_repeated_decisions: u64,
    pub analysis_state_changes: u64,
    #[serde(serialize_with = "crate::telemetry::sources::serialize_fusion_rejection_counts")]
    pub fusion_rejection_counts: [u64; 16],
}

#[derive(Clone, Debug, Serialize)]
pub struct AcquisitionCounterDelta {
    pub network: NetworkCounters,
    pub sources: SourceCounterDelta,
}

impl AcquisitionCounterDelta {
    fn between(start: &AcquisitionDiagnostics, end: &AcquisitionDiagnostics) -> Option<Self> {
        let a = start.network;
        let b = end.network;
        let mut per_packet = [0; 18];
        for (index, count) in per_packet.iter_mut().enumerate() {
            *count = b.per_packet[index].checked_sub(a.per_packet[index])?;
        }
        let network = NetworkCounters {
            received: b.received.checked_sub(a.received)?,
            accepted: b.accepted.checked_sub(a.accepted)?,
            malformed: b.malformed.checked_sub(a.malformed)?,
            unsupported: b.unsupported.checked_sub(a.unsupported)?,
            reordered: b.reordered.checked_sub(a.reordered)?,
            duplicates: b.duplicates.checked_sub(a.duplicates)?,
            sessions: b.sessions.checked_sub(a.sessions)?,
            flashbacks: b.flashbacks.checked_sub(a.flashbacks)?,
            restarts: b.restarts.checked_sub(a.restarts)?,
            flashback_counter_resets: b
                .flashback_counter_resets
                .checked_sub(a.flashback_counter_resets)?,
            unclassified_counter_resets: b
                .unclassified_counter_resets
                .checked_sub(a.unclassified_counter_resets)?,
            per_packet,
        };
        let a = start.sources;
        let b = end.sources;
        let mut reasons = [0; 16];
        for (index, count) in reasons.iter_mut().enumerate() {
            *count =
                b.fusion_rejection_counts[index].checked_sub(a.fusion_rejection_counts[index])?;
        }
        Some(Self {
            network,
            sources: SourceCounterDelta {
                official_frames: b.official_frames.checked_sub(a.official_frames)?,
                live_frames: b.live_frames.checked_sub(a.live_frames)?,
                rejected: b.rejected.checked_sub(a.rejected)?,
                busy_reads: b.busy_reads.checked_sub(a.busy_reads)?,
                switches: b.switches.checked_sub(a.switches)?,
                analysis_switches: b.analysis_switches.checked_sub(a.analysis_switches)?,
                fusion_rejected: b.fusion_rejected.checked_sub(a.fusion_rejected)?,
                fusion_attempts: b.fusion_attempts.checked_sub(a.fusion_attempts)?,
                fusion_succeeded: b.fusion_succeeded.checked_sub(a.fusion_succeeded)?,
                fusion_unique_decisions: b
                    .fusion_unique_decisions
                    .checked_sub(a.fusion_unique_decisions)?,
                fusion_repeated_decisions: b
                    .fusion_repeated_decisions
                    .checked_sub(a.fusion_repeated_decisions)?,
                analysis_state_changes: b
                    .analysis_state_changes
                    .checked_sub(a.analysis_state_changes)?,
                fusion_rejection_counts: reasons,
            },
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AcquisitionWindow {
    pub scope: &'static str,
    pub capture_start_us: u64,
    pub capture_end_us: u64,
    pub baseline: Option<AcquisitionDiagnostics>,
    pub end: Option<AcquisitionDiagnostics>,
    pub delta: Option<AcquisitionCounterDelta>,
    pub unavailable_reason: Option<&'static str>,
    pub note: &'static str,
}

impl AcquisitionWindow {
    pub fn between(
        baseline: Option<AcquisitionDiagnostics>,
        end: Option<AcquisitionDiagnostics>,
        capture_start_us: u64,
        capture_end_us: u64,
    ) -> Self {
        let (delta, unavailable_reason) = match (&baseline, &end) {
            (None, _) => (None, Some("baseline_not_observed")),
            (_, None) => (None, Some("final_counters_not_observed")),
            (Some(a), Some(b)) if a.source_epoch != b.source_epoch => {
                (None, Some("source_epoch_changed"))
            }
            (Some(a), Some(b)) if b.observed_us < a.observed_us => {
                (None, Some("observation_clock_reversed"))
            }
            (Some(a), Some(b)) => match AcquisitionCounterDelta::between(a, b) {
                Some(delta) => (Some(delta), None),
                None => (None, Some("counter_reset_or_wrap")),
            },
        };
        Self {
            scope: "capture_boundary_observations",
            capture_start_us,
            capture_end_us,
            baseline,
            end,
            delta,
            unavailable_reason,
            note: "Deltas span the observed counter snapshots, not exact raw admission boundaries. capture.frames/datagrams/dropped_inputs are the per-file recorder counts; network and source counters have different scopes and update points.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_keep_lifetime_totals_and_do_not_invent_deltas_after_resets() {
        let clock = Instant::now();
        let mut snapshot = Snapshot::default();
        snapshot.counters.received = 1000;
        snapshot.sources.switches = 23;
        let first = AcquisitionDiagnostics::observe(&snapshot, clock, clock);
        snapshot.counters.received = 1050;
        snapshot.sources.switches = 25;
        let last = AcquisitionDiagnostics::observe(
            &snapshot,
            clock,
            clock + std::time::Duration::from_secs(1),
        );
        let window =
            AcquisitionWindow::between(Some(first.clone()), Some(last.clone()), 1, 1_000_001);
        assert_eq!(window.end.as_ref().unwrap().network.received, 1050);
        assert_eq!(window.delta.as_ref().unwrap().network.received, 50);
        assert_eq!(window.delta.as_ref().unwrap().sources.switches, 2);
        assert!(window.note.contains("not exact raw admission"));
        let missing = AcquisitionWindow::between(None, Some(last.clone()), 0, 1);
        assert!(missing.delta.is_none());
        assert_eq!(missing.unavailable_reason, Some("baseline_not_observed"));
        let mut reset = last.clone();
        reset.source_epoch += 1;
        let changed = AcquisitionWindow::between(Some(first.clone()), Some(reset), 0, 1);
        assert!(changed.delta.is_none());
        assert_eq!(changed.unavailable_reason, Some("source_epoch_changed"));
        let mut reset = last;
        reset.network.received = 3;
        let changed = AcquisitionWindow::between(Some(first), Some(reset), 0, 1);
        assert!(changed.delta.is_none());
        assert_eq!(changed.unavailable_reason, Some("counter_reset_or_wrap"));
    }
}

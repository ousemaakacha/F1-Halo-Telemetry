use super::{Engine, Lap, LapProgress};
use crate::intelligence::model::{Channel, Frame, Source};
use serde::Serialize;

const MAX_BOUNDARY_EVENTS: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum LapStartState {
    #[default]
    AwaitingTimedLapStart,
    ObservingLap,
    LapBoundaryPending,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LapBoundaryEvent {
    pub detected_us: u64,
    pub resolved_us: Option<u64>,
    pub before: LapProgress,
    pub before_received_us: u64,
    pub candidate: Channel<LapProgress>,
    pub resolved_observation: Option<Channel<LapProgress>>,
    pub result: &'static str,
    pub wait_limit_us: u64,
}

pub(super) struct PendingBoundary {
    started_us: u64,
    source: Source,
    old: LapProgress,
    old_received_us: u64,
    event: Option<usize>,
}

fn retain_boundary_evidence(lap: Option<&mut Lap>, frame: &Frame, progress: LapProgress) {
    let Some(lap) = lap else { return };
    lap.observation_us = frame.captured_us;
    lap.observation_distance_m = Some(progress.distance_m);
    if progress.invalid {
        lap.reject("invalid_lap");
    }
    if progress.pit {
        lap.reject("pit_lap");
    }
    if lap.started {
        lap.observe_comparison(frame);
    }
}

impl Engine {
    pub(super) fn end_pending_boundary(&mut self, now: u64, result: &'static str) {
        let Some(pending) = self.pending_boundary.take() else {
            return;
        };
        if let Some(event) = pending
            .event
            .and_then(|index| self.sessions.last_mut()?.boundaries.get_mut(index))
        {
            event.resolved_us = Some(now);
            event.result = result;
        }
        if let Some(session) = self.sessions.last_mut() {
            session.lap_start_state = LapStartState::ObservingLap;
        }
    }

    /// Keep the observed end-of-lap prefix while independent Live groups catch up.
    /// The wait uses the existing gap budget, never an interpolation or a wider driving gap.
    pub(super) fn wait_for_boundary(
        &mut self,
        frame: &Frame,
        channel: Channel<LapProgress>,
        length: f64,
    ) -> bool {
        let progress = channel.value;
        if self.pending_boundary.is_some() {
            retain_boundary_evidence(self.current.as_mut(), frame, progress);
        }
        if let Some(pending) = &self.pending_boundary {
            let old = pending.old;
            let compatible_number =
                progress.number == old.number || progress.number == old.number.saturating_add(1);
            let near_start = (0.0..=self.config.boundary_m).contains(&progress.distance_m);
            let near_end = progress.distance_m >= length - self.config.boundary_m;
            let within = channel.source == pending.source
                && compatible_number
                && frame.captured_us.saturating_sub(pending.old_received_us)
                    <= self.config.max_gap_us
                && frame.captured_us.saturating_sub(pending.started_us) <= self.config.max_gap_us;
            let clock_reset = progress.elapsed_ms < old.elapsed_ms;
            let finish_time = progress.previous_ms > 0
                && u64::from(progress.previous_ms.abs_diff(old.elapsed_ms)) * 1000
                    <= self.config.max_gap_us;
            let partial_prefix = self.current.as_ref().is_none_or(|lap| !lap.started);
            if within && near_start && clock_reset && (finish_time || partial_prefix) {
                let event_index = pending.event;
                self.diagnostics.boundaries_reconciled += 1;
                self.diagnostics.boundary_wait_max_us = self
                    .diagnostics
                    .boundary_wait_max_us
                    .max(frame.captured_us.saturating_sub(pending.started_us));
                self.end_pending_boundary(frame.captured_us, "reconciled_from_observed_groups");
                if let Some(event) =
                    event_index.and_then(|i| self.sessions.last_mut()?.boundaries.get_mut(i))
                {
                    event.resolved_observation = Some(channel);
                }
                return false;
            }
            if within && (near_start || near_end) {
                return true;
            }
            self.diagnostics.boundaries_unresolved += 1;
            self.end_pending_boundary(frame.captured_us, "expired_or_incompatible_boundary");
            self.interrupt("lap_boundary_unresolved");
            return false;
        }
        if channel.source != Source::Swofty {
            return false;
        }
        let Some((old, received)) = self.previous else {
            return false;
        };
        let near_old_end = old.distance_m >= length - self.config.boundary_m;
        let near_start = (0.0..=self.config.boundary_m).contains(&progress.distance_m);
        let near_end = progress.distance_m >= length - self.config.boundary_m;
        let number_ok =
            progress.number == old.number || progress.number == old.number.saturating_add(1);
        let clock_reset = progress.elapsed_ms < old.elapsed_ms;
        let finish_time = progress.previous_ms > 0
            && u64::from(progress.previous_ms.abs_diff(old.elapsed_ms)) * 1000
                <= self.config.max_gap_us;
        let partial_prefix = self.current.as_ref().is_none_or(|lap| !lap.started);
        let asynchronous = (near_start && (!clock_reset || (!finish_time && !partial_prefix)))
            || (near_end && clock_reset);
        if near_old_end
            && number_ok
            && asynchronous
            && frame.captured_us.saturating_sub(received) <= self.config.max_gap_us
        {
            retain_boundary_evidence(self.current.as_mut(), frame, progress);
            let session = self.sessions.last_mut().unwrap();
            let event = (session.boundaries.len() < MAX_BOUNDARY_EVENTS).then(|| {
                let index = session.boundaries.len();
                session.boundaries.push(LapBoundaryEvent {
                    detected_us: frame.captured_us,
                    resolved_us: None,
                    before: old,
                    before_received_us: received,
                    candidate: channel,
                    resolved_observation: None,
                    result: "awaiting_observed_clock_progress_and_previous_time",
                    wait_limit_us: self.config.max_gap_us,
                });
                index
            });
            self.diagnostics.boundaries_pending += 1;
            session.lap_start_state = LapStartState::LapBoundaryPending;
            self.pending_boundary = Some(PendingBoundary {
                started_us: frame.captured_us,
                source: channel.source,
                old,
                old_received_us: received,
                event,
            });
            return true;
        }
        false
    }
}

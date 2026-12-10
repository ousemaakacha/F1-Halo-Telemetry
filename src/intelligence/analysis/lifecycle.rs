use super::{ComparisonConditions, Engine, Lap, LapConfirmation, LapProgress};
use crate::intelligence::{
    model::{Channel, Flashback, Frame},
    quality::Stamp,
};
use serde::Serialize;

const MAX_EVENTS: usize = 256;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum PauseEvidence {
    GameSignal,
    FrozenGameClock,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PauseEvent {
    pub start_us: u64,
    pub end_us: Option<u64>,
    pub evidence: PauseEvidence,
    pub continuity_verified: bool,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum TelemetryIntegrity {
    Coherent,
    Partial,
    Discontinuous,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DescriptiveSegment {
    pub start_m: f64,
    pub end_m: f64,
    pub start_elapsed_ms: f64,
    pub end_elapsed_ms: f64,
    pub samples: usize,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FlashbackEvent {
    pub detected_us: u64,
    pub resumed_us: Option<u64>,
    pub timeline: u64,
    pub first_overall_frame: Option<u32>,
    pub target: Option<Flashback>,
    pub restored_lap: Option<u8>,
    pub rollback_supported: bool,
    pub discarded_samples: usize,
    pub discarded_completed_laps: usize,
    pub limitation: Option<&'static str>,
}

pub(super) struct Suspension {
    start_us: u64,
    evidence: PauseEvidence,
}

pub(super) struct PendingRewind {
    target: Option<Channel<Flashback>>,
    target_received_us: u64,
    marked_sequence: Option<u32>,
    arrived_us: Option<u64>,
    fallback: bool,
    queue_loss: bool,
    missing_context: bool,
}

#[derive(Default)]
pub(super) struct Decision {
    pub suspend: bool,
    pub resumed: bool,
}

pub(super) fn lap_game_time(frame: &Frame) -> Option<f64> {
    frame
        .lap
        .filter(|v| v.source != crate::intelligence::model::Source::Swofty)
        .and(frame.extra.udp_packet_game_time_s[2])
        .or(frame.game_time_s)
}

impl Lap {
    pub(super) fn telemetry_integrity(&self) -> TelemetryIntegrity {
        if self.reasons.iter().any(|r| {
            matches!(
                *r,
                "sample_gap"
                    | "progress_reversed"
                    | "game_clock_reversed"
                    | "capture_clock_reversed"
                    | "invalid_frame"
                    | "queue_loss"
                    | "missing_source_context"
                    | "missing_lap_clock"
                    | "missing_track_length"
                    | "not_driving"
                    | "lap_counter_jump"
                    | "lap_boundary_unresolved"
                    | "sample_limit"
                    | "pause_resume_unverified"
                    | "flashback_unresolved"
                    | "history_time_conflict"
            )
        }) {
            TelemetryIntegrity::Discontinuous
        } else if self.total_ms.is_none()
            || self.reasons.iter().any(|r| {
                matches!(
                    *r,
                    "partial_start"
                        | "insufficient_samples"
                        | "missing_start_coverage"
                        | "missing_end_coverage"
                        | "unconfirmed_finish"
                )
            })
        {
            TelemetryIntegrity::Partial
        } else {
            TelemetryIntegrity::Coherent
        }
    }

    pub(super) fn descriptive_segments(&self) -> Vec<DescriptiveSegment> {
        let mut segments = Vec::new();
        let mut start = 0;
        for end in 1..=self.samples.len() {
            if end < self.samples.len()
                && self.samples[end].span == self.samples[end - 1].span
                && self.samples[end].distance_m >= self.samples[end - 1].distance_m
                && self.samples[end].elapsed_ms >= self.samples[end - 1].elapsed_ms
            {
                continue;
            }
            if end - start >= 3 {
                let first = &self.samples[start];
                let last = &self.samples[end - 1];
                segments.push(DescriptiveSegment {
                    start_m: first.distance_m,
                    end_m: last.distance_m,
                    start_elapsed_ms: first.elapsed_ms,
                    end_elapsed_ms: last.elapsed_ms,
                    samples: end - start,
                });
            }
            start = end;
        }
        segments
    }
}

impl Engine {
    pub(super) fn has_pending_rewind(&self) -> bool {
        self.pending_rewind
            .as_ref()
            .is_some_and(|p| p.arrived_us.is_some() && !p.fallback)
    }

    pub(super) fn discard_other_context_branches(&mut self, frame: &Frame) {
        let expected = frame.lap.map(|v| v.source).unwrap_or_else(|| {
            if frame.context.identity.source == crate::intelligence::model::Source::Mixed {
                crate::intelligence::model::Source::Udp
            } else {
                frame.context.identity.source
            }
        });
        let target = frame
            .extra
            .flashback
            .filter(|v| v.age_us <= 5_000_000 && v.source == expected)
            .map(|v| v.value.game_time_s)
            .filter(|target| {
                lap_game_time(frame)
                    .is_some_and(|now| now >= *target - 0.001 && now - *target <= 5.0)
            });
        for index in 0..self.sessions.len().saturating_sub(1) {
            if !self.sessions[index]
                .context
                .same_game_session(&frame.context)
            {
                continue;
            }
            let laps = std::mem::take(&mut self.sessions[index].laps);
            for lap in laps {
                // A context boundary prevents a trustworthy cross-context reconstruction.
                // Retain only completions demonstrably before the restore; raw history is untouched.
                let before_restore = target
                    .zip(lap.total_ms)
                    .zip(lap.samples.last())
                    .is_some_and(|((target, total), last)| {
                        last.game_time_s.is_some_and(|time| {
                            time + (f64::from(total) - last.elapsed_ms).max(0.0) / 1000.0
                                < target - 0.001
                        })
                    });
                if before_restore {
                    self.sessions[index].laps.push(lap);
                } else {
                    self.subtract_lap(&lap);
                    self.sessions[index].omitted += 1;
                }
            }
        }
    }

    fn fresh_driving_activity(&self, frame: &Frame) -> bool {
        frame
            .lap
            .zip(frame.extra.lap_activity)
            .is_some_and(|(lap, activity)| {
                lap.source == activity.source
                    && lap.frame == activity.frame
                    && lap.age_us <= self.config.max_gap_us
                    && activity.age_us <= self.config.max_gap_us
                    && activity.value.result_status == 2
                    && (1..=4).contains(&activity.value.driver_status)
            })
            && !frame.extra.conditions.is_some_and(|v| v.value.spectating)
    }

    pub(super) fn reacquiring_driving(&self, frame: &Frame) -> bool {
        !frame.driving
            && !self.pause_signal(frame)
            && [self.rewind_started_us, self.resume_context_pending_since_us]
                .into_iter()
                .flatten()
                .any(|us| frame.captured_us.saturating_sub(us) <= 5_000_000)
            && self.fresh_driving_activity(frame)
    }

    fn pause_signal(&self, frame: &Frame) -> bool {
        let authoritative = |source| {
            if frame.context.identity.source == crate::intelligence::model::Source::Mixed
                && source == crate::intelligence::model::Source::Swofty
            {
                return true;
            }
            frame.lap.map_or_else(
                || {
                    let s = frame.context.identity.source;
                    source == s
                        || (s == crate::intelligence::model::Source::Mixed
                            && source == crate::intelligence::model::Source::Udp)
                },
                |lap| source == lap.source,
            )
        };
        frame
            .extra
            .pause
            .is_some_and(|v| v.age_us <= 5_000_000 && v.value && authoritative(v.source))
            || frame
                .extra
                .conditions
                .is_some_and(|v| v.age_us <= 5_000_000 && v.value.paused && authoritative(v.source))
    }

    fn resume_continuity(&self, frame: &Frame) -> bool {
        let Some((old, _)) = self.previous else {
            return false;
        };
        let Some(new) = frame.lap.filter(|v| v.age_us <= self.config.max_gap_us) else {
            return false;
        };
        let Some(dt) = self
            .previous_game_time_s
            .zip(lap_game_time(frame))
            .map(|(a, b)| b - a)
        else {
            return false;
        };
        if dt < -0.001 || dt * 1e6 > self.config.max_gap_us as f64 {
            return false;
        }
        let length = self
            .sessions
            .last()
            .and_then(|s| s.context.track_length_m)
            .unwrap_or(0.0);
        let crossed = old.distance_m >= length - self.config.boundary_m
            && (0.0..=self.config.boundary_m).contains(&new.value.distance_m)
            && new.value.elapsed_ms < old.elapsed_ms
            && (new.value.number == old.number || new.value.number == old.number.saturating_add(1));
        let distance = if crossed {
            length - old.distance_m + new.value.distance_m
        } else {
            new.value.distance_m - old.distance_m
        };
        if distance < 0.0 || distance > self.config.max_gap_m {
            return false;
        }
        if !crossed
            && (new.value.number != old.number
                || new.value.elapsed_ms < old.elapsed_ms
                || u64::from(new.value.elapsed_ms - old.elapsed_ms) * 1000 > self.config.max_gap_us)
        {
            return false;
        }
        if let Some((a, b)) = self
            .current
            .as_ref()
            .and_then(|l| l.samples.last())
            .and_then(|s| s.position_m)
            .zip(
                frame
                    .position_m
                    .filter(|v| {
                        v.frame == new.frame
                            && v.source == new.source
                            && v.age_us <= self.config.max_gap_us
                    })
                    .map(|v| v.value),
            )
        {
            if (a[0] - b[0]).hypot(a[2] - b[2]) > self.config.max_gap_m {
                return false;
            }
        }
        self.current
            .as_ref()
            .and_then(|l| l.samples.last())
            .and_then(|s| s.stamp)
            .is_none_or(|old| {
                old.source == new.source
                    && (new.frame == old.frame || new.frame.wrapping_sub(old.frame) < 0x8000_0000)
            })
    }

    fn end_suspension(&mut self, now: u64, verified: bool) {
        let Some(pause) = self.suspension.take() else {
            return;
        };
        if let Some(lap) = &mut self.current {
            if lap.pauses.len() < MAX_EVENTS {
                lap.pauses.push(PauseEvent {
                    start_us: pause.start_us,
                    end_us: Some(now),
                    evidence: pause.evidence,
                    continuity_verified: verified,
                });
            } else {
                lap.reject("lifecycle_event_limit");
            }
        }
        self.diagnostics.pauses += 1;
        self.diagnostics.verified_pause_resumes += u64::from(verified);
        if !verified {
            self.interrupt("pause_resume_unverified");
        }
    }

    pub(super) fn end_pending_lifecycle(&mut self, now: u64) {
        self.close_resume_context(now, None);
        self.end_suspension(now, false);
        if self
            .pending_rewind
            .as_ref()
            .is_some_and(|p| p.arrived_us.is_some())
        {
            self.interrupt("flashback_unresolved");
            if let Some(event) = self
                .sessions
                .last_mut()
                .and_then(|s| s.flashbacks.last_mut())
                .filter(|e| e.resumed_us.is_none())
            {
                event.limitation =
                    Some("Session/context ended before a fresh restored lap was observed");
            }
        }
    }

    pub(super) fn observe_lifecycle(&mut self, frame: &Frame) -> Decision {
        if self.resume_context_pending_since_us.is_some()
            && self.suspension.is_none()
            && !self.pause_signal(frame)
        {
            if self.resume_context_observed(frame) {
                self.close_resume_context(frame.captured_us, Some(frame));
            } else if self
                .resume_context_pending_since_us
                .is_some_and(|us| frame.captured_us.saturating_sub(us) > 5_000_000)
            {
                self.close_resume_context(frame.captured_us, None);
            }
        }
        if let Some(target) = frame.extra.flashback.filter(|v| {
            v.age_us <= 5_000_000
                && frame.lap.map_or_else(
                    || {
                        let source = frame.context.identity.source;
                        v.source == source
                            || (source == crate::intelligence::model::Source::Mixed
                                && v.source == crate::intelligence::model::Source::Udp)
                    },
                    |lap| v.source == lap.source,
                )
        }) {
            let stamp = Stamp::from(&target, frame.captured_us);
            if self.last_flashback_stamp != Some(stamp) {
                self.last_flashback_stamp = Some(stamp);
                self.diagnostics.flashback_events += 1;
                let late = self
                    .sessions
                    .last()
                    .and_then(|s| s.flashbacks.last())
                    .is_some_and(|e| {
                        e.target.is_none()
                            && e.first_overall_frame.is_some_and(|overall| {
                                overall == stamp.frame
                                    || overall.wrapping_sub(stamp.frame) < 0x8000_0000
                            })
                    });
                if late {
                    self.sessions
                        .last_mut()
                        .unwrap()
                        .flashbacks
                        .last_mut()
                        .unwrap()
                        .target = Some(target.value);
                    if let Some(pending) = &mut self.pending_rewind {
                        if pending.arrived_us.is_some() && !pending.fallback {
                            pending.target = Some(target);
                            pending.target_received_us = stamp.received_us;
                        }
                    }
                }
                if self
                    .pending_rewind
                    .as_ref()
                    .is_none_or(|p| p.arrived_us.is_none())
                    && !late
                {
                    self.pending_rewind = Some(PendingRewind {
                        target: Some(target),
                        target_received_us: stamp.received_us,
                        marked_sequence: self.current.as_mut().map(|lap| {
                            lap.flashbacks = lap.flashbacks.saturating_add(1);
                            lap.reject("flashback");
                            lap.sequence
                        }),
                        arrived_us: None,
                        fallback: false,
                        queue_loss: false,
                        missing_context: false,
                    });
                }
            }
        }
        if frame.context.identity.timeline != self.timeline {
            self.close_resume_context(frame.captured_us, None);
            self.discard_other_context_branches(frame);
            self.timeline = frame.context.identity.timeline;
            self.rewind_started_us = Some(frame.captured_us);
            let mut pending = self.pending_rewind.take().unwrap_or(PendingRewind {
                target: None,
                target_received_us: 0,
                marked_sequence: None,
                arrived_us: None,
                fallback: false,
                queue_loss: false,
                missing_context: false,
            });
            // An event from an earlier rewind must not be used for a later missing FLBK.
            if self
                .previous
                .is_some_and(|(_, us)| pending.target_received_us < us)
            {
                pending.target = None;
            }
            pending.arrived_us = Some(frame.captured_us);
            pending.fallback = false;
            pending.queue_loss |= frame.discontinuity;
            pending.missing_context |= frame.missing_source_context;
            let event = FlashbackEvent {
                detected_us: frame.captured_us,
                resumed_us: None,
                timeline: self.timeline,
                first_overall_frame: frame
                    .lap
                    .map(|v| v.frame)
                    .or(frame.inputs.map(|v| v.frame))
                    .or(frame.position_m.map(|v| v.frame))
                    .or(frame.extra.pause.map(|v| v.frame))
                    .or(frame.extra.flashback.map(|v| v.frame)),
                target: pending.target.map(|v| v.value),
                restored_lap: None,
                rollback_supported: false,
                discarded_samples: 0,
                discarded_completed_laps: 0,
                limitation: Some("Awaiting fresh driving and lap observations after rewind"),
            };
            let session = self.sessions.last_mut().unwrap();
            session.history_after_us = frame.captured_us;
            if session.flashbacks.len() < MAX_EVENTS {
                session.flashbacks.push(event);
            }
            self.pending_rewind = Some(pending);
            self.suspension = None; // A rewind menu is not a verified pause/resume.
            self.diagnostics.flashbacks += 1;
        }
        let reacquiring = self.reacquiring_driving(frame);
        if frame.driving {
            self.rewind_started_us = None;
        }
        if let Some(pending) = &mut self.pending_rewind {
            pending.queue_loss |= frame.discontinuity;
            pending.missing_context |= frame.missing_source_context;
            if pending.arrived_us.is_some() && !pending.fallback {
                if (!frame.driving && !reacquiring)
                    || frame.lap.is_none_or(|v| v.age_us > self.config.max_gap_us)
                {
                    return Decision {
                        suspend: true,
                        resumed: false,
                    };
                }
                return self.restore_branch(frame);
            }
            if pending.arrived_us.is_none()
                && pending.target.is_some()
                && self
                    .previous
                    .is_some_and(|(_, us)| us <= pending.target_received_us)
                && (!frame.driving
                    || frame.lap.is_none_or(|v| v.age_us > self.config.max_gap_us)
                    || self
                        .previous_game_time_s
                        .zip(lap_game_time(frame))
                        .is_some_and(|(old, new)| new + 0.001 < old))
            {
                // EA can emit the first restored packet at the FLBK event's overall frame,
                // before the header-based timeline counter advances. Do not analyze that branch yet.
                return Decision {
                    suspend: true,
                    resumed: false,
                };
            }
        }
        let explicit = self.pause_signal(frame);
        if explicit {
            if self.suspension.is_none() {
                self.suspension = Some(Suspension {
                    start_us: frame.captured_us,
                    evidence: PauseEvidence::GameSignal,
                });
            }
            return Decision {
                suspend: true,
                resumed: false,
            };
        }
        // Offline pauses can stop UDP without gamePaused. Require two independently observed
        // clocks and physical continuity on resume; a growing game-clock gap stays a loss.
        let wall_gap = self
            .previous
            .is_some_and(|(_, us)| frame.captured_us.saturating_sub(us) > self.config.max_gap_us);
        let frozen = self
            .previous_game_time_s
            .zip(frame.game_time_s)
            .is_some_and(|(a, b)| b >= a - 0.001 && (b - a) * 1e6 <= self.config.max_gap_us as f64);
        if self.suspension.is_none()
            && wall_gap
            && frozen
            && !frame.discontinuity
            && !frame.missing_source_context
            && !frame.extra.conditions.is_some_and(|v| v.value.spectating)
        {
            self.suspension = Some(Suspension {
                start_us: self.previous.unwrap().1,
                evidence: PauseEvidence::FrozenGameClock,
            });
        }
        if self.suspension.is_some() {
            if (!frame.driving && !self.fresh_driving_activity(frame))
                || frame.lap.is_none_or(|v| v.age_us > self.config.max_gap_us)
            {
                return Decision {
                    suspend: true,
                    resumed: false,
                };
            }
            let verified = self.resume_continuity(frame);
            self.end_suspension(frame.captured_us, verified);
            if verified {
                if self.resume_context_observed(frame) {
                    self.close_resume_context(frame.captured_us, Some(frame));
                } else {
                    self.resume_context_pending_since_us = Some(frame.captured_us);
                    self.recovery_after_flashback = false;
                    if let Some(lap) = &mut self.current {
                        lap.reject("resume_context_pending");
                    }
                }
            }
            return Decision {
                suspend: false,
                resumed: verified,
            };
        }
        Decision::default()
    }

    fn resume_context_observed(&self, frame: &Frame) -> bool {
        let Some(session) = self.sessions.last() else {
            return false;
        };
        let context = &frame.context;
        let observed = ComparisonConditions::observed(frame);
        let covered = |old: ComparisonConditions| {
            (old.setup.is_none() || observed.setup.is_some())
                && (old.weather.is_none() || observed.weather.is_some())
                && (old.traction_control.is_none() || observed.traction_control.is_some())
                && (old.abs.is_none() || observed.abs.is_some())
                && (old.actual_compound.is_none() || observed.actual_compound.is_some())
        };
        frame.driving
            && context.track_length_m.is_some()
            && context.session_type.is_some()
            && (context.track_id.is_some() || context.mod_track.is_some())
            && (session.context.team_id.is_none() || context.team_id.is_some())
            && (session.context.compound.is_none() || context.compound.is_some())
            && (context.session_type == Some(18) || frame.caution.is_some())
            && self
                .current
                .as_ref()
                .is_none_or(|lap| covered(lap.conditions))
            && session
                .laps
                .iter()
                .filter(|l| l.reasons.contains(&"resume_context_pending"))
                .all(|lap| covered(lap.conditions))
    }

    fn close_resume_context(&mut self, now: u64, observed: Option<&Frame>) {
        if self.resume_context_pending_since_us.take().is_none() {
            return;
        }
        let Some(session) = self.sessions.last_mut() else {
            return;
        };
        for lap in self.current.iter_mut().chain(session.laps.iter_mut()) {
            if !lap.reasons.contains(&"resume_context_pending") {
                continue;
            }
            let was_eligible = lap.eligible();
            lap.reasons.retain(|r| *r != "resume_context_pending");
            lap.events.retain(|e| e.reason != "resume_context_pending");
            if let Some(frame) = observed {
                let old = lap.conditions;
                lap.observe_comparison(frame);
                if lap.conditions != old {
                    if lap.condition_history.len() == self.config.max_samples {
                        lap.reject_at("sample_limit", now, None);
                    } else {
                        lap.condition_history
                            .push((now, lap.conditions, lap.condition_stamps));
                    }
                }
                if frame.caution == Some(true) {
                    lap.reject_at("caution", now, None);
                }
            } else {
                lap.reject_at(
                    if self.recovery_after_flashback {
                        "flashback_context_unverified"
                    } else {
                        "pause_resume_context_unverified"
                    },
                    now,
                    None,
                );
            }
            if !was_eligible && lap.eligible() {
                self.diagnostics.eligible_laps += 1;
                self.diagnostics.rejected_laps = self.diagnostics.rejected_laps.saturating_sub(1);
            }
        }
        if self.diagnostics.last_rejection == Some("resume_context_pending") {
            self.diagnostics.last_rejection = self
                .sessions
                .iter()
                .rev()
                .flat_map(|s| s.laps.iter().rev())
                .find(|l| !l.eligible())
                .and_then(|l| l.reasons.first().copied());
        }
        self.recovery_after_flashback = false;
    }

    fn subtract_lap(&mut self, lap: &Lap) {
        if lap.eligible() {
            self.diagnostics.eligible_laps = self.diagnostics.eligible_laps.saturating_sub(1);
        } else {
            self.diagnostics.rejected_laps = self.diagnostics.rejected_laps.saturating_sub(1);
        }
    }

    fn restore_branch(&mut self, frame: &Frame) -> Decision {
        let mut pending = self.pending_rewind.take().unwrap();
        let progress = frame.lap.unwrap().value;
        let target = pending.target.map(|v| v.value);
        let valid_target = target.filter(|t| {
            lap_game_time(frame)
                .is_some_and(|now| now >= t.game_time_s - 0.001 && now - t.game_time_s <= 5.0)
        });
        let current = self.current.take();
        let mut branch = std::mem::take(&mut self.sessions.last_mut().unwrap().laps);
        let completed = branch.len();
        if let Some(lap) = current {
            branch.push(lap);
        }
        let before_samples: usize = branch.iter().map(|l| l.samples.len()).sum();
        let restore = valid_target.and_then(|t| {
            branch.iter().enumerate().rev().find_map(|(index, lap)| {
                lap.samples
                    .iter()
                    .rposition(|s| {
                        s.game_time_s
                            .is_some_and(|time| time <= t.game_time_s + 0.001)
                            && s.game_frame.is_none_or(|f| f <= t.frame)
                    })
                    .and_then(|sample| {
                        let anchor = &lap.samples[sample];
                        (t.game_time_s - anchor.game_time_s.unwrap()
                            <= self.config.max_gap_us as f64 / 1e6
                            && (lap.number == progress.number
                                || (anchor.distance_m
                                    >= self
                                        .sessions
                                        .last()
                                        .unwrap()
                                        .context
                                        .track_length_m
                                        .unwrap_or(0.0)
                                        - self.config.boundary_m
                                    && progress.number == lap.number.saturating_add(1))))
                        .then_some((index, sample))
                    })
            })
        });
        let mut discarded_completed = 0;
        let supported = restore.is_some();
        if let Some((index, sample)) = restore {
            for (i, lap) in branch.iter().enumerate().skip(index) {
                if i < completed {
                    self.subtract_lap(lap);
                    discarded_completed += 1;
                }
            }
            branch.truncate(index + 1);
            let mut lap = branch.pop().unwrap();
            lap.samples.truncate(sample + 1);
            let anchor = *lap.samples.last().unwrap();
            let cutoff = anchor.stamp.map_or(lap.start_us, |s| s.received_us);
            lap.events.retain(|e| e.detected_us <= cutoff);
            lap.reasons
                .retain(|r| lap.events.iter().any(|e| e.reason == *r));
            lap.condition_history.retain(|(us, _, _)| *us <= cutoff);
            lap.conditions = lap
                .condition_history
                .last()
                .map_or_else(|| ComparisonConditions::observed(frame), |(_, c, _)| *c);
            lap.condition_stamps = lap
                .condition_history
                .last()
                .map_or_else(|| super::metadata::stamps(frame), |(_, _, stamps)| *stamps);
            if lap.history_first_match_us.is_some_and(|us| us > cutoff) {
                lap.history_first_match_us = None;
            }
            lap.pauses
                .retain(|p| p.end_us.is_some_and(|us| us <= cutoff));
            lap.total_ms = None;
            lap.confirmation = LapConfirmation::Provisional;
            lap.observation_us = frame.captured_us;
            lap.observation_distance_m = Some(progress.distance_m);
            lap.observation = Some(super::RejectionEvidence::observe(frame));
            lap.flashbacks = lap
                .flashbacks
                .saturating_add(u32::from(pending.marked_sequence != Some(lap.sequence)));
            lap.reject("flashback");
            lap.span = anchor.span;
            self.next_sequence = lap.sequence.saturating_add(1);
            self.previous = Some((
                LapProgress {
                    number: lap.number,
                    distance_m: anchor.distance_m,
                    elapsed_ms: anchor.elapsed_ms as u32,
                    previous_ms: 0,
                    invalid: false,
                    pit: false,
                },
                frame.captured_us - frame.lap.unwrap().age_us,
            ));
            self.previous_game_time_s = anchor.game_time_s;
            self.last_game_time_s = valid_target.map(|v| v.game_time_s);
            self.current = Some(lap);
        } else {
            let keep = branch
                .iter()
                .position(|l| l.number >= progress.number)
                .unwrap_or(branch.len());
            for (i, lap) in branch.iter().enumerate().skip(keep) {
                if i < completed {
                    self.subtract_lap(lap);
                    discarded_completed += 1;
                }
            }
            branch.truncate(keep.min(completed));
            self.previous = None;
            self.previous_game_time_s = None;
            self.last_game_time_s = frame.game_time_s;
            self.next_sequence = branch.last().map_or(1, |l| l.sequence.saturating_add(1));
            pending.fallback = true;
        }
        self.sessions.last_mut().unwrap().laps = branch;
        self.sessions.last_mut().unwrap().history_stamp = None;
        self.sessions.last_mut().unwrap().history_latest.clear();
        self.sessions.last_mut().unwrap().history_after_us = pending.arrived_us.unwrap();
        let after_samples: usize = self
            .sessions
            .last()
            .unwrap()
            .laps
            .iter()
            .map(|l| l.samples.len())
            .sum::<usize>()
            + self.current.as_ref().map_or(0, |l| l.samples.len());
        let event = FlashbackEvent { detected_us: pending.arrived_us.unwrap(), resumed_us: Some(frame.captured_us), timeline: self.timeline,
            first_overall_frame: self.sessions.last().and_then(|s| s.flashbacks.last()).and_then(|e| e.first_overall_frame),
            target, restored_lap: Some(progress.number), rollback_supported: supported, discarded_samples: before_samples.saturating_sub(after_samples),
            discarded_completed_laps: discarded_completed, limitation: (!supported).then_some("Restore target or retained time/frame coverage unavailable; affected lap kept conservative") };
        let session = self.sessions.last_mut().unwrap();
        if let Some(waiting) = session
            .flashbacks
            .last_mut()
            .filter(|e| e.timeline == self.timeline)
        {
            *waiting = event;
        }
        self.diagnostics.supported_rollbacks += u64::from(supported);
        self.diagnostics.unresolved_rollbacks += u64::from(!supported);
        if pending.queue_loss {
            self.interrupt("queue_loss");
        }
        if pending.missing_context {
            self.interrupt("missing_source_context");
        }
        if !supported {
            self.pending_rewind = Some(pending);
        }
        if supported && !self.resume_context_observed(frame) {
            self.resume_context_pending_since_us = Some(frame.captured_us);
            self.recovery_after_flashback = true;
            if let Some(lap) = &mut self.current {
                lap.reject("resume_context_pending");
            }
        }
        Decision {
            suspend: false,
            resumed: supported,
        }
    }

    pub(super) fn apply_unresolved_rewind(&mut self, frame: &Frame) {
        if self.pending_rewind.as_ref().is_some_and(|p| p.fallback) {
            let p = self.pending_rewind.take().unwrap();
            let lap = self.current.as_mut().unwrap();
            lap.observation_us = frame.captured_us;
            lap.flashbacks = lap.flashbacks.saturating_add(1);
            lap.reject("flashback");
            lap.reject("flashback_unresolved");
            if p.queue_loss {
                lap.reject("queue_loss");
            }
            if p.missing_context {
                lap.reject("missing_source_context");
            }
        } else if let Some(pending) = self
            .pending_rewind
            .as_mut()
            .filter(|p| p.marked_sequence.is_none() && p.target.is_some())
        {
            // The first observable lap after an event/context boundary is still flashback-affected,
            // even when there was no active Lap when the FLBK payload arrived.
            let lap = self.current.as_mut().unwrap();
            lap.flashbacks = lap.flashbacks.saturating_add(1);
            lap.reject("flashback");
            pending.marked_sequence = Some(lap.sequence);
        }
    }
}

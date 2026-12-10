use super::Engine;
use serde::Serialize;

/// Consecutive interrupt calls, closed by the next usable driving observation.
/// Calls and episodes are acquisition evidence, including abandoned branches.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct InterruptionEpisode {
    pub start_us: u64,
    pub end_us: Option<u64>,
    pub initial_reason: &'static str,
    pub interrupt_calls: u64,
}

impl Engine {
    pub(super) fn note_interruption(&mut self, reason: &'static str) {
        let Some(session) = self.sessions.last_mut() else {
            return;
        };
        if !self.interruption_open {
            self.interruption_open = true;
            self.diagnostics.interruption_episodes += 1;
            self.interruption_index = if session.interruptions.len() < 128 {
                session.interruptions.push(InterruptionEpisode {
                    start_us: self.last_capture_us.unwrap_or(0),
                    end_us: None,
                    initial_reason: reason,
                    interrupt_calls: 0,
                });
                Some(session.interruptions.len() - 1)
            } else {
                session.omitted_interruptions += 1;
                None
            };
        }
        if let Some(event) = self
            .interruption_index
            .and_then(|i| session.interruptions.get_mut(i))
        {
            event.interrupt_calls += 1;
        }
    }

    pub(super) fn close_interruption(&mut self, now_us: u64) {
        if let Some(event) = self
            .interruption_index
            .take()
            .and_then(|i| self.sessions.last_mut()?.interruptions.get_mut(i))
        {
            event.end_us = Some(now_us);
        }
        self.interruption_open = false;
    }
}

//! Bounded command-only diagnostics. No frame or polling events enter this journal.
use super::recorder_control::Mode;
use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::Instant,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Phase {
    #[default]
    Idle,
    Starting,
    Recording,
    StopRequested,
    Draining,
    Finalizing,
    Verifying,
    Saved,
    Error,
}
impl Phase {
    pub fn closing(self) -> bool {
        matches!(
            self,
            Self::StopRequested | Self::Draining | Self::Finalizing | Self::Verifying
        )
    }
    pub fn busy(self) -> bool {
        self == Self::Starting || self.closing()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Origin {
    Ui,
    Hotkey,
    Lifecycle,
    Shutdown,
    #[default]
    Api,
}

#[derive(Clone, Debug, Serialize)]
pub struct Event {
    pub command_id: u64,
    pub timestamp_us: u64,
    pub unix_ms: Option<u64>,
    pub origin: Origin,
    pub mode: Mode,
    pub capture_id: Option<String>,
    pub source_epoch: Option<u64>,
    pub stage: String,
    pub phase: Phase,
    pub detail: String,
    pub latency_us: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Trace {
    pub omitted_events: u64,
    pub events: VecDeque<Event>,
}

#[derive(Clone)]
pub struct Journal {
    clock: Instant,
    next: Arc<AtomicU64>,
    trace: Arc<Mutex<Trace>>,
}
impl Journal {
    pub fn new(clock: Instant) -> Self {
        Self {
            clock,
            next: Arc::new(AtomicU64::new(1)),
            trace: Default::default(),
        }
    }
    pub fn next_id(&self) -> u64 {
        self.next.fetch_add(1, Relaxed)
    }
    pub fn snapshot(&self) -> Trace {
        self.trace.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn latest(&self) -> Option<Event> {
        self.trace
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .events
            .back()
            .cloned()
    }
    pub fn record(&self, mut event: Event) {
        event.timestamp_us = self.clock.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        event.unix_ms = crate::runtime::unix_ms();
        event.detail = event.detail.chars().take(256).collect();
        let mut trace = self.trace.lock().unwrap_or_else(|e| e.into_inner());
        if trace.events.len() == 128 {
            trace.events.pop_front();
            trace.omitted_events += 1;
        }
        trace.events.push_back(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journal_is_bounded_and_preserves_delivery_distinctions() {
        let journal = Journal::new(Instant::now());
        for id in 0..140 {
            journal.record(Event {
                command_id: id,
                timestamp_us: 0,
                unix_ms: None,
                origin: Origin::Api,
                mode: Mode::Manual,
                capture_id: None,
                source_epoch: None,
                stage: if id % 2 == 0 {
                    "enqueue_failed"
                } else {
                    "rejected"
                }
                .into(),
                phase: Phase::Idle,
                detail: "x".repeat(1024),
                latency_us: None,
            });
        }
        let trace = journal.snapshot();
        assert_eq!(trace.events.len(), 128);
        assert_eq!(trace.omitted_events, 12);
        assert_eq!(trace.events[0].command_id, 12);
        assert_eq!(trace.events[0].detail.len(), 256);
        assert_ne!(trace.events[0].stage, trace.events[1].stage);
    }
}

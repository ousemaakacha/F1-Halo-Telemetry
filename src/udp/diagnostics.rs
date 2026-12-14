//! Receiver-owned, bounded evidence. This observer never publishes telemetry or runs RIE.
use crate::telemetry::{
    Header, Snapshot,
    state::{FAST_TTL, NetworkCounters},
};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub const EVENT_CAPACITY: usize = 32;
const PUBLICATION_INTERVAL: Duration = Duration::from_millis(16);

pub(crate) fn micros(clock: Instant, at: Instant) -> u64 {
    at.saturating_duration_since(clock)
        .as_micros()
        .min(u128::from(u64::MAX)) as u64
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Timestamp {
    pub monotonic_us: u64,
    /// Wall clock sampled by the observer; it is not the theoretical TTL deadline.
    pub unix_ms: Option<u64>,
}
impl Timestamp {
    pub(crate) fn observe(clock: Instant, at: Instant) -> Self {
        Self {
            monotonic_us: micros(clock, at),
            unix_ms: crate::runtime::unix_ms(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum State {
    Missing,
    Ready,
    Stale,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct AcceptedPacket {
    /// Original receiver Instant. Its wall-clock counterpart was not sampled at receipt.
    pub received: Timestamp,
    pub accepted_observed: Timestamp,
    pub packet_id: u8,
    pub frame: u32,
    pub overall_frame: u32,
    pub session_time_s: Option<f32>,
    pub format: u16,
    pub session_uid: Option<u64>,
    pub source_epoch: u64,
    pub session_generation: u64,
    pub parser_received: u64,
    pub parser_accepted: u64,
}
impl AcceptedPacket {
    fn identity(self) -> (u64, Option<u64>, u64) {
        (self.source_epoch, self.session_uid, self.session_generation)
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Gap {
    pub last_accepted_before: AcceptedPacket,
    pub first_accepted_after: AcceptedPacket,
    pub accepted_to_accepted_us: u64,
    pub ttl_expires_monotonic_us: u64,
    pub stale_observed: Timestamp,
    pub ready_observed: Timestamp,
    pub same_session: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub enum Reason {
    ReceiverStarted,
    AcceptedPacket,
    SilenceObserved,
    SourceReset,
    SessionReset,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Event {
    pub sequence: u64,
    pub observed: Timestamp,
    pub from: State,
    pub to: State,
    pub reason: Reason,
    pub source_epoch: u64,
    pub last_accepted: Option<AcceptedPacket>,
    pub ttl_expires_monotonic_us: Option<u64>,
    pub gap: Option<Gap>,
}

// Copying this fixed buffer under a try_lock is bounded; serialization happens after unlocking.
#[derive(Clone, Copy)]
struct Buffer {
    state: State,
    source_epoch: u64,
    received: u64,
    accepted: u64,
    parser_network: NetworkCounters,
    last_accepted: Option<AcceptedPacket>,
    stale_observed: Option<Timestamp>,
    last_gap: Option<Gap>,
    transition_count: u64,
    session_reset_count: u64,
    event_count: u64,
    evicted_events: u64,
    events: [Option<Event>; EVENT_CAPACITY],
    published: Option<Timestamp>,
    publication_skips: u64,
}
impl Default for Buffer {
    fn default() -> Self {
        Self {
            state: State::Missing,
            source_epoch: 0,
            received: 0,
            accepted: 0,
            parser_network: NetworkCounters::default(),
            last_accepted: None,
            stale_observed: None,
            last_gap: None,
            transition_count: 0,
            session_reset_count: 0,
            event_count: 0,
            evicted_events: 0,
            events: [None; EVENT_CAPACITY],
            published: None,
            publication_skips: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct SnapshotTrace {
    pub state: State,
    pub source_epoch: u64,
    /// Lifetime receiver counts, independent of parser counters that reset with acquisition.
    pub received: u64,
    pub accepted: u64,
    pub parser_network: NetworkCounters,
    pub last_accepted: Option<AcceptedPacket>,
    pub last_accepted_age_us: Option<u64>,
    pub ttl_expires_monotonic_us: Option<u64>,
    pub stale_observed: Option<Timestamp>,
    pub last_gap: Option<Gap>,
    pub transition_count: u64,
    pub session_reset_count: u64,
    pub event_count: u64,
    pub evicted_events: u64,
    pub event_capacity: usize,
    pub events: Vec<Event>,
    pub published: Option<Timestamp>,
    pub publication_age_us: Option<u64>,
    pub publication_skips: u64,
    pub fast_ttl_us: u64,
}

#[derive(Clone)]
pub struct Shared {
    clock: Instant,
    buffer: Arc<Mutex<Buffer>>,
}
impl Shared {
    pub fn new(clock: Instant) -> Self {
        Self {
            clock,
            buffer: Arc::new(Mutex::new(Buffer::default())),
        }
    }
    pub fn snapshot(&self, now: Instant) -> SnapshotTrace {
        let b = *self.buffer.lock().unwrap_or_else(|e| e.into_inner());
        let at = micros(self.clock, now);
        let start = b.event_count.saturating_sub(EVENT_CAPACITY as u64);
        SnapshotTrace {
            state: b.state,
            source_epoch: b.source_epoch,
            received: b.received,
            accepted: b.accepted,
            parser_network: b.parser_network,
            last_accepted: b.last_accepted,
            last_accepted_age_us: b
                .last_accepted
                .map(|p| at.saturating_sub(p.received.monotonic_us)),
            ttl_expires_monotonic_us: b.last_accepted.map(deadline),
            stale_observed: b.stale_observed,
            last_gap: b.last_gap,
            transition_count: b.transition_count,
            session_reset_count: b.session_reset_count,
            event_count: b.event_count,
            evicted_events: b.evicted_events,
            event_capacity: EVENT_CAPACITY,
            events: (start..b.event_count)
                .filter_map(|n| b.events[n as usize % EVENT_CAPACITY])
                .collect(),
            published: b.published,
            publication_age_us: b.published.map(|p| at.saturating_sub(p.monotonic_us)),
            publication_skips: b.publication_skips,
            fast_ttl_us: FAST_TTL.as_micros() as u64,
        }
    }
}

fn deadline(packet: AcceptedPacket) -> u64 {
    packet
        .received
        .monotonic_us
        .saturating_add(FAST_TTL.as_micros() as u64)
}

/// Single owner on the UDP receiver. No allocation, disk I/O or blocking lock on receipt/tick.
pub struct Observer {
    shared: Shared,
    buffer: Buffer,
    last_publication: Option<Instant>,
    dirty_event: bool,
    last_accepted_at: Option<Instant>,
}
impl Observer {
    pub fn new(shared: Shared, now: Instant) -> Self {
        let mut observer = Self {
            shared,
            buffer: Buffer::default(),
            last_publication: None,
            dirty_event: false,
            last_accepted_at: None,
        };
        observer.event(State::Missing, Reason::ReceiverStarted, now, None);
        observer.publish(now);
        observer
    }
    fn event(&mut self, to: State, reason: Reason, now: Instant, gap: Option<Gap>) {
        let b = &mut self.buffer;
        let from = b.state;
        if from != to {
            b.transition_count = b.transition_count.saturating_add(1);
        }
        let index = b.event_count as usize % EVENT_CAPACITY;
        b.event_count = b.event_count.saturating_add(1);
        if b.events[index].is_some() {
            b.evicted_events = b.evicted_events.saturating_add(1);
        }
        b.events[index] = Some(Event {
            sequence: b.event_count,
            observed: Timestamp::observe(self.shared.clock, now),
            from,
            to,
            reason,
            source_epoch: b.source_epoch,
            last_accepted: b.last_accepted,
            ttl_expires_monotonic_us: b.last_accepted.map(deadline),
            gap,
        });
        b.state = to;
        self.dirty_event = true;
    }
    /// Called only for an existing acquisition reset; never changes the source epoch itself.
    pub fn source_reset(&mut self, epoch: u64, now: Instant) {
        self.buffer.source_epoch = epoch;
        self.buffer.last_accepted = None;
        self.last_accepted_at = None;
        self.buffer.stale_observed = None;
        self.buffer.last_gap = None;
        self.buffer.parser_network = NetworkCounters::default();
        self.event(State::Missing, Reason::SourceReset, now, None);
        self.publish(now);
    }
    fn silence(&mut self, now: Instant, observed: Instant) {
        if self.buffer.state == State::Ready
            && self
                .last_accepted_at
                .is_some_and(|at| now.saturating_duration_since(at) > FAST_TTL)
        {
            self.buffer.stale_observed = Some(Timestamp::observe(self.shared.clock, observed));
            self.event(State::Stale, Reason::SilenceObserved, observed, None);
        }
    }
    pub fn tick(&mut self, now: Instant) {
        self.silence(now, now);
        self.publish(now);
    }
    /// `accepted` is supplied only when TelemetryState::apply increased its accepted counter.
    pub fn received(&mut self, snapshot: &Snapshot, accepted: Option<Header>, now: Instant) {
        self.received_observed(snapshot, accepted, now, now);
    }
    pub(crate) fn received_observed(
        &mut self,
        snapshot: &Snapshot,
        accepted: Option<Header>,
        now: Instant,
        observed: Instant,
    ) {
        self.silence(now, observed);
        self.buffer.received = self.buffer.received.saturating_add(1);
        self.buffer.parser_network = snapshot.counters;
        self.buffer.source_epoch = snapshot.source_epoch;
        if let Some(h) = accepted {
            self.buffer.accepted = self.buffer.accepted.saturating_add(1);
            let packet = AcceptedPacket {
                received: Timestamp {
                    monotonic_us: micros(self.shared.clock, now),
                    unix_ms: None,
                },
                accepted_observed: Timestamp::observe(self.shared.clock, observed),
                packet_id: h.packet_id,
                frame: h.frame,
                overall_frame: h.overall_frame,
                session_time_s: h.session_time.is_finite().then_some(h.session_time),
                format: h.format,
                session_uid: (h.session_uid != 0).then_some(h.session_uid),
                source_epoch: snapshot.source_epoch,
                session_generation: snapshot.session_generation,
                parser_received: snapshot.counters.received,
                parser_accepted: snapshot.counters.accepted,
            };
            let session_reset = self
                .buffer
                .last_accepted
                .is_some_and(|p| p.identity() != packet.identity());
            let gap = self
                .buffer
                .last_accepted
                .zip(self.buffer.stale_observed)
                .map(|(before, stale)| Gap {
                    last_accepted_before: before,
                    first_accepted_after: packet,
                    accepted_to_accepted_us: packet
                        .received
                        .monotonic_us
                        .saturating_sub(before.received.monotonic_us),
                    ttl_expires_monotonic_us: deadline(before),
                    stale_observed: stale,
                    ready_observed: Timestamp::observe(self.shared.clock, observed),
                    same_session: before.identity() == packet.identity(),
                });
            if let Some(gap) = gap {
                self.buffer.last_gap = Some(gap);
            }
            self.buffer.last_accepted = Some(packet);
            self.last_accepted_at = Some(now);
            if session_reset {
                self.buffer.session_reset_count = self.buffer.session_reset_count.saturating_add(1);
                self.event(self.buffer.state, Reason::SessionReset, observed, gap);
            }
            if self.buffer.state != State::Ready {
                self.event(State::Ready, Reason::AcceptedPacket, observed, gap);
            }
            self.buffer.stale_observed = None;
        }
        self.publish(observed);
    }
    fn publish(&mut self, now: Instant) {
        if !self.dirty_event
            && self
                .last_publication
                .is_some_and(|at| now.saturating_duration_since(at) < PUBLICATION_INTERVAL)
        {
            return;
        }
        if let Ok(mut published) = self.shared.buffer.try_lock() {
            self.buffer.published = Some(Timestamp::observe(self.shared.clock, now));
            *published = self.buffer;
            self.last_publication = Some(now);
            self.dirty_event = false;
        } else {
            self.buffer.publication_skips = self.buffer.publication_skips.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepted(observer: &mut Observer, at: Instant, frame: u32) {
        let snapshot = Snapshot {
            source_epoch: 7,
            session_generation: 3,
            counters: NetworkCounters {
                received: u64::from(frame),
                accepted: u64::from(frame),
                ..Default::default()
            },
            ..Default::default()
        };
        observer.received(
            &snapshot,
            Some(Header {
                format: 2025,
                session_uid: 42,
                packet_id: 6,
                frame,
                overall_frame: frame,
                ..Default::default()
            }),
            at,
        );
    }

    #[test]
    fn ready_stale_ready_records_accepted_gap_and_distinct_deadline_and_observation() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        accepted(&mut observer, now, 1);
        observer.tick(now + FAST_TTL);
        assert_eq!(shared.snapshot(now + FAST_TTL).state, State::Ready);
        let stale = now + FAST_TTL + Duration::from_nanos(1);
        observer.tick(stale);
        assert_eq!(shared.snapshot(stale).state, State::Stale);
        let later = now + Duration::from_secs(4);
        // Received malformed traffic cannot shorten or close the accepted-to-accepted gap.
        observer.received(&Snapshot::default(), None, now + Duration::from_secs(2));
        accepted(&mut observer, later, 2);
        let trace = shared.snapshot(later);
        assert_eq!((trace.received, trace.accepted), (3, 2));
        assert_eq!(trace.state, State::Ready);
        assert_eq!(trace.transition_count, 3);
        let gap = trace.last_gap.unwrap();
        assert_eq!(gap.accepted_to_accepted_us, 4_000_000);
        assert_eq!(gap.ttl_expires_monotonic_us, 500_000);
        assert_eq!(gap.stale_observed.monotonic_us, 500_000); // microsecond export precision
        assert_eq!(gap.ready_observed.monotonic_us, 4_000_000);
        assert_eq!(gap.first_accepted_after.frame, 2);
        assert_eq!(gap.last_accepted_before.frame, 1);
        assert!(gap.same_session);
        assert_eq!(
            gap.last_accepted_before.source_epoch,
            gap.first_accepted_after.source_epoch
        );
        assert_eq!(trace.session_reset_count, 0);
        assert!(trace.events.iter().all(|e| e.observed.unix_ms.is_some()));
    }

    #[test]
    fn accepted_receipt_and_observed_transition_times_remain_distinct() {
        let clock = Instant::now();
        let shared = Shared::new(clock);
        let mut observer = Observer::new(shared.clone(), clock);
        let snapshot = Snapshot::default();
        let mut header = Header {
            format: 2026,
            session_uid: 42,
            packet_id: 6,
            frame: 1,
            ..Default::default()
        };
        observer.received_observed(
            &snapshot,
            Some(header),
            clock + Duration::from_millis(10),
            clock + Duration::from_millis(15),
        );
        observer.tick(clock + Duration::from_millis(511));
        header.frame = 2;
        observer.received_observed(
            &snapshot,
            Some(header),
            clock + Duration::from_secs(1),
            clock + Duration::from_millis(1020),
        );
        let gap = shared
            .snapshot(clock + Duration::from_millis(1020))
            .last_gap
            .unwrap();
        assert_eq!(gap.last_accepted_before.received.monotonic_us, 10_000);
        assert_eq!(
            gap.last_accepted_before.accepted_observed.monotonic_us,
            15_000
        );
        assert_eq!(gap.last_accepted_before.received.unix_ms, None);
        assert_eq!(gap.ttl_expires_monotonic_us, 510_000);
        assert_eq!(gap.stale_observed.monotonic_us, 511_000);
        assert_eq!(gap.first_accepted_after.received.monotonic_us, 1_000_000);
        assert_eq!(gap.ready_observed.monotonic_us, 1_020_000);
        assert_eq!(gap.accepted_to_accepted_us, 990_000);
    }

    #[test]
    fn missing_and_rejected_receipts_never_attest_an_accepted_packet() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        observer.received(&Snapshot::default(), None, now);
        observer.tick(now + Duration::from_secs(1));
        let trace = shared.snapshot(now + Duration::from_secs(1));
        assert_eq!(trace.state, State::Missing);
        assert_eq!((trace.received, trace.accepted), (1, 0));
        assert!(trace.last_accepted.is_none() && trace.last_gap.is_none());
        assert_eq!(trace.transition_count, 0);
    }

    #[test]
    fn source_reset_clears_endpoints_without_inventing_a_cross_epoch_reconnection() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        accepted(&mut observer, now, 1);
        observer.source_reset(8, now + Duration::from_secs(1));
        let trace = shared.snapshot(now + Duration::from_secs(1));
        assert_eq!(trace.source_epoch, 8);
        assert_eq!(trace.state, State::Missing);
        assert!(trace.last_accepted.is_none());
        assert!(trace.last_gap.is_none());
        assert_eq!((trace.received, trace.accepted), (1, 1));
    }

    #[test]
    fn session_generation_reset_is_explicit_and_zero_uid_stays_unavailable() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        accepted(&mut observer, now, 1);
        let snapshot = Snapshot {
            source_epoch: 7,
            session_generation: 4,
            ..Default::default()
        };
        observer.received(
            &snapshot,
            Some(Header {
                format: 2026,
                session_uid: 0,
                ..Default::default()
            }),
            now + Duration::from_millis(10),
        );
        let trace = shared.snapshot(now + Duration::from_millis(10));
        assert_eq!(trace.session_reset_count, 1);
        let event = trace.events.last().unwrap();
        assert!(matches!(event.reason, Reason::SessionReset));
        assert_eq!(event.last_accepted.unwrap().session_generation, 4);
        assert_eq!(event.last_accepted.unwrap().session_uid, None);
    }

    #[test]
    fn transition_ring_evicts_with_exact_counts_and_keeps_latest_gap() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        for frame in 1..=50 {
            let at = now + Duration::from_secs(u64::from(frame));
            accepted(&mut observer, at, frame);
            observer.tick(at + Duration::from_millis(600));
        }
        let trace = shared.snapshot(now + Duration::from_secs(51));
        assert_eq!(trace.events.len(), EVENT_CAPACITY);
        assert_eq!(trace.event_count, 101);
        assert_eq!(trace.transition_count, 100);
        assert_eq!(trace.evicted_events, 69);
        assert_eq!(trace.events.first().unwrap().sequence, 70);
        assert_eq!(trace.events.last().unwrap().sequence, 101);
        assert_eq!(trace.last_gap.unwrap().first_accepted_after.frame, 50);
    }

    #[test]
    fn publication_contention_never_blocks_receiver_or_loses_local_events() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        let guard = shared.buffer.lock().unwrap();
        accepted(&mut observer, now, 1);
        observer.tick(now + Duration::from_secs(1));
        accepted(&mut observer, now + Duration::from_secs(2), 2);
        drop(guard);
        observer.tick(now + Duration::from_secs(2));
        let trace = shared.snapshot(now + Duration::from_secs(2));
        assert_eq!(trace.publication_skips, 3);
        assert_eq!(trace.transition_count, 3);
        assert_eq!(trace.accepted, 2);
        assert_eq!(trace.last_gap.unwrap().accepted_to_accepted_us, 2_000_000);
        assert_eq!(trace.events.len(), 4);
    }

    #[test]
    fn reading_a_snapshot_never_observes_a_new_transition_or_refreshes_old_evidence() {
        let now = Instant::now();
        let shared = Shared::new(now);
        let mut observer = Observer::new(shared.clone(), now);
        accepted(&mut observer, now, 1);
        let trace = shared.snapshot(now + Duration::from_secs(5));
        assert_eq!(trace.state, State::Ready); // explicitly an old publication, not a fresh observation
        assert_eq!(trace.publication_age_us, Some(5_000_000));
        assert_eq!(trace.last_accepted_age_us, Some(5_000_000));
        assert_eq!(trace.event_count, 2);
        assert!(trace.stale_observed.is_none());
    }
}

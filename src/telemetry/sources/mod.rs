//! Source ownership and fusion live on the existing receiver worker.
mod mapping;
mod reader_diagnostics;
pub use reader_diagnostics::{ReadFailure, ReadRejection, ReaderDiagnostics};
pub mod swofty;

use crate::telemetry::{
    RaceAlert, Snapshot, Timed,
    alerts::AlertTracker,
    state::{DAMAGE_TTL, FAST_TTL},
};
use mapping::FeedReader;
use serde::Serialize;
use std::time::{Duration, Instant};
use swofty::{FeedError, LiveFrame};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum ActiveSource {
    #[default]
    Waiting,
    Udp,
    Swofty,
    Mixed,
}
impl ActiveSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Waiting => "AUTO · WAITING",
            Self::Udp => "AUTO · UDP",
            Self::Swofty => "AUTO · SWOFTY",
            Self::Mixed => "AUTO · SWOFTY + UDP",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum FeedStatus {
    #[default]
    Missing,
    Initializing,
    Ready,
    Busy,
    Stale,
    Invalid,
    Incompatible,
    MappingError,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct SourceDiagnostics {
    pub udp: FeedStatus,
    pub official_reader: ReaderDiagnostics,
    pub live_reader: ReaderDiagnostics,
    pub active: ActiveSource,
    pub analysis_active: Option<ActiveSource>,
    pub analysis_reason: AnalysisSourceReason,
    pub analysis_switches: u64,
    pub analysis_state: AnalysisState,
    pub analysis_state_changes: u64,
    pub official: FeedStatus,
    pub bridge: FeedStatus,
    pub official_version: Option<u32>,
    pub bridge_version: Option<u32>,
    pub official_frames: u64,
    pub live_frames: u64,
    pub rejected: u64,
    pub busy_reads: u64,
    pub switches: u64,
    pub fusion_rejected: u64,
    pub fusion_attempts: u64,
    pub fusion_succeeded: u64,
    pub fusion_unique_decisions: u64,
    pub fusion_repeated_decisions: u64,
    pub last_fusion_evidence: Option<FusionEvidence>,
    pub last_fusion_rejection: Option<FusionRejection>,
    #[serde(serialize_with = "serialize_fusion_rejection_counts")]
    pub fusion_rejection_counts: [u64; 16],
    pub mapping_error: i32,
    pub live_hz: f32,
    pub available_cars: u32,
    pub live_have: u64,
    pub session_have: u64,
}

impl SourceDiagnostics {
    pub fn preflight(&self) -> String {
        let udp = match self.udp {
            FeedStatus::Ready => "Ready",
            FeedStatus::Missing => "Waiting",
            _ => "Stale",
        };
        format!(
            "Requested AUTO · UDP {udp} · Official {:?}, envelope {:?}\r\nLive {:?}, envelope {:?}, SDK {:?} (supported 1..={}) · {} accepted frames @ {:.1} Hz\r\nRead refusals {} · busy {} · inconsistent {} · reconnects {} · reopen in {:?} ms · last refusal {:?}\r\nHUD {:?} · analysis {:?} / {:?} · fusion {} successes / {} attempts · last refusal {:?}",
            self.official,
            self.official_reader.observed_envelope_version,
            self.bridge,
            self.live_reader.observed_envelope_version,
            self.live_reader.observed_struct_version,
            self.live_reader.supported_struct_version_max,
            self.live_frames,
            self.live_hz,
            self.live_reader.rejected_reads,
            self.live_reader.busy_reads,
            self.live_reader.inconsistent_reads,
            self.live_reader.reconnections,
            self.live_reader.retry_in_us.map(|us| us / 1000),
            self.live_reader.last_rejection,
            self.active,
            self.analysis_active,
            self.analysis_state,
            self.fusion_succeeded,
            self.fusion_attempts,
            self.last_fusion_rejection
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum AnalysisSourceReason {
    #[default]
    NoTimingSource,
    EaSession,
    EaContextRetained,
    EaSessionEnded,
    SwoftyOnly,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum AnalysisState {
    #[default]
    Waiting,
    EaActive,
    MixedCompatible,
    EaPaused,
    EaTemporarilyUnavailable,
    SourceTransitionPending,
    SwoftyActive,
    SwoftyLimited,
    SessionEnded,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct FusionEvidence {
    pub ea_session_uid: Option<u64>,
    pub ea_player: Option<u8>,
    pub live_vehicle: Option<usize>,
    pub live_producer: u64,
    pub live_frame: u64,
    pub active_ea_participants: Option<u8>,
    pub exact_active_name_matches: Option<usize>,
    pub player_name_matches: bool,
    pub ea_session_type: Option<u8>,
    pub live_session_type: Option<u8>,
    pub ea_track_length_m: Option<u16>,
    pub live_track_length_m: Option<u16>,
    pub ea_lap: Option<u8>,
    pub live_lap: Option<u8>,
    pub ea_distance_m: Option<f32>,
    pub live_distance_m: Option<f32>,
    pub identity_basis: &'static str,
}

impl FusionEvidence {
    fn observe(frame: &LiveFrame, live: &Snapshot, udp: &Snapshot) -> Self {
        let name = frame.player().and_then(|p| frame.name(p));
        let names = udp.driver_names.map(|v| v.value);
        Self {
            ea_session_uid: udp.header.map(|v| v.session_uid),
            ea_player: udp.header.map(|v| v.player),
            live_vehicle: frame.player(),
            live_producer: frame.identity().0,
            live_frame: frame.frame(),
            active_ea_participants: names.map(|v| v.active_cars),
            exact_active_name_matches: names.zip(name).map(|(names, name)| {
                (0..names.active_cars.min(24))
                    .filter(|&i| names.name(i) == Some(name))
                    .count()
            }),
            player_name_matches: names.zip(udp.header).zip(name).is_some_and(
                |((names, h), name)| {
                    h.player < names.active_cars && names.name(h.player) == Some(name)
                },
            ),
            ea_session_type: udp.session.map(|v| v.value.session_type),
            live_session_type: live.session.map(|v| v.value.session_type),
            ea_track_length_m: udp.session.map(|v| v.value.track_length_m),
            live_track_length_m: live.session.map(|v| v.value.track_length_m),
            ea_lap: udp.current_lap.map(|v| v.value),
            live_lap: live.current_lap.map(|v| v.value),
            ea_distance_m: udp.lap_distance_m.map(|v| v.value),
            live_distance_m: live.lap_distance_m.map(|v| v.value),
            identity_basis: "Exact unique active EA participant name, documented local Live player, local UDP and fresh compatible session/progress; vehicle indices and UIDs are independent.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(usize)]
pub enum FusionRejection {
    NonLocalUdp,
    MissingLivePlayer,
    MissingUdpHeader,
    MissingUdpSession,
    MissingLiveSession,
    MissingLiveName,
    MissingUdpParticipants,
    PlayerNameMismatch,
    AmbiguousPlayerName,
    SessionTypeMismatch,
    TrackLengthMismatch,
    MissingLapProgress,
    StaleLapProgress,
    LapNumberMismatch,
    LapDistanceMismatch,
    RetiredUdpSession,
}

pub(crate) fn serialize_fusion_rejection_counts<S: serde::Serializer>(
    counts: &[u64; 16],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let names = [
        "NonLocalUdp",
        "MissingLivePlayer",
        "MissingUdpHeader",
        "MissingUdpSession",
        "MissingLiveSession",
        "MissingLiveName",
        "MissingUdpParticipants",
        "PlayerNameMismatch",
        "AmbiguousPlayerName",
        "SessionTypeMismatch",
        "TrackLengthMismatch",
        "MissingLapProgress",
        "StaleLapProgress",
        "LapNumberMismatch",
        "LapDistanceMismatch",
        "RetiredUdpSession",
    ];
    let mut map = serializer.serialize_map(Some(counts.len()))?;
    for (name, count) in names.into_iter().zip(counts) {
        map.serialize_entry(name, count)?;
    }
    map.end()
}

#[derive(Clone, Copy, Debug)]
pub struct LiveContext {
    pub visibility_available: bool,
    pub visible: bool,
    pub paused: bool,
    pub vehicle: u8,
    pub track_name: [u8; 48],
    pub turn: Option<u8>,
    pub penalties_available: bool,
    pub red_flag: Option<bool>,
    pub yellow_flag: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct AnalysisStamp {
    last_packet: Option<Instant>,
    accepted: u64,
    malformed: u64,
    unsupported: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FusionPair {
    live_identity: (u64, u64, u32),
    live_frame: u64,
    ea_identity: Option<(u64, u64, u64)>,
    session: Option<(u32, Instant)>,
    participants: Option<(u32, Instant)>,
    progress: Option<(u32, Instant)>,
    local_udp: bool,
    retired: bool,
    rejection: Option<FusionRejection>,
}

fn observation_stamp<T: Copy>(
    value: Option<Timed<T>>,
    now: Instant,
    ttl: Duration,
) -> Option<(u32, Instant)> {
    value
        .filter(|v| v.fresh(now, ttl))
        .map(|v| (v.overall_frame, v.received))
}

pub struct SourceManager {
    official: FeedReader,
    bridge: FeedReader,
    live: Option<(LiveFrame, Instant)>,
    normalized: Option<Snapshot>,
    last_frame: Option<((u64, u64, u32), u64)>,
    live_generation: u64,
    next_poll: Instant,
    rate_start: Instant,
    rate_frames: u64,
    pub diagnostics: SourceDiagnostics,
    binding: Option<((u64, u64, u32), u64, u64)>,
    retired_udp: Option<(u64, u64)>,
    alerts: AlertTracker,
    alert_slots: [Option<Timed<RaceAlert>>; 5],
    alert_key: Option<(u64, u64, u64)>,
    analysis_udp: Option<(u64, u64, u64)>,
    analysis_stamp: Option<AnalysisStamp>,
    fusion_pair: Option<FusionPair>,
}

impl SourceManager {
    pub fn new(now: Instant) -> Self {
        let official = FeedReader::new(swofty::OFFICIAL_NAME, swofty::OFFICIAL_SIZE, now);
        let bridge = FeedReader::new(swofty::BRIDGE_NAME, swofty::BRIDGE_SIZE, now);
        let diagnostics = SourceDiagnostics {
            official_reader: official.diagnostics(now),
            live_reader: bridge.diagnostics(now),
            ..Default::default()
        };
        Self {
            official,
            bridge,
            live: None,
            normalized: None,
            last_frame: None,
            live_generation: 0,
            next_poll: now,
            rate_start: now,
            rate_frames: 0,
            diagnostics,
            binding: None,
            retired_udp: None,
            alerts: AlertTracker::default(),
            alert_slots: [None; 5],
            alert_key: None,
            analysis_udp: None,
            analysis_stamp: None,
            fusion_pair: None,
        }
    }

    /// HUD fallback does not change an established EA timing domain. EA updates and parser
    /// invalidations are analytical observations; Live polls must not manufacture stale frames.
    pub fn snapshots(&mut self, udp: &Snapshot, now: Instant) -> (Snapshot, Snapshot, bool) {
        let mut hud = self.fuse(udp, now);
        let identity = udp
            .header
            .map(|h| (udp.source_epoch, h.session_uid, udp.session_generation));
        if self.analysis_udp.is_some() && self.analysis_udp != identity {
            self.analysis_udp = None;
            self.analysis_stamp = None;
        }
        if self.analysis_udp.is_none()
            && !udp.session_ended
            && udp
                .header
                .is_some_and(|h| h.session_uid != 0 && matches!(h.format, 2025 | 2026))
            && udp
                .last_packet
                .is_some_and(|at| now.saturating_duration_since(at) <= FAST_TTL)
        {
            self.analysis_udp = identity;
        }
        let (mode, reason, mut analysis, analyze) = if self.analysis_udp.is_some() {
            let stamp = AnalysisStamp {
                last_packet: udp.last_packet,
                accepted: udp.counters.accepted,
                malformed: udp.counters.malformed,
                unsupported: udp.counters.unsupported,
            };
            let changed = self.analysis_stamp != Some(stamp);
            self.analysis_stamp = Some(stamp);
            let reason = if udp.session_ended {
                self.analysis_udp = None;
                self.analysis_stamp = None;
                AnalysisSourceReason::EaSessionEnded
            } else if udp.driving(now) {
                AnalysisSourceReason::EaSession
            } else {
                AnalysisSourceReason::EaContextRetained
            };
            if hud.sources.active == ActiveSource::Mixed {
                let mut timing = hud;
                // Lap activity must retain the EA provenance of the analytical lap clock.
                timing.driver_status = udp.driver_status;
                timing.lap_status = udp.lap_status;
                (ActiveSource::Mixed, reason, timing, changed)
            } else {
                (ActiveSource::Udp, reason, *udp, changed)
            }
        } else {
            let reason = if hud.sources.active == ActiveSource::Swofty {
                AnalysisSourceReason::SwoftyOnly
            } else {
                AnalysisSourceReason::NoTimingSource
            };
            (hud.sources.active, reason, hud, true)
        };
        if self.diagnostics.analysis_active != Some(mode) {
            self.diagnostics.analysis_switches += 1;
        }
        self.diagnostics.analysis_active = Some(mode);
        self.diagnostics.analysis_reason = reason;
        let state = match mode {
            ActiveSource::Mixed => AnalysisState::MixedCompatible,
            ActiveSource::Swofty
                if analysis.lap_clock.is_some()
                    && (analysis.swofty_track.is_some()
                        || analysis.session.is_some_and(|v| v.value.track_id >= 0)) =>
            {
                AnalysisState::SwoftyActive
            }
            ActiveSource::Swofty => AnalysisState::SwoftyLimited,
            ActiveSource::Udp if reason == AnalysisSourceReason::EaSessionEnded => {
                AnalysisState::SessionEnded
            }
            ActiveSource::Udp
                if udp.session.is_some_and(|v| v.value.paused)
                    || udp.status.is_some_and(|v| v.value.paused) =>
            {
                AnalysisState::EaPaused
            }
            ActiveSource::Udp if reason == AnalysisSourceReason::EaSession => {
                AnalysisState::EaActive
            }
            ActiveSource::Udp
                if hud.sources.active == ActiveSource::Swofty
                    && udp
                        .last_packet
                        .is_none_or(|at| now.saturating_duration_since(at) > FAST_TTL) =>
            {
                AnalysisState::SourceTransitionPending
            }
            ActiveSource::Udp => AnalysisState::EaTemporarilyUnavailable,
            ActiveSource::Waiting => AnalysisState::Waiting,
        };
        if self.diagnostics.analysis_state != state {
            self.diagnostics.analysis_state_changes += 1;
        }
        self.diagnostics.analysis_state = state;
        hud.sources = self.diagnostics;
        analysis.sources = self.diagnostics;
        (hud, analysis, analyze)
    }

    pub fn poll(&mut self, now: Instant) -> bool {
        if now < self.next_poll {
            return false;
        }
        // A Windows socket timeout can round to ~15.6 ms. A 16 ms gate skips alternate ticks.
        self.next_poll = now + Duration::from_millis(8);
        let previous = (self.official.status, self.bridge.status);
        let previous_opens = (
            self.official.diagnostics.open_attempts,
            self.bridge.diagnostics.open_attempts,
        );
        let official = self.official.poll(now).map(|bytes| {
            let result = swofty::parse_official(bytes);
            let failure = result
                .as_ref()
                .err()
                .and_then(|_| swofty::explain(bytes, swofty::OFFICIAL_SIZE, 2).err());
            (result, failure)
        });
        if let Some((result, failure)) = official {
            match result {
                Ok(_) => {
                    self.official.validated(now);
                    self.diagnostics.official_frames += 1;
                    self.diagnostics.official_version = Some(2);
                }
                Err(error) => self.reject(error, failure, false, now),
            }
        }
        let mut changed = false;
        let live = self.bridge.poll(now).map(|bytes| {
            let result = swofty::parse_live(bytes);
            let failure = result
                .as_ref()
                .err()
                .and_then(|_| swofty::explain(bytes, swofty::BRIDGE_SIZE, 1).err());
            (result, failure)
        });
        if let Some((result, failure)) = live {
            match result {
                Ok(frame) => {
                    self.bridge.validated(now);
                    changed = self.accept(frame, now);
                }
                Err(error) => {
                    self.reject(error, failure, true, now);
                    self.live = None;
                    changed = true;
                }
            }
        }
        if self
            .live
            .as_ref()
            .is_some_and(|(_, received)| now.saturating_duration_since(*received) > FAST_TTL)
        {
            self.live = None;
            if self.bridge.status != FeedStatus::Stale {
                self.bridge.reject(
                    FeedStatus::Stale,
                    ReadRejection::condition(ReadFailure::StaleSnapshot),
                    now,
                );
            }
            changed = true;
        }
        self.diagnostics.official = self.official.status;
        self.diagnostics.bridge = self.bridge.status;
        self.diagnostics.mapping_error = self.bridge.error;
        self.diagnostics.official_reader = self.official.diagnostics(now);
        self.diagnostics.live_reader = self.bridge.diagnostics(now);
        if self.bridge.status == FeedStatus::Busy || self.official.status == FeedStatus::Busy {
            self.diagnostics.busy_reads += 1;
        }
        let elapsed = now.saturating_duration_since(self.rate_start).as_secs_f32();
        if elapsed >= 1.0 {
            let rate = self.rate_frames as f32 / elapsed;
            changed |= self.diagnostics.live_hz != rate;
            self.diagnostics.live_hz = rate;
            self.rate_frames = 0;
            self.rate_start = now;
        }
        changed
            || previous != (self.official.status, self.bridge.status)
            || previous_opens
                != (
                    self.official.diagnostics.open_attempts,
                    self.bridge.diagnostics.open_attempts,
                )
    }

    pub fn accept(&mut self, frame: LiveFrame, now: Instant) -> bool {
        if !frame.publisher_ready() {
            self.bridge.status = FeedStatus::Initializing;
            self.bridge.diagnostics.unavailable_publications += 1;
            self.bridge.failure(
                ReadRejection::condition(ReadFailure::PublisherNotReady),
                now,
            );
            self.live = None;
            self.normalized = None;
            return true;
        }
        let identity = frame.identity();
        let key = (identity, frame.frame());
        if self.last_frame == Some(key) {
            self.bridge.diagnostics.duplicate_provider_frames += 1;
            return false;
        }
        if self
            .last_frame
            .is_none_or(|(previous, _)| previous != identity)
        {
            if self
                .last_frame
                .is_some_and(|(previous, _)| previous.0 != identity.0)
            {
                self.bridge.diagnostics.provider_restarts += 1;
            }
            self.live_generation = self.live_generation.wrapping_add(1);
            self.alerts.inactive(&mut self.alert_slots);
            self.alert_key = None;
        }
        if let Some((identity, uid, generation)) = self.binding {
            if identity != frame.identity() {
                self.retired_udp = Some((uid, generation));
                self.binding = None;
            }
        }
        self.last_frame = Some(key);
        self.bridge.accepted_frame(now);
        self.diagnostics.live_frames += 1;
        self.rate_frames += 1;
        self.diagnostics.bridge_version = Some(1);
        let (have, shave, cars) = frame.capabilities();
        self.diagnostics.live_have = have;
        self.diagnostics.session_have = shave;
        self.diagnostics.available_cars = cars;
        let mut normalized = frame.snapshot(now);
        // Keep local session generations distinct from EA's independent counter.
        normalized.session_generation = self.live_generation | (1 << 63);
        self.normalized = Some(normalized);
        self.live = Some((frame, now));
        true
    }

    fn reject(
        &mut self,
        error: FeedError,
        failure: Option<ReadRejection>,
        bridge: bool,
        now: Instant,
    ) {
        self.diagnostics.rejected += 1;
        let mut status = match error {
            FeedError::Version | FeedError::Size => FeedStatus::Incompatible,
            FeedError::Busy => FeedStatus::Busy,
            FeedError::Invalid => FeedStatus::Invalid,
        };
        // Every parser error has a specific explanation; no fabricated magic/mask checks.
        let failure = failure.expect("parser errors have a validation explanation");
        if failure.reason == ReadFailure::HeaderNotInitialized {
            status = FeedStatus::Initializing;
        }
        if failure.reason == ReadFailure::UnsupportedStructVersion
            || failure.reason == ReadFailure::IncompatibleStructSize
        {
            status = FeedStatus::Incompatible;
        }
        if bridge {
            self.bridge.reject(status, failure, now);
        } else {
            self.official.reject(status, failure, now);
        }
    }

    pub fn active(&self, now: Instant) -> bool {
        self.live.as_ref().is_some_and(|(frame, at)| {
            frame.player().is_some() && now.saturating_duration_since(*at) <= FAST_TTL
        })
    }

    pub fn next_poll(&self) -> Instant {
        self.next_poll
    }

    pub fn fuse(&mut self, udp: &Snapshot, now: Instant) -> Snapshot {
        self.diagnostics.udp = if udp
            .last_packet
            .is_some_and(|at| now.saturating_duration_since(at) <= FAST_TTL)
        {
            FeedStatus::Ready
        } else if udp.last_packet.is_some() {
            FeedStatus::Stale
        } else {
            FeedStatus::Missing
        };
        let mut out = *udp;
        let mut mode = if udp.driving(now) {
            ActiveSource::Udp
        } else {
            ActiveSource::Waiting
        };
        if let Some((frame, _)) = self
            .live
            .as_ref()
            .filter(|(_, at)| now.saturating_duration_since(*at) <= FAST_TTL)
        {
            let live = self.normalized.unwrap_or_default();
            if live.source == crate::telemetry::Connection::Live {
                let compatibility = compatible(frame, &live, udp, now);
                if udp.driving(now) {
                    let retired = self.retired_udp
                        == udp.header.map(|h| (h.session_uid, udp.session_generation));
                    let pair = FusionPair {
                        live_identity: frame.identity(),
                        live_frame: frame.frame(),
                        ea_identity: udp
                            .header
                            .map(|h| (udp.source_epoch, h.session_uid, udp.session_generation)),
                        session: observation_stamp(udp.session, now, DAMAGE_TTL),
                        participants: observation_stamp(
                            udp.driver_names,
                            now,
                            super::state::PARTICIPANTS_TTL,
                        ),
                        progress: observation_stamp(udp.lap_clock, now, FAST_TTL),
                        local_udp: udp.udp_local,
                        retired,
                        rejection: compatibility
                            .err()
                            .or(retired.then_some(FusionRejection::RetiredUdpSession)),
                    };
                    self.diagnostics.fusion_attempts += 1;
                    if self.fusion_pair == Some(pair) {
                        self.diagnostics.fusion_repeated_decisions += 1;
                    } else {
                        self.diagnostics.fusion_unique_decisions += 1;
                        self.fusion_pair = Some(pair);
                    }
                    self.diagnostics.last_fusion_evidence =
                        Some(FusionEvidence::observe(frame, &live, udp));
                }
                if udp.driving(now)
                    && compatibility.is_ok()
                    && self.retired_udp
                        != udp.header.map(|h| (h.session_uid, udp.session_generation))
                {
                    let binding = (
                        frame.identity(),
                        udp.header.unwrap().session_uid,
                        udp.session_generation,
                    );
                    self.binding = Some(binding);
                    self.diagnostics.fusion_succeeded += 1;
                    merge_local(&mut out, &live, now);
                    mode = ActiveSource::Mixed;
                } else if !udp.driving(now) {
                    out = live;
                    out.source_epoch = udp.source_epoch;
                    out.counters = udp.counters;
                    out.socket_error = udp.socket_error;
                    mode = ActiveSource::Swofty;
                } else {
                    // The public APIs export no common session UID or proven vehicle-slot map.
                    // Fail closed; do not combine merely because both sources are alive.
                    self.diagnostics.fusion_rejected += 1;
                    let reason = compatibility
                        .err()
                        .unwrap_or(FusionRejection::RetiredUdpSession);
                    self.diagnostics.last_fusion_rejection = Some(reason);
                    self.diagnostics.fusion_rejection_counts[reason as usize] += 1;
                }
            }
        }
        if self.diagnostics.active != mode {
            self.diagnostics.switches += 1;
            self.alerts.inactive(&mut self.alert_slots);
            self.alert_key = None;
        }
        if mode == ActiveSource::Swofty {
            let key = self
                .live
                .as_ref()
                .map(|(f, _)| (f.identity().0, f.identity().1, f.frame()));
            if self.alert_key != key {
                self.alert_key = key;
                if out.on_track(now) {
                    let context = out.live_context.unwrap().value;
                    let received = out.live_context.unwrap().received;
                    let frame = out.header.unwrap().overall_frame;
                    self.alerts.safety(
                        out.session.and_then(|s| s.value.safety_car),
                        received,
                        frame,
                        &mut self.alert_slots,
                    );
                    self.alerts.flag(
                        context.yellow_flag.map(|yellow| if yellow { 3 } else { 0 }),
                        received,
                        frame,
                        &mut self.alert_slots,
                    );
                    if context.penalties_available {
                        self.alerts.control(
                            out.race_penalties,
                            received,
                            frame,
                            &mut self.alert_slots,
                        );
                    } else {
                        self.alerts.invalidate(2, &mut self.alert_slots);
                    }
                    // This is a state, so preserve the original receipt time until it clears.
                    if context.red_flag == Some(true) {
                        if self.alert_slots[4].is_none() {
                            self.alert_slots[4] = Some(Timed {
                                value: RaceAlert::RedFlag,
                                received,
                                overall_frame: frame,
                            });
                        }
                    } else {
                        self.alert_slots[4] = None;
                    }
                } else {
                    self.alerts.inactive(&mut self.alert_slots);
                }
            }
            out.race_alerts = self.alert_slots;
        }
        self.diagnostics.active = mode;
        out.sources = self.diagnostics;
        out
    }
}

fn compatible(
    frame: &LiveFrame,
    live: &Snapshot,
    udp: &Snapshot,
    now: Instant,
) -> Result<(), FusionRejection> {
    if !udp.udp_local {
        return Err(FusionRejection::NonLocalUdp);
    }
    let Some(player) = frame.player() else {
        return Err(FusionRejection::MissingLivePlayer);
    };
    let Some(header) = udp.header else {
        return Err(FusionRejection::MissingUdpHeader);
    };
    let Some(session) = udp.session.filter(|s| s.fresh(now, DAMAGE_TTL)) else {
        return Err(FusionRejection::MissingUdpSession);
    };
    let Some(local) = live.session else {
        return Err(FusionRejection::MissingLiveSession);
    };
    let Some(name) = frame.name(player) else {
        return Err(FusionRejection::MissingLiveName);
    };
    let Some(names) = udp
        .driver_names
        .filter(|n| n.fresh(now, super::state::PARTICIPANTS_TTL))
    else {
        return Err(FusionRejection::MissingUdpParticipants);
    };
    if header.player >= names.value.active_cars || names.value.name(header.player) != Some(name) {
        return Err(FusionRejection::PlayerNameMismatch);
    }
    if names
        .value
        .names
        .iter()
        .take(usize::from(names.value.active_cars).min(24))
        .filter(|b| {
            let end = b.iter().position(|&v| v == 0).unwrap_or(b.len());
            std::str::from_utf8(&b[..end]).ok() == Some(name)
        })
        .count()
        != 1
    {
        return Err(FusionRejection::AmbiguousPlayerName);
    }
    if session.value.session_type != local.value.session_type {
        return Err(FusionRejection::SessionTypeMismatch);
    }
    if local.value.track_length_m == 0
        || session
            .value
            .track_length_m
            .abs_diff(local.value.track_length_m)
            > 1
    {
        return Err(FusionRejection::TrackLengthMismatch);
    }
    let (Some(a), Some(b), Some(ad), Some(bd)) = (
        live.current_lap,
        udp.current_lap,
        live.lap_distance_m,
        udp.lap_distance_m,
    ) else {
        return Err(FusionRejection::MissingLapProgress);
    };
    if !b.fresh(now, FAST_TTL) || !bd.fresh(now, FAST_TTL) {
        return Err(FusionRejection::StaleLapProgress);
    }
    if a.value != b.value {
        return Err(FusionRejection::LapNumberMismatch);
    }
    if (ad.value - bd.value)
        .abs()
        .partial_cmp(&25.0)
        .is_none_or(|v| v.is_gt())
    {
        return Err(FusionRejection::LapDistanceMismatch);
    }
    Ok(())
}

fn merge_local(out: &mut Snapshot, live: &Snapshot, now: Instant) {
    let player = usize::from(out.header.unwrap().player);
    out.udp_temperatures = out.telemetry.filter(|t| t.fresh(now, FAST_TTL));
    out.udp_status = out.status.filter(|s| s.fresh(now, FAST_TTL));
    if live.telemetry.is_some() {
        out.telemetry = live.telemetry;
    }
    // Rebuild every publication from the original UDP state. Missing UDP fields expire
    // independently even while the Live car-systems group keeps advancing.
    if let Some(live_status) = live.status {
        let mut status = out.status.filter(|s| s.fresh(now, FAST_TTL)).map_or_else(
            || crate::telemetry::CarStatus {
                visual_compounds: [u8::MAX; super::protocol::CAR_COUNT],
                fuel_remaining_laps: f32::NAN,
                ers_joules: f32::NAN,
                deploy_mode: u8::MAX,
                harvested_mguk_joules: f32::NAN,
                harvest_limit_joules: f32::NAN,
                deployed_joules: f32::NAN,
                ..Default::default()
            },
            |s| s.value,
        );
        let value = live_status.value;
        if value.max_rpm > 0 {
            status.max_rpm = value.max_rpm;
        }
        if value.ers_joules.is_finite() {
            status.ers_joules = value.ers_joules;
        }
        if value.deploy_mode <= 3 {
            status.deploy_mode = value.deploy_mode;
        }
        if value.visual_compounds[0] != u8::MAX {
            status.visual_compounds[player] = value.visual_compounds[0];
        }
        if value.harvested_mguk_joules.is_finite() {
            status.harvested_mguk_joules = value.harvested_mguk_joules;
        }
        if value.harvest_limit_joules.is_finite() {
            status.harvest_limit_joules = value.harvest_limit_joules;
        }
        if value.deployed_joules.is_finite() {
            status.deployed_joules = value.deployed_joules;
        }
        out.status = Some(Timed {
            value: status,
            ..live_status
        });
    }
    if live.ers_capacity.is_some() {
        out.ers_capacity = live.ers_capacity;
    }
    if live.ers_deploy_limit_joules.is_some() {
        out.ers_deploy_limit_joules = live.ers_deploy_limit_joules;
    }
    if live.damage.is_some() {
        out.damage = live.damage;
    }
    if live.current_lap.is_some() {
        out.current_lap = live.current_lap;
    }
    if live.lap_distance_m.is_some() {
        out.lap_distance_m = live.lap_distance_m;
    }
    out.lap_status = live
        .lap_status
        .or(out.lap_status.filter(|s| s.fresh(now, FAST_TTL)));
    out.driver_status = live
        .driver_status
        .or(out.driver_status.filter(|s| s.fresh(now, FAST_TTL)));
    out.live_context = live.live_context;
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::{settings::Settings, udp::Receiver};
    use std::{
        net::UdpSocket,
        sync::atomic::{AtomicU64, Ordering},
        thread,
    };
    use windows::{
        Win32::{
            Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, INVALID_HANDLE_VALUE},
            System::Memory::*,
        },
        core::PCWSTR,
    };

    struct Producer {
        handle: windows::Win32::Foundation::HANDLE,
        view: MEMORY_MAPPED_VIEW_ADDRESS,
    }
    impl Producer {
        fn new(restarting: bool) -> Self {
            let name: Vec<_> = swofty::BRIDGE_NAME.encode_utf16().chain(Some(0)).collect();
            unsafe {
                let handle = CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    None,
                    PAGE_READWRITE,
                    0,
                    swofty::BRIDGE_SIZE as u32,
                    PCWSTR(name.as_ptr()),
                )
                .unwrap();
                if GetLastError() == ERROR_ALREADY_EXISTS && !restarting {
                    CloseHandle(handle).unwrap();
                    panic!("Close a real Swofty session before this mapping test");
                }
                let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, swofty::BRIDGE_SIZE);
                assert!(!view.Value.is_null());
                Self { handle, view }
            }
        }
        fn write(&self, frame: u64, producer: u64) {
            let mut bytes = *include_bytes!("../../../tests/fixtures/swofty-live-v1.bin");
            bytes[16..24].copy_from_slice(&frame.to_le_bytes());
            bytes[24..32].copy_from_slice(&producer.to_le_bytes());
            unsafe {
                let base = self.view.Value.cast::<u8>();
                let seq = &*base.add(8).cast::<AtomicU64>();
                seq.fetch_add(1, Ordering::SeqCst);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), base, 8);
                std::ptr::copy_nonoverlapping(
                    bytes.as_ptr().add(16),
                    base.add(16),
                    bytes.len() - 16,
                );
                seq.fetch_add(1, Ordering::SeqCst);
            }
        }
    }
    impl Drop for Producer {
        fn drop(&mut self) {
            unsafe {
                UnmapViewOfFile(self.view).unwrap();
                CloseHandle(self.handle).unwrap();
            }
        }
    }

    #[test]
    fn receiver_auto_detects_mapping_despite_udp_bind_error_and_recovers_after_restart() {
        // Holding this socket forces the independent UDP error path throughout the test.
        let blocker = UdpSocket::bind("127.0.0.1:0").unwrap();
        let settings = Settings {
            port: blocker.local_addr().unwrap().port(),
            ..Settings::default()
        };
        let producer = Producer::new(false);
        let receiver = Receiver::start(&settings, false, || ()).unwrap();
        let mut frame = 1;
        let pump = |producer: &Producer, frame: &mut u64, id| {
            let start = Instant::now();
            loop {
                producer.write(*frame, id);
                *frame += 1;
                thread::sleep(Duration::from_millis(20));
                let snapshot = *receiver.shared.read().unwrap();
                if snapshot.sources.active == ActiveSource::Swofty
                    && snapshot.on_track(Instant::now())
                {
                    break;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(3),
                    "Swofty mapping not detected: {:?}",
                    snapshot.sources
                );
            }
        };
        pump(&producer, &mut frame, 123);
        assert_ne!(receiver.shared.read().unwrap().socket_error, 0);
        let start = Instant::now();
        while receiver.shared.read().unwrap().on_track(Instant::now()) {
            thread::sleep(Duration::from_millis(20));
            assert!(start.elapsed() < Duration::from_secs(2));
        }
        // Allow the reader to release its stale view before a new producer creates it.
        thread::sleep(Duration::from_millis(100));
        drop(producer);
        let restarted = Producer::new(true);
        frame = 1;
        pump(&restarted, &mut frame, 987);
        receiver.source(&settings, true).unwrap();
        let start = Instant::now();
        while receiver.shared.read().unwrap().source != crate::telemetry::Connection::Demo {
            thread::sleep(Duration::from_millis(10));
            assert!(start.elapsed() < Duration::from_secs(2));
        }
        assert!(receiver.shared.read().unwrap().live_context.is_none());
    }
}

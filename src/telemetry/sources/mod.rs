//! Source ownership and fusion live on the existing receiver worker.
mod mapping;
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
    Ready,
    Busy,
    Stale,
    Invalid,
    Incompatible,
    MappingError,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct SourceDiagnostics {
    pub active: ActiveSource,
    pub analysis_active: Option<ActiveSource>,
    pub analysis_reason: AnalysisSourceReason,
    pub analysis_switches: u64,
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
    pub last_fusion_rejection: Option<FusionRejection>,
    #[serde(serialize_with = "serialize_fusion_rejection_counts")]
    pub fusion_rejection_counts: [u64; 16],
    pub mapping_error: i32,
    pub live_hz: f32,
    pub available_cars: u32,
    pub live_have: u64,
    pub session_have: u64,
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
}

impl SourceManager {
    pub fn new(now: Instant) -> Self {
        Self {
            official: FeedReader::new(swofty::OFFICIAL_NAME, swofty::OFFICIAL_SIZE, now),
            bridge: FeedReader::new(swofty::BRIDGE_NAME, swofty::BRIDGE_SIZE, now),
            live: None,
            normalized: None,
            last_frame: None,
            live_generation: 0,
            next_poll: now,
            rate_start: now,
            rate_frames: 0,
            diagnostics: SourceDiagnostics::default(),
            binding: None,
            retired_udp: None,
            alerts: AlertTracker::default(),
            alert_slots: [None; 5],
            alert_key: None,
            analysis_udp: None,
            analysis_stamp: None,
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
        let official = self.official.poll(now).map(swofty::parse_official);
        if let Some(result) = official {
            match result {
                Ok(_) => {
                    self.diagnostics.official_frames += 1;
                    self.diagnostics.official_version = Some(2);
                }
                Err(error) => self.reject(error, false, now),
            }
        }
        let mut changed = false;
        let live = self.bridge.poll(now).map(swofty::parse_live);
        if let Some(result) = live {
            match result {
                Ok(frame) => changed = self.accept(frame, now),
                Err(error) => {
                    self.reject(error, true, now);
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
            self.bridge.reject(FeedStatus::Stale, now);
            changed = true;
        }
        self.diagnostics.official = self.official.status;
        self.diagnostics.bridge = self.bridge.status;
        self.diagnostics.mapping_error = self.bridge.error;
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
        changed || previous != (self.official.status, self.bridge.status)
    }

    pub fn accept(&mut self, frame: LiveFrame, now: Instant) -> bool {
        let identity = frame.identity();
        let key = (identity, frame.frame());
        if self.last_frame == Some(key) {
            return false;
        }
        if self
            .last_frame
            .is_none_or(|(previous, _)| previous != identity)
        {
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

    fn reject(&mut self, error: FeedError, bridge: bool, now: Instant) {
        self.diagnostics.rejected += 1;
        let status = match error {
            FeedError::Version | FeedError::Size => FeedStatus::Incompatible,
            FeedError::Busy => FeedStatus::Busy,
            FeedError::Invalid => FeedStatus::Invalid,
        };
        if bridge {
            self.bridge.reject(status, now);
        } else {
            self.official.reject(status, now);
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
    if names.value.name(header.player) != Some(name) {
        return Err(FusionRejection::PlayerNameMismatch);
    }
    if names
        .value
        .names
        .iter()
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

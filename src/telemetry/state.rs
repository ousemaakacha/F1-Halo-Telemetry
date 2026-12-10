use super::{
    Aero, CarGap, CarStatus, CarTelemetry, Damage, ErsCapacity, GapReading, Header, LapHistory,
    LapTiming, Motion, Packet, Participants, RaceAlert, RaceControl, SessionData, SwoftyTrack,
    TimeTrialReading,
    alerts::AlertTracker,
    gaps::GapTracker,
    protocol::{CAR_COUNT, PACKET_SLOTS},
    time_trial::TimeTrialTracker,
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

pub const FAST_TTL: Duration = Duration::from_millis(500);
pub const DAMAGE_TTL: Duration = Duration::from_secs(2);
pub const HISTORY_TTL: Duration = Duration::from_secs(5);
pub const PARTICIPANTS_TTL: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Connection {
    #[default]
    Waiting,
    Listening,
    Live,
    Demo,
    Stale,
    BindError,
    Unsupported,
    Inactive,
    Paused,
}

impl Connection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Waiting | Self::Listening => "WAITING FOR TELEMETRY",
            Self::Live => "LIVE",
            Self::Demo => "DEMO · SIMULATED DATA",
            Self::Stale => "STALE DATA",
            Self::BindError => "UDP PORT ERROR",
            Self::Unsupported => "UNSUPPORTED FORMAT",
            Self::Inactive => "CAR INACTIVE",
            Self::Paused => "PAUSED",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Timed<T: Copy> {
    pub value: T,
    pub received: Instant,
    pub overall_frame: u32,
}

impl<T: Copy> Timed<T> {
    pub fn fresh(&self, now: Instant, ttl: Duration) -> bool {
        now.saturating_duration_since(self.received) <= ttl
    }
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct NetworkCounters {
    pub received: u64,
    pub accepted: u64,
    pub malformed: u64,
    pub unsupported: u64,
    pub reordered: u64,
    pub duplicates: u64,
    pub sessions: u64,
    pub flashbacks: u64,
    pub restarts: u64,
    pub flashback_counter_resets: u64,
    pub unclassified_counter_resets: u64,
    pub per_packet: [u64; PACKET_SLOTS],
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub enum CounterResetKind {
    FlashbackTargetMatched,
    UnclassifiedCounterReset,
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct CounterResetEvidence {
    pub kind: CounterResetKind,
    pub previous_game_time_s: f32,
    pub observed_game_time_s: f32,
    pub previous_game_frame: u32,
    pub previous_overall_frame: u32,
    pub observed_game_frame: u32,
    pub observed_overall_frame: u32,
    pub target: Option<super::protocol::Flashback>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RaceStanding {
    pub car_index: u8,
    pub position: u8,
    pub gap_ms: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct LapClock {
    pub timing: LapTiming,
    pub number: u8,
    pub pit_status: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub counter_reset: Option<Timed<CounterResetEvidence>>,
    pub sources: super::sources::SourceDiagnostics,
    pub live_context: Option<Timed<super::sources::LiveContext>>,
    /// UDP temperatures retain their own age when Live replaces the basic inputs.
    pub udp_temperatures: Option<Timed<CarTelemetry>>,
    /// Full UDP groups survive HUD fusion with their original receive clocks.
    pub udp_status: Option<Timed<CarStatus>>,
    pub setup: Option<Timed<super::protocol::CarSetup>>,
    pub motion_ex: Option<Timed<super::protocol::MotionEx>>,
    pub history_records: Option<Timed<super::protocol::HistoryRecords>>,
    pub live_position_m: Option<Timed<[f32; 3]>>,
    pub live_dynamics: Option<Timed<super::protocol::MotionDynamics>>,
    /// True only after an accepted datagram from this machine.
    pub udp_local: bool,
    pub motion: Option<Timed<Motion>>,
    pub radar_active: Option<Timed<[bool; CAR_COUNT]>>,
    pub source_epoch: u64,
    pub session_generation: u64,
    /// Latched only by an accepted EA SEND; staleness and pauses are not session ends.
    pub session_ended: bool,
    pub ers_capacity: Option<ErsCapacity>,
    pub ers_deploy_limit_joules: Option<f32>,
    pub header: Option<Header>,
    pub packet_game_time_s: [Option<f32>; PACKET_SLOTS],
    pub packet_game_frames: [Option<u32>; PACKET_SLOTS],
    pub flashback: Option<Timed<super::protocol::Flashback>>,
    pub telemetry: Option<Timed<CarTelemetry>>,
    pub status: Option<Timed<CarStatus>>,
    pub damage: Option<Timed<Damage>>,
    pub aero: Option<Timed<Aero>>,
    pub lap_status: Option<Timed<u8>>,
    pub driver_status: Option<Timed<u8>>,
    pub current_lap: Option<Timed<u8>>,
    pub lap_distance_m: Option<Timed<f32>>,
    /// Full local lap clock and validity, also outside Time Trial.
    pub lap_clock: Option<Timed<LapClock>>,
    pub lap_history: Option<Timed<LapHistory>>,
    pub time_trial: Option<Timed<TimeTrialReading>>,
    pub time_trial_reference_error: bool,
    pub gap_behind: Option<Timed<u32>>,
    pub race_gaps: Option<Timed<[Option<GapReading>; 2]>>,
    pub race_alerts: [Option<Timed<RaceAlert>>; 5],
    pub race_penalties: RaceControl,
    pub session: Option<Timed<SessionData>>,
    pub swofty_track: Option<SwoftyTrack>,
    pub formula: Option<u8>,
    pub participants: Option<u8>,
    pub driver_names: Option<Timed<Participants>>,
    pub race_position: Option<Timed<u8>>,
    pub preceding_car: Option<Timed<u8>>,
    pub following_car: Option<Timed<u8>>,
    pub source: Connection,
    pub counters: NetworkCounters,
    pub last_packet: Option<Instant>,
    pub socket_error: i32,
    pub last_parse_error: Option<super::ParseError>,
    pub last_error_packet_id: Option<u8>,
}

impl Snapshot {
    pub fn visual_tyre_compound(&self, index: u8, now: Instant) -> Option<u8> {
        self.status
            .as_ref()
            .filter(|status| self.driving(now) && status.fresh(now, FAST_TTL))?
            .value
            .visual_compounds
            .get(usize::from(index))
            .copied()
            .filter(|&value| value != u8::MAX)
    }

    pub fn participant_name(&self, index: u8, now: Instant) -> Option<&str> {
        self.driver_names
            .as_ref()
            .filter(|names| self.driving(now) && names.fresh(now, PARTICIPANTS_TTL))?
            .value
            .name(index)
    }

    pub fn connection(&self, now: Instant) -> Connection {
        if matches!(self.source, Connection::BindError | Connection::Unsupported) {
            return self.source;
        }
        if let Some(context) = self.live_context {
            if !context.fresh(now, FAST_TTL) {
                return Connection::Stale;
            }
            if context.value.visibility_available {
                if context.value.paused {
                    return Connection::Paused;
                }
                if !context.value.visible {
                    return Connection::Inactive;
                }
            } else if self.sources.active != super::sources::ActiveSource::Mixed {
                return Connection::Listening;
            }
        }
        let Some(t) = self.telemetry else {
            return self.source;
        };
        if !t.fresh(now, FAST_TTL) {
            return Connection::Stale;
        }
        if self
            .lap_status
            .is_some_and(|s| s.fresh(now, FAST_TTL) && s.value <= 1)
        {
            return Connection::Inactive;
        }
        if self
            .session
            .is_some_and(|s| s.fresh(now, DAMAGE_TTL) && s.value.paused)
            || self
                .status
                .is_some_and(|s| s.fresh(now, FAST_TTL) && s.value.paused)
        {
            return Connection::Paused;
        }
        if self.source == Connection::Demo {
            Connection::Demo
        } else {
            Connection::Live
        }
    }

    pub fn driving(&self, now: Instant) -> bool {
        matches!(self.connection(now), Connection::Live | Connection::Demo)
    }

    pub fn on_track(&self, now: Instant) -> bool {
        if let Some(context) = self.live_context.filter(|c| c.value.visibility_available) {
            return self.driving(now)
                && context.fresh(now, FAST_TTL)
                && context.value.visible
                && self.session.is_some_and(|s| {
                    s.fresh(now, DAMAGE_TTL) && (1..=18).contains(&s.value.session_type)
                })
                && self
                    .lap_status
                    .is_none_or(|s| s.fresh(now, FAST_TTL) && s.value == 2)
                && self
                    .driver_status
                    .is_none_or(|s| s.fresh(now, FAST_TTL) && (1..=4).contains(&s.value));
        }
        self.driving(now)
            && self.session.is_some_and(|s| {
                s.fresh(now, DAMAGE_TTL)
                    && (1..=18).contains(&s.value.session_type)
                    && !s.value.paused
                    && !s.value.spectating
            })
            && self
                .lap_status
                .is_some_and(|s| s.fresh(now, FAST_TTL) && s.value == 2)
            && self
                .driver_status
                .is_some_and(|s| s.fresh(now, FAST_TTL) && (1..=4).contains(&s.value))
    }

    pub fn lap_counter(&self, now: Instant) -> Option<u8> {
        if !self.on_track(now) {
            return None;
        }
        let current = self
            .current_lap
            .filter(|lap| lap.fresh(now, FAST_TTL))?
            .value;
        (current > 0).then_some(current)
    }

    pub fn current_turn(&self, now: Instant) -> Option<u8> {
        if !self.on_track(now) {
            return None;
        }
        if let Some(context) = self.live_context.filter(|c| c.fresh(now, FAST_TTL)) {
            if context.value.turn.is_some()
                || self.sources.active == super::sources::ActiveSource::Swofty
            {
                return context.value.turn;
            }
        }
        let distance = self.lap_distance_m.filter(|d| d.fresh(now, FAST_TTL))?;
        let session = self.session?.value;
        if self.swofty_track.is_some() {
            return None;
        }
        super::turns::at_distance(session.track_id, session.track_length_m, distance.value)
    }

    pub fn current_corner(&self, now: Instant) -> Option<(u8, Option<&'static str>)> {
        let turn = self.current_turn(now)?;
        if self.live_context.is_some_and(|c| c.value.turn.is_some()) {
            return Some((turn, None));
        }
        let session = self.session?.value;
        super::turns::in_corner(
            session.track_id,
            session.track_length_m,
            self.lap_distance_m?.value,
        )
    }

    pub fn pending_penalties(&self, now: Instant) -> Option<RaceControl> {
        let control = self.race_penalties;
        (self.on_track(now)
            && self.session.is_some_and(|s| s.value.session_type != 18)
            && (control.penalty_seconds > 0 || control.drive_through > 0 || control.stop_go > 0))
            .then_some(control)
    }

    pub fn lap_delta_ms(&self, now: Instant) -> Option<i64> {
        let history = self.lap_history?;
        if !self.driving(now)
            || !history.fresh(now, HISTORY_TTL)
            || self.current_lap.is_some_and(|lap| {
                lap.value == 0 || lap.value.saturating_sub(1) != history.value.completed_laps
            })
        {
            return None;
        }
        history.value.delta_ms()
    }

    pub fn gap_behind_ms(&self, now: Instant) -> Option<u32> {
        self.gap_behind
            .filter(|gap| self.driving(now) && gap.fresh(now, FAST_TTL))
            .map(|gap| gap.value)
    }

    pub fn race_gaps(&self, now: Instant) -> [Option<GapReading>; 2] {
        self.race_gaps
            .filter(|gaps| self.on_track(now) && gaps.fresh(now, FAST_TTL))
            .map_or([None; 2], |gaps| gaps.value)
    }

    pub fn race_opponents(&self, now: Instant) -> [Option<CarGap>; 2] {
        let gaps = self.race_gaps(now);
        let cars = [self.preceding_car, self.following_car];
        std::array::from_fn(|i| {
            Some(CarGap {
                car_index: cars[i].filter(|car| car.fresh(now, FAST_TTL))?.value,
                millis: gaps[i]?.millis,
            })
        })
    }

    pub fn race_standings(&self, now: Instant) -> [Option<RaceStanding>; 2] {
        let max_position = if self.live_context.is_some() {
            super::sources::swofty::LIVE_CARS as u8
        } else {
            CAR_COUNT as u8
        };
        let Some(position) = self.race_position.filter(|position| {
            self.on_track(now)
                && position.fresh(now, FAST_TTL)
                && (1..=max_position).contains(&position.value)
        }) else {
            return [None; 2];
        };
        let cars = [self.preceding_car, self.following_car];
        let gaps = self.race_gaps(now);
        std::array::from_fn(|i| {
            let leader = i == 0 && position.value == 1;
            let car_index = if leader {
                self.header?.player
            } else {
                cars[i].filter(|car| car.fresh(now, FAST_TTL))?.value
            };
            Some(RaceStanding {
                car_index,
                position: if leader {
                    1
                } else if i == 0 {
                    position.value - 1
                } else {
                    position.value + 1
                },
                gap_ms: if leader {
                    None
                } else {
                    gaps[i].map(|gap| gap.millis)
                },
            })
        })
    }

    pub fn time_trial(&self, now: Instant) -> Option<TimeTrialReading> {
        self.time_trial
            .filter(|reading| self.on_track(now) && reading.fresh(now, FAST_TTL))
            .map(|reading| reading.value)
    }

    pub fn freshness_mask(&self, now: Instant) -> u32 {
        (self.driving(now) as u32)
            | ((self.status.is_some_and(|x| x.fresh(now, FAST_TTL)) as u32) << 1)
            | ((self.damage.is_some_and(|x| x.fresh(now, DAMAGE_TTL)) as u32) << 2)
            | ((self.aero.is_some_and(|x| x.fresh(now, FAST_TTL)) as u32) << 3)
            | ((self.connection(now) as u32) << 4)
            | ((self.lap_history.is_some_and(|x| x.fresh(now, HISTORY_TTL)) as u32) << 8)
            | ((self.gap_behind.is_some_and(|x| x.fresh(now, FAST_TTL)) as u32) << 9)
            | ((self.race_gaps.is_some_and(|x| x.fresh(now, FAST_TTL)) as u32) << 10)
            | (u32::from(self.race_alert(now).map_or(0, |alert| alert.value.code())) << 11)
            | ((self.time_trial(now).is_some() as u32) << 16)
            | ((self.motion.is_some_and(|v| v.fresh(now, FAST_TTL)) as u32) << 17)
            | ((self.radar_active.is_some_and(|v| v.fresh(now, FAST_TTL)) as u32) << 18)
            | ((self
                .driver_names
                .is_some_and(|v| v.fresh(now, PARTICIPANTS_TTL)) as u32)
                << 19)
            | ((self.current_corner(now).is_some() as u32) << 20)
    }

    pub fn tyre_temperature(&self, wheel: usize, inner: bool, now: Instant) -> Option<u8> {
        if !self.driving(now) {
            return None;
        }
        let telemetry = if self.live_context.is_some() {
            self.udp_temperatures
        } else {
            self.telemetry
        }?;
        let value = telemetry.fresh(now, FAST_TTL).then_some(telemetry.value)?;
        (if inner {
            value.inner_c
        } else {
            value.surface_c
        })
        .get(wheel)
        .copied()
    }
}

pub fn serial_newer(new: u32, old: u32) -> bool {
    let distance = new.wrapping_sub(old);
    distance != 0 && distance < 0x8000_0000
}

#[derive(Default)]
pub struct TelemetryState {
    pub snapshot: Snapshot,
    sequence: [Option<u32>; PACKET_SLOTS],
    high: Option<Header>,
    boundary: Option<u32>,
    retired: [Option<u64>; 8],
    retired_next: usize,
    ended: bool,
    gap_trackers: [GapTracker; 2],
    alert_tracker: AlertTracker,
    time_trial_tracker: TimeTrialTracker,
    race_order: Option<Timed<[u8; CAR_COUNT]>>,
    race_laps: [u8; CAR_COUNT],
    pending_race_order: Option<Timed<[u8; CAR_COUNT]>>,
}

impl TelemetryState {
    pub fn with_time_trial_references(directory: PathBuf) -> Self {
        Self {
            time_trial_tracker: TimeTrialTracker::with_references(directory),
            ..Self::default()
        }
    }

    pub fn invalidate_time_trial(&mut self) {
        self.time_trial_tracker.interrupt();
        self.snapshot.time_trial = None;
    }

    pub fn invalidate_race_alerts(&mut self, packet_id: u8) {
        self.alert_tracker
            .invalidate(packet_id, &mut self.snapshot.race_alerts);
    }

    pub fn invalidate_race_gaps(&mut self) {
        self.snapshot.race_gaps = None;
        self.snapshot.preceding_car = None;
        self.snapshot.following_car = None;
        self.gap_trackers = Default::default();
        self.race_order = None;
        self.race_laps = [0; CAR_COUNT];
        self.pending_race_order = None;
    }

    fn update_race_order(
        &mut self,
        positions: [u8; CAR_COUNT],
        position: u8,
        gaps: [Option<CarGap>; 2],
        h: Header,
        now: Instant,
    ) {
        let cars = std::array::from_fn::<_, 2, _>(|i| {
            let target = if i == 0 {
                position.checked_sub(1)?
            } else {
                position.checked_add(1)?
            };
            if !(1..=CAR_COUNT as u8).contains(&target) {
                return None;
            }
            let mut matches = positions
                .iter()
                .enumerate()
                .filter(|&(index, &rank)| index != usize::from(h.player) && rank == target);
            let (index, _) = matches.next()?;
            matches.next().is_none().then_some(index as u8)
        });
        let timed = |value| Timed {
            value,
            received: now,
            overall_frame: h.overall_frame,
        };
        self.snapshot.race_position = Some(timed(position));
        self.snapshot.preceding_car = cars[0].map(timed);
        self.snapshot.following_car = cars[1].map(timed);
        self.snapshot.race_gaps = Some(Timed {
            value: std::array::from_fn(|i| {
                let gap = gaps[i].filter(|gap| Some(gap.car_index) == cars[i]);
                self.gap_trackers[i].update(gap, h.session_time, now)
            }),
            received: now,
            overall_frame: h.overall_frame,
        });
        self.race_order = Some(Timed {
            value: positions,
            received: now,
            overall_frame: h.overall_frame,
        });
    }

    fn overtake(&mut self, h: Header, passing: u8, passed: u8, now: Instant) -> bool {
        if self.ended
            || !self.snapshot.on_track(now)
            || self
                .high
                .is_some_and(|high| high.session_time - h.session_time > FAST_TTL.as_secs_f32())
        {
            return false;
        }
        let Some(order) = self.race_order.filter(|order| order.fresh(now, FAST_TTL)) else {
            return false;
        };
        let mut positions = order.value;
        let (Some(&a), Some(&b)) = (
            positions.get(usize::from(passing)),
            positions.get(usize::from(passed)),
        ) else {
            return false;
        };
        // Lapping another car must not change the race classification.
        if !(1..CAR_COUNT as u8).contains(&b)
            || self.race_laps[usize::from(passing)] == 0
            || self.race_laps[usize::from(passing)] != self.race_laps[usize::from(passed)]
            || a != b + 1
            || positions.iter().filter(|&&rank| rank == a).count() != 1
            || positions.iter().filter(|&&rank| rank == b).count() != 1
        {
            return false;
        }
        positions.swap(usize::from(passing), usize::from(passed));
        self.pending_race_order = Some(Timed {
            value: positions,
            received: now,
            overall_frame: h.overall_frame,
        });
        self.update_race_order(
            positions,
            positions[usize::from(h.player)],
            [None; 2],
            h,
            now,
        );
        self.snapshot.gap_behind = None;
        true
    }

    fn clear_values(&mut self) {
        self.snapshot.session_ended = false;
        self.snapshot.udp_local = false;
        self.snapshot.udp_status = None;
        self.snapshot.udp_temperatures = None;
        self.snapshot.setup = None;
        self.snapshot.motion_ex = None;
        self.snapshot.history_records = None;
        self.snapshot.live_position_m = None;
        self.snapshot.live_dynamics = None;
        self.snapshot.motion = None;
        self.snapshot.radar_active = None;
        self.time_trial_tracker.reset();
        self.snapshot.time_trial = None;
        self.snapshot.time_trial_reference_error = false;
        self.invalidate_race_gaps();
        self.snapshot.race_alerts = [None; 5];
        self.snapshot.race_penalties = RaceControl::default();
        self.alert_tracker = AlertTracker::default();
        self.snapshot.ers_capacity = None;
        self.snapshot.ers_deploy_limit_joules = None;
        self.snapshot.telemetry = None;
        self.snapshot.status = None;
        self.snapshot.damage = None;
        self.snapshot.aero = None;
        self.snapshot.lap_status = None;
        self.snapshot.driver_status = None;
        self.snapshot.current_lap = None;
        self.snapshot.lap_distance_m = None;
        self.snapshot.lap_clock = None;
        self.snapshot.lap_history = None;
        self.snapshot.gap_behind = None;
        self.snapshot.session = None;
        self.snapshot.swofty_track = None;
        self.snapshot.formula = None;
        self.snapshot.participants = None;
        self.snapshot.driver_names = None;
        self.snapshot.race_position = None;
        self.sequence = [None; PACKET_SLOTS];
        self.snapshot.packet_game_time_s = [None; PACKET_SLOTS];
        self.snapshot.packet_game_frames = [None; PACKET_SLOTS];
        self.snapshot.flashback = None;
        self.snapshot.counter_reset = None;
    }

    pub fn apply(&mut self, packet: Packet, now: Instant) -> bool {
        if matches!(packet, Packet::Ignored(_)) {
            return false;
        }
        let h = packet.header();
        let old = self.high;
        if matches!(packet, Packet::SwoftyTrack(..))
            && old.is_some_and(|v| v.session_uid == h.session_uid && v.format == h.format)
            && self
                .snapshot
                .session
                .is_some_and(|s| serial_newer(s.overall_frame, h.overall_frame))
        {
            self.snapshot.counters.reordered += 1;
            return false;
        }
        if matches!(packet, Packet::Event(_, code) if &code == b"SSTA" || &code == b"SEND")
            && old.is_some_and(|v| {
                v.session_uid == h.session_uid && serial_newer(v.overall_frame, h.overall_frame)
            })
        {
            self.snapshot.counters.reordered += 1;
            return false;
        }
        let session_changed = old.is_none_or(|v| {
            v.session_uid != h.session_uid || v.player != h.player || v.format != h.format
        });
        if session_changed {
            if self.retired.contains(&Some(h.session_uid)) {
                self.snapshot.counters.reordered += 1;
                return false;
            }
            if let Some(old) = old.filter(|v| v.session_uid != h.session_uid) {
                self.retired[self.retired_next] = Some(old.session_uid);
                self.retired_next = (self.retired_next + 1) % self.retired.len();
            }
            self.clear_values();
            self.snapshot.session_generation = self.snapshot.session_generation.wrapping_add(1);
            self.boundary = None;
            self.high = None;
            self.ended = false;
            self.snapshot.counters.sessions += 1;
        } else if let Some(old) = old {
            // A duplicate FLBK must not renew its age or become another rollback after counters reset.
            if let Packet::Flashback(_, target) = packet {
                if self
                    .snapshot
                    .flashback
                    .is_some_and(|v| v.overall_frame == h.overall_frame && v.value == target)
                {
                    self.snapshot.counters.duplicates += 1;
                    return false;
                }
            }
            let reset_target = self.snapshot.flashback.filter(|target| {
                target.fresh(now, HISTORY_TTL)
                    && target.value.frame <= old.frame
                    && target.value.session_time + 0.001 < old.session_time
                    && h.session_time >= target.value.session_time
                    && h.session_time - target.value.session_time <= FAST_TTL.as_secs_f32()
                    && h.frame < old.frame
                    && h.overall_frame < old.overall_frame
            });
            let restarted = self
                .snapshot
                .last_packet
                .is_some_and(|t| now.saturating_duration_since(t) > DAMAGE_TTL)
                && h.overall_frame < old.overall_frame
                && h.session_time < old.session_time;
            if let Some(target) = reset_target {
                let tracker = std::mem::take(&mut self.time_trial_tracker);
                let track = self.snapshot.swofty_track;
                self.clear_values();
                self.time_trial_tracker = tracker;
                self.snapshot.swofty_track = track;
                self.snapshot.flashback = Some(target);
                self.invalidate_time_trial();
                self.high = None;
                self.boundary = Some(h.overall_frame);
                self.ended = false;
                self.snapshot.counters.flashbacks += 1;
                self.snapshot.counters.flashback_counter_resets += 1;
                self.snapshot.counter_reset = Some(Timed {
                    value: CounterResetEvidence {
                        kind: CounterResetKind::FlashbackTargetMatched,
                        previous_game_time_s: old.session_time,
                        observed_game_time_s: h.session_time,
                        previous_game_frame: old.frame,
                        previous_overall_frame: old.overall_frame,
                        observed_game_frame: h.frame,
                        observed_overall_frame: h.overall_frame,
                        target: Some(target.value),
                    },
                    received: now,
                    overall_frame: h.overall_frame,
                });
            } else if restarted {
                self.clear_values();
                self.snapshot.session_generation = self.snapshot.session_generation.wrapping_add(1);
                self.high = None;
                self.boundary = None;
                self.ended = false;
                self.snapshot.counters.restarts += 1;
                self.snapshot.counters.unclassified_counter_resets += 1;
                // Legacy restarts is a silence/counter heuristic, not evidence of the user's action.
                self.snapshot.counter_reset = Some(Timed {
                    value: CounterResetEvidence {
                        kind: CounterResetKind::UnclassifiedCounterReset,
                        previous_game_time_s: old.session_time,
                        observed_game_time_s: h.session_time,
                        previous_game_frame: old.frame,
                        previous_overall_frame: old.overall_frame,
                        observed_game_frame: h.frame,
                        observed_overall_frame: h.overall_frame,
                        target: None,
                    },
                    received: now,
                    overall_frame: h.overall_frame,
                });
            } else if serial_newer(h.overall_frame, old.overall_frame)
                && h.session_time + 0.001 < old.session_time
                && h.frame < old.frame
            {
                // A rewind interrupts the active trace, not completed reference laps.
                let time_trial_tracker = std::mem::take(&mut self.time_trial_tracker);
                let swofty_track = self.snapshot.swofty_track;
                let flashback = self.snapshot.flashback;
                self.clear_values();
                self.snapshot.flashback = flashback;
                self.time_trial_tracker = time_trial_tracker;
                self.snapshot.swofty_track = swofty_track;
                self.invalidate_time_trial();
                self.boundary = Some(h.overall_frame);
                self.snapshot.counters.flashbacks += 1;
            }
        }
        if self
            .boundary
            .is_some_and(|b| h.overall_frame != b && !serial_newer(h.overall_frame, b))
        {
            self.snapshot.counters.reordered += 1;
            return false;
        }
        let id = if h.packet_id == 200 {
            17
        } else {
            h.packet_id as usize
        };
        if let Some(previous) = self.sequence[id] {
            if h.overall_frame == previous {
                self.snapshot.counters.duplicates += 1;
                if let Packet::Flashback(_, target) = packet {
                    if !self.ended
                        && self
                            .high
                            .is_none_or(|v| !serial_newer(v.overall_frame, h.overall_frame))
                        && self
                            .snapshot
                            .flashback
                            .is_none_or(|v| v.overall_frame != h.overall_frame || v.value != target)
                    {
                        self.snapshot.flashback = Some(Timed {
                            value: target,
                            received: now,
                            overall_frame: h.overall_frame,
                        });
                        return true;
                    }
                }
                if let Packet::Overtake(_, passing, passed) = packet {
                    return self.overtake(h, passing, passed, now);
                }
                // Different event codes can share a frame; deduplicate new notices separately.
                if let Packet::Event(_, code) = packet {
                    if !self.ended
                        && self.snapshot.on_track(now)
                        && !self
                            .high
                            .is_some_and(|v| serial_newer(v.overall_frame, h.overall_frame))
                    {
                        return self.alert_tracker.event(
                            code,
                            h,
                            now,
                            &mut self.snapshot.race_alerts,
                        );
                    }
                }
                return false;
            }
            if !serial_newer(h.overall_frame, previous) {
                self.snapshot.counters.reordered += 1;
                return false;
            }
        }
        self.sequence[id] = Some(h.overall_frame);
        self.snapshot.packet_game_time_s[id] = Some(h.session_time);
        self.snapshot.packet_game_frames[id] = Some(h.frame);
        if self
            .high
            .is_none_or(|v| serial_newer(h.overall_frame, v.overall_frame))
        {
            self.high = Some(h);
        }
        self.snapshot.header = self.high;
        self.snapshot.last_packet = Some(now);
        self.snapshot.counters.accepted += 1;
        self.snapshot.counters.per_packet[id] += 1;
        self.snapshot.source = Connection::Listening;
        macro_rules! timed {
            ($v:expr) => {
                Some(Timed {
                    value: $v,
                    received: now,
                    overall_frame: h.overall_frame,
                })
            };
        }
        let alert_lag = self
            .high
            .map_or(0.0, |v| (v.session_time - h.session_time).max(0.0));
        match packet {
            Packet::Motion(_, v) if !self.ended && alert_lag <= FAST_TTL.as_secs_f32() => {
                self.snapshot.motion = timed!(v)
            }
            Packet::Telemetry(_, v) if !self.ended => self.snapshot.telemetry = timed!(v),
            Packet::Setup(_, v) if !self.ended => self.snapshot.setup = timed!(v),
            Packet::MotionEx(_, v) if !self.ended && alert_lag <= FAST_TTL.as_secs_f32() => {
                self.snapshot.motion_ex = timed!(v)
            }
            Packet::Status(_, v) => {
                self.snapshot.status = timed!(v);
                if alert_lag <= FAST_TTL.as_secs_f32() {
                    self.alert_tracker.flag(
                        v.fia_flag,
                        now,
                        h.overall_frame,
                        &mut self.snapshot.race_alerts,
                    );
                } else {
                    self.invalidate_race_alerts(7);
                }
            }
            Packet::Damage(_, v) => self.snapshot.damage = timed!(v),
            Packet::Aero(_, v) => self.snapshot.aero = timed!(v),
            Packet::Session(_, session) => {
                if self.snapshot.session.is_some_and(|previous| {
                    previous.value.track_id != session.track_id
                        || previous.value.track_length_m != session.track_length_m
                        || previous.value.session_type != session.session_type
                }) {
                    self.snapshot.lap_distance_m = None;
                    self.snapshot.lap_clock = None;
                    self.snapshot.swofty_track = None;
                    self.time_trial_tracker.reset();
                    self.snapshot.time_trial = None;
                    self.snapshot.lap_history = None;
                    self.snapshot.history_records = None;
                    self.snapshot.race_penalties = RaceControl::default();
                }
                self.snapshot.session = timed!(session);
                self.snapshot.formula = Some(session.formula);
                if alert_lag <= DAMAGE_TTL.as_secs_f32() {
                    self.alert_tracker.safety(
                        session.safety_car,
                        now,
                        h.overall_frame,
                        &mut self.snapshot.race_alerts,
                    );
                } else {
                    self.invalidate_race_alerts(1);
                }
            }
            Packet::Lap(_, lap) if !self.ended => {
                self.snapshot.lap_clock = lap
                    .timing
                    .filter(|_| alert_lag <= FAST_TTL.as_secs_f32())
                    .map(|timing| Timed {
                        value: LapClock {
                            timing,
                            number: lap.current_lap,
                            pit_status: lap.pit_status,
                        },
                        received: now,
                        overall_frame: h.overall_frame,
                    });
                self.snapshot.radar_active = if alert_lag <= FAST_TTL.as_secs_f32() {
                    timed!(lap.radar_active)
                } else {
                    None
                };
                self.snapshot.lap_distance_m = lap
                    .distance_m
                    .filter(|_| lap.pit_status == 0 && alert_lag <= FAST_TTL.as_secs_f32())
                    .map(|value| Timed {
                        value,
                        received: now,
                        overall_frame: h.overall_frame,
                    });
                if let Some(session) = self.snapshot.session.filter(|session| {
                    alert_lag <= FAST_TTL.as_secs_f32()
                        && session.fresh(now, DAMAGE_TTL)
                        && !session.value.paused
                        && !session.value.spectating
                }) {
                    self.time_trial_tracker.context(&self.snapshot);
                    self.snapshot.time_trial = self
                        .time_trial_tracker
                        .update(lap, session.value.track_length_m, now)
                        .map(|value| Timed {
                            value,
                            received: now,
                            overall_frame: h.overall_frame,
                        });
                } else {
                    self.invalidate_time_trial();
                }
                let pending = self.pending_race_order.filter(|pending| {
                    pending.fresh(now, FAST_TTL) && pending.value != lap.race_positions
                });
                self.pending_race_order = pending;
                self.race_laps = lap.race_laps;
                let positions = pending.map_or(lap.race_positions, |pending| pending.value);
                let position = if pending.is_some() {
                    positions[usize::from(h.player)]
                } else {
                    lap.position
                };
                self.update_race_order(positions, position, lap.race_gaps, h, now);
                self.snapshot.lap_status = timed!(lap.result_status);
                self.snapshot.driver_status = timed!(lap.driver_status);
                self.snapshot.current_lap = timed!(lap.current_lap);
                let rear_gap = lap.gap_behind_ms.filter(|_| {
                    pending.is_none()
                        || lap.race_gaps[1].map(|gap| gap.car_index)
                            == self.snapshot.following_car.map(|car| car.value)
                });
                self.snapshot.gap_behind = rear_gap.map(|gap| Timed {
                    value: gap,
                    received: now,
                    overall_frame: h.overall_frame,
                });
                if alert_lag <= FAST_TTL.as_secs_f32() {
                    // Lap Data is authoritative, including penalties served or removed during SC.
                    self.snapshot.race_penalties = lap.race_control;
                    self.alert_tracker.control(
                        lap.race_control,
                        now,
                        h.overall_frame,
                        &mut self.snapshot.race_alerts,
                    );
                } else {
                    self.invalidate_race_alerts(2);
                }
            }
            Packet::History(_, history) if !self.ended => {
                self.time_trial_tracker.history(history);
                self.snapshot.lap_history = timed!(history)
            }
            Packet::HistoryRecords(_, history, records) if !self.ended => {
                self.time_trial_tracker.history(history);
                self.snapshot.lap_history = timed!(history);
                self.snapshot.history_records = timed!(records);
            }
            Packet::Participants(_, names) => {
                self.snapshot.participants = Some(names.active_cars);
                self.snapshot.driver_names = timed!(names);
            }
            Packet::SwoftyTrack(_, track) if !self.ended => {
                if self.snapshot.swofty_track != Some(track) {
                    self.time_trial_tracker.reset();
                    self.snapshot.time_trial = None;
                    self.snapshot.lap_history = None;
                    self.snapshot.history_records = None;
                    self.snapshot.lap_distance_m = None;
                    self.snapshot.lap_clock = None;
                }
                self.snapshot.swofty_track = Some(track);
            }
            Packet::Overtake(_, passing, passed) => {
                self.overtake(h, passing, passed, now);
            }
            Packet::Flashback(_, target) => {
                if !self.ended {
                    self.snapshot.flashback = timed!(target);
                }
            }
            Packet::Event(_, code) => match &code {
                b"SEND" => {
                    self.clear_values();
                    self.snapshot.session_ended = true;
                    self.snapshot.session_generation =
                        self.snapshot.session_generation.wrapping_add(1);
                    self.sequence[id] = Some(h.overall_frame);
                    self.ended = true;
                }
                b"SSTA" => {
                    self.clear_values();
                    self.snapshot.session_generation =
                        self.snapshot.session_generation.wrapping_add(1);
                    self.sequence[id] = Some(h.overall_frame);
                    self.ended = false;
                }
                // Header rollback is authoritative; a delayed FLBK event must not clear new data twice.
                _ => {
                    if !self.ended
                        && self.snapshot.on_track(now)
                        && !self
                            .high
                            .is_some_and(|v| serial_newer(v.overall_frame, h.overall_frame))
                    {
                        self.alert_tracker
                            .event(code, h, now, &mut self.snapshot.race_alerts);
                    }
                }
            },
            _ => (),
        }
        self.snapshot.time_trial_reference_error = self.time_trial_tracker.reference_error;
        if !self.snapshot.on_track(now) {
            self.invalidate_race_gaps();
            self.alert_tracker.inactive(&mut self.snapshot.race_alerts);
        }
        true
    }
}

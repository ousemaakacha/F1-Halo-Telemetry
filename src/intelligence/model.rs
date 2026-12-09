use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Source {
    Udp,
    Swofty,
    Mixed,
    Demo,
    Synthetic,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Identity {
    pub source: Source,
    pub source_epoch: u64,
    pub session_uid: u64,
    pub generation: u64,
    pub timeline: u64,
    pub car: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Context {
    pub identity: Identity,
    pub format: Option<u16>,
    pub game_year: Option<u8>,
    pub track_id: Option<i8>,
    pub track_length_m: Option<f64>,
    pub mod_track: Option<String>,
    pub session_type: Option<u8>,
    pub formula: Option<u8>,
    pub team_id: Option<u16>,
    pub compound: Option<u8>,
}

impl Context {
    pub(crate) fn same_game_session(&self, observed: &Self) -> bool {
        let mut identity = observed.identity.clone();
        // A flashback changes the analytical branch within the same game session.
        identity.timeline = self.identity.timeline;
        // Auxiliary Live availability does not change the authoritative EA timing identity.
        if matches!(
            (self.identity.source, identity.source),
            (Source::Udp, Source::Mixed) | (Source::Mixed, Source::Udp)
        ) && matches!(self.format, Some(2025 | 2026))
            && self.format == observed.format
        {
            identity.source = self.identity.source;
        }
        self.identity == identity
            && self.format.zip(observed.format).is_none_or(|(a, b)| a == b)
            && self
                .game_year
                .zip(observed.game_year)
                .is_none_or(|(a, b)| a == b)
    }

    pub(crate) fn conflicts_with(&self, observed: &Self) -> bool {
        fn changed<T: PartialEq>(old: &Option<T>, new: &Option<T>) -> bool {
            old.as_ref()
                .zip(new.as_ref())
                .is_some_and(|(old, new)| old != new)
        }
        !self.same_game_session(observed)
            || changed(&self.format, &observed.format)
            || changed(&self.game_year, &observed.game_year)
            || changed(&self.track_id, &observed.track_id)
            || changed(&self.track_length_m, &observed.track_length_m)
            || changed(&self.mod_track, &observed.mod_track)
            || (self.mod_track.is_some()
                && observed.mod_track.is_none()
                && observed.track_id.is_some())
            || (self.mod_track.is_none() && self.track_id.is_some() && observed.mod_track.is_some())
            || changed(&self.session_type, &observed.session_type)
            || changed(&self.formula, &observed.formula)
            || changed(&self.team_id, &observed.team_id)
            || changed(&self.compound, &observed.compound)
    }

    /// Session descriptors retain learned identity; frame channels still express current availability.
    pub(crate) fn enrich(&mut self, observed: &Self) {
        self.format = self.format.or(observed.format);
        self.game_year = self.game_year.or(observed.game_year);
        self.track_id = self.track_id.or(observed.track_id);
        self.track_length_m = self.track_length_m.or(observed.track_length_m);
        if self.mod_track.is_none() {
            self.mod_track.clone_from(&observed.mod_track);
        }
        self.session_type = self.session_type.or(observed.session_type);
        self.formula = self.formula.or(observed.formula);
        self.team_id = self.team_id.or(observed.team_id);
        self.compound = self.compound.or(observed.compound);
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Channel<T> {
    pub value: T,
    pub source: Source,
    pub frame: u32,
    pub age_us: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct LapProgress {
    pub number: u8,
    pub distance_m: f64,
    pub elapsed_ms: u32,
    pub previous_ms: u32,
    pub invalid: bool,
    pub pit: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Inputs {
    pub speed_mps: f64,
    pub throttle: f64,
    pub brake: f64,
    pub gear: i8,
    pub rpm: u16,
}

/// Additive v2 channels. A group exists only when its source exports the fields.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Extensions {
    #[serde(default)]
    pub routing: Option<AnalysisRoute>,
    #[serde(default)]
    pub network_game: Option<Channel<bool>>,
    #[serde(default)]
    pub telemetry_public: Option<Channel<[Option<bool>; 24]>>,
    #[serde(default)]
    pub pause: Option<Channel<bool>>,
    #[serde(default)]
    pub flashback: Option<Channel<Flashback>>,
    /// EA Lap Data frame identifier, which can rewind; Channel.frame remains overallFrameIdentifier.
    #[serde(default)]
    pub lap_game_frame: Option<u32>,
    #[serde(default)]
    pub lap_activity: Option<Channel<LapActivity>>,
    pub steering: Option<Channel<f64>>,
    pub dynamics: Option<Channel<Dynamics>>,
    pub wheels: Option<Channel<Wheels>>,
    pub tyres: Option<Channel<Tyres>>,
    pub tyre_state: Option<Channel<Tyres>>,
    pub tyre_wear_pct: Option<Channel<[f64; 4]>>,
    pub resources: Option<Channel<Resources>>,
    pub setup: Option<Channel<Setup>>,
    pub conditions: Option<Channel<Conditions>>,
    pub history: Option<Channel<Vec<HistoryLap>>>,
    pub udp_packet_game_time_s: [Option<f64>; 18],
}

/// Adapter capabilities are declarations, not confirmation of any particular lap.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AnalysisRoute {
    pub hud_source: Option<Source>,
    pub timing_source: Source,
    pub retained_ea_context: bool,
    pub game_clock_supported: bool,
    pub stable_track_identity_supported: bool,
    pub lap_history_supported: bool,
    pub flashback_target_supported: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Flashback {
    pub frame: u32,
    pub game_time_s: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LapActivity {
    pub driver_status: u8,
    pub result_status: u8,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Dynamics {
    pub velocity_world_mps: Option<[f64; 3]>,
    /// X lateral, Y vertical, Z longitudinal, in g; unavailable if scaling is unproven.
    pub acceleration_g: Option<[f64; 3]>,
    pub acceleration_quantized_native: Option<[i16; 3]>,
    /// Yaw, pitch, roll; radians. Not a derived heading from the driven line.
    pub orientation_rad: Option<[f64; 3]>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Wheels {
    /// EA labels these as wheel speed without specifying units; never assume m/s or rad/s.
    pub speed_native: [f64; 4],
    pub slip_ratio: [f64; 4],
    pub slip_angle_rad: [f64; 4],
    pub angular_velocity_rad_s: [f64; 3],
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Tyres {
    pub surface_c: Option<[f64; 4]>,
    pub inner_c: Option<[f64; 4]>,
    pub pressure_psi: Option<[f64; 4]>,
    pub actual_compound: Option<u8>,
    pub visual_compound: Option<u8>,
    pub age_laps: Option<u8>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Resources {
    pub fuel_kg: Option<f64>,
    pub fuel_capacity_kg: Option<f64>,
    pub ers_store_j: Option<f64>,
    pub ers_deployed_lap_j: Option<f64>,
    pub ers_harvested_lap_j: Option<f64>,
    pub traction_control: Option<u8>,
    pub abs: Option<bool>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Setup {
    pub wings: [u8; 2],
    pub differential_pct: [u8; 2],
    pub camber_deg: [f64; 2],
    pub toe_deg: [f64; 2],
    pub suspension: [u8; 2],
    pub anti_roll_bars: [u8; 2],
    pub ride_height: [u8; 2],
    pub brake_pressure_pct: u8,
    pub brake_bias_pct: u8,
    pub engine_braking_pct: u8,
    pub tyre_pressure_psi: [f64; 4],
    pub ballast: u8,
    pub fuel_load_kg: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Conditions {
    pub weather: Option<u8>,
    pub track_temperature_c: Option<i8>,
    pub air_temperature_c: Option<i8>,
    pub paused: bool,
    pub spectating: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct HistoryLap {
    pub number: u8,
    pub total_ms: u32,
    pub valid: bool,
}

/// Normalized observations only. Algorithms below this boundary never read UDP.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Frame {
    pub captured_us: u64,
    pub context: Context,
    pub game_time_s: Option<f64>,
    pub driving: bool,
    pub caution: Option<bool>,
    pub lap: Option<Channel<LapProgress>>,
    pub inputs: Option<Channel<Inputs>>,
    pub position_m: Option<Channel<[f64; 3]>>,
    #[serde(default)]
    pub extra: Extensions,
    /// A loss at the bounded queue invalidates the active lap during replay too.
    pub discontinuity: bool,
    /// Deferred until the next observable frame so live and replay see the same interruption.
    #[serde(default)]
    pub missing_source_context: bool,
}

impl Frame {
    /// Privacy policy only: Some(false) never proves that a physical channel was received.
    pub fn private_telemetry_restricted(&self, car: u8) -> Option<bool> {
        if !matches!(self.context.identity.source, Source::Udp | Source::Mixed) || car >= 24 {
            return None;
        }
        if car == self.context.identity.car {
            return Some(false);
        }
        let network = self.extra.network_game.filter(|v| {
            v.source == Source::Udp && v.age_us <= 2_000_000 && v.age_us <= self.captured_us
        })?;
        if !network.value {
            return Some(false);
        }
        let permissions = self.extra.telemetry_public.filter(|v| {
            v.source == Source::Udp && v.age_us <= 10_000_000 && v.age_us <= self.captured_us
        })?;
        permissions.value[usize::from(car)].map(|public| !public)
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let context = &self.context;
        if context.identity.car >= 32
            || context
                .track_length_m
                .is_some_and(|v| !v.is_finite() || !(1.0..=100_000.0).contains(&v))
            || context.format.is_some_and(|v| !matches!(v, 2025 | 2026))
            || context.mod_track.as_ref().is_some_and(|v| {
                v.trim().is_empty() || v.len() > 160 || v.chars().any(char::is_control)
            })
            || context.track_id.is_some_and(|v| v < 0)
            || context.session_type.is_some_and(|v| !(1..=18).contains(&v))
            || self.game_time_s.is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            return Err("invalid normalized context");
        }
        if let Some(lap) = self.lap {
            let value = lap.value;
            if value.number == 0
                || !value.distance_m.is_finite()
                || !(-10_000.0..=100_000.0).contains(&value.distance_m)
                || context
                    .track_length_m
                    // Session length is whole metres; preserve fractional distance beyond it.
                    .is_some_and(|length| value.distance_m >= length + 1.0)
                || lap.age_us > self.captured_us
            {
                return Err("invalid normalized lap");
            }
        }
        if let Some(inputs) = self.inputs {
            let value = inputs.value;
            if !value.speed_mps.is_finite()
                || !(0.0..=200.0).contains(&value.speed_mps)
                || !value.throttle.is_finite()
                || !(0.0..=1.0).contains(&value.throttle)
                || !value.brake.is_finite()
                || !(0.0..=1.0).contains(&value.brake)
                || !(-1..=8).contains(&value.gear)
                || inputs.age_us > self.captured_us
            {
                return Err("invalid normalized inputs");
            }
        }
        if self.position_m.is_some_and(|position| {
            position.age_us > self.captured_us
                || position
                    .value
                    .iter()
                    .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
        }) {
            return Err("invalid normalized position");
        }
        self.extra.validate(self.captured_us)?;
        Ok(())
    }
}

impl Extensions {
    fn validate(&self, captured_us: u64) -> Result<(), &'static str> {
        fn fresh<T>(channel: &Option<Channel<T>>, now: u64) -> bool {
            channel.as_ref().is_none_or(|v| v.age_us <= now)
        }
        fn finite(values: &[f64]) -> bool {
            values.iter().all(|v| v.is_finite() && v.abs() <= 1e12)
        }
        if !fresh(&self.steering, captured_us)
            || !fresh(&self.network_game, captured_us)
            || !fresh(&self.telemetry_public, captured_us)
            || !fresh(&self.pause, captured_us)
            || !fresh(&self.flashback, captured_us)
            || !fresh(&self.lap_activity, captured_us)
            || self
                .lap_activity
                .is_some_and(|v| v.value.driver_status > 4 || v.value.result_status > 7)
            || self
                .flashback
                .is_some_and(|v| !v.value.game_time_s.is_finite() || v.value.game_time_s < 0.0)
            || !fresh(&self.dynamics, captured_us)
            || !fresh(&self.wheels, captured_us)
            || !fresh(&self.tyres, captured_us)
            || !fresh(&self.tyre_state, captured_us)
            || !fresh(&self.tyre_wear_pct, captured_us)
            || !fresh(&self.resources, captured_us)
            || !fresh(&self.setup, captured_us)
            || !fresh(&self.conditions, captured_us)
            || !fresh(&self.history, captured_us)
            || self
                .steering
                .is_some_and(|v| !v.value.is_finite() || !(-1.0..=1.0).contains(&v.value))
            || self.dynamics.is_some_and(|v| {
                [
                    v.value.velocity_world_mps,
                    v.value.acceleration_g,
                    v.value.orientation_rad,
                ]
                .iter()
                .flatten()
                .any(|v| !finite(v))
            })
            || self.wheels.is_some_and(|v| {
                !finite(&v.value.speed_native)
                    || !finite(&v.value.slip_ratio)
                    || !finite(&v.value.slip_angle_rad)
                    || !finite(&v.value.angular_velocity_rad_s)
            })
            || [self.tyres, self.tyre_state].iter().flatten().any(|v| {
                [v.value.surface_c, v.value.inner_c, v.value.pressure_psi]
                    .iter()
                    .flatten()
                    .any(|v| !finite(v) || v.iter().any(|v| *v < 0.0))
            })
            || self.tyre_wear_pct.is_some_and(|v| {
                v.value
                    .iter()
                    .any(|v| !v.is_finite() || !(0.0..=100.0).contains(v))
            })
            || self.resources.is_some_and(|v| {
                [
                    v.value.fuel_kg,
                    v.value.fuel_capacity_kg,
                    v.value.ers_store_j,
                    v.value.ers_deployed_lap_j,
                    v.value.ers_harvested_lap_j,
                ]
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || !(0.0..=1e12).contains(v))
                    || v.value.traction_control.is_some_and(|v| v > 2)
            })
            || self.setup.is_some_and(|v| {
                !finite(&v.value.camber_deg)
                    || !finite(&v.value.toe_deg)
                    || !finite(&v.value.tyre_pressure_psi)
                    || !v.value.fuel_load_kg.is_finite()
                    || v.value.fuel_load_kg < 0.0
                    || v.value.brake_pressure_pct > 100
                    || v.value.brake_bias_pct > 100
                    || v.value.engine_braking_pct > 100
            })
            || self
                .conditions
                .is_some_and(|v| v.value.weather.is_some_and(|v| v > 5))
            || self
                .udp_packet_game_time_s
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || *v < 0.0)
            || self.history.as_ref().is_some_and(|v| {
                v.value.len() > 100
                    || v.value
                        .iter()
                        .enumerate()
                        .any(|(i, lap)| usize::from(lap.number) != i + 1)
            })
        {
            return Err("invalid extended channels");
        }
        Ok(())
    }
}

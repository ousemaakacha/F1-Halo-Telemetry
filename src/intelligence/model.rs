use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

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
    pub(crate) fn conflicts_with(&self, observed: &Self) -> bool {
        fn changed<T: PartialEq>(old: &Option<T>, new: &Option<T>) -> bool {
            old.as_ref()
                .zip(new.as_ref())
                .is_some_and(|(old, new)| old != new)
        }
        let mut identity = observed.identity.clone();
        // Auxiliary Live availability does not change the authoritative EA timing identity.
        if matches!(
            (self.identity.source, identity.source),
            (Source::Udp, Source::Mixed) | (Source::Mixed, Source::Udp)
        ) && matches!(self.format, Some(2025 | 2026))
            && self.format == observed.format
        {
            identity.source = self.identity.source;
        }
        self.identity != identity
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
    /// A loss at the bounded queue invalidates the active lap during replay too.
    pub discontinuity: bool,
    /// Deferred until the next observable frame so live and replay see the same interruption.
    #[serde(default)]
    pub missing_source_context: bool,
}

impl Frame {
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
        Ok(())
    }
}

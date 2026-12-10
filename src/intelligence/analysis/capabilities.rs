use super::{MetadataStamp, SourceReadiness};
use crate::intelligence::{
    model::{Channel, Frame, Source},
    quality::Stamp,
};
use serde::Serialize;

const FIELDS: [(&str, bool); 36] = [
    ("lap.progress", true),
    ("inputs.speed_pedals_gear_rpm", true),
    ("position.xyz", true),
    ("steering", true),
    ("dynamics.velocity_world_mps", true),
    ("dynamics.acceleration_g", false),
    ("dynamics.acceleration_quantized_native", false),
    ("dynamics.orientation_rad", false),
    ("wheels.speed_slip_angular_velocity", false),
    ("tyres.surface_c", false),
    ("tyres.inner_c", false),
    ("tyres.pressure_psi", false),
    ("tyre_state.actual_compound", true),
    ("tyre_state.visual_compound", true),
    ("tyre_state.age_laps", true),
    ("tyre_wear_pct", true),
    ("resources.fuel_kg", false),
    ("resources.fuel_capacity_kg", false),
    ("resources.ers_store_j", true),
    ("resources.ers_deployed_lap_j", true),
    ("resources.ers_harvested_lap_j", true),
    ("resources.traction_control", false),
    ("resources.abs", false),
    ("setup", false),
    ("conditions.weather", false),
    ("conditions.track_temperature_c", false),
    ("conditions.air_temperature_c", false),
    ("pause", true),
    ("history", false),
    ("game_clock", false),
    ("stable_track_identity", false),
    ("flashback_target", false),
    ("track_length_m", true),
    ("session_type", true),
    ("caution", true),
    ("conditions.spectating", true),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FieldState {
    current: Option<MetadataStamp>,
    last: Option<MetadataStamp>,
    available: bool,
    observed: bool,
    observations_by_source: [u64; 5],
    aligned_observations: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct FieldTracker([FieldState; FIELDS.len()]);
impl Default for FieldTracker {
    fn default() -> Self {
        Self([FieldState::default(); FIELDS.len()])
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FieldCapability {
    pub field: &'static str,
    /// Scope: this application's normalized adapters, not every public SDK feature.
    pub udp_adapter: &'static str,
    pub swofty_live_adapter: &'static str,
    pub capture_declaration: &'static str,
    pub observed: bool,
    pub currently_available: bool,
    pub current_age_us: Option<u64>,
    pub freshness: &'static str,
    pub last_channel_observation: Option<MetadataStamp>,
    /// Order is the same as quality.source_observation_order; includes cached observations.
    pub observations_by_source: [u64; 5],
    pub aligned_observations: u64,
    pub analytical_suitability: &'static str,
}

impl FieldTracker {
    pub(super) fn observe(&mut self, frame: &Frame, alignment_us: u64, gap_us: u64) {
        fn present<T>(
            channel: Option<&Channel<T>>,
            frame: &Frame,
            has: impl FnOnce(&T) -> bool,
        ) -> (bool, Option<MetadataStamp>) {
            let Some(v) = channel else {
                return (false, None);
            };
            if !has(&v.value) {
                return (false, None);
            }
            (
                true,
                Some(MetadataStamp {
                    source: v.source,
                    frame: v.frame,
                    received_us: frame.captured_us.saturating_sub(v.age_us),
                    timeline: frame.context.identity.timeline,
                }),
            )
        }
        macro_rules! field {
            ($channel:expr, $has:expr) => {
                present($channel.as_ref(), frame, $has)
            };
        }
        let context = |has| (has, None);
        let values = [
            field!(frame.lap, |_| true),
            field!(frame.inputs, |_| true),
            field!(frame.position_m, |_| true),
            field!(frame.extra.steering, |_| true),
            field!(frame.extra.dynamics, |v| v.velocity_world_mps.is_some()),
            field!(frame.extra.dynamics, |v| v.acceleration_g.is_some()),
            field!(frame.extra.dynamics, |v| v
                .acceleration_quantized_native
                .is_some()),
            field!(frame.extra.dynamics, |v| v.orientation_rad.is_some()),
            field!(frame.extra.wheels, |_| true),
            field!(frame.extra.tyres, |v| v.surface_c.is_some()),
            field!(frame.extra.tyres, |v| v.inner_c.is_some()),
            field!(frame.extra.tyres, |v| v.pressure_psi.is_some()),
            field!(frame.extra.tyre_state, |v| v.actual_compound.is_some()),
            field!(frame.extra.tyre_state, |v| v.visual_compound.is_some()),
            field!(frame.extra.tyre_state, |v| v.age_laps.is_some()),
            field!(frame.extra.tyre_wear_pct, |_| true),
            field!(frame.extra.resources, |v| v.fuel_kg.is_some()),
            field!(frame.extra.resources, |v| v.fuel_capacity_kg.is_some()),
            field!(frame.extra.resources, |v| v.ers_store_j.is_some()),
            field!(frame.extra.resources, |v| v.ers_deployed_lap_j.is_some()),
            field!(frame.extra.resources, |v| v.ers_harvested_lap_j.is_some()),
            field!(frame.extra.resources, |v| v.traction_control.is_some()),
            field!(frame.extra.resources, |v| v.abs.is_some()),
            field!(frame.extra.setup, |_| true),
            field!(frame.extra.conditions, |v| v.weather.is_some()),
            field!(frame.extra.conditions, |v| v.track_temperature_c.is_some()),
            field!(frame.extra.conditions, |v| v.air_temperature_c.is_some()),
            field!(frame.extra.pause, |_| true),
            field!(frame.extra.history, |_| true),
            context(super::lifecycle::lap_game_time(frame).is_some()),
            context(frame.context.track_id.is_some() || frame.context.mod_track.is_some()),
            field!(frame.extra.flashback, |_| true),
            context(frame.context.track_length_m.is_some()),
            context(frame.context.session_type.is_some()),
            context(frame.caution.is_some()),
            field!(frame.extra.conditions, |_| true),
        ];
        for (index, ((available, stamp), state)) in values.into_iter().zip(&mut self.0).enumerate()
        {
            state.current = stamp;
            state.available = available;
            state.observed |= available;
            if !available {
                continue;
            }
            if stamp.is_some() {
                state.last = stamp;
            }
            let source = stamp.map_or(frame.context.identity.source, |v| v.source);
            let source_index = match source {
                Source::Udp => 0,
                Source::Swofty => 1,
                Source::Mixed => 2,
                Source::Demo => 3,
                Source::Synthetic => 4,
            };
            state.observations_by_source[source_index] += 1;
            if matches!(index, 1..=8)
                && stamp.zip(frame.lap).is_some_and(|(s, lap)| {
                    let lap = Stamp::from(&lap, frame.captured_us);
                    s.source == lap.source
                        && s.frame == lap.frame
                        && s.received_us.abs_diff(lap.received_us) <= alignment_us
                        && frame
                            .captured_us
                            .saturating_sub(s.received_us.min(lap.received_us))
                            <= gap_us
                })
            {
                state.aligned_observations += 1;
            }
        }
    }

    pub(super) fn report(
        &self,
        readiness: &SourceReadiness,
        now_us: u64,
        gap_us: u64,
    ) -> Vec<FieldCapability> {
        FIELDS.iter().zip(self.0).enumerate().map(|(index, (&(field, live_supported), state))| {
            let age = state.current.map(|v| now_us.saturating_sub(v.received_us));
            let budget = match index { 12..=14 | 16..=22 => 500_000, 15 | 23..=26 => 2_000_000, 28 => 5_000_000, _ => gap_us };
            FieldCapability {
                field, udp_adapter: "supported", swofty_live_adapter: if live_supported { "supported_if_masked" } else { "unsupported_in_current_adapter" },
                capture_declaration: if readiness.declared_route.is_some() { "present" } else { "unknown_legacy_or_custom_adapter" },
                observed: state.observed, currently_available: state.available,
                current_age_us: age,
                freshness: if !state.available { "unavailable" } else if age.is_none() { "context_observation_without_independent_channel_stamp" } else if age.is_some_and(|v| v <= budget) { "within_channel_budget" } else { "stale" },
                last_channel_observation: state.last, observations_by_source: state.observations_by_source,
                aligned_observations: state.aligned_observations,
                analytical_suitability: if matches!(index, 1..=8) { "requires_lap_source_frame_and_age_alignment; see quality association counts" } else { "observed_evidence_only; lap admission and reference rules still apply" },
            }
        }).collect()
    }
}

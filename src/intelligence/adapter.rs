use super::model::{
    AnalysisRoute, Channel, Conditions, Context, Dynamics, Extensions, Frame, HistoryLap, Identity,
    Inputs, LapProgress, Resources, Setup, Source, Tyres, Wheels,
};
use crate::telemetry::{
    Connection, Snapshot,
    sources::{ActiveSource, AnalysisSourceReason},
    state::{DAMAGE_TTL, FAST_TTL, HISTORY_TTL, PARTICIPANTS_TTL},
};
use std::time::Instant;

pub fn normalize(snapshot: &Snapshot, start: Instant, now: Instant) -> Option<Frame> {
    let header = snapshot.header?;
    let source = if snapshot.source == Connection::Demo {
        Source::Demo
    } else {
        match snapshot
            .sources
            .analysis_active
            .unwrap_or(snapshot.sources.active)
        {
            ActiveSource::Swofty => Source::Swofty,
            ActiveSource::Mixed => Source::Mixed,
            _ => Source::Udp,
        }
    };
    let car = if source == Source::Swofty {
        snapshot
            .live_context
            .filter(|v| v.fresh(now, FAST_TTL))?
            .value
            .vehicle
    } else {
        header.player
    };
    let offset_us = |instant: Instant| {
        instant
            .saturating_duration_since(start)
            .as_micros()
            .min(u128::from(u64::MAX)) as u64
    };
    let captured_us = offset_us(now);
    // Round absolute offsets once so repeated publications cannot move a channel's receive clock backwards.
    let age = |received: Instant| captured_us.saturating_sub(offset_us(received));
    let session = snapshot
        .session
        .filter(|v| v.fresh(now, DAMAGE_TTL))
        .map(|v| v.value);
    let lap = snapshot
        .lap_clock
        .filter(|v| v.fresh(now, FAST_TTL))
        .map(|clock| {
            let timing = clock.value.timing;
            Channel {
                value: LapProgress {
                    number: clock.value.number,
                    distance_m: f64::from(timing.distance_m),
                    elapsed_ms: timing.current_ms,
                    previous_ms: timing.last_ms,
                    invalid: timing.invalid,
                    pit: clock.value.pit_status != 0,
                },
                source: if source == Source::Mixed {
                    Source::Udp
                } else {
                    source
                },
                frame: clock.overall_frame,
                age_us: age(clock.received),
            }
        });
    // Independent Swofty frame IDs cannot be equated to EA frame IDs.
    let telemetry = if source == Source::Mixed {
        snapshot
            .udp_temperatures
            .filter(|v| v.fresh(now, FAST_TTL))
            .or(snapshot.telemetry)
    } else {
        snapshot.telemetry
    };
    let input_source = if source == Source::Mixed
        && snapshot
            .udp_temperatures
            .zip(telemetry)
            .is_some_and(|(a, b)| a.received == b.received && a.overall_frame == b.overall_frame)
    {
        Source::Udp
    } else if matches!(source, Source::Swofty | Source::Mixed) {
        Source::Swofty
    } else {
        source
    };
    let inputs = telemetry
        .filter(|v| v.fresh(now, FAST_TTL))
        .map(|v| Channel {
            value: Inputs {
                speed_mps: v
                    .value
                    .speed_mps
                    .map(f64::from)
                    .unwrap_or_else(|| f64::from(v.value.speed_kmh) / 3.6),
                throttle: f64::from(v.value.throttle),
                brake: f64::from(v.value.brake),
                gear: v.value.gear,
                rpm: v.value.rpm,
            },
            source: input_source,
            frame: v.overall_frame,
            age_us: age(v.received),
        });
    let position_m = if source == Source::Swofty {
        snapshot
            .live_position_m
            .filter(|v| v.fresh(now, FAST_TTL))
            .map(|v| Channel {
                value: v.value.map(f64::from),
                source,
                frame: v.overall_frame,
                age_us: age(v.received),
            })
    } else {
        snapshot
            .motion
            .filter(|v| v.fresh(now, FAST_TTL))
            .and_then(|v| {
                Some(Channel {
                    value: v
                        .value
                        .cars
                        .get(usize::from(header.player))?
                        .as_ref()?
                        .position
                        .map(f64::from),
                    source: if source == Source::Demo {
                        Source::Demo
                    } else {
                        Source::Udp
                    },
                    frame: v.overall_frame,
                    age_us: age(v.received),
                })
            })
    };
    let ea_source = if source == Source::Demo {
        Source::Demo
    } else {
        Source::Udp
    };
    let udp_status = if source == Source::Mixed {
        snapshot.udp_status
    } else {
        snapshot.status
    };
    let status_source = if source == Source::Swofty {
        Source::Swofty
    } else {
        ea_source
    };
    let status = udp_status.filter(|v| v.fresh(now, FAST_TTL));
    let dynamics = if source == Source::Swofty {
        snapshot
            .live_dynamics
            .filter(|v| v.fresh(now, FAST_TTL))
            .map(|v| (v, Source::Swofty))
    } else {
        snapshot
            .motion
            .filter(|v| v.fresh(now, FAST_TTL))
            .and_then(|v| {
                v.value.player_dynamics.map(|value| {
                    (
                        crate::telemetry::Timed {
                            value,
                            received: v.received,
                            overall_frame: v.overall_frame,
                        },
                        ea_source,
                    )
                })
            })
    };
    let extra = Extensions {
        network_game: snapshot
            .session
            .filter(|v| source != Source::Swofty && v.fresh(now, DAMAGE_TTL))
            .and_then(|v| {
                Some(Channel {
                    value: v.value.network_game?,
                    source: ea_source,
                    frame: v.overall_frame,
                    age_us: age(v.received),
                })
            }),
        telemetry_public: snapshot
            .driver_names
            .filter(|v| source != Source::Swofty && v.fresh(now, PARTICIPANTS_TTL))
            .map(|v| Channel {
                value: v.value.telemetry_public,
                source: ea_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        routing: snapshot.sources.analysis_active.map(|_| {
            let ea = source != Source::Swofty && matches!(header.format, 2025 | 2026);
            AnalysisRoute {
                hud_source: match snapshot.sources.active {
                    ActiveSource::Udp => Some(Source::Udp),
                    ActiveSource::Swofty => Some(Source::Swofty),
                    ActiveSource::Mixed => Some(Source::Mixed),
                    ActiveSource::Waiting => None,
                },
                timing_source: source,
                retained_ea_context: snapshot.sources.analysis_reason
                    == AnalysisSourceReason::EaContextRetained,
                game_clock_supported: ea,
                stable_track_identity_supported: ea,
                lap_history_supported: ea,
                flashback_target_supported: ea,
            }
        }),
        pause: [
            snapshot
                .live_context
                .filter(|v| v.fresh(now, FAST_TTL) && v.value.visibility_available)
                .map(|v| Channel {
                    value: v.value.paused,
                    source: Source::Swofty,
                    frame: v.overall_frame,
                    age_us: age(v.received),
                }),
            snapshot
                .session
                .filter(|v| v.fresh(now, DAMAGE_TTL))
                .map(|v| Channel {
                    value: v.value.paused,
                    source: status_source,
                    frame: v.overall_frame,
                    age_us: age(v.received),
                }),
            status.map(|v| Channel {
                value: v.value.paused,
                source: status_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|v| (!v.value, v.age_us)),
        flashback: snapshot
            .flashback
            .filter(|v| v.fresh(now, HISTORY_TTL))
            .map(|v| Channel {
                value: super::model::Flashback {
                    frame: v.value.frame,
                    game_time_s: f64::from(v.value.session_time),
                },
                source: ea_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        lap_game_frame: (source != Source::Swofty)
            .then_some(snapshot.packet_game_frames[2])
            .flatten(),
        lap_activity: snapshot
            .driver_status
            .zip(snapshot.lap_status)
            .filter(|(driver, result)| {
                driver.fresh(now, FAST_TTL)
                    && result.fresh(now, FAST_TTL)
                    && driver.overall_frame == result.overall_frame
                    && driver.received == result.received
            })
            .map(|(driver, result)| Channel {
                value: super::model::LapActivity {
                    driver_status: driver.value,
                    result_status: result.value,
                },
                source: status_source,
                frame: driver.overall_frame,
                age_us: age(driver.received),
            }),
        steering: telemetry.filter(|v| v.fresh(now, FAST_TTL)).and_then(|v| {
            Some(Channel {
                value: f64::from(v.value.steering?),
                source: input_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            })
        }),
        dynamics: dynamics.map(|(v, source)| Channel {
            value: Dynamics {
                velocity_world_mps: Some(v.value.velocity_mps.map(f64::from)),
                acceleration_g: v.value.acceleration_g.map(|v| v.map(f64::from)),
                acceleration_quantized_native: v.value.acceleration_quantized_native,
                orientation_rad: (source != Source::Swofty)
                    .then(|| v.value.orientation_rad.map(f64::from)),
            },
            source,
            frame: v.overall_frame,
            age_us: age(v.received),
        }),
        wheels: snapshot
            .motion_ex
            .filter(|v| v.fresh(now, FAST_TTL))
            .map(|v| Channel {
                value: Wheels {
                    speed_native: v.value.wheel_speed_native.map(f64::from),
                    slip_ratio: v.value.wheel_slip_ratio.map(f64::from),
                    slip_angle_rad: v.value.wheel_slip_angle_rad.map(f64::from),
                    angular_velocity_rad_s: v.value.angular_velocity_rad_s.map(f64::from),
                },
                source: ea_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        tyres: telemetry
            .filter(|v| v.fresh(now, FAST_TTL) && input_source != Source::Swofty)
            .map(|v| Channel {
                value: Tyres {
                    surface_c: Some(v.value.surface_c.map(f64::from)),
                    inner_c: Some(v.value.inner_c.map(f64::from)),
                    pressure_psi: v.value.pressure_psi.map(|v| v.map(f64::from)),
                    ..Tyres::default()
                },
                source: input_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        tyre_state: status
            .map(|v| Channel {
                value: Tyres {
                    actual_compound: v.value.actual_compound,
                    visual_compound: v
                        .value
                        .visual_compounds
                        .get(usize::from(header.player))
                        .copied()
                        .filter(|v| *v != u8::MAX && *v != 0),
                    age_laps: v.value.tyre_age_laps,
                    ..Tyres::default()
                },
                source: status_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            })
            .filter(|v| {
                v.value.actual_compound.is_some()
                    || v.value.visual_compound.is_some()
                    || v.value.age_laps.is_some()
            }),
        tyre_wear_pct: snapshot
            .damage
            .filter(|v| v.fresh(now, DAMAGE_TTL) && source != Source::Mixed)
            .map(|v| Channel {
                value: v.value.wear.map(f64::from),
                source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        resources: status
            .map(|v| Channel {
                value: Resources {
                    fuel_kg: v.value.fuel_kg.map(f64::from),
                    fuel_capacity_kg: v.value.fuel_capacity_kg.map(f64::from),
                    ers_store_j: v
                        .value
                        .ers_joules
                        .is_finite()
                        .then(|| f64::from(v.value.ers_joules)),
                    ers_deployed_lap_j: v
                        .value
                        .deployed_joules
                        .is_finite()
                        .then(|| f64::from(v.value.deployed_joules)),
                    ers_harvested_lap_j: v
                        .value
                        .harvested_mguk_joules
                        .is_finite()
                        .then(|| f64::from(v.value.harvested_mguk_joules)),
                    traction_control: v.value.traction_control,
                    abs: v.value.abs,
                },
                source: status_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            })
            .filter(|v| {
                v.value.fuel_kg.is_some()
                    || v.value.fuel_capacity_kg.is_some()
                    || v.value.ers_store_j.is_some()
                    || v.value.ers_deployed_lap_j.is_some()
                    || v.value.ers_harvested_lap_j.is_some()
                    || v.value.traction_control.is_some()
                    || v.value.abs.is_some()
            }),
        setup: snapshot
            .setup
            .filter(|v| v.fresh(now, DAMAGE_TTL))
            .map(|v| Channel {
                value: Setup {
                    wings: v.value.wings,
                    differential_pct: v.value.differential_pct,
                    camber_deg: v.value.camber_deg.map(f64::from),
                    toe_deg: v.value.toe_deg.map(f64::from),
                    suspension: v.value.suspension,
                    anti_roll_bars: v.value.anti_roll_bars,
                    ride_height: v.value.ride_height,
                    brake_pressure_pct: v.value.brake_pressure_pct,
                    brake_bias_pct: v.value.brake_bias_pct,
                    engine_braking_pct: v.value.engine_braking_pct,
                    tyre_pressure_psi: v.value.tyre_pressure_psi.map(f64::from),
                    ballast: v.value.ballast,
                    fuel_load_kg: f64::from(v.value.fuel_load_kg),
                },
                source: ea_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        conditions: snapshot
            .session
            .filter(|v| v.fresh(now, DAMAGE_TTL))
            .filter(|_| {
                source != Source::Swofty
                    || snapshot
                        .live_context
                        .is_some_and(|v| v.fresh(now, FAST_TTL) && v.value.visibility_available)
            })
            .map(|v| Channel {
                value: Conditions {
                    weather: v.value.weather,
                    track_temperature_c: v.value.track_temperature_c,
                    air_temperature_c: v.value.air_temperature_c,
                    paused: v.value.paused,
                    spectating: v.value.spectating,
                },
                source: if source == Source::Swofty {
                    source
                } else {
                    ea_source
                },
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        history: snapshot
            .history_records
            .filter(|v| v.fresh(now, HISTORY_TTL))
            .map(|v| Channel {
                value: v.value.laps[..usize::from(v.value.completed)]
                    .iter()
                    .enumerate()
                    .map(|(i, lap)| HistoryLap {
                        number: i as u8 + 1,
                        total_ms: lap.total_ms,
                        valid: lap.valid,
                    })
                    .collect(),
                source: ea_source,
                frame: v.overall_frame,
                age_us: age(v.received),
            }),
        udp_packet_game_time_s: snapshot.packet_game_time_s.map(|v| v.map(f64::from)),
    };
    let team_id = snapshot
        .driver_names
        .filter(|v| v.fresh(now, PARTICIPANTS_TTL))
        .and_then(|v| v.value.team_ids.get(usize::from(header.player)).copied())
        .filter(|&v| v != u16::MAX);
    let compound = snapshot
        .status
        .filter(|v| v.fresh(now, FAST_TTL))
        .and_then(|v| {
            v.value
                .visual_compounds
                .get(usize::from(header.player))
                .copied()
        })
        .filter(|&v| v != 0 && v != u8::MAX);
    let safety = session.and_then(|v| v.safety_car);
    let flag = snapshot
        .status
        .filter(|v| v.fresh(now, FAST_TTL))
        .and_then(|v| v.value.fia_flag);
    let caution = if safety.is_some_and(|v| v != 0) || flag.is_some_and(|v| v >= 3) {
        Some(true)
    } else if safety == Some(0) && flag.is_some() {
        Some(false)
    } else {
        None
    };
    Some(Frame {
        captured_us,
        context: Context {
            identity: Identity {
                source,
                source_epoch: snapshot.source_epoch,
                session_uid: header.session_uid,
                generation: snapshot.session_generation,
                timeline: snapshot.counters.flashbacks,
                car,
            },
            format: matches!(header.format, 2025 | 2026).then_some(header.format),
            game_year: (header.game_year != 0).then_some(header.game_year),
            track_id: session.map(|v| v.track_id).filter(|&v| v >= 0),
            track_length_m: session
                .map(|v| f64::from(v.track_length_m))
                .filter(|&v| v > 0.0),
            mod_track: snapshot
                .swofty_track
                .and_then(|v| v.key().map(|key| format!("{}:{key}", v.id))),
            session_type: session
                .map(|v| v.session_type)
                .filter(|v| (1..=18).contains(v)),
            formula: session.map(|v| v.formula),
            team_id,
            compound,
        },
        game_time_s: (source != Source::Swofty).then_some(f64::from(header.session_time)),
        driving: snapshot.on_track(now),
        caution,
        lap,
        inputs,
        position_m,
        extra,
        discontinuity: false,
        missing_source_context: false,
    })
}

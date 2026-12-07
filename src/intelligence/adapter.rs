use super::model::{Channel, Context, Frame, Identity, Inputs, LapProgress, Source};
use crate::telemetry::{
    Connection, Snapshot,
    sources::ActiveSource,
    state::{DAMAGE_TTL, FAST_TTL, PARTICIPANTS_TTL},
};
use std::time::Instant;

pub fn normalize(snapshot: &Snapshot, start: Instant, now: Instant) -> Option<Frame> {
    let header = snapshot.header?;
    let source = if snapshot.source == Connection::Demo {
        Source::Demo
    } else {
        match snapshot.sources.active {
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
                source: if source == Source::Demo {
                    Source::Demo
                } else {
                    Source::Udp
                },
                frame: clock.overall_frame,
                age_us: age(clock.received),
            }
        });
    // Independent Swofty frame IDs cannot be equated to EA frame IDs.
    let inputs = snapshot
        .telemetry
        .filter(|v| v.fresh(now, FAST_TTL))
        .map(|v| Channel {
            value: Inputs {
                speed_mps: f64::from(v.value.speed_kmh) / 3.6,
                throttle: f64::from(v.value.throttle),
                brake: f64::from(v.value.brake),
                gear: v.value.gear,
                rpm: v.value.rpm,
            },
            source: if source == Source::Mixed
                && snapshot.udp_temperatures.is_some_and(|udp| {
                    udp.overall_frame == v.overall_frame && udp.received == v.received
                }) {
                Source::Udp
            } else if matches!(source, Source::Swofty | Source::Mixed) {
                Source::Swofty
            } else {
                source
            },
            frame: v.overall_frame,
            age_us: age(v.received),
        });
    let position_m = snapshot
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
        });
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
        discontinuity: false,
        missing_source_context: false,
    })
}

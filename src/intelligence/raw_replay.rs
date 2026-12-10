//! Offline raw UDP decoding is separate from replay of previously normalized frames.
use super::{
    adapter,
    analysis::{Engine, Report},
    model::{Channel, Identity, Inputs, Source},
    recording::{Recovery, Replay, ReplayEvent},
};
use crate::telemetry::{self, Packet, TelemetryState};
use serde::Serialize;
use std::{
    collections::{BTreeMap, VecDeque},
    io,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Serialize)]
pub struct RawReport {
    pub analysis_build: crate::runtime::BuildIdentity,
    pub capture_identity: super::recording::CaptureIdentity,
    pub parser_network_counters: crate::telemetry::state::NetworkCounters,
    pub last_counter_reset: Option<crate::telemetry::state::CounterResetEvidence>,
    pub capture_content: super::recording::CaptureContent,
    pub mode: &'static str,
    pub analysis: Report,
    pub capture_complete: bool,
    pub recovery: Recovery,
    pub raw_packets: u64,
    pub rejected_packets: BTreeMap<String, u64>,
    pub restored_input_observations: u64,
    pub recorded_loss_markers: u64,
    pub recorded_context_markers: u64,
    pub limitations: Vec<&'static str>,
}

/// With `recover_inputs`, retain the historical observations and recover only exact EA frames.
/// Otherwise run the current parser/state/adapter on raw UDP using the recorded receive clock.
pub fn analyze(path: &Path, recover_inputs: bool) -> io::Result<RawReport> {
    let mut replay = Replay::open(path)?;
    let mut engine = Engine::default();
    let mut state = TelemetryState::default();
    let start = Instant::now();
    let mut inputs = VecDeque::with_capacity(64);
    let mut identity: Option<Identity> = None;
    let mut raw_packets = 0;
    let mut rejected_packets = BTreeMap::new();
    let mut restored_input_observations = 0;
    let mut recorded_loss_markers = 0;
    let mut recorded_context_markers = 0;
    let mut pending_gap = false;
    let mut pending_context_loss = false;
    let mut missing =
        replay.recovery.missing_segments.len() + replay.recovery.unfinished_segments.len();
    while let Some(event) = replay.next_event()? {
        match event {
            ReplayEvent::Datagram {
                captured_us,
                bytes,
                discontinuity,
            } => {
                pending_gap |= discontinuity;
                if discontinuity {
                    inputs.clear();
                }
                raw_packets += 1;
                match telemetry::parse(&bytes) {
                    Ok(packet) => {
                        if let Packet::Telemetry(header, value) = packet {
                            if inputs.len() == 64 {
                                inputs.pop_front();
                            }
                            inputs.push_back((header, value, captured_us));
                        }
                        if !recover_inputs {
                            let now = start
                                .checked_add(Duration::from_micros(captured_us))
                                .ok_or_else(|| {
                                    io::Error::other("raw timestamp outside simulated clock")
                                })?;
                            if state.apply(packet, now) {
                                if let Some(mut frame) =
                                    adapter::normalize(&state.snapshot, start, now)
                                {
                                    let gaps = replay.recovery.missing_segments.len()
                                        + replay.recovery.unfinished_segments.len();
                                    frame.discontinuity = gaps != missing || pending_gap;
                                    frame.missing_source_context = pending_context_loss;
                                    pending_gap = false;
                                    pending_context_loss = false;
                                    missing = gaps;
                                    engine.ingest(&frame).map_err(io::Error::other)?;
                                }
                            }
                        }
                    }
                    Err(error) => {
                        *rejected_packets.entry(error.to_string()).or_default() += 1;
                    }
                }
            }
            ReplayEvent::Frame(mut frame) if recover_inputs => {
                recorded_loss_markers += u64::from(frame.discontinuity);
                recorded_context_markers += u64::from(frame.missing_source_context);
                if identity.as_ref().is_some_and(|id| {
                    let mut observed = frame.context.identity.clone();
                    if matches!(
                        (id.source, observed.source),
                        (Source::Udp, Source::Mixed) | (Source::Mixed, Source::Udp)
                    ) {
                        observed.source = id.source;
                    }
                    *id != observed
                }) {
                    inputs.clear();
                }
                identity = Some(frame.context.identity.clone());
                if let Some(lap) = frame.lap.filter(|v| v.source == Source::Udp) {
                    if let Some((header, value, at_us)) = inputs.iter().rev().find(|(h, _, at)| {
                        h.session_uid == frame.context.identity.session_uid
                            && h.player == frame.context.identity.car
                            && Some(h.format) == frame.context.format
                            && h.overall_frame == lap.frame
                            && *at <= frame.captured_us
                            && frame.captured_us - *at <= 250_000
                            && (frame.captured_us - *at).abs_diff(lap.age_us) <= 50_000
                    }) {
                        if frame
                            .inputs
                            .is_none_or(|v| v.source != Source::Udp || v.frame != lap.frame)
                        {
                            frame.inputs = Some(Channel {
                                value: Inputs {
                                    speed_mps: f64::from(value.speed_kmh) / 3.6,
                                    throttle: f64::from(value.throttle),
                                    brake: f64::from(value.brake),
                                    gear: value.gear,
                                    rpm: value.rpm,
                                },
                                source: Source::Udp,
                                frame: header.overall_frame,
                                age_us: frame.captured_us - at_us,
                            });
                            frame.extra.steering = value.steering.map(|v| Channel {
                                value: f64::from(v),
                                source: Source::Udp,
                                frame: header.overall_frame,
                                age_us: frame.captured_us - at_us,
                            });
                            frame.extra.udp_packet_game_time_s[6] =
                                Some(f64::from(header.session_time));
                            restored_input_observations += 1;
                        }
                    }
                }
                engine.ingest(&frame).map_err(io::Error::other)?;
            }
            ReplayEvent::Frame(frame) => {
                // Raw packet presence cannot prove that a recorded queue/context loss was repaired.
                // Preserve the interruption even when re-normalizing with a newer adapter.
                if frame.discontinuity {
                    recorded_loss_markers += 1;
                    pending_gap = true;
                }
                if frame.missing_source_context {
                    recorded_context_markers += 1;
                    pending_context_loss = true;
                }
            }
        }
    }
    if raw_packets == 0 {
        return Err(io::Error::other(
            "capture has no raw UDP; parser reprocessing unavailable",
        ));
    }
    Ok(RawReport {
        analysis_build: crate::runtime::identity().clone(),
        capture_identity: replay.capture_identity(),
        parser_network_counters: state.snapshot.counters,
        last_counter_reset: state.snapshot.counter_reset.map(|v| v.value),
        capture_content: super::recording::CaptureContent::from_counts(
            replay.recovery.frames,
            replay.recovery.datagrams,
        ),
        mode: if recover_inputs {
            "historical_observations_with_exact_raw_udp_inputs"
        } else {
            "raw_udp_parser_state_adapter"
        },
        analysis: engine.report(),
        capture_complete: replay.complete(),
        recovery: replay.recovery,
        raw_packets,
        rejected_packets,
        restored_input_observations,
        recorded_loss_markers,
        recorded_context_markers,
        limitations: vec![
            "Raw UDP replay does not reproduce Swofty mappings, peer addresses, original publication cadence or receiver OS events.",
            "Recovered input samples require the original EA session, car, format, exact overall frame and bounded receive skew; Live frame IDs are never equated to EA.",
            "Normalized replay alone does not validate parser changes. Historical data absent from the capture cannot be recovered.",
            "Recorded queue-loss and missing-context markers remain authoritative during raw reprocessing; packet presence alone does not prove complete recovery.",
        ],
    })
}

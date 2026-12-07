use super::{
    model::{Context, Frame, Inputs, LapProgress, SCHEMA_VERSION},
    track::{self, TrackModel},
};
use serde::{Deserialize, Serialize};

pub const ALGORITHM_VERSION: &str = "rie-deterministic-3";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub sample_step_m: f64,
    pub microsector_m: f64,
    pub max_gap_m: f64,
    pub max_gap_us: u64,
    pub boundary_m: f64,
    pub min_track_laps: usize,
    pub curve_radius_m: f64,
    pub min_curve_length_m: f64,
    pub max_laps: usize,
    pub max_samples: usize,
    pub max_sessions: usize,
    #[serde(default = "default_alignment_us")]
    pub max_alignment_us: u64,
}

fn default_alignment_us() -> u64 {
    50_000
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_step_m: 5.0,
            microsector_m: 100.0,
            max_gap_m: 50.0,
            max_gap_us: 250_000,
            boundary_m: 25.0,
            min_track_laps: 3,
            curve_radius_m: 300.0,
            min_curve_length_m: 20.0,
            max_laps: 32,
            max_samples: 16_384,
            max_sessions: 8,
            max_alignment_us: default_alignment_us(),
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), &'static str> {
        if [
            self.sample_step_m,
            self.microsector_m,
            self.max_gap_m,
            self.boundary_m,
            self.curve_radius_m,
            self.min_curve_length_m,
        ]
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
            || self.sample_step_m < 1.0
            || self.max_gap_m < self.sample_step_m
            || self.microsector_m < self.sample_step_m
            || self.boundary_m > self.max_gap_m
            || !(1_000..=2_000_000).contains(&self.max_gap_us)
            || !(2..=32).contains(&self.min_track_laps)
            || !(2..=64).contains(&self.max_laps)
            || self.min_track_laps > self.max_laps
            || !(3..=65_536).contains(&self.max_samples)
            || !(1..=16).contains(&self.max_sessions)
            || self.max_alignment_us > self.max_gap_us
        {
            return Err("invalid analysis limits");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct RobustStats {
    pub count: usize,
    pub mean_ms: f64,
    pub median_ms: f64,
    pub mad_ms: f64,
    pub sample_stddev_ms: Option<f64>,
}

pub(crate) fn median(values: &mut [f64]) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 0 {
        values[middle - 1] / 2.0 + values[middle] / 2.0
    } else {
        values[middle]
    }
}

pub fn robust_stats(values: &[f64]) -> Option<RobustStats> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let count = values.len();
    let mean_ms = values.iter().sum::<f64>() / count as f64;
    let median_ms = median(&mut values.to_vec());
    let mad_ms = median(
        &mut values
            .iter()
            .map(|v| (v - median_ms).abs())
            .collect::<Vec<_>>(),
    );
    let stats = RobustStats {
        count,
        mean_ms,
        median_ms,
        mad_ms,
        sample_stddev_ms: (count > 1).then(|| {
            (values.iter().map(|v| (v - mean_ms).powi(2)).sum::<f64>() / (count - 1) as f64).sqrt()
        }),
    };
    (stats.mean_ms.is_finite()
        && stats.median_ms.is_finite()
        && stats.mad_ms.is_finite()
        && stats.sample_stddev_ms.is_none_or(f64::is_finite))
    .then_some(stats)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub distance_m: f64,
    pub elapsed_ms: f64,
    pub inputs: Option<Inputs>,
    pub position_m: Option<[f64; 3]>,
}

#[derive(Clone, Debug)]
pub(crate) struct Lap {
    pub sequence: u32,
    pub number: u8,
    pub total_ms: Option<u32>,
    pub samples: Vec<Sample>,
    pub reasons: Vec<&'static str>,
    started: bool,
    start_us: u64,
    observation_us: u64,
    observation_distance_m: Option<f64>,
    events: Vec<RejectionEvent>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct RejectionEvent {
    pub reason: String,
    pub detected_us: u64,
    pub distance_m: Option<f64>,
}

impl Lap {
    fn reject(&mut self, reason: &'static str) {
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
            self.events.push(RejectionEvent {
                reason: reason.into(),
                detected_us: self.observation_us,
                distance_m: self.observation_distance_m,
            });
        }
    }

    pub fn eligible(&self) -> bool {
        self.total_ms.is_some() && self.reasons.is_empty()
    }

    pub fn at(&self, distance_m: f64, config: &Config) -> Option<Sample> {
        if !distance_m.is_finite() {
            return None;
        }
        let upper = self.samples.partition_point(|p| p.distance_m < distance_m);
        let right = *self.samples.get(upper)?;
        if right.distance_m == distance_m {
            return Some(right);
        }
        let left = *self.samples.get(upper.checked_sub(1)?)?;
        let gap = right.distance_m - left.distance_m;
        if gap <= 0.0
            || gap > config.max_gap_m
            || right.elapsed_ms - left.elapsed_ms > config.max_gap_us as f64 / 1000.0
        {
            return None;
        }
        let f = (distance_m - left.distance_m) / gap;
        let interpolate = |a: f64, b: f64| a + (b - a) * f;
        let inputs = left.inputs.zip(right.inputs).map(|(a, b)| Inputs {
            speed_mps: interpolate(a.speed_mps, b.speed_mps),
            throttle: interpolate(a.throttle, b.throttle),
            brake: interpolate(a.brake, b.brake),
            gear: if f < 0.5 { a.gear } else { b.gear },
            rpm: if f < 0.5 { a.rpm } else { b.rpm },
        });
        Some(Sample {
            distance_m,
            elapsed_ms: interpolate(left.elapsed_ms, right.elapsed_ms),
            inputs,
            position_m: left
                .position_m
                .zip(right.position_m)
                .map(|(a, b)| std::array::from_fn(|i| interpolate(a[i], b[i]))),
        })
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TraceDifference {
    pub distance_m: f64,
    pub cumulative_delta_ms: f64,
    pub speed_delta_mps: Option<f64>,
    pub throttle_delta: Option<f64>,
    pub brake_delta: Option<f64>,
    pub line_separation_m: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Microsector {
    pub start_m: f64,
    pub end_m: f64,
    pub delta_ms: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Comparison {
    pub reference_sequence: u32,
    pub total_delta_ms: i64,
    pub trace: Vec<TraceDifference>,
    pub microsectors: Vec<Microsector>,
}

fn compare(lap: &Lap, reference: &Lap, length: f64, config: &Config) -> Comparison {
    let mut trace = Vec::new();
    let mut microsectors = Vec::new();
    let steps = (length / config.sample_step_m).ceil() as usize;
    for step in 0..=steps.min(100_000) {
        let distance_m = (step as f64 * config.sample_step_m).min(length);
        if let Some((a, b)) = lap
            .at(distance_m, config)
            .zip(reference.at(distance_m, config))
        {
            trace.push(TraceDifference {
                distance_m,
                cumulative_delta_ms: a.elapsed_ms - b.elapsed_ms,
                speed_delta_mps: a
                    .inputs
                    .zip(b.inputs)
                    .map(|(a, b)| a.speed_mps - b.speed_mps),
                throttle_delta: a.inputs.zip(b.inputs).map(|(a, b)| a.throttle - b.throttle),
                brake_delta: a.inputs.zip(b.inputs).map(|(a, b)| a.brake - b.brake),
                line_separation_m: a
                    .position_m
                    .zip(b.position_m)
                    .map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()),
            });
        }
    }
    for step in 0..(length / config.microsector_m).ceil() as usize {
        let start_m = step as f64 * config.microsector_m;
        let end_m = (start_m + config.microsector_m).min(length);
        if let Some(((a0, a1), (b0, b1))) = lap.at(start_m, config).zip(lap.at(end_m, config)).zip(
            reference
                .at(start_m, config)
                .zip(reference.at(end_m, config)),
        ) {
            microsectors.push(Microsector {
                start_m,
                end_m,
                delta_ms: (a1.elapsed_ms - a0.elapsed_ms) - (b1.elapsed_ms - b0.elapsed_ms),
            });
        }
    }
    Comparison {
        reference_sequence: reference.sequence,
        total_delta_ms: i64::from(lap.total_ms.unwrap()) - i64::from(reference.total_ms.unwrap()),
        trace,
        microsectors,
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LapResult {
    pub sequence: u32,
    pub observed_number: u8,
    pub total_ms: Option<u32>,
    pub eligible: bool,
    pub rejection_reasons: Vec<String>,
    pub samples: usize,
    pub observed_start_m: Option<f64>,
    pub observed_end_m: Option<f64>,
    pub comparison: Option<Comparison>,
    pub start_us: u64,
    pub end_us: u64,
    pub rejection_events: Vec<RejectionEvent>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SessionReport {
    pub context: Context,
    pub omitted_laps: u64,
    pub laps: Vec<LapResult>,
    pub pace: Option<RobustStats>,
    pub reference_sequence: Option<u32>,
    pub track: Option<TrackModel>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Diagnostics {
    pub frames: u64,
    pub invalid_frames: u64,
    pub missing_lap_clock_frames: u64,
    pub eligible_laps: u64,
    pub rejected_laps: u64,
    pub last_rejection: Option<&'static str>,
    pub context_changes: u64,
    pub discontinuities: u64,
    pub omitted_sessions: u64,
    pub lap_observations: u64,
    pub aligned_input_observations: u64,
    pub aligned_position_observations: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub algorithm_version: String,
    pub config: Config,
    pub diagnostics: Diagnostics,
    pub sessions: Vec<SessionReport>,
    pub limitations: Vec<String>,
}

struct Session {
    context: Context,
    laps: Vec<Lap>,
    omitted: u64,
}

pub struct Engine {
    config: Config,
    diagnostics: Diagnostics,
    sessions: Vec<Session>,
    current: Option<Lap>,
    previous: Option<(LapProgress, u64)>,
    last_capture_us: Option<u64>,
    last_game_time_s: Option<f64>,
    next_sequence: u32,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(Config::default()).expect("valid built-in limits")
    }
}

impl Engine {
    pub fn new(config: Config) -> Result<Self, &'static str> {
        config.validate()?;
        Ok(Self {
            config,
            diagnostics: Diagnostics::default(),
            sessions: Vec::new(),
            current: None,
            previous: None,
            last_capture_us: None,
            last_game_time_s: None,
            next_sequence: 1,
        })
    }

    pub fn diagnostics(&self) -> Diagnostics {
        self.diagnostics
    }

    pub fn interrupt(&mut self, reason: &'static str) {
        let active = self.current.is_some() || self.previous.is_some();
        if let Some(lap) = &mut self.current {
            lap.reject(reason);
        }
        self.previous = None;
        if active {
            self.diagnostics.discontinuities += 1;
        }
    }

    fn finish(&mut self, total_ms: Option<u32>, detected_us: u64) {
        let Some(mut lap) = self.current.take() else {
            return;
        };
        lap.total_ms = total_ms.filter(|&v| v > 0);
        lap.observation_us = detected_us;
        lap.observation_distance_m = None;
        // The game can reset the lap clock before its distance crosses the timing line.
        if let Some(total) = lap.total_ms {
            lap.samples
                .retain(|sample| sample.elapsed_ms <= f64::from(total));
        }
        let length = self.sessions.last().and_then(|s| s.context.track_length_m);
        if !lap.started {
            lap.reject("partial_start");
        }
        if lap.samples.len() < 3 {
            lap.reject("insufficient_samples");
        }
        if lap
            .samples
            .first()
            .is_none_or(|v| v.distance_m > self.config.boundary_m)
        {
            lap.reject("missing_start_coverage");
        }
        if length.is_none_or(|length| {
            lap.samples
                .last()
                .is_none_or(|v| v.distance_m < length - self.config.boundary_m)
        }) {
            lap.reject("missing_end_coverage");
        }
        if lap.total_ms.is_none_or(|total| {
            lap.samples
                .last()
                .is_some_and(|v| v.elapsed_ms > f64::from(total))
        }) {
            lap.reject("unconfirmed_finish");
        }
        if lap.eligible() {
            self.diagnostics.eligible_laps += 1;
        } else {
            self.diagnostics.rejected_laps += 1;
            self.diagnostics.last_rejection = lap.reasons.first().copied();
        }
        let session = self.sessions.last_mut().expect("lap has a session");
        if session.laps.len() == self.config.max_laps {
            session.laps.remove(0);
            session.omitted += 1;
        }
        session.laps.push(lap);
    }

    pub fn ingest(&mut self, frame: &Frame) -> Result<(), &'static str> {
        if let Err(error) = frame.validate() {
            self.diagnostics.invalid_frames += 1;
            self.interrupt("invalid_frame");
            return Err(error);
        }
        if self.last_capture_us.is_some_and(|v| frame.captured_us < v) {
            self.diagnostics.invalid_frames += 1;
            self.interrupt("capture_clock_reversed");
            return Err("capture clock reversed");
        }
        self.last_capture_us = Some(frame.captured_us);
        self.diagnostics.frames += 1;
        if let Some(lap) = &mut self.current {
            lap.observation_us = frame.captured_us;
            lap.observation_distance_m = None;
        }
        if self
            .sessions
            .last()
            .is_none_or(|s| s.context.conflicts_with(&frame.context))
        {
            self.finish(None, frame.captured_us);
            if self.sessions.len() == self.config.max_sessions {
                self.sessions.remove(0);
                self.diagnostics.omitted_sessions += 1;
            }
            self.sessions.push(Session {
                context: frame.context.clone(),
                laps: Vec::new(),
                omitted: 0,
            });
            self.previous = None;
            self.last_game_time_s = None;
            self.next_sequence = 1;
            self.diagnostics.context_changes += 1;
        }
        self.sessions
            .last_mut()
            .unwrap()
            .context
            .enrich(&frame.context);
        if frame.discontinuity {
            self.interrupt("queue_loss");
        }
        if frame.missing_source_context {
            self.interrupt("missing_source_context");
        }
        if frame
            .game_time_s
            .zip(self.last_game_time_s)
            .is_some_and(|(new, old)| new + 0.001 < old)
        {
            self.interrupt("game_clock_reversed");
        }
        self.last_game_time_s = frame.game_time_s;
        if !frame.driving {
            self.interrupt("not_driving");
            return Ok(());
        }
        let Some(channel) = frame.lap.filter(|v| v.age_us <= self.config.max_gap_us) else {
            self.diagnostics.missing_lap_clock_frames += 1;
            self.interrupt("missing_lap_clock");
            return Ok(());
        };
        let Some(length) = frame
            .context
            .track_length_m
            .filter(|length| *length > 2.0 * self.config.boundary_m)
        else {
            self.interrupt("missing_track_length");
            return Ok(());
        };
        let progress = channel.value;
        let received_us = frame.captured_us - channel.age_us;
        let crossed = self.previous.is_some_and(|(old, received)| {
            old.distance_m >= length - self.config.boundary_m
                && progress.distance_m <= self.config.boundary_m
                && progress.distance_m >= 0.0
                && (progress.elapsed_ms < old.elapsed_ms || old.elapsed_ms == 0)
                && (progress.number == old.number
                    || progress.number == old.number.saturating_add(1))
                && received_us >= received
                && received_us - received <= self.config.max_gap_us
        });
        let started = self.previous.is_some_and(|(old, _)| {
            old.distance_m < 0.0 && (0.0..=self.config.boundary_m).contains(&progress.distance_m)
        });
        if crossed {
            let confirmed = self
                .previous
                .filter(|(old, _)| {
                    old.elapsed_ms > 0
                        && progress.previous_ms > 0
                        && u64::from(progress.previous_ms.abs_diff(old.elapsed_ms)) * 1000
                            <= self.config.max_gap_us
                })
                .map(|_| progress.previous_ms);
            self.finish(confirmed, frame.captured_us);
        }
        if self.current.is_none() {
            self.current = Some(Lap {
                sequence: self.next_sequence,
                number: progress.number,
                total_ms: None,
                samples: Vec::new(),
                reasons: Vec::new(),
                started: crossed
                    || started
                    || (progress.distance_m == 0.0 && progress.elapsed_ms == 0),
                start_us: frame.captured_us,
                observation_us: frame.captured_us,
                observation_distance_m: Some(progress.distance_m),
                events: Vec::new(),
            });
            self.next_sequence = self.next_sequence.saturating_add(1);
        }
        let lap = self.current.as_mut().unwrap();
        lap.observation_us = frame.captured_us;
        lap.observation_distance_m = Some(progress.distance_m);
        if started {
            lap.started = true;
        }
        if progress.invalid {
            lap.reject("invalid_lap");
        }
        if progress.pit {
            lap.reject("pit_lap");
        }
        if frame.caution == Some(true) {
            lap.reject("caution");
        }
        if frame.caution.is_none() && frame.context.session_type != Some(18) {
            lap.reject("unknown_flags");
        }
        if frame.context.track_id.is_none() && frame.context.mod_track.is_none() {
            lap.reject("unknown_track_identity");
        }
        if frame.context.session_type.is_none() {
            lap.reject("unknown_session_type");
        }
        let descriptor = &self.sessions.last().unwrap().context;
        if (descriptor.team_id.is_some() && frame.context.team_id.is_none())
            || (descriptor.compound.is_some() && frame.context.compound.is_none())
        {
            lap.reject("missing_comparison_metadata");
        }
        if self.previous.is_some_and(|(old, _)| {
            old.distance_m >= length - self.config.boundary_m
                && progress.distance_m >= length - self.config.boundary_m
                && progress.elapsed_ms < old.elapsed_ms
                && (progress.number != old.number || progress.previous_ms != old.previous_ms)
        }) {
            // Timing and progress can update on adjacent ticks; wait for distance to wrap.
            return Ok(());
        }
        if let Some((old, received)) = self.previous.filter(|_| !crossed) {
            if received_us < received
                || received_us - received > self.config.max_gap_us
                || progress.distance_m - old.distance_m > self.config.max_gap_m
                || u64::from(progress.elapsed_ms.saturating_sub(old.elapsed_ms)) * 1000
                    > self.config.max_gap_us
            {
                lap.reject("sample_gap");
            }
            if progress.distance_m < old.distance_m || progress.elapsed_ms < old.elapsed_ms {
                lap.reject("progress_reversed");
            }
            let boundary_counter = progress.number == old.number.saturating_add(1)
                && ((old.distance_m >= length - self.config.boundary_m
                    && progress.distance_m >= length - self.config.boundary_m)
                    || (old.distance_m <= self.config.boundary_m
                        && progress.distance_m <= self.config.boundary_m));
            if progress.number != old.number && !boundary_counter {
                lap.reject("lap_counter_jump");
            }
        }
        if progress.distance_m >= 0.0 {
            let aligned = |source, frame_id, age_us: u64| {
                source == channel.source
                    && frame_id == channel.frame
                    && age_us.abs_diff(channel.age_us) <= self.config.max_alignment_us
            };
            let sample = Sample {
                distance_m: progress.distance_m,
                elapsed_ms: f64::from(progress.elapsed_ms),
                inputs: frame
                    .inputs
                    .filter(|v| aligned(v.source, v.frame, v.age_us))
                    .map(|v| v.value),
                position_m: frame
                    .position_m
                    .filter(|v| aligned(v.source, v.frame, v.age_us))
                    .map(|v| v.value),
            };
            self.diagnostics.lap_observations += 1;
            self.diagnostics.aligned_input_observations += u64::from(sample.inputs.is_some());
            self.diagnostics.aligned_position_observations +=
                u64::from(sample.position_m.is_some());
            if let Some(last) = lap
                .samples
                .last_mut()
                .filter(|v| v.distance_m == sample.distance_m && v.elapsed_ms == sample.elapsed_ms)
            {
                if sample.inputs.is_some() {
                    last.inputs = sample.inputs;
                }
                if sample.position_m.is_some() {
                    last.position_m = sample.position_m;
                }
            } else if lap
                .samples
                .last()
                .is_none_or(|v| sample.distance_m >= v.distance_m + self.config.sample_step_m)
            {
                if lap.samples.len() == self.config.max_samples {
                    lap.reject("sample_limit");
                } else {
                    lap.samples.push(sample);
                }
            }
        }
        self.previous = Some((progress, received_us));
        Ok(())
    }

    pub fn report(&self) -> Report {
        let sessions = self
            .sessions
            .iter()
            .map(|session| {
                let reference = session
                    .laps
                    .iter()
                    .filter(|lap| lap.eligible())
                    .min_by_key(|lap| lap.total_ms);
                let values: Vec<_> = session
                    .laps
                    .iter()
                    .filter(|lap| lap.eligible())
                    .map(|lap| f64::from(lap.total_ms.unwrap()))
                    .collect();
                let length = session.context.track_length_m.unwrap_or(0.0);
                SessionReport {
                    context: session.context.clone(),
                    omitted_laps: session.omitted,
                    reference_sequence: reference.map(|lap| lap.sequence),
                    pace: robust_stats(&values),
                    laps: session
                        .laps
                        .iter()
                        .map(|lap| LapResult {
                            sequence: lap.sequence,
                            observed_number: lap.number,
                            total_ms: lap.total_ms,
                            eligible: lap.eligible(),
                            rejection_reasons: lap
                                .reasons
                                .iter()
                                .map(|v| (*v).to_owned())
                                .collect(),
                            samples: lap.samples.len(),
                            observed_start_m: lap.samples.first().map(|v| v.distance_m),
                            observed_end_m: lap.samples.last().map(|v| v.distance_m),
                            comparison: reference
                                .filter(|r| lap.eligible() && r.sequence != lap.sequence)
                                .map(|r| compare(lap, r, length, &self.config)),
                            start_us: lap.start_us,
                            end_us: lap.observation_us,
                            rejection_events: lap.events.clone(),
                        })
                        .collect(),
                    track: track::learn(&session.laps, length, &self.config),
                }
            })
            .collect();
        Report {
            schema_version: SCHEMA_VERSION, algorithm_version: ALGORITHM_VERSION.into(), config: self.config.clone(), diagnostics: self.diagnostics, sessions,
            limitations: [
                "Observed differences are not proof of driving errors or their causes.",
                "Comparisons are restricted to the same observed context; fuel, setup, assists and full track conditions remain unverified.",
                "Inputs and positions require matching source/frame; missing channels and out-of-range distances are never filled with zero or extrapolated.",
                "Only retained laps and sessions contribute to statistics and references; omitted counts are explicit. The unfinished current lap is excluded.",
                "Track geometry is the driven line; curve IDs and geometric thresholds are experimental, not official corners.",
                "Synthetic tests do not validate coaching accuracy, game FPS impact or real-world vehicle dynamics.",
            ].iter().map(|v| (*v).to_owned()).collect(),
        }
    }
}

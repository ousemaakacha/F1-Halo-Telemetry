use super::{
    model::{Context, Frame, Inputs, LapProgress, SCHEMA_VERSION},
    quality::{QualityReport, QualityTracker, Stamp},
    track::{self, TrackModel},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod boundary;
mod capabilities;
pub use capabilities::FieldCapability;
mod metadata;
mod observations;
pub use metadata::{MetadataChange, MetadataStamp};
pub use observations::InterruptionEpisode;
mod lifecycle;
pub use boundary::{LapBoundaryEvent, LapStartState};
pub use lifecycle::{
    DescriptiveSegment, FlashbackEvent, PauseEvent, PauseEvidence, TelemetryIntegrity,
};
use lifecycle::{PendingRewind, Suspension};

pub const ALGORITHM_VERSION: &str = "rie-deterministic-7.2";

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
    pub stamp: Option<Stamp>,
    game_time_s: Option<f64>,
    game_frame: Option<u32>,
    timeline: u64,
    span: u32,
}

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub enum LapConfirmation {
    #[default]
    Provisional,
    Confirmed,
    Invalidated,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ComparisonConditions {
    setup: Option<super::model::Setup>,
    weather: Option<u8>,
    traction_control: Option<u8>,
    abs: Option<bool>,
    actual_compound: Option<u8>,
}

impl ComparisonConditions {
    fn observed(frame: &Frame) -> Self {
        Self {
            setup: frame.extra.setup.map(|v| v.value),
            weather: frame.extra.conditions.and_then(|v| v.value.weather),
            traction_control: frame.extra.resources.and_then(|v| v.value.traction_control),
            abs: frame.extra.resources.and_then(|v| v.value.abs),
            actual_compound: frame.extra.tyre_state.and_then(|v| v.value.actual_compound),
        }
    }

    fn update(&mut self, frame: &Frame) -> bool {
        fn merge<T: Copy + PartialEq>(old: &mut Option<T>, new: Option<T>) -> bool {
            let changed = old.zip(new).is_some_and(|(a, b)| a != b);
            *old = old.or(new);
            changed
        }
        let next = Self::observed(frame);
        let changes = [
            merge(&mut self.setup, next.setup),
            merge(&mut self.weather, next.weather),
            merge(&mut self.traction_control, next.traction_control),
            merge(&mut self.abs, next.abs),
            merge(&mut self.actual_compound, next.actual_compound),
        ];
        changes.into_iter().any(|v| v)
    }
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
    observation: Option<RejectionEvidence>,
    events: Vec<RejectionEvent>,
    confirmation: LapConfirmation,
    history_number: Option<u8>,
    history_attempts: u64,
    history_unmatched_observations: u64,
    history_matched_observations: u64,
    history_first_match_us: Option<u64>,
    pub conditions: ComparisonConditions,
    condition_history: Vec<(u64, ComparisonConditions, [Option<MetadataStamp>; 5])>,
    condition_stamps: [Option<MetadataStamp>; 5],
    pauses: Vec<PauseEvent>,
    flashbacks: u32,
    span: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct RejectionEvent {
    pub reason: String,
    pub detected_us: u64,
    pub distance_m: Option<f64>,
    pub requirement: &'static str,
    pub evidence: Option<RejectionEvidence>,
    pub metadata_changes: Vec<MetadataChange>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct RejectionEvidence {
    pub observed_us: u64,
    pub identity: super::model::Identity,
    pub track_id: Option<i8>,
    pub stable_track_identity_available: bool,
    pub session_type: Option<u8>,
    pub game_time_s: Option<f64>,
    pub lap: Option<super::model::Channel<LapProgress>>,
    pub position_m: Option<super::model::Channel<[f64; 3]>>,
    pub pause: Option<super::model::Channel<bool>>,
    pub driving: bool,
    pub caution: Option<bool>,
    pub history_available: bool,
    pub routing: Option<super::model::AnalysisRoute>,
    pub previous_lap: Option<LapProgress>,
    pub previous_lap_received_us: Option<u64>,
}

impl RejectionEvidence {
    fn observe(frame: &Frame) -> Self {
        Self {
            observed_us: frame.captured_us,
            identity: frame.context.identity.clone(),
            track_id: frame.context.track_id,
            stable_track_identity_available: frame.context.track_id.is_some()
                || frame.context.mod_track.is_some(),
            session_type: frame.context.session_type,
            game_time_s: lifecycle::lap_game_time(frame),
            lap: frame.lap,
            position_m: frame.position_m,
            pause: frame.extra.pause,
            driving: frame.driving,
            caution: frame.caution,
            history_available: frame.extra.history.is_some(),
            routing: frame.extra.routing,
            previous_lap: None,
            previous_lap_received_us: None,
        }
    }
}

impl RejectionEvent {
    fn new(
        reason: &str,
        detected_us: u64,
        distance_m: Option<f64>,
        evidence: Option<RejectionEvidence>,
    ) -> Self {
        let requirement = match reason {
            "unknown_track_identity" => {
                "An observed stable track ID or mod track key is required; a name or length is insufficient."
            }
            "pause_resume_unverified" => {
                "Resume needs comparable observed game clocks, lap progress and spatial continuity within analysis.config limits."
            }
            "invalid_lap" | "history_invalidated" => {
                "Official lap invalidity excludes performance references independently of telemetry integrity."
            }
            "not_driving" => {
                "Fresh session and driver/result activity must support driving; unavailable activity is not a measured zero."
            }
            "progress_reversed" => {
                "Lap distance and elapsed time must be monotone on the retained analytical branch."
            }
            "lap_counter_jump" => "Lap number may change only across a supported timing boundary.",
            "sample_gap" => {
                "Observed receive time, elapsed lap time and distance gaps must satisfy analysis.config; absence is not interpolated."
            }
            "flashback" | "flashback_unresolved" => {
                "Flashback excludes performance use; analytical rollback also needs an observed target and retained prefix."
            }
            "unconfirmed_finish" | "history_time_conflict" => {
                "Final lap time needs an unambiguous supported completion or matching official history."
            }
            "partial_start" | "missing_start_coverage" => {
                "The beginning of the timed lap must be observed within analysis.config.boundary_m."
            }
            "missing_end_coverage" => {
                "The end of the lap must have sufficient observed coverage before the timing boundary."
            }
            "queue_loss" | "missing_source_context" => {
                "The retained branch must not bridge unobserved input or missing source identity."
            }
            "unknown_flags" | "caution" => {
                "Applicable flags must be observed and must permit a performance comparison."
            }
            "pit_lap" => "A lap involving observed pit activity is not a performance reference.",
            "comparison_conditions_changed" | "missing_comparison_metadata" => {
                "Observed comparison metadata must remain compatible; missing values do not prove equivalence."
            }
            _ => {
                "The named rule and analysis.config define the required evidence; unavailable values remain unavailable."
            }
        };
        Self {
            reason: reason.into(),
            detected_us,
            distance_m,
            requirement,
            evidence,
            metadata_changes: Vec::new(),
        }
    }
}

impl Lap {
    fn reject(&mut self, reason: &'static str) {
        self.reject_at(reason, self.observation_us, self.observation_distance_m);
    }

    fn reject_at(&mut self, reason: &'static str, detected_us: u64, distance_m: Option<f64>) {
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
            self.events.push(RejectionEvent::new(
                reason,
                detected_us,
                distance_m,
                self.observation.clone(),
            ));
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
            || left.span != right.span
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
            stamp: None,
            game_time_s: None,
            game_frame: None,
            timeline: right.timeline,
            span: right.span,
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
    pub completion: &'static str,
    pub history_match_attempts: u64,
    pub history_unmatched_observations: u64,
    pub history_matched_record_observations: u64,
    pub history_first_match_us: Option<u64>,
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
    pub confirmation: LapConfirmation,
    pub history_number: Option<u8>,
    pub aligned_input_samples: usize,
    pub aligned_position_samples: usize,
    pub official_game_validity: LapConfirmation,
    pub telemetry_integrity: TelemetryIntegrity,
    pub performance_reference_eligible: bool,
    pub confirmed_reference_eligible: bool,
    pub descriptive_analysis_eligible: bool,
    pub descriptive_segments: Vec<DescriptiveSegment>,
    pub pauses_present: bool,
    pub pauses: Vec<PauseEvent>,
    pub flashbacks_present: bool,
    pub flashbacks: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SessionReport {
    pub field_capabilities: Vec<FieldCapability>,
    pub interruption_episodes: Vec<InterruptionEpisode>,
    pub omitted_interruption_episodes: u64,
    pub official_records_without_retained_analytical_match: Vec<super::model::HistoryLap>,
    pub unfinished_current_lap: Option<UnfinishedLap>,
    pub context: Context,
    pub omitted_laps: u64,
    pub laps: Vec<LapResult>,
    pub pace: Option<RobustStats>,
    pub reference_sequence: Option<u32>,
    pub confirmed_reference_sequence: Option<u32>,
    pub source_readiness: SourceReadiness,
    pub track: Option<TrackModel>,
    pub quality: QualityReport,
    pub observed_end_us: u64,
    pub flashbacks: Vec<FlashbackEvent>,
    pub lap_start_state: LapStartState,
    pub lap_boundary_events: Vec<LapBoundaryEvent>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct UnfinishedLap {
    pub sequence: u32,
    pub observed_number: u8,
    pub started: bool,
    pub spatial_samples: usize,
    pub observed_start_m: Option<f64>,
    pub observed_end_m: Option<f64>,
    pub rejection_reasons: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Diagnostics {
    pub interruption_episodes: u64,
    pub inactive_observations: u64,
    pub gap_observations: u64,
    pub progress_reversal_observations: u64,
    pub history_unique_updates: u64,
    pub history_duplicate_observations: u64,
    pub history_match_attempts: u64,
    pub history_matched_record_observations: u64,
    pub history_unique_unmatched_analytical_laps: u64,
    pub history_late_first_matches: u64,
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
    pub history_updates: u64,
    pub history_confirmations: u64,
    pub history_invalidations: u64,
    pub history_unmatched_laps: u64,
    pub late_input_associations: u64,
    pub unique_input_samples: u64,
    pub duplicate_input_observations: u64,
    pub associated_input_lap_samples: u64,
    pub driving_unique_lap_samples: u64,
    pub pauses: u64,
    pub verified_pause_resumes: u64,
    pub flashbacks: u64,
    pub flashback_events: u64,
    pub supported_rollbacks: u64,
    pub unresolved_rollbacks: u64,
    pub prestart_observations: u64,
    pub boundaries_pending: u64,
    pub boundaries_reconciled: u64,
    pub boundaries_unresolved: u64,
    pub boundary_wait_max_us: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub algorithm_version: String,
    pub config: Config,
    pub diagnostics: Diagnostics,
    pub sessions: Vec<SessionReport>,
    pub limitations: Vec<String>,
    pub quality: QualityReport,
    pub retained_laps_by_rejection_reason: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct SourceReadiness {
    pub declared_route: Option<super::model::AnalysisRoute>,
    pub game_clock_observed: bool,
    pub stable_track_identity_observed: bool,
    pub lap_history_observed: bool,
    pub flashback_target_observed: bool,
}

impl SourceReadiness {
    fn observe(&mut self, frame: &Frame) {
        self.declared_route = frame.extra.routing.or(self.declared_route);
        self.game_clock_observed |= lifecycle::lap_game_time(frame).is_some();
        self.stable_track_identity_observed |=
            frame.context.track_id.is_some() || frame.context.mod_track.is_some();
        self.lap_history_observed |= frame.extra.history.is_some();
        self.flashback_target_observed |= frame.extra.flashback.is_some();
    }
}

struct Session {
    field_tracker: capabilities::FieldTracker,
    interruptions: Vec<InterruptionEpisode>,
    omitted_interruptions: u64,
    history_latest: Vec<super::model::HistoryLap>,
    context: Context,
    laps: Vec<Lap>,
    omitted: u64,
    quality: QualityTracker,
    history_stamp: Option<(Stamp, usize)>,
    observed_end_us: u64,
    flashbacks: Vec<FlashbackEvent>,
    history_after_us: u64,
    source_readiness: SourceReadiness,
    lap_start_state: LapStartState,
    boundaries: Vec<LapBoundaryEvent>,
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
    quality: QualityTracker,
    timeline: u64,
    suspension: Option<Suspension>,
    pending_rewind: Option<PendingRewind>,
    last_flashback_stamp: Option<Stamp>,
    previous_game_time_s: Option<f64>,
    rewind_started_us: Option<u64>,
    resume_context_pending_since_us: Option<u64>,
    pending_boundary: Option<boundary::PendingBoundary>,
    awaiting_timed_start: bool,
    recovery_after_flashback: bool,
    interruption_open: bool,
    interruption_index: Option<usize>,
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
            quality: QualityTracker::default(),
            timeline: 0,
            suspension: None,
            pending_rewind: None,
            last_flashback_stamp: None,
            previous_game_time_s: None,
            rewind_started_us: None,
            resume_context_pending_since_us: None,
            pending_boundary: None,
            awaiting_timed_start: false,
            recovery_after_flashback: false,
            interruption_open: false,
            interruption_index: None,
        })
    }

    pub fn diagnostics(&self) -> Diagnostics {
        self.diagnostics
    }

    pub fn interrupt(&mut self, reason: &'static str) {
        self.end_pending_boundary(
            self.last_capture_us.unwrap_or(0),
            "interrupted_before_reconciliation",
        );
        let active = self.current.is_some() || self.previous.is_some();
        if let Some(lap) = &mut self.current {
            lap.reject(reason);
            lap.span = lap.span.saturating_add(1);
        }
        self.previous = None;
        self.previous_game_time_s = None;
        if active {
            self.diagnostics.discontinuities += 1;
            self.note_interruption(reason);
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
        if lap.reasons.contains(&"invalid_lap") {
            lap.confirmation = LapConfirmation::Invalidated;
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
        if let Some(lap) = &mut self.current {
            lap.observation_us = frame.captured_us;
            lap.observation_distance_m = None;
            lap.observation = None;
        }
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
            lap.observation = Some(RejectionEvidence::observe(frame));
            if let Some(evidence) = &mut lap.observation {
                evidence.previous_lap = self.previous.map(|v| v.0);
                evidence.previous_lap_received_us = self.previous.map(|v| v.1);
            }
        }
        if self
            .sessions
            .last()
            .is_none_or(|s| s.context.conflicts_with(&frame.context))
        {
            let same_game_session = self
                .sessions
                .last()
                .is_some_and(|s| s.context.same_game_session(&frame.context));
            let previous_timeline = self.timeline;
            let context_interrupted_rewind = same_game_session && self.has_pending_rewind();
            self.end_pending_lifecycle(frame.captured_us);
            self.end_pending_boundary(frame.captured_us, "context_changed");
            self.close_interruption(frame.captured_us);
            self.finish(None, frame.captured_us);
            if self.sessions.len() == self.config.max_sessions {
                self.sessions.remove(0);
                self.diagnostics.omitted_sessions += 1;
            }
            self.sessions.push(Session {
                field_tracker: capabilities::FieldTracker::default(),
                interruptions: Vec::new(),
                omitted_interruptions: 0,
                history_latest: Vec::new(),
                context: frame.context.clone(),
                laps: Vec::new(),
                omitted: 0,
                quality: QualityTracker::default(),
                history_stamp: None,
                observed_end_us: frame.captured_us,
                flashbacks: Vec::new(),
                history_after_us: 0,
                source_readiness: SourceReadiness::default(),
                lap_start_state: LapStartState::default(),
                boundaries: Vec::new(),
            });
            self.quality.reset_stamps();
            self.previous = None;
            self.last_game_time_s = None;
            self.next_sequence = 1;
            self.timeline = if same_game_session {
                previous_timeline
            } else {
                frame.context.identity.timeline
            };
            self.suspension = None;
            self.pending_rewind = None;
            self.last_flashback_stamp = None;
            self.previous_game_time_s = None;
            self.rewind_started_us = None;
            self.resume_context_pending_since_us = None;
            self.awaiting_timed_start = false;
            self.recovery_after_flashback = false;
            self.diagnostics.context_changes += 1;
            if context_interrupted_rewind {
                self.discard_other_context_branches(frame);
            }
        }
        self.sessions
            .last_mut()
            .unwrap()
            .context
            .enrich(&frame.context);
        self.sessions.last_mut().unwrap().observed_end_us = frame.captured_us;
        self.sessions
            .last_mut()
            .unwrap()
            .source_readiness
            .observe(frame);
        self.sessions.last_mut().unwrap().field_tracker.observe(
            frame,
            self.config.max_alignment_us,
            self.config.max_gap_us,
        );
        self.quality.observe(frame, &self.config);
        let inputs = self.quality.input_counts();
        self.diagnostics.unique_input_samples = inputs.unique_source_samples;
        self.diagnostics.duplicate_input_observations = inputs.duplicate_observations;
        self.diagnostics.associated_input_lap_samples = inputs.associated_unique_lap_samples;
        self.diagnostics.driving_unique_lap_samples = self.quality.driving_lap_samples();
        self.sessions
            .last_mut()
            .unwrap()
            .quality
            .observe(frame, &self.config);
        if frame.discontinuity {
            self.interrupt("queue_loss");
        }
        if frame.missing_source_context {
            self.interrupt("missing_source_context");
        }
        let lifecycle = self.observe_lifecycle(frame);
        if lifecycle.suspend {
            if self.suspension.is_some() {
                // Driving analysis is suspended; authoritative invalidations still apply.
                self.reconcile_history(frame);
                if let Some(channel) = frame
                    .lap
                    .filter(|v| v.age_us <= self.config.max_gap_us && v.value.invalid)
                {
                    if let Some(lap) = &mut self.current {
                        if channel.value.number == lap.number
                            && lap
                                .samples
                                .last()
                                .and_then(|s| s.stamp)
                                .is_none_or(|s| s.source == channel.source)
                        {
                            lap.observation_distance_m = Some(channel.value.distance_m);
                            lap.reject("invalid_lap");
                        }
                    }
                }
            }
            return Ok(());
        }
        self.reconcile_history(frame);
        self.associate_recent_channels(frame);
        if frame
            .game_time_s
            .zip(self.last_game_time_s)
            .is_some_and(|(new, old)| new + 0.001 < old)
        {
            self.interrupt("game_clock_reversed");
        }
        self.last_game_time_s = frame.game_time_s;
        let reacquiring = self.reacquiring_driving(frame);
        if !frame.driving && !reacquiring {
            self.diagnostics.inactive_observations += 1;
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
            .or_else(|| {
                reacquiring
                    .then(|| self.sessions.last().unwrap().context.track_length_m)
                    .flatten()
            })
            .filter(|length| *length > 2.0 * self.config.boundary_m)
        else {
            self.interrupt("missing_track_length");
            return Ok(());
        };
        let progress = channel.value;
        let received_us = frame.captured_us - channel.age_us;
        if progress.distance_m < 0.0 && self.current.is_none() {
            self.diagnostics.prestart_observations += 1;
            self.awaiting_timed_start = true;
            self.sessions.last_mut().unwrap().lap_start_state =
                LapStartState::AwaitingTimedLapStart;
            self.previous = Some((progress, received_us));
            self.previous_game_time_s = lifecycle::lap_game_time(frame);
            return Ok(());
        }
        if self.wait_for_boundary(frame, channel, length) {
            return Ok(());
        }
        let crossed = self.previous.is_some_and(|(old, received)| {
            old.distance_m >= length - self.config.boundary_m
                && progress.distance_m <= self.config.boundary_m
                && progress.distance_m >= 0.0
                && (progress.elapsed_ms < old.elapsed_ms || old.elapsed_ms == 0)
                && (progress.number == old.number
                    || progress.number == old.number.saturating_add(1))
                && received_us >= received
                && (lifecycle.resumed || received_us - received <= self.config.max_gap_us)
        });
        let started = self.previous.is_some_and(|(old, _)| {
            old.distance_m < 0.0
                && (0.0..=self.config.boundary_m).contains(&progress.distance_m)
                && u64::from(progress.elapsed_ms) * 1000 <= self.config.max_gap_us
        });
        if self.awaiting_timed_start
            && (started || (progress.distance_m == 0.0 && progress.elapsed_ms == 0))
        {
            self.previous = None;
            self.awaiting_timed_start = false;
        }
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
            self.reconcile_history(frame);
        }
        if self.current.is_none() {
            self.sessions.last_mut().unwrap().lap_start_state = LapStartState::ObservingLap;
            self.awaiting_timed_start = false;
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
                observation: Some(RejectionEvidence::observe(frame)),
                events: Vec::new(),
                confirmation: LapConfirmation::Provisional,
                history_number: (frame.context.session_type != Some(18)).then_some(progress.number),
                history_attempts: 0,
                history_unmatched_observations: 0,
                history_matched_observations: 0,
                history_first_match_us: None,
                conditions: ComparisonConditions::observed(frame),
                condition_history: vec![(
                    frame.captured_us,
                    ComparisonConditions::observed(frame),
                    metadata::stamps(frame),
                )],
                condition_stamps: metadata::stamps(frame),
                pauses: Vec::new(),
                flashbacks: 0,
                span: 0,
            });
            self.next_sequence = self.next_sequence.saturating_add(1);
        }
        self.apply_unresolved_rewind(frame);
        let confirming_pause_context = self.resume_context_pending_since_us.is_some();
        let lap = self.current.as_mut().unwrap();
        lap.observation_us = frame.captured_us;
        lap.observation_distance_m = Some(progress.distance_m);
        if confirming_pause_context {
            lap.reject("resume_context_pending");
        }
        let old_conditions = lap.conditions;
        if progress.distance_m < 0.0 || started || !lap.started {
            lap.conditions = ComparisonConditions::observed(frame);
            lap.condition_stamps = metadata::stamps(frame);
        } else {
            lap.observe_comparison(frame);
        }
        if lap.conditions != old_conditions {
            if lap.condition_history.len() == self.config.max_samples {
                lap.reject("sample_limit");
            } else {
                lap.condition_history.push((
                    frame.captured_us,
                    lap.conditions,
                    lap.condition_stamps,
                ));
            }
        }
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
        if !confirming_pause_context
            && frame.caution.is_none()
            && frame.context.session_type != Some(18)
        {
            lap.reject("unknown_flags");
        }
        if !confirming_pause_context
            && frame.context.track_id.is_none()
            && frame.context.mod_track.is_none()
        {
            lap.reject("unknown_track_identity");
        }
        if !confirming_pause_context && frame.context.session_type.is_none() {
            lap.reject("unknown_session_type");
        }
        let descriptor = &self.sessions.last().unwrap().context;
        if !confirming_pause_context
            && ((descriptor.team_id.is_some() && frame.context.team_id.is_none())
                || (descriptor.compound.is_some() && frame.context.compound.is_none()))
        {
            let first = !lap.reasons.contains(&"missing_comparison_metadata");
            lap.reject("missing_comparison_metadata");
            if first {
                let event = lap.events.last_mut().unwrap();
                for (field, before, after) in [
                    (
                        "context.team_id",
                        descriptor.team_id.map(u64::from),
                        frame.context.team_id.map(u64::from),
                    ),
                    (
                        "context.compound",
                        descriptor.compound.map(u64::from),
                        frame.context.compound.map(u64::from),
                    ),
                ] {
                    if before.is_some() && after.is_none() {
                        event.metadata_changes.push(MetadataChange {
                            field: field.into(),
                            previous_value: serde_json::json!(before),
                            current_value: serde_json::Value::Null,
                            previous_observation: None,
                            current_observation: None,
                            compared_us: frame.captured_us,
                        });
                    }
                }
            }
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
                || (!lifecycle.resumed && received_us - received > self.config.max_gap_us)
                || progress.distance_m - old.distance_m > self.config.max_gap_m
                || u64::from(progress.elapsed_ms.saturating_sub(old.elapsed_ms)) * 1000
                    > self.config.max_gap_us
            {
                lap.reject("sample_gap");
                self.diagnostics.gap_observations += 1;
                lap.span = lap.span.saturating_add(1);
            }
            if progress.distance_m < old.distance_m || progress.elapsed_ms < old.elapsed_ms {
                lap.reject("progress_reversed");
                self.diagnostics.progress_reversal_observations += 1;
                lap.span = lap.span.saturating_add(1);
            }
            let boundary_counter = progress.number == old.number.saturating_add(1)
                && ((old.distance_m >= length - self.config.boundary_m
                    && progress.distance_m >= length - self.config.boundary_m)
                    || (old.distance_m <= self.config.boundary_m
                        && progress.distance_m <= self.config.boundary_m));
            if progress.number != old.number && !boundary_counter {
                lap.reject("lap_counter_jump");
            }
            if channel.source == super::model::Source::Swofty
                && boundary_counter
                && old.distance_m <= self.config.boundary_m
                && progress.distance_m <= self.config.boundary_m
            {
                lap.number = progress.number;
                lap.history_number =
                    (frame.context.session_type != Some(18)).then_some(progress.number);
            }
        }
        if progress.distance_m >= 0.0 {
            let aligned = |source, frame_id, age_us: u64| {
                source == channel.source
                    && frame_id == channel.frame
                    && age_us <= self.config.max_gap_us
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
                stamp: Some(Stamp::from(&channel, frame.captured_us)),
                game_time_s: lifecycle::lap_game_time(frame),
                game_frame: frame.extra.lap_game_frame,
                timeline: frame.context.identity.timeline,
                span: lap.span,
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
                if last.stamp == sample.stamp && sample.inputs.is_some() {
                    last.inputs = sample.inputs;
                }
                if last.stamp == sample.stamp && sample.position_m.is_some() {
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
        self.previous_game_time_s = lifecycle::lap_game_time(frame);
        self.close_interruption(frame.captured_us);
        Ok(())
    }

    fn associate_recent_channels(&mut self, frame: &Frame) {
        let config = &self.config;
        let previous_lap = self.sessions.last_mut().and_then(|s| s.laps.last_mut());
        for lap in self.current.iter_mut().chain(previous_lap) {
            for sample in lap.samples.iter_mut().rev().take(64) {
                if sample.timeline != frame.context.identity.timeline {
                    continue;
                }
                let Some(stamp) = sample.stamp else { continue };
                if frame.captured_us.saturating_sub(stamp.received_us) > config.max_gap_us {
                    break;
                }
                if let Some(inputs) = frame.inputs.filter(|v| {
                    stamp.associates(Stamp::from(v, frame.captured_us), frame.captured_us, config)
                }) {
                    if sample.inputs.is_none() {
                        sample.inputs = Some(inputs.value);
                        self.diagnostics.late_input_associations += 1;
                    }
                }
                if let Some(position) = frame.position_m.filter(|v| {
                    stamp.associates(Stamp::from(v, frame.captured_us), frame.captured_us, config)
                }) {
                    if sample.position_m.is_none() {
                        sample.position_m = Some(position.value);
                    }
                }
            }
        }
    }

    fn reconcile_history(&mut self, frame: &Frame) {
        let Some(history) = frame
            .extra
            .history
            .as_ref()
            .filter(|v| v.age_us <= 5_000_000)
        else {
            return;
        };
        let expected_source = frame.lap.map(|v| v.source).unwrap_or_else(|| {
            if frame.context.identity.source == super::model::Source::Mixed {
                super::model::Source::Udp
            } else {
                frame.context.identity.source
            }
        });
        if history.source != expected_source {
            return;
        }
        let session = self.sessions.last_mut().unwrap();
        let stamp = Stamp::from(history, frame.captured_us);
        if stamp.received_us < session.history_after_us {
            return;
        }
        let key = (stamp, session.laps.len());
        if session.history_stamp == Some(key) {
            self.diagnostics.history_duplicate_observations += 1;
            return;
        }
        if session
            .history_stamp
            .is_some_and(|(old, _)| old.received_us > stamp.received_us)
        {
            return;
        }
        if session.history_stamp.is_none_or(|(old, _)| old != stamp) {
            self.diagnostics.history_unique_updates += 1;
            session.history_latest.clone_from(&history.value);
        }
        session.history_stamp = Some(key);
        self.diagnostics.history_updates += 1;
        // TT often keeps lap number 1. Bind only an unambiguous exact time after the finish.
        let mut used: Vec<_> = session
            .laps
            .iter()
            .filter_map(|v| v.history_number)
            .collect();
        for lap in &mut session.laps {
            lap.history_attempts += 1;
            self.diagnostics.history_match_attempts += 1;
            if lap.history_number.is_none() && stamp.received_us >= lap.observation_us {
                let candidates: Vec<_> = history
                    .value
                    .iter()
                    .filter(|v| {
                        Some(v.total_ms) == lap.total_ms
                            && v.total_ms > 0
                            && !used.contains(&v.number)
                    })
                    .collect();
                if candidates.len() == 1 {
                    lap.history_number = Some(candidates[0].number);
                    used.push(candidates[0].number);
                }
            }
            let Some(record) = lap
                .history_number
                .and_then(|n| history.value.iter().find(|v| v.number == n))
            else {
                self.diagnostics.history_unmatched_laps += 1;
                if lap.history_unmatched_observations == 0 {
                    self.diagnostics.history_unique_unmatched_analytical_laps += 1;
                }
                lap.history_unmatched_observations += 1;
                continue;
            };
            let was_eligible = lap.eligible();
            if record.total_ms == 0 {
                continue;
            }
            lap.history_matched_observations += 1;
            self.diagnostics.history_matched_record_observations += 1;
            if lap.history_first_match_us.is_none() {
                lap.history_first_match_us = Some(stamp.received_us);
                self.diagnostics.history_late_first_matches +=
                    u64::from(stamp.received_us > lap.observation_us);
            }
            let finish_supported = lap.samples.last().is_some_and(|v| {
                v.elapsed_ms <= f64::from(record.total_ms)
                    && f64::from(record.total_ms) - v.elapsed_ms
                        <= self.config.max_gap_us as f64 / 1000.0
            });
            if finish_supported {
                lap.total_ms = Some(record.total_ms);
            }
            if !record.valid {
                if lap.confirmation != LapConfirmation::Invalidated {
                    self.diagnostics.history_invalidations += 1;
                    lap.confirmation = LapConfirmation::Invalidated;
                    lap.reasons.push("history_invalidated");
                    lap.events.push(RejectionEvent::new(
                        "history_invalidated",
                        frame.captured_us,
                        None,
                        Some(RejectionEvidence::observe(frame)),
                    ));
                }
            } else if lap.confirmation != LapConfirmation::Invalidated {
                if finish_supported {
                    lap.total_ms = Some(record.total_ms);
                    lap.reasons
                        .retain(|v| *v != "unconfirmed_finish" && *v != "history_time_conflict");
                    lap.events.retain(|v| {
                        v.reason != "unconfirmed_finish" && v.reason != "history_time_conflict"
                    });
                    if lap.confirmation != LapConfirmation::Confirmed {
                        self.diagnostics.history_confirmations += 1;
                    }
                    lap.confirmation = LapConfirmation::Confirmed;
                } else if !lap.reasons.contains(&"history_time_conflict") {
                    lap.confirmation = LapConfirmation::Provisional;
                    lap.reasons.push("history_time_conflict");
                    lap.events.push(RejectionEvent::new(
                        "history_time_conflict",
                        frame.captured_us,
                        None,
                        Some(RejectionEvidence::observe(frame)),
                    ));
                }
            }
            if was_eligible && !lap.eligible() {
                self.diagnostics.eligible_laps = self.diagnostics.eligible_laps.saturating_sub(1);
                self.diagnostics.rejected_laps += 1;
                self.diagnostics.last_rejection = lap.reasons.last().copied();
            } else if !was_eligible && lap.eligible() {
                self.diagnostics.eligible_laps += 1;
                self.diagnostics.rejected_laps = self.diagnostics.rejected_laps.saturating_sub(1);
            }
        }
    }

    pub fn report(&self) -> Report {
        let sessions = self
            .sessions
            .iter()
            .enumerate()
            .map(|(index, session)| {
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
                    field_capabilities: session.field_tracker.report(
                        &session.source_readiness,
                        session.observed_end_us,
                        self.config.max_gap_us,
                    ),
                    interruption_episodes: session.interruptions.clone(),
                    omitted_interruption_episodes: session.omitted_interruptions,
                    official_records_without_retained_analytical_match: session
                        .history_latest
                        .iter()
                        .filter(|record| {
                            !session
                                .laps
                                .iter()
                                .any(|lap| lap.history_number == Some(record.number))
                        })
                        .copied()
                        .collect(),
                    unfinished_current_lap: (index + 1 == self.sessions.len())
                        .then_some(self.current.as_ref())
                        .flatten()
                        .map(|lap| UnfinishedLap {
                            sequence: lap.sequence,
                            observed_number: lap.number,
                            started: lap.started,
                            spatial_samples: lap.samples.len(),
                            observed_start_m: lap.samples.first().map(|v| v.distance_m),
                            observed_end_m: lap.samples.last().map(|v| v.distance_m),
                            rejection_reasons: lap
                                .reasons
                                .iter()
                                .map(|v| (*v).to_owned())
                                .collect(),
                        }),
                    context: session.context.clone(),
                    omitted_laps: session.omitted,
                    reference_sequence: reference.map(|lap| lap.sequence),
                    confirmed_reference_sequence: session
                        .laps
                        .iter()
                        .filter(|lap| {
                            lap.eligible() && lap.confirmation == LapConfirmation::Confirmed
                        })
                        .min_by_key(|lap| lap.total_ms)
                        .map(|lap| lap.sequence),
                    source_readiness: session.source_readiness.clone(),
                    lap_start_state: session.lap_start_state,
                    lap_boundary_events: session.boundaries.clone(),
                    pace: robust_stats(&values),
                    laps: session
                        .laps
                        .iter()
                        .map(|lap| LapResult {
                            completion: if lap.total_ms.is_some() {
                                "observed_completion"
                            } else {
                                "incomplete_or_unconfirmed"
                            },
                            history_match_attempts: lap.history_attempts,
                            history_unmatched_observations: lap.history_unmatched_observations,
                            history_matched_record_observations: lap.history_matched_observations,
                            history_first_match_us: lap.history_first_match_us,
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
                            comparison: session
                                .laps
                                .iter()
                                .filter(|r| r.eligible() && r.conditions == lap.conditions)
                                .min_by_key(|r| r.total_ms)
                                .filter(|r| lap.eligible() && r.sequence != lap.sequence)
                                .map(|r| compare(lap, r, length, &self.config)),
                            start_us: lap.start_us,
                            end_us: lap.observation_us,
                            rejection_events: lap.events.clone(),
                            confirmation: lap.confirmation,
                            history_number: lap.history_number,
                            aligned_input_samples: lap
                                .samples
                                .iter()
                                .filter(|v| v.inputs.is_some())
                                .count(),
                            aligned_position_samples: lap
                                .samples
                                .iter()
                                .filter(|v| v.position_m.is_some())
                                .count(),
                            official_game_validity: lap.confirmation,
                            telemetry_integrity: lap.telemetry_integrity(),
                            performance_reference_eligible: lap.eligible(),
                            confirmed_reference_eligible: lap.eligible()
                                && lap.confirmation == LapConfirmation::Confirmed,
                            descriptive_analysis_eligible: !lap.descriptive_segments().is_empty(),
                            descriptive_segments: lap.descriptive_segments(),
                            pauses_present: !lap.pauses.is_empty(),
                            pauses: lap.pauses.clone(),
                            flashbacks_present: lap.flashbacks > 0,
                            flashbacks: lap.flashbacks,
                        })
                        .collect(),
                    track: track::learn(&session.laps, length, &self.config),
                    quality: session.quality.report(),
                    observed_end_us: session.observed_end_us,
                    flashbacks: session.flashbacks.clone(),
                }
            })
            .collect();
        let mut retained_laps_by_rejection_reason = BTreeMap::new();
        for session in &self.sessions {
            for lap in &session.laps {
                for reason in &lap.reasons {
                    *retained_laps_by_rejection_reason
                        .entry((*reason).to_owned())
                        .or_default() += 1;
                }
            }
        }
        Report {
            schema_version: SCHEMA_VERSION, algorithm_version: ALGORITHM_VERSION.into(), config: self.config.clone(), diagnostics: self.diagnostics, sessions,
            quality: self.quality.report(),
            retained_laps_by_rejection_reason,
            limitations: [
                "Observed differences are not proof of driving errors or their causes.",
                "References require the same session/mode and observed setup, weather, actual compound and TC/ABS when available; unknown physical conditions, fuel and tyre age still prevent causal coaching claims.",
                "Inputs and positions require matching source/frame; missing channels and out-of-range distances are never filled with zero or extrapolated.",
                "Only retained laps and sessions contribute to statistics and references; omitted counts are explicit. The unfinished current lap is excluded.",
                "Track geometry is the driven line; curve IDs and geometric thresholds are experimental, not official corners.",
                "Synthetic tests do not validate coaching accuracy, game FPS impact or real-world vehicle dynamics.",
                "Pause resumes require observed game-clock and spatial continuity. A wall-clock gap alone is not evidence of a pause.",
                "Flashback laps are excluded from performance references and learning. Rollback needs a recorded restore target and retained coverage; raw records are never removed. Descriptive segments never bridge a discontinuity.",
                "Quality and observation counters describe acquisition, including abandoned branches; lap samples, pace, references and geometry use only the retained analytical branch.",
                "diagnostics.discontinuities counts Engine::interrupt calls, including repeated inactive observations. sample_gap/progress_reversed can reject a lap without that call; retained_laps_by_rejection_reason counts retained laps once per reason and excludes omitted contexts.",
                "Source readiness records observed channel availability and optional adapter capability declarations, not confirmation of lap validity or independence from UDP. Missing declarations in historical frames remain unknown.",
                "reference_sequence/performance_reference_eligible preserve exploratory provisional references. confirmed_reference_sequence/confirmed_reference_eligible additionally require Confirmed, but do not by themselves establish coaching conditions, traffic or accuracy.",
                "v7 history counters separate fresh channel updates, repeated cached observations and per-lap match attempts. Unmatched counts include abandoned branches; official records without a match are scoped to retained laps in the latest observed History, not proof of missing game laps.",
                "v7 interruption episodes group consecutive Engine::interrupt calls until a usable driving observation. Gap and reversal observations, context changes, pauses and flashbacks retain separate counters; old discontinuities semantics are unchanged.",
                "Field capabilities describe current normalized adapters, conditional masks and observed fields. Group availability never establishes all optional fields. Source observation counts include cached observations; aligned counts and quality associations must be checked before interpreting analytical contribution.",
            ].iter().map(|v| (*v).to_owned()).collect(),
        }
    }
}

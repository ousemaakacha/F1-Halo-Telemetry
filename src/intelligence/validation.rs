//! Offline review of observed lap decisions. Labels always come from a human or independent evidence.
use super::{
    analysis::{Config, Engine, Report},
    model::Context,
    recording::{CaptureHeader, Recovery, Replay},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, BufWriter, Read, Write},
    path::Path,
};

const VERSION: u32 = 1;
const JSON_LIMIT: u64 = 4 * 1024 * 1024;
pub const REASONS: &[&str] = &[
    "partial_start",
    "insufficient_samples",
    "missing_start_coverage",
    "missing_end_coverage",
    "unconfirmed_finish",
    "invalid_frame",
    "capture_clock_reversed",
    "queue_loss",
    "missing_source_context",
    "game_clock_reversed",
    "not_driving",
    "missing_lap_clock",
    "missing_track_length",
    "invalid_lap",
    "pit_lap",
    "caution",
    "unknown_flags",
    "unknown_track_identity",
    "unknown_session_type",
    "missing_comparison_metadata",
    "sample_gap",
    "progress_reversed",
    "lap_counter_jump",
    "sample_limit",
    "history_invalidated",
    "history_time_conflict",
    "comparison_conditions_changed",
];

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<T> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(JSON_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > JSON_LIMIT {
        return Err(invalid("validation JSON exceeds 4 MiB"));
    }
    Ok(serde_json::from_slice(&bytes)?)
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Fingerprint {
    pub bytes: u64,
    /// Accidental mismatch detection only; not a cryptographic signature.
    pub fnv1a64: String,
}

fn fingerprint_bytes(bytes: &[u8]) -> Fingerprint {
    Fingerprint {
        bytes: bytes.len() as u64,
        fnv1a64: format!("{:016x}", hash(0xcbf29ce484222325, bytes)),
    }
}

fn hash(previous: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(previous, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub fn fingerprint(path: &Path) -> io::Result<Fingerprint> {
    let files = super::segmented::capture_files(path)?;
    let mut buffer = [0; 65536];
    let mut bytes = 0;
    let mut value = 0xcbf29ce484222325;
    for path in &files {
        if files.len() > 1 {
            let name = path.file_name().unwrap().to_string_lossy();
            value = hash(value, &(name.len() as u64).to_le_bytes());
            value = hash(value, name.as_bytes());
        }
        if !path.exists() && files.len() > 1 {
            value = hash(value, b"missing segment");
            continue;
        }
        let mut file = File::open(path)?;
        if file.metadata()?.len() > 1024 * 1024 * 1024 {
            return Err(invalid("segment exceeds 1 GiB"));
        }
        let mut segment_bytes = 0;
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            bytes += count as u64;
            segment_bytes += count as u64;
            if segment_bytes > 1024 * 1024 * 1024 {
                return Err(invalid("capture grew beyond 1 GiB"));
            }
            value = hash(value, &buffer[..count]);
        }
    }
    Ok(Fingerprint {
        bytes,
        fnv1a64: format!("{value:016x}"),
    })
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub format: Option<u16>,
    pub game_year: Option<u8>,
    pub track_id: Option<i8>,
    pub mod_track: Option<String>,
    pub session_type: Option<u8>,
    pub formula: Option<u8>,
    pub team_id: Option<u16>,
    pub compound: Option<u8>,
}

impl Scope {
    fn matches(&self, context: &Context) -> bool {
        fn same<T: PartialEq>(wanted: &Option<T>, observed: &Option<T>) -> bool {
            wanted.as_ref().is_none_or(|v| observed.as_ref() == Some(v))
        }
        same(&self.format, &context.format)
            && same(&self.game_year, &context.game_year)
            && same(&self.track_id, &context.track_id)
            && same(&self.mod_track, &context.mod_track)
            && same(&self.session_type, &context.session_type)
            && same(&self.formula, &context.formula)
            && same(&self.team_id, &context.team_id)
            && same(&self.compound, &context.compound)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Calibration {
    pub schema_version: u32,
    pub id: String,
    pub revision: u32,
    pub rationale: String,
    pub calibration_session_groups: Vec<String>,
    pub calibration_session_uids: Vec<u64>,
    pub scope: Scope,
    pub config: Config,
}

impl Default for Calibration {
    fn default() -> Self {
        Self {
            schema_version: VERSION,
            id: "experimental-baseline".into(),
            revision: 1,
            rationale:
                "Existing deterministic defaults; no empirical calibration or accuracy claim."
                    .into(),
            calibration_session_groups: Vec::new(),
            calibration_session_uids: Vec::new(),
            scope: Scope::default(),
            config: Config::default(),
        }
    }
}

impl Calibration {
    pub fn validate(&self) -> io::Result<()> {
        self.config.validate().map_err(invalid)?;
        if self.schema_version != VERSION
            || self.revision == 0
            || self.id.trim().is_empty()
            || self.rationale.trim().is_empty()
            || self.id.len() > 128
            || self
                .calibration_session_groups
                .iter()
                .any(|g| g.trim().is_empty())
            || self
                .calibration_session_groups
                .iter()
                .collect::<BTreeSet<_>>()
                .len()
                != self.calibration_session_groups.len()
            || self.calibration_session_uids.contains(&0)
            || self.scope.format.is_some_and(|v| !matches!(v, 2025 | 2026))
            || self.scope.track_id.is_some_and(|v| v < 0)
            || self
                .scope
                .session_type
                .is_some_and(|v| !(1..=18).contains(&v))
        {
            return Err(invalid("invalid calibration metadata or scope"));
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct OfflineReport {
    pub analysis_build: crate::runtime::BuildIdentity,
    pub capture_identity: super::recording::CaptureIdentity,
    pub capture_content: super::recording::CaptureContent,
    pub analysis: Report,
    pub capture_header: CaptureHeader,
    pub capture_complete: bool,
    pub recovery: Recovery,
    pub calibration: Calibration,
    pub session_manifest: Option<super::segmented::SessionManifest>,
}

pub fn analyze(path: &Path, calibration: Calibration) -> io::Result<OfflineReport> {
    calibration.validate()?;
    let mut replay = Replay::open(path)?;
    let mut engine = Engine::new(calibration.config.clone()).map_err(invalid)?;
    while let Some(frame) = replay.next_frame()? {
        if frame.driving && frame.lap.is_some() && !calibration.scope.matches(&frame.context) {
            return Err(invalid(
                "calibration scope does not match available driving context",
            ));
        }
        engine.ingest(&frame).map_err(invalid)?;
    }
    Ok(OfflineReport {
        analysis_build: crate::runtime::identity().clone(),
        capture_identity: replay.capture_identity(),
        capture_content: super::recording::CaptureContent::from_counts(
            replay.recovery.frames,
            replay.recovery.datagrams,
        ),
        analysis: engine.report(),
        capture_header: replay.header.clone(),
        capture_complete: replay.complete(),
        session_manifest: replay.session_manifest().cloned(),
        recovery: replay.recovery,
        calibration,
    })
}

/// Streaming timestamp/provenance export for matching video and manual annotations.
pub fn timeline(path: &Path, output: &Path) -> io::Result<(u64, bool)> {
    fn cell(value: Option<impl std::fmt::Display>) -> String {
        value.map(|v| v.to_string()).unwrap_or_default()
    }
    let mut replay = Replay::open(path)?;
    let mut writer = BufWriter::new(
        std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?,
    );
    writeln!(
        writer,
        "captured_us,source,source_epoch,session_uid,generation,timeline,car,lap_number,distance_m,elapsed_ms,driving,caution,lap_frame,lap_age_us,input_frame,input_age_us,position_frame,position_age_us,discontinuity,missing_source_context,input_source,position_source,speed_mps,throttle,brake,gear,rpm,steering,steering_source,steering_frame,steering_age_us,lap_game_time_s,input_game_time_s,position_game_time_s,fuel_kg,actual_compound,tyre_age_laps,weather,track_temperature_c,history_frame,history_age_us,hud_source,retained_ea_context,network_game,network_game_frame,network_game_age_us,telemetry_permissions_source,telemetry_permissions_frame,telemetry_permissions_age_us,telemetry_permissions"
    )?;
    let mut rows = 0;
    while let Some(frame) = replay.next_frame()? {
        let id = &frame.context.identity;
        write!(
            writer,
            "{},{:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            frame.captured_us,
            id.source,
            id.source_epoch,
            id.session_uid,
            id.generation,
            id.timeline,
            id.car,
            cell(frame.lap.map(|v| v.value.number)),
            cell(frame.lap.map(|v| v.value.distance_m)),
            cell(frame.lap.map(|v| v.value.elapsed_ms)),
            frame.driving,
            cell(frame.caution),
            cell(frame.lap.map(|v| v.frame)),
            cell(frame.lap.map(|v| v.age_us)),
            cell(frame.inputs.map(|v| v.frame)),
            cell(frame.inputs.map(|v| v.age_us)),
            cell(frame.position_m.map(|v| v.frame)),
            cell(frame.position_m.map(|v| v.age_us)),
            frame.discontinuity,
            frame.missing_source_context,
            cell(frame.inputs.map(|v| format!("{:?}", v.source))),
            cell(frame.position_m.map(|v| format!("{:?}", v.source))),
            cell(frame.inputs.map(|v| v.value.speed_mps)),
            cell(frame.inputs.map(|v| v.value.throttle)),
            cell(frame.inputs.map(|v| v.value.brake)),
            cell(frame.inputs.map(|v| v.value.gear)),
            cell(frame.inputs.map(|v| v.value.rpm)),
            cell(frame.extra.steering.map(|v| v.value)),
            cell(frame.extra.steering.map(|v| format!("{:?}", v.source))),
            cell(frame.extra.steering.map(|v| v.frame)),
            cell(frame.extra.steering.map(|v| v.age_us)),
            cell(
                frame
                    .lap
                    .filter(|v| v.source == super::model::Source::Udp)
                    .and(frame.extra.udp_packet_game_time_s[2])
            ),
            cell(
                frame
                    .inputs
                    .filter(|v| v.source == super::model::Source::Udp)
                    .and(frame.extra.udp_packet_game_time_s[6])
            ),
            cell(
                frame
                    .position_m
                    .filter(|v| v.source == super::model::Source::Udp)
                    .and(frame.extra.udp_packet_game_time_s[0])
            ),
            cell(frame.extra.resources.and_then(|v| v.value.fuel_kg)),
            cell(frame.extra.tyre_state.and_then(|v| v.value.actual_compound)),
            cell(frame.extra.tyre_state.and_then(|v| v.value.age_laps)),
            cell(frame.extra.conditions.and_then(|v| v.value.weather)),
            cell(
                frame
                    .extra
                    .conditions
                    .and_then(|v| v.value.track_temperature_c)
            ),
            cell(frame.extra.history.as_ref().map(|v| v.frame)),
            cell(frame.extra.history.as_ref().map(|v| v.age_us))
        )?;
        writeln!(
            writer,
            ",{},{},{},{},{},{},{},{},{}",
            cell(
                frame
                    .extra
                    .routing
                    .and_then(|v| v.hud_source)
                    .map(|v| format!("{v:?}"))
            ),
            cell(frame.extra.routing.map(|v| v.retained_ea_context)),
            cell(frame.extra.network_game.map(|v| v.value)),
            cell(frame.extra.network_game.map(|v| v.frame)),
            cell(frame.extra.network_game.map(|v| v.age_us)),
            cell(
                frame
                    .extra
                    .telemetry_public
                    .map(|v| format!("{:?}", v.source))
            ),
            cell(frame.extra.telemetry_public.map(|v| v.frame)),
            cell(frame.extra.telemetry_public.map(|v| v.age_us)),
            cell(frame.extra.telemetry_public.map(|v| {
                v.value
                    .map(|permission| match permission {
                        Some(true) => "Public",
                        Some(false) => "Restricted",
                        None => "Unknown",
                    })
                    .join(";")
            })),
        )?;
        rows += 1;
    }
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok((rows, replay.complete()))
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum Split {
    Unassigned,
    Calibration,
    Evaluation,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EventLabel {
    pub reason: String,
    pub onset_us: u64,
    pub distance_m: Option<f64>,
    pub corner: Option<String>,
    pub evidence: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LapLabel {
    pub session_index: usize,
    pub sequence: u32,
    pub start_us: u64,
    pub end_us: u64,
    pub reviewed: bool,
    pub expected_eligible: Option<bool>,
    pub expected_total_ms: Option<u32>,
    pub events: Vec<EventLabel>,
    /// Driver observations are retained for future detectors, never scored as existing detections.
    #[serde(default)]
    pub manual_observations: Vec<EventLabel>,
    pub notes: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Annotations {
    pub schema_version: u32,
    pub capture: Fingerprint,
    /// Clips from the same gameplay session must share this human-assigned group.
    pub session_group: String,
    pub split: Split,
    pub reviewer: String,
    pub evidence: String,
    pub study_context: BTreeMap<String, String>,
    /// Exhaustively reviewed reasons on each reviewed lap; one first occurrence per reason/lap.
    pub reviewed_reasons: Vec<String>,
    pub laps: Vec<LapLabel>,
}

pub fn prepare(path: &Path) -> io::Result<Annotations> {
    let capture = fingerprint(path)?;
    let report = analyze(path, Calibration::default())?;
    let annotations = Annotations {
        schema_version: VERSION,
        capture,
        session_group: String::new(),
        split: Split::Unassigned,
        reviewer: String::new(),
        evidence: String::new(),
        reviewed_reasons: Vec::new(),
        study_context: [
            "circuit",
            "car",
            "season",
            "session",
            "weather",
            "tyres",
            "fuel",
            "driving_style",
            "telemetry_quality",
            "game_build",
            "assists",
            "setup",
            "controller",
            "swofty_version",
        ]
        .into_iter()
        .map(|key| (key.into(), String::new()))
        .collect(),
        laps: report
            .analysis
            .sessions
            .iter()
            .enumerate()
            .flat_map(|(session_index, session)| {
                session.laps.iter().map(move |lap| LapLabel {
                    session_index,
                    sequence: lap.sequence,
                    start_us: lap.start_us,
                    end_us: lap.end_us,
                    reviewed: false,
                    expected_eligible: None,
                    expected_total_ms: None,
                    events: Vec::new(),
                    manual_observations: Vec::new(),
                    notes: String::new(),
                })
            })
            .collect(),
    };
    if fingerprint(path)? != annotations.capture {
        return Err(invalid("capture changed during preparation"));
    }
    Ok(annotations)
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Confusion {
    pub true_positive: u64,
    pub false_positive: u64,
    pub false_negative: u64,
    pub true_negative: u64,
}

impl Confusion {
    fn add(&mut self, expected: bool, detected: bool) {
        match (expected, detected) {
            (true, true) => self.true_positive += 1,
            (false, true) => self.false_positive += 1,
            (true, false) => self.false_negative += 1,
            (false, false) => self.true_negative += 1,
        }
    }
    pub fn metrics(self) -> Classification {
        let tp = self.true_positive;
        let fp = self.false_positive;
        let fn_ = self.false_negative;
        let tn = self.true_negative;
        let ratio = |n, d| (d > 0).then(|| n as f64 / d as f64);
        Classification {
            counts: self,
            precision: ratio(tp, tp + fp),
            recall: ratio(tp, tp + fn_),
            f1: ratio(2 * tp, 2 * tp + fp + fn_),
            false_positive_rate: ratio(fp, fp + tn),
            false_negative_rate: ratio(fn_, tp + fn_),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Classification {
    pub counts: Confusion,
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub f1: Option<f64>,
    pub false_positive_rate: Option<f64>,
    pub false_negative_rate: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Errors {
    pub samples: u64,
    pub mean_signed_ms: Option<f64>,
    pub mean_absolute_ms: Option<f64>,
    pub max_absolute_ms: Option<f64>,
}

impl Errors {
    fn from_values(values: &[f64]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        Self {
            samples: values.len() as u64,
            mean_signed_ms: Some(values.iter().sum::<f64>() / values.len() as f64),
            mean_absolute_ms: Some(
                values.iter().map(|v| v.abs()).sum::<f64>() / values.len() as f64,
            ),
            max_absolute_ms: Some(values.iter().map(|v| v.abs()).fold(0.0, f64::max)),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EvaluatedLap {
    pub session_index: usize,
    pub sequence: u32,
    pub predicted_eligible: bool,
    pub predicted_total_ms: Option<u32>,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Evaluation {
    pub schema_version: u32,
    pub algorithm_version: String,
    pub calibration: Calibration,
    pub capture: Fingerprint,
    pub annotations: Fingerprint,
    pub capture_complete: bool,
    pub contains_synthetic: bool,
    pub session_group: String,
    pub session_uids: Vec<u64>,
    pub split: Split,
    pub reviewed_laps: usize,
    /// Positive means a rejected lap, rather than a proven driving error.
    pub lap_rejection: Classification,
    pub events_by_reason: BTreeMap<String, Classification>,
    pub lap_time_error: Errors,
    pub missing_lap_time_predictions: u64,
    /// Signed first-latch minus annotated onset in capture time; negative means early.
    pub event_detection_offset: Errors,
    pub laps: Vec<EvaluatedLap>,
    pub limitations: Vec<String>,
}

pub fn evaluate(
    path: &Path,
    labels: &Annotations,
    calibration: Calibration,
) -> io::Result<Evaluation> {
    if labels.schema_version != VERSION || fingerprint(path)? != labels.capture {
        return Err(invalid("annotation schema or capture fingerprint mismatch"));
    }
    let report = analyze(path, calibration)?;
    let reasons: BTreeSet<_> = labels.reviewed_reasons.iter().collect();
    if reasons.len() != labels.reviewed_reasons.len()
        || reasons.iter().any(|r| !REASONS.contains(&r.as_str()))
    {
        return Err(invalid("duplicate or unsupported reviewed reason"));
    }
    let reviewed_laps = labels.laps.iter().filter(|l| l.reviewed).count();
    if reviewed_laps > 0
        && (labels.session_group.trim().is_empty()
            || labels.split == Split::Unassigned
            || labels.reviewer.trim().is_empty()
            || labels.evidence.trim().is_empty())
    {
        return Err(invalid(
            "reviewed labels require session group, split, reviewer and independent evidence",
        ));
    }
    if labels.split == Split::Evaluation
        && (report
            .calibration
            .calibration_session_groups
            .contains(&labels.session_group)
            || report.analysis.sessions.iter().any(|s| {
                report
                    .calibration
                    .calibration_session_uids
                    .contains(&s.context.identity.session_uid)
            }))
    {
        return Err(invalid("evaluation session was used for calibration"));
    }
    let mut seen = BTreeSet::new();
    let mut lap_counts = Confusion::default();
    let mut event_counts: BTreeMap<_, _> = reasons
        .iter()
        .map(|r| ((*r).clone(), Confusion::default()))
        .collect();
    let mut time_errors = Vec::new();
    let mut offsets = Vec::new();
    let mut laps = Vec::new();
    let mut missing_lap_time_predictions = 0;
    for label in &labels.laps {
        if !seen.insert((label.session_index, label.sequence)) {
            return Err(invalid("duplicate annotated lap"));
        }
        let lap = report
            .analysis
            .sessions
            .get(label.session_index)
            .and_then(|s| s.laps.iter().find(|l| l.sequence == label.sequence))
            .ok_or_else(|| {
                invalid("annotated lap absent; inspect retention or changed segmentation")
            })?;
        if label.start_us != lap.start_us || label.end_us != lap.end_us {
            return Err(invalid(
                "lap time anchors changed; review correspondence before comparing versions",
            ));
        }
        if !label.reviewed {
            continue;
        }
        if let Some(expected) = label.expected_eligible {
            lap_counts.add(!expected, !lap.eligible);
        }
        if let Some(expected) = label.expected_total_ms {
            if expected == 0 {
                return Err(invalid("annotated lap time must be positive"));
            }
            if let Some(actual) = lap.total_ms {
                time_errors.push(f64::from(actual) - f64::from(expected));
            } else {
                missing_lap_time_predictions += 1;
            }
        }
        let mut event_seen = BTreeSet::new();
        for event in &label.events {
            let event_end_us = if matches!(
                event.reason.as_str(),
                "history_invalidated" | "history_time_conflict"
            ) {
                report.analysis.sessions[label.session_index].observed_end_us
            } else {
                label.end_us
            };
            if !reasons.contains(&event.reason)
                || !event_seen.insert(&event.reason)
                || !(label.start_us..=event_end_us).contains(&event.onset_us)
                || event.evidence.trim().is_empty()
                || event.distance_m.is_some_and(|v| {
                    !v.is_finite()
                        || v < 0.0
                        || report.analysis.sessions[label.session_index]
                            .context
                            .track_length_m
                            .is_some_and(|length| v > length)
                })
            {
                return Err(invalid("invalid, duplicate or unreviewed event label"));
            }
        }
        for (reason, counts) in &mut event_counts {
            let expected = label.events.iter().find(|e| e.reason == *reason);
            let detected = lap.rejection_events.iter().find(|e| e.reason == *reason);
            counts.add(expected.is_some(), detected.is_some());
            if let (Some(a), Some(b)) = (expected, detected) {
                let offset = i128::from(b.detected_us) - i128::from(a.onset_us);
                offsets.push(offset as f64 / 1000.0);
            }
        }
        for observation in &label.manual_observations {
            if observation.reason.trim().is_empty()
                || observation.evidence.trim().is_empty()
                || !(label.start_us..=label.end_us).contains(&observation.onset_us)
                || observation.distance_m.is_some_and(|v| {
                    !v.is_finite()
                        || v < 0.0
                        || report.analysis.sessions[label.session_index]
                            .context
                            .track_length_m
                            .is_some_and(|length| v > length)
                })
            {
                return Err(invalid(
                    "manual observations require an in-lap onset, valid distance and independent evidence",
                ));
            }
        }
        laps.push(EvaluatedLap {
            session_index: label.session_index,
            sequence: label.sequence,
            predicted_eligible: lap.eligible,
            predicted_total_ms: lap.total_ms,
            reasons: lap.rejection_reasons.clone(),
        });
    }
    if fingerprint(path)? != labels.capture {
        return Err(invalid("capture changed during evaluation"));
    }
    Ok(Evaluation { schema_version: VERSION, algorithm_version: report.analysis.algorithm_version,
        calibration: report.calibration, capture: labels.capture.clone(),
        annotations: fingerprint_bytes(&serde_json::to_vec(labels)?), capture_complete: report.capture_complete,
        contains_synthetic: report.analysis.sessions.iter().any(|s| matches!(s.context.identity.source,
            super::model::Source::Demo | super::model::Source::Synthetic)),
        session_group: labels.session_group.clone(), split: labels.split, reviewed_laps,
        session_uids: report.analysis.sessions.iter().map(|s| s.context.identity.session_uid)
            .filter(|&uid| uid != 0).collect::<BTreeSet<_>>().into_iter().collect(),
        lap_rejection: lap_counts.metrics(), events_by_reason: event_counts.into_iter().map(|(r, c)| (r, c.metrics())).collect(),
        lap_time_error: Errors::from_values(&time_errors), missing_lap_time_predictions,
        event_detection_offset: Errors::from_values(&offsets), laps,
        limitations: vec![
            "Metrics cover only independently reviewed retained laps and explicitly reviewed reasons; missing denominators are null.".into(),
            "Each reason is one binary opportunity per reviewed lap, with at most its first latched occurrence. This is not a driving-error detector.".into(),
            "Detection offsets use recorded observation time, include early detections and exclude queue, audio and optical latency; they are not prediction accuracy.".into(),
            "Synthetic data, incomplete captures, small datasets and manually declared conditions cannot establish real-session reliability.".into(),
        ] })
}

pub fn compare(before: &Evaluation, after: &Evaluation) -> io::Result<serde_json::Value> {
    if before.schema_version != VERSION
        || after.schema_version != VERSION
        || before.capture != after.capture
        || before.annotations != after.annotations
        || before.session_group != after.session_group
        || before.split != after.split
    {
        return Err(invalid(
            "version comparison requires the same capture, labels and split",
        ));
    }
    Ok(
        serde_json::json!({"schema_version": VERSION, "before": before, "after": after,
        "changed_laps": after.laps.iter().filter(|lap| before.laps.iter().find(|old|
            old.session_index == lap.session_index && old.sequence == lap.sequence).is_none_or(|old|
            old.predicted_eligible != lap.predicted_eligible || old.predicted_total_ms != lap.predicted_total_ms
                || old.reasons != lap.reasons)).collect::<Vec<_>>() }),
    )
}

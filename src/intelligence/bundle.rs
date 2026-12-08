use super::{
    analysis::ALGORITHM_VERSION,
    save_report,
    segmented::{capture_files, file_fingerprint},
    validation::{self, Calibration, Fingerprint},
};
use serde::Serialize;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
};

#[derive(Serialize)]
pub struct BundleSummary {
    pub schema_version: u32,
    pub analyzer_algorithm: &'static str,
    pub analyzer_executable_fnv1a64: String,
    pub capture_fingerprint: Fingerprint,
    pub capture_complete: bool,
    pub missing_files: Vec<String>,
    pub frames: u64,
    pub eligible_laps: u64,
    pub independently_reviewed_laps: usize,
}

fn copy_new(from: &Path, to: &Path) -> io::Result<()> {
    let mut input = fs::File::open(from)?;
    let mut output = OpenOptions::new().create_new(true).write(true).open(to)?;
    io::copy(&mut input, &mut output)?;
    output.sync_all()
}

/// A local directory is deliberately used instead of adding a compression dependency.
pub fn export(
    capture: &Path,
    output: &Path,
    annotations: Option<&Path>,
) -> io::Result<BundleSummary> {
    let fingerprint = validation::fingerprint(capture)?;
    let files = capture_files(capture)?;
    fs::create_dir(output)?;
    let mut missing_files = Vec::new();
    for path in &files {
        let name = path.file_name().unwrap();
        if path.exists() {
            copy_new(path, &output.join(name))?;
        } else {
            missing_files.push(name.to_string_lossy().into_owned());
        }
    }
    if validation::fingerprint(capture)? != fingerprint {
        return Err(io::Error::other(
            "capture changed during export; bundle is partial",
        ));
    }
    let local_capture = output.join(capture.file_name().unwrap());
    let offline = validation::analyze(&local_capture, Calibration::default())?;
    save_report(&output.join("analysis.json"), &offline)?;
    let mut independently_reviewed_laps = 0;
    if let Some(path) = annotations {
        let labels = validation::read_json(path)?;
        let evaluation = validation::evaluate(&local_capture, &labels, Calibration::default())?;
        independently_reviewed_laps = evaluation.reviewed_laps;
        save_report(&output.join("evaluation.json"), &evaluation)?;
        copy_new(path, &output.join("annotations.json"))?;
    } else {
        save_report(
            &output.join("annotations.json"),
            &validation::prepare(&local_capture)?,
        )?;
    }
    validation::timeline(&local_capture, &output.join("timeline.csv"))?;
    let root = files
        .iter()
        .find(|p| {
            !p.file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".manifest.json")
        })
        .unwrap();
    let mut run_name = root.as_os_str().to_os_string();
    run_name.push(".run.json");
    let run_path = Path::new(&run_name);
    if run_path.exists() {
        copy_new(run_path, &output.join("live-run.json"))?;
    } else {
        let legacy = root.with_extension("json");
        if legacy.exists() {
            copy_new(&legacy, &output.join("legacy-live-report.json"))?;
        }
    }
    let mut laps = String::from(
        "session,sequence,observed_number,total_ms,eligible,confirmation,history_number,start_us,end_us,reference_sequence,rejection_reasons\n",
    );
    let mut quality = String::from(
        "session,channel,observations,available,unique_source_samples,duplicate_observations,aligned_observations,associated_unique_lap_samples,different_source,different_frame,stale,receive_skew,age_max_us,receive_skew_max_us,missing_intervals\n",
    );
    let mut markdown = format!(
        "# RIE diagnostic bundle\n\nAlgorithm: `{ALGORITHM_VERSION}`. Capture complete: **{}**.\n\n{} frames; {} eligible laps; {} rejected laps. These are software observations, not independently validated driving judgments.\n\n",
        offline.capture_complete,
        offline.recovery.frames,
        offline.analysis.diagnostics.eligible_laps,
        offline.analysis.diagnostics.rejected_laps
    );
    for (index, session) in offline.analysis.sessions.iter().enumerate() {
        markdown.push_str(&format!("## Session {index}\n\nSource {:?}; UID {}; timeline {}; mode {:?}; track {:?}.\n\n| Lap | Time ms | Eligible | History | Exclusions |\n|---|---:|---|---|---|\n", session.context.identity.source, session.context.identity.session_uid, session.context.identity.timeline, session.context.session_type, session.context.track_id));
        for lap in &session.laps {
            let reasons = lap.rejection_reasons.join("|");
            laps.push_str(&format!(
                "{index},{},{},{},{},{:?},{},{},{},{},{}\n",
                lap.sequence,
                lap.observed_number,
                lap.total_ms.map(|v| v.to_string()).unwrap_or_default(),
                lap.eligible,
                lap.confirmation,
                lap.history_number
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                lap.start_us,
                lap.end_us,
                lap.comparison
                    .as_ref()
                    .map(|v| v.reference_sequence.to_string())
                    .unwrap_or_default(),
                reasons
            ));
            markdown.push_str(&format!(
                "| {} | {} | {} | {:?} | {} |\n",
                lap.sequence,
                lap.total_ms.map(|v| v.to_string()).unwrap_or_default(),
                lap.eligible,
                lap.confirmation,
                reasons
            ));
        }
        markdown.push_str("\n| Channel | Observations | Unique source samples | Duplicates | Direct aligned | Associated lap samples |\n|---|---:|---:|---:|---:|---:|\n");
        for channel in &session.quality.channels {
            let c = channel.counts;
            quality.push_str(&format!(
                "{index},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                channel.channel,
                c.observations,
                c.available,
                c.unique_source_samples,
                c.duplicate_observations,
                c.aligned_observations,
                c.associated_unique_lap_samples,
                c.different_source,
                c.different_frame,
                c.stale,
                c.receive_skew,
                c.age_max_us,
                c.receive_skew_max_us,
                c.missing_intervals
            ));
            markdown.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                channel.channel,
                c.observations,
                c.unique_source_samples,
                c.duplicate_observations,
                c.aligned_observations,
                c.associated_unique_lap_samples
            ));
        }
        markdown.push('\n');
    }
    markdown.push_str("## Interpretation\n\nMissing channels remain unavailable. Distinct source stamps are not proof of statistically independent physical measurements. Frame/receive matching is limited to one source and timeline. Slow context channels need not share every Lap Data frame.\n\n`analysis.json` contains spatial comparisons, microsectors, experimental driven-line geometry, provenance and exclusion evidence. `live-run.json`, when present, contains queue losses, acquisition errors and measured worker timings; these are not game FPS. `annotations.json` is initially unreviewed unless independent annotations were supplied. Accuracy and coaching metrics are unavailable without independent evidence. Video/audio must be added explicitly. No live coaching is enabled.\n");
    for (name, text) in [
        ("laps.csv", laps),
        ("quality.csv", quality),
        ("REPORT.md", markdown),
    ] {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output.join(name))?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    let summary = BundleSummary {
        schema_version: 2,
        analyzer_algorithm: ALGORITHM_VERSION,
        analyzer_executable_fnv1a64: file_fingerprint(&std::env::current_exe()?)?.1,
        capture_fingerprint: fingerprint,
        capture_complete: offline.capture_complete,
        missing_files,
        frames: offline.recovery.frames,
        eligible_laps: offline.analysis.diagnostics.eligible_laps,
        independently_reviewed_laps,
    };
    save_report(&output.join("bundle.json"), &summary)?;
    Ok(summary)
}

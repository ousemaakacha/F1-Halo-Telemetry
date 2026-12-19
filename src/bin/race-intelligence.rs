use f1_halo_telemetry::{
    intelligence::{
        analysis::Engine,
        recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
        save_report, synthetic,
        validation::{self, Calibration},
    },
    settings::Settings,
    udp::Receiver,
};
use std::{
    io,
    path::Path,
    time::{Duration, Instant},
};

fn main() {
    let _ = f1_halo_telemetry::runtime::identity();
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("build-info") if arguments.len()==1 => {
            let mut identity=serde_json::to_value(f1_halo_telemetry::runtime::identity())?;
            identity["diagnostic_capabilities"]=serde_json::json!([f1_halo_telemetry::intelligence::recorder_control::v6c_auto_export::CAPABILITY]);
            println!("{}",serde_json::to_string_pretty(&identity)?);
        }
        Some("storage-inventory") if arguments.len()==3=>{
            let inventory=f1_halo_telemetry::intelligence::storage::scan(Path::new(&arguments[1]),&Default::default(),1,None)?;
            save_report(Path::new(&arguments[2]),&inventory)?;
            println!("{} captures; {} unique logical bytes; {} protected bytes; {} reclaimable logical bytes. Read-only inventory.",inventory.sessions.len(),inventory.used_bytes,inventory.protected_bytes,inventory.reclaimable_bytes);
        }
        Some("demo") if arguments.len() == 3 => {
            let mut recorder = Recorder::create(Path::new(&arguments[1]), DEFAULT_CAPTURE_LIMIT)?;
            let mut engine = Engine::default();
            for frame in synthetic::session() { recorder.frame(&frame)?; engine.ingest(&frame)?; }
            recorder.finish(0, None)?;
            save_report(Path::new(&arguments[2]), &engine.report())?;
            println!("Synthetic data only. Four laps recorded; reference 19.500 s. No real-session validation.");
        }
        Some("analyze") if (3..=4).contains(&arguments.len()) => {
            let calibration = arguments.get(3).map(|p| validation::read_json(Path::new(p))).transpose()?.unwrap_or_default();
            let report = validation::analyze(Path::new(&arguments[1]), calibration)?;
            save_report(Path::new(&arguments[2]), &report)?;
            println!("{} frames analyzed. Capture complete: {}.", report.recovery.frames, report.capture_complete);
        }
        Some("reparse-udp" | "recover-udp-inputs") if arguments.len() == 3 => {
            let report = f1_halo_telemetry::intelligence::raw_replay::analyze(Path::new(&arguments[1]), arguments[0] == "recover-udp-inputs")?;
            save_report(Path::new(&arguments[2]), &report)?;
            println!("{} raw packets; {} restored input observations; {} eligible laps. Mode: {}. Complete: {}.", report.raw_packets, report.restored_input_observations, report.analysis.diagnostics.eligible_laps, report.mode, report.capture_complete);
        }
        Some("bundle") if (3..=4).contains(&arguments.len()) => {
            let report = f1_halo_telemetry::intelligence::bundle::export(Path::new(&arguments[1]), Path::new(&arguments[2]), arguments.get(3).map(Path::new))?;
            println!("Bundle exported: {} frames, {} eligible laps. Complete: {}. Independently reviewed: {}.", report.frames, report.eligible_laps, report.capture_complete, report.independently_reviewed_laps);
        }
        Some("prepare") if arguments.len() == 3 => {
            let annotations = validation::prepare(Path::new(&arguments[1]))?;
            save_report(Path::new(&arguments[2]), &annotations)?;
            println!("{} candidate laps. Labels are empty: review independent evidence before evaluation.", annotations.laps.len());
        }
        Some("evaluate") if (4..=5).contains(&arguments.len()) => {
            let labels = validation::read_json(Path::new(&arguments[2]))?;
            let calibration = arguments.get(4).map(|p| validation::read_json(Path::new(p))).transpose()?.unwrap_or_default();
            let report = validation::evaluate(Path::new(&arguments[1]), &labels, calibration)?;
            save_report(Path::new(&arguments[3]), &report)?;
            println!("{} independently reviewed laps. Synthetic data: {}. Capture complete: {}.", report.reviewed_laps, report.contains_synthetic, report.capture_complete);
        }
        Some("timeline") if arguments.len() == 3 => {
            let (rows, complete) = validation::timeline(Path::new(&arguments[1]), Path::new(&arguments[2]))?;
            println!("{rows} observation rows exported. Capture complete: {complete}. Empty cells are unavailable.");
        }
        Some("compare") if arguments.len() == 4 => {
            let before = validation::read_json(Path::new(&arguments[1]))?;
            let after = validation::read_json(Path::new(&arguments[2]))?;
            save_report(Path::new(&arguments[3]), &validation::compare(&before, &after)?)?;
        }
        Some("calibration-template") if arguments.len() == 2 => {
            save_report(Path::new(&arguments[1]), &Calibration::default())?;
        }
        Some("record") if (3..=5).contains(&arguments.len()) => {
            let seconds: f64 = arguments[2].parse()?;
            if !seconds.is_finite() || !(0.1..=86400.0).contains(&seconds) { return Err("Duration: 0.1–86400 seconds".into()); }
            let mut settings = Settings::default();
            if let Some(port) = arguments.get(3) { settings.port = port.parse()?; }
            if let Some(path) = arguments.get(4) { settings.recording = validation::read_json(Path::new(path))?; }
            let mut receiver = Receiver::start_with_intelligence(&settings, false, None, Some(arguments[1].clone().into()), || ()).map_err(io::Error::other)?;
            println!("Recording on {}. Segment {} bytes; session budget {} bytes. Keep every segment and the manifest.", settings.endpoint()?, settings.recording.segment_bytes, settings.recording.session_bytes);
            let deadline = Instant::now() + Duration::from_secs_f64(seconds);
            while Instant::now() < deadline { std::thread::sleep(deadline.saturating_duration_since(Instant::now()).min(Duration::from_millis(100))); }
            let report = receiver.finish().map_err(io::Error::other)?;
            if let Some(error) = report.recording_error { return Err(error.into()); }
            println!("Recording finished. Queue losses: {}. Use analyze to export the report.", report.dropped_inputs);
        }
        Some("replay") if arguments.len() == 3 => {
            let speed: f64 = arguments[2].parse()?;
            if !speed.is_finite() || !(0.1..=100.0).contains(&speed) { return Err("Replay speed: 0.1–100".into()); }
            let mut replay = Replay::open(Path::new(&arguments[1]))?;
            let start = Instant::now();
            let mut first_us = None;
            let mut engine = Engine::default();
            while let Some(frame) = replay.next_frame()? {
                let first = *first_us.get_or_insert(frame.captured_us);
                let delay = Duration::from_secs_f64((frame.captured_us - first) as f64 / 1_000_000.0 / speed);
                let deadline = start.checked_add(delay).ok_or("Replay timestamp outside the supported clock range")?;
                while Instant::now() < deadline { std::thread::sleep(deadline.saturating_duration_since(Instant::now()).min(Duration::from_millis(100))); }
                engine.ingest(&frame)?;
            }
            println!("{} frames replayed; {} eligible laps. Capture complete: {}.", engine.diagnostics().frames, engine.diagnostics().eligible_laps, replay.complete());
        }
        _ => return Err("race-intelligence\n  demo <new-capture.f1rie> <new-report.json>\n  record <new-capture.f1rie> <seconds> [port] [recording-options.json]\n  analyze <capture.f1rie> <new-report.json> [calibration.json]\n  reparse-udp <capture-or-manifest> <new-report.json>\n  recover-udp-inputs <capture-or-manifest> <new-report.json>\n  bundle <capture-or-manifest> <new-directory> [annotations.json]\n  replay <capture.f1rie> <speed>\n  prepare <capture.f1rie> <new-annotations.json>\n  timeline <capture.f1rie> <new-timeline.csv>\n  evaluate <capture.f1rie> <annotations.json> <new-evaluation.json> [calibration.json]\n  compare <before-evaluation.json> <after-evaluation.json> <new-comparison.json>\n  calibration-template <new-calibration.json>\n  storage-inventory <archive-directory> <new-inventory.json>\nFiles are never overwritten. The synthetic demo is not real-session validation.".into()),
    }
    Ok(())
}

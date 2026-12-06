use f1_halo_telemetry::{
    intelligence::{
        analysis::Engine,
        recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
        save_report, synthetic,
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
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("demo") if arguments.len() == 3 => {
            let mut recorder = Recorder::create(Path::new(&arguments[1]), DEFAULT_CAPTURE_LIMIT)?;
            let mut engine = Engine::default();
            for frame in synthetic::session() { recorder.frame(&frame)?; engine.ingest(&frame)?; }
            recorder.finish(0, None)?;
            save_report(Path::new(&arguments[2]), &engine.report())?;
            println!("Synthetic data only. Four laps recorded; reference 19.500 s. No real-session validation.");
        }
        Some("analyze") if arguments.len() == 3 => {
            let mut replay = Replay::open(Path::new(&arguments[1]))?;
            let mut engine = Engine::default();
            while let Some(frame) = replay.next_frame()? { engine.ingest(&frame)?; }
            let report = serde_json::json!({ "analysis": engine.report(), "capture_complete": replay.complete(), "recovery": replay.recovery });
            save_report(Path::new(&arguments[2]), &report)?;
            println!("{} frames analyzed. Capture complete: {}.", replay.recovery.frames, replay.complete());
        }
        Some("record") if (3..=4).contains(&arguments.len()) => {
            let seconds: f64 = arguments[2].parse()?;
            if !seconds.is_finite() || !(0.1..=86400.0).contains(&seconds) { return Err("Duration: 0.1–86400 seconds".into()); }
            let mut settings = Settings::default();
            if let Some(port) = arguments.get(3) { settings.port = port.parse()?; }
            let mut receiver = Receiver::start_with_intelligence(&settings, false, None, Some(arguments[1].clone().into()), || ()).map_err(io::Error::other)?;
            println!("Recording on {}. Local file limit: 256 MiB.", settings.endpoint()?);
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
        _ => return Err("race-intelligence\n  demo <new-capture.f1rie> <new-report.json>\n  record <new-capture.f1rie> <seconds> [port]\n  analyze <capture.f1rie> <new-report.json>\n  replay <capture.f1rie> <speed>\nFiles are never overwritten. The synthetic demo is not real-session validation.".into()),
    }
    Ok(())
}

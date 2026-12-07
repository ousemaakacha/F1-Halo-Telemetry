use f1_halo_telemetry::{
    intelligence::{
        adapter,
        analysis::Engine,
        model::Frame,
        recording::{DEFAULT_CAPTURE_LIMIT, Recorder, Replay},
        synthetic,
    },
    telemetry::{TelemetryState, demo},
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

fn measure(name: &str, mut work: impl FnMut()) {
    for _ in 0..100 {
        work();
    }
    let mut samples = Vec::with_capacity(10_000);
    for _ in 0..10_000 {
        let start = Instant::now();
        work();
        samples.push(start.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!(
        "{name},{:.1},{},{}",
        samples.iter().sum::<u128>() as f64 / samples.len() as f64,
        samples[9499],
        samples[9899]
    );
}

fn pipeline(name: &str, frames: &[Frame], analysis: bool, observations: bool, raw: bool) {
    let mut elapsed = Vec::new();
    let mut replay_elapsed = Vec::new();
    let mut capture_bytes = 0;
    for iteration in 0..5 {
        let path = std::env::temp_dir().join(format!(
            "rie-bench-{}-{}-{iteration}.f1rie",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let start = Instant::now();
        let mut engine = analysis.then(Engine::default);
        let mut recorder =
            (observations || raw).then(|| Recorder::create(&path, DEFAULT_CAPTURE_LIMIT).unwrap());
        for frame in frames {
            black_box(frame);
            if let Some(engine) = &mut engine {
                engine.ingest(frame).unwrap();
            }
            if let Some(recorder) = &mut recorder {
                if raw {
                    recorder.datagram(frame.captured_us, &[0; 1470]).unwrap();
                }
                if observations {
                    recorder.frame(frame).unwrap();
                }
            }
        }
        if let Some(engine) = engine {
            assert_eq!(engine.diagnostics().eligible_laps, 4);
            black_box(engine.report());
        }
        if let Some(recorder) = recorder {
            assert!(recorder.finish(0, None).unwrap().complete);
        }
        elapsed.push(start.elapsed().as_secs_f64() * 1000.0);
        if observations || raw {
            capture_bytes = std::fs::metadata(&path).unwrap().len();
            let start = Instant::now();
            let mut replay = Replay::open(&path).unwrap();
            let mut engine = Engine::default();
            while let Some(frame) = replay.next_frame().unwrap() {
                engine.ingest(&frame).unwrap();
            }
            assert!(replay.complete());
            assert_eq!(
                engine.diagnostics().frames,
                if observations { frames.len() as u64 } else { 0 }
            );
            if observations {
                assert_eq!(engine.diagnostics().eligible_laps, 4);
            }
            replay_elapsed.push(start.elapsed().as_secs_f64() * 1000.0);
            drop(replay);
            std::fs::remove_file(path).unwrap();
        }
    }
    let mean = |v: &[f64]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    let max = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    println!(
        "{name},5,{},{capture_bytes},{:.3},{:.3},{:.3},{:.3}",
        frames.len(),
        mean(&elapsed),
        max(&elapsed),
        mean(&replay_elapsed),
        max(&replay_elapsed)
    );
}

fn main() {
    let frames = synthetic::session();
    let mut samples = Vec::with_capacity(50);
    for _ in 0..50 {
        let start = Instant::now();
        let mut engine = Engine::default();
        for frame in &frames {
            engine.ingest(black_box(frame)).unwrap();
        }
        assert_eq!(engine.diagnostics().eligible_laps, 4);
        samples.push(start.elapsed().as_nanos() as f64 / frames.len() as f64);
        black_box(engine);
    }
    samples.sort_by(f64::total_cmp);
    let mut engine = Engine::default();
    for frame in &frames {
        engine.ingest(frame).unwrap();
    }
    let start = Instant::now();
    let report = engine.report();
    assert!(report.sessions[0].track.is_some());
    let report_us = start.elapsed().as_micros();
    black_box(report);
    println!(
        "Synthetic CPU only; 50 batches of {} frames. No disk, socket, rendering or game FPS.",
        frames.len()
    );
    println!("case,mean_ns_per_frame,p95_batch_ns_per_frame,p99_batch_ns_per_frame");
    println!(
        "engine,{:.1},{:.1},{:.1}",
        samples.iter().sum::<f64>() / samples.len() as f64,
        samples[47],
        samples[49]
    );
    println!("report_with_track_us,{report_us}");
    let start = Instant::now();
    let now = start + Duration::from_secs(1);
    let mut state = TelemetryState::default();
    for packet in demo::sample(1.0, 60) {
        state.apply(packet, now);
    }
    println!("case,mean_ns,p95_ns,p99_ns");
    measure("normalize_snapshot", || {
        black_box(adapter::normalize(black_box(&state.snapshot), start, now)).unwrap();
    });
    measure("serialize_observation", || {
        black_box(serde_json::to_vec(black_box(&frames[100]))).unwrap();
    });
    println!(
        "Synthetic stage matrix: pipeline includes open/close/final disk sync; raw payload is synthetic. Zero replay time means no capture. Warm OS cache; no UI, audio or game FPS."
    );
    println!(
        "case,runs,frames,capture_bytes,mean_pipeline_ms,max_pipeline_ms,mean_replay_ms,max_replay_ms"
    );
    pipeline("pass_through", &frames, false, false, false);
    pipeline("analysis_and_report", &frames, true, false, false);
    pipeline("raw_recorder_only", &frames, false, false, true);
    pipeline("normalized_recorder_only", &frames, false, true, false);
    pipeline("analysis_raw_normalized_report", &frames, true, true, true);
}

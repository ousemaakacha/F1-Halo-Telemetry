use f1_halo_telemetry::{
    intelligence::{adapter, analysis::Engine, synthetic},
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
}

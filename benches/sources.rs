use f1_halo_telemetry::telemetry::{
    Snapshot,
    sources::{
        ActiveSource, SourceManager,
        swofty::{parse_live, parse_official},
    },
};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, mut work: impl FnMut()) {
    let mut samples = Vec::with_capacity(20_000);
    for _ in 0..100 {
        work();
    }
    for _ in 0..20_000 {
        let start = Instant::now();
        work();
        samples.push(start.elapsed().as_nanos() as u64);
    }
    samples.sort_unstable();
    println!(
        "{name},{},{:.1},{},{}",
        samples.len(),
        samples.iter().sum::<u64>() as f64 / samples.len() as f64,
        samples[samples.len() * 95 / 100],
        samples[samples.len() * 99 / 100]
    );
}

fn main() {
    println!(
        "Synthetic CPU operations only; no socket, mapping, rendering, optical latency or game FPS."
    );
    println!("case,samples,mean_ns,p95_ns,p99_ns");
    diagnostic_benchmarks();
    let bytes = include_bytes!("../tests/fixtures/swofty-live-v1.bin");
    measure("parse_official", || {
        black_box(parse_official(black_box(include_bytes!(
            "../tests/fixtures/swofty-v2.bin"
        ))))
        .unwrap();
    });
    measure("parse_live", || {
        black_box(parse_live(black_box(bytes))).unwrap();
    });
    let now = Instant::now();
    let frame = parse_live(bytes).unwrap();
    measure("normalize_live", || {
        black_box(frame.snapshot(black_box(now)));
    });
    let mut udp = frame.snapshot(now);
    udp.live_context = None;
    udp.udp_local = true;
    udp.header.as_mut().unwrap().format = 2026;
    udp.header.as_mut().unwrap().session_uid = 456;
    for (name, source, live) in [
        ("waiting", Snapshot::default(), false),
        ("udp_only", udp, false),
        ("swofty_only", Snapshot::default(), true),
        ("mixed", udp, true),
    ] {
        let mut manager = SourceManager::new(now);
        if live {
            manager.accept(frame.clone(), now);
        }
        let expected = match name {
            "waiting" => ActiveSource::Waiting,
            "udp_only" => ActiveSource::Udp,
            "swofty_only" => ActiveSource::Swofty,
            _ => ActiveSource::Mixed,
        };
        assert_eq!(manager.fuse(&source, now).sources.active, expected);
        measure(name, || {
            black_box(manager.fuse(black_box(&source), black_box(now)));
        });
        measure(&format!("{name}_hud_and_analysis"), || {
            black_box(manager.snapshots(black_box(&source), black_box(now)));
        });
    }
}

fn diagnostic_benchmarks() {
    use f1_halo_telemetry::{
        telemetry::Header,
        udp::diagnostics::{Observer, Shared},
    };
    use std::time::Duration;
    let start = Instant::now();
    let shared = Shared::new(start);
    let mut observer = Observer::new(shared, start);
    let mut snapshot = Snapshot::default();
    let mut header = Header {
        format: 2026,
        session_uid: 42,
        packet_id: 6,
        ..Default::default()
    };
    measure("udp_diagnostics_accepted", || {
        header.frame += 1;
        snapshot.counters.accepted += 1;
        snapshot.counters.received += 1;
        observer.received(
            black_box(&snapshot),
            Some(black_box(header)),
            Instant::now(),
        );
    });
    measure("udp_diagnostics_silence_poll", || {
        observer.tick(Instant::now())
    });
    let mut synthetic_at = Instant::now();
    measure("udp_diagnostics_gap_transitions", || {
        synthetic_at += Duration::from_secs(1);
        observer.tick(synthetic_at);
        header.frame += 1;
        observer.received(black_box(&snapshot), Some(black_box(header)), synthetic_at);
    });
}

//! Allocation accounting in this benchmark executable only, with no production instrumentation.
use f1_halo_telemetry::intelligence::{analysis::Engine, synthetic};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

struct Counted;
static ENABLED: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn allocated(size: usize) {
    CALLS.fetch_add(1, Ordering::Relaxed);
    BYTES.fetch_add(size, Ordering::Relaxed);
    let live = LIVE.fetch_add(size, Ordering::Relaxed) + size;
    PEAK.fetch_max(live, Ordering::Relaxed);
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() && ENABLED.load(Ordering::Relaxed) {
            allocated(layout.size());
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() && ENABLED.load(Ordering::Relaxed) {
            allocated(layout.size());
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if ENABLED.load(Ordering::Relaxed) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        }
        unsafe { System.dealloc(pointer, layout) };
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let result = unsafe { System.realloc(pointer, layout, size) };
        if !result.is_null() && ENABLED.load(Ordering::Relaxed) {
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            allocated(size);
        }
        result
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

fn count(name: &str, work: impl FnOnce()) {
    for counter in [&CALLS, &BYTES, &LIVE, &PEAK] {
        counter.store(0, Ordering::Relaxed);
    }
    ENABLED.store(true, Ordering::Relaxed);
    work();
    ENABLED.store(false, Ordering::Relaxed);
    println!(
        "{name},{},{},{},{}",
        CALLS.load(Ordering::Relaxed),
        BYTES.load(Ordering::Relaxed),
        PEAK.load(Ordering::Relaxed),
        LIVE.load(Ordering::Relaxed)
    );
    assert_eq!(
        LIVE.load(Ordering::Relaxed),
        0,
        "counted objects must be dropped within the measured scope"
    );
}

fn main() {
    use f1_halo_telemetry::intelligence::{
        recording::Replay,
        save_report,
        segmented::{RecordingOptions, SessionRecorder},
        storage,
    };
    use std::{
        fs,
        time::{Instant, SystemTime, UNIX_EPOCH},
    };
    let _ = f1_halo_telemetry::runtime::identity();
    let root = std::env::temp_dir().join(format!(
        "rie-storage-bench-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let frames: Vec<_> = synthetic::session().into_iter().take(100).collect();
    for index in 0..20 {
        let path = root.join(format!("synthetic-{index}.f1rie"));
        let mut writer = SessionRecorder::create(
            &path,
            RecordingOptions {
                segment_bytes: 32 * 1024,
                session_bytes: 64 * 1024 * 1024,
                min_free_bytes: 0,
                raw_udp: false,
                normalized_frames: true,
            },
            Default::default(),
        )
        .unwrap();
        let mut engine = Engine::default();
        for frame in &frames {
            writer.frame(frame).unwrap();
            engine.ingest(frame).unwrap();
        }
        let (stats, manifest) = writer.finish_with_manifest(0, None).unwrap();
        let mut replay = Replay::open(&path).unwrap();
        while replay.next_event().unwrap().is_some() {}
        assert!(replay.complete());
        let identity = serde_json::json!({"capture_id":manifest.recording_id});
        save_report(&root.join(format!("synthetic-{index}.f1rie.run.json")),&serde_json::json!({"capture_identity":identity,"capture":stats,"analysis":engine.report(),"synthetic_benchmark":true})).unwrap();
        save_report(&root.join(format!("synthetic-{index}.f1rie.diagnostics.json")),&serde_json::json!({"capture_identity":identity,"capture":stats,"integrity_verified":true,"synthetic_benchmark":true})).unwrap();
    }
    let warm = storage::scan(&root, &Default::default(), 0, None).unwrap();
    assert_eq!(warm.sessions.len(), 20);
    drop(warm);
    println!(
        "Synthetic storage only; logical file sizes; Rust allocations exclude OS handles/caches, COM and GPU. No game FPS claim."
    );
    println!(
        "case,allocation_or_reallocation_calls,total_requested_bytes,peak_live_requested_bytes,remaining_bytes"
    );
    count("catalog_20_captures", || {
        black_box(storage::scan(&root, &Default::default(), 1, None).unwrap());
    });
    let mut scans = Vec::new();
    let mut json_bytes = 0;
    for revision in 0..10 {
        let start = Instant::now();
        let catalog = storage::scan(&root, &Default::default(), revision, None).unwrap();
        scans.push(start.elapsed().as_secs_f64() * 1000.0);
        json_bytes = serde_json::to_vec(&catalog).unwrap().len();
        black_box(catalog);
    }
    println!(
        "catalog_scan,20,10,{:.3},{:.3},{:.3},{}",
        scans.iter().sum::<f64>() / scans.len() as f64,
        scans.iter().copied().fold(f64::INFINITY, f64::min),
        scans.iter().copied().fold(0.0, f64::max),
        json_bytes
    );
    let service = storage::Service::start(root.clone(), Default::default()).unwrap();
    let lease = service
        .handle
        .prepare(&root.join("guard-only.f1rie"), &Default::default())
        .unwrap();
    let start = Instant::now();
    for _ in 0..100_000 {
        black_box(lease.guard.check(8192, 128)).unwrap();
    }
    println!(
        "archive_guard,100000,{:.3}",
        start.elapsed().as_secs_f64() * 1_000_000_000.0 / 100_000.0
    );
    drop(lease);
    drop(service);
    assert_eq!(
        fs::canonicalize(&root).unwrap().parent().unwrap(),
        fs::canonicalize(std::env::temp_dir()).unwrap()
    );
    fs::remove_dir_all(&root).unwrap();
}

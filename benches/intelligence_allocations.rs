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
    let frames = synthetic::session();
    println!(
        "Synthetic single-thread requested Rust heap allocations only. Excludes OS/COM/GPU heaps and game RAM."
    );
    println!(
        "case,allocation_or_reallocation_calls,total_requested_bytes,peak_live_requested_bytes,remaining_bytes"
    );
    count("engine_801_frames", || {
        let mut engine = Engine::default();
        for frame in &frames {
            engine.ingest(black_box(frame)).unwrap();
        }
        assert_eq!(engine.diagnostics().eligible_laps, 4);
        black_box(engine);
    });
    let mut engine = Engine::default();
    for frame in &frames {
        engine.ingest(frame).unwrap();
    }
    count("report_with_track", || {
        black_box(engine.report());
    });
    count("serialize_one_frame", || {
        black_box(serde_json::to_vec(&frames[100]).unwrap());
    });
}

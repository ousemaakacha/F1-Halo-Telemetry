use f1_halo_telemetry::intelligence::{
    analysis::Config,
    recording::Replay,
    segmented::{RecordingOptions, SessionRecorder, capture_files, manifest_path, read_manifest},
    synthetic,
};
use std::{
    fs,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

fn main() {
    let frames = synthetic::session();
    println!(
        "Synthetic recorder V2 only. Includes final sync and manifest integrity reads. Simulated duration is not wall-clock endurance or game FPS validation."
    );
    println!(
        "case,runs,frames,segments,segment_bytes,total_bytes,mean_write_ms,max_write_ms,mean_replay_ms,max_replay_ms"
    );
    for (name, segment_bytes, cycles) in [
        ("single_segment", 256 * 1024 * 1024, 1),
        ("forced_rotation", 64 * 1024, 1),
        ("long_simulated_session", 1024 * 1024, 20),
    ] {
        let mut writes = Vec::new();
        let mut reads = Vec::new();
        let mut bytes = 0;
        let mut segments = 0;
        for iteration in 0..3 {
            let directory = std::env::temp_dir().join(format!(
                "rie-recording-bench-{}-{}-{iteration}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&directory).unwrap();
            let path = directory.join("capture.f1rie");
            let start = Instant::now();
            let mut recorder = SessionRecorder::create(
                &path,
                RecordingOptions {
                    segment_bytes,
                    session_bytes: 512 * 1024 * 1024,
                    min_free_bytes: 0,
                    raw_udp: false,
                    normalized_frames: true,
                },
                Config::default(),
            )
            .unwrap();
            for cycle in 0..cycles {
                for original in &frames {
                    let mut frame = original.clone();
                    frame.captured_us += cycle * 100_000_000;
                    frame.context.identity.session_uid += cycle;
                    frame.game_time_s = frame.game_time_s.map(|v| v + cycle as f64 * 100.0);
                    recorder.frame(&frame).unwrap();
                }
            }
            assert!(recorder.finish(0, None).unwrap().complete);
            writes.push(start.elapsed().as_secs_f64() * 1000.0);
            let manifest = read_manifest(&manifest_path(&path)).unwrap();
            segments = manifest.segments.len();
            bytes = capture_files(&path)
                .unwrap()
                .iter()
                .map(|p| fs::metadata(p).unwrap().len())
                .sum::<u64>();
            let start = Instant::now();
            let mut replay = Replay::open(&path).unwrap();
            let mut count = 0;
            while replay.next_frame().unwrap().is_some() {
                count += 1;
            }
            assert_eq!(count, frames.len() as u64 * cycles);
            assert!(replay.complete());
            reads.push(start.elapsed().as_secs_f64() * 1000.0);
            drop(replay);
            fs::remove_dir_all(&directory).unwrap();
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let max = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
        println!(
            "{name},3,{},{},{segment_bytes},{bytes},{:.3},{:.3},{:.3},{:.3}",
            frames.len() as u64 * cycles,
            segments,
            mean(&writes),
            max(&writes),
            mean(&reads),
            max(&reads)
        );
    }
    controlled_recording();
}

fn controlled_recording() {
    use f1_halo_telemetry::intelligence::recorder_control::{Mode, Preferences, RecorderService};
    use std::{
        sync::{Arc, atomic::AtomicU64},
        time::Duration,
    };
    println!(
        "Synthetic manual controls; queue admission timing excludes asynchronous disk work. No game FPS claim."
    );
    println!("run,frames,start_request_us,stop_request_us,stop_save_verify_ms,complete");
    for run in 0..3 {
        let directory = std::env::temp_dir().join(format!(
            "rie-controls-bench-{}-{}-{run}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let mut service = RecorderService::start(
            Preferences {
                storage: f1_halo_telemetry::intelligence::storage::Options {
                    budget_bytes: None,
                    reserve_bytes: 0,
                },
                mode: Mode::Manual,
                directory: directory.clone(),
                options: RecordingOptions {
                    raw_udp: false,
                    min_free_bytes: 0,
                    ..Default::default()
                },
            },
            Config::default(),
            None,
            None,
            Arc::new(AtomicU64::new(0)),
            Instant::now(),
        )
        .unwrap();
        let request = Instant::now();
        service.start_manual().unwrap();
        let start_us = request.elapsed().as_secs_f64() * 1_000_000.0;
        let deadline = Instant::now() + Duration::from_secs(10);
        while !service.status().recording {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        let feed = service.feed();
        for frame in synthetic::session().into_iter().take(100) {
            feed.frame(frame);
        }
        let request = Instant::now();
        service.stop_manual().unwrap();
        let stop_us = request.elapsed().as_secs_f64() * 1_000_000.0;
        let stats = service.finish().unwrap().unwrap();
        assert!(stats.complete);
        assert_eq!(stats.frames, 100);
        assert!(service.status().verified);
        let trace = service.command_diagnostics();
        let stop = trace
            .events
            .iter()
            .find(|e| e.stage == "requested" && e.detail == "Stop")
            .unwrap()
            .command_id;
        let takeup = trace
            .events
            .iter()
            .find(|e| e.command_id == stop && e.stage == "worker_received")
            .and_then(|e| e.latency_us)
            .unwrap();
        let saved = trace
            .events
            .iter()
            .find(|e| e.command_id == stop && e.stage == "completed")
            .and_then(|e| e.latency_us)
            .unwrap();
        println!("recorder_command_latency,{run},{takeup},{saved}");
        println!(
            "{run},100,{start_us:.3},{stop_us:.3},{:.3},{}",
            request.elapsed().as_secs_f64() * 1000.0,
            stats.complete
        );
        drop(service);
        assert_eq!(
            fs::canonicalize(&directory).unwrap().parent().unwrap(),
            fs::canonicalize(std::env::temp_dir()).unwrap()
        );
        fs::remove_dir_all(directory).unwrap();
    }
}

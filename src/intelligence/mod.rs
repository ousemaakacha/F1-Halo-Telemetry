pub mod adapter;
pub mod analysis;
pub mod model;
pub mod recording;
pub mod synthetic;
pub mod track;
pub mod validation;

use crate::telemetry::Snapshot;
use analysis::{Config, Diagnostics, Engine, Report};
use recording::{CaptureStats, DEFAULT_CAPTURE_LIMIT, Recorder};
use serde::Serialize;
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[allow(clippy::large_enum_variant)]
enum Input {
    Snapshot(Snapshot, Instant, u64),
    Datagram(Vec<u8>, Instant),
    Stop,
}

#[derive(Clone)]
pub struct Feed {
    sender: SyncSender<Input>,
    dropped: Arc<AtomicU64>,
    recording: Arc<AtomicBool>,
}

impl Feed {
    pub fn snapshot(&self, snapshot: Snapshot, now: Instant) {
        if self
            .sender
            .try_send(Input::Snapshot(
                snapshot,
                now,
                self.dropped.load(Ordering::Relaxed),
            ))
            .is_err()
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn datagram(&self, bytes: &[u8], now: Instant) {
        if self.recording.load(Ordering::Relaxed)
            && self
                .sender
                .try_send(Input::Datagram(bytes.to_vec(), now))
                .is_err()
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub analysis: Diagnostics,
    pub dropped_inputs: u64,
    pub recording: bool,
    pub recorded_frames: u64,
    pub recorded_datagrams: u64,
    pub recording_error: Option<String>,
    pub analysis_error: Option<String>,
    pub timings: WorkerTimings,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Timing {
    pub samples: u64,
    pub total_ns: u64,
    pub max_ns: u64,
}

impl Timing {
    fn observe(&mut self, elapsed: Duration) {
        let ns = elapsed.as_nanos().min(u128::from(u64::MAX)) as u64;
        self.samples = self.samples.saturating_add(1);
        self.total_ns = self.total_ns.saturating_add(ns);
        self.max_ns = self.max_ns.max(ns);
    }
    pub fn mean_us(&self) -> Option<f64> {
        (self.samples > 0).then(|| self.total_ns as f64 / self.samples as f64 / 1000.0)
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct WorkerTimings {
    pub queue_wait: Timing,
    pub analysis: Timing,
    pub recorder: Timing,
}

#[derive(Serialize)]
pub struct RunReport {
    pub analysis: Report,
    pub capture: Option<CaptureStats>,
    pub dropped_inputs: u64,
    pub recording_error: Option<String>,
    pub analysis_error: Option<String>,
    pub timings: WorkerTimings,
}

pub fn save_report(path: &Path, report: &impl Serialize) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(report)?;
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    file.write_all(&bytes)?;
    file.sync_all()
}

pub struct Worker {
    feed: Option<Feed>,
    status: Arc<RwLock<Status>>,
    thread: Option<JoinHandle<io::Result<RunReport>>>,
}

impl Worker {
    pub fn start(config: Config, path: Option<PathBuf>) -> io::Result<Self> {
        let engine = Engine::new(config).map_err(io::Error::other)?;
        let requested = path.is_some();
        let recording = Arc::new(AtomicBool::new(requested));
        let dropped = Arc::new(AtomicU64::new(0));
        let status = Arc::new(RwLock::new(Status {
            recording: requested,
            ..Status::default()
        }));
        let (sender, inbox) = mpsc::sync_channel(64);
        let (ready, initialized) = mpsc::sync_channel(1);
        let feed = Feed {
            sender,
            dropped: dropped.clone(),
            recording: recording.clone(),
        };
        let shared = status.clone();
        let start = Instant::now();
        let thread = thread::Builder::new()
            .name("f1-race-intelligence".into())
            .spawn(move || {
                let mut engine = engine;
                let mut recorder = match path
                    .as_deref()
                    .map(|path| Recorder::create(path, DEFAULT_CAPTURE_LIMIT))
                    .transpose()
                {
                    Ok(recorder) => recorder,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Err(io::Error::other("recorder initialization failed"));
                    }
                };
                let _ = ready.send(Ok(()));
                let mut current = Status {
                    recording: recorder.is_some(),
                    ..Status::default()
                };
                let mut capture = None;
                let mut seen_dropped = 0;
                let mut missing_source_context = false;
                while let Ok(input) = inbox.recv() {
                    let losses = dropped.load(Ordering::Relaxed);
                    let result = match input {
                        Input::Stop => break,
                        Input::Snapshot(snapshot, now, preceding_losses) => {
                            current
                                .timings
                                .queue_wait
                                .observe(Instant::now().saturating_duration_since(now));
                            let processing = Instant::now();
                            if let Some(mut frame) = adapter::normalize(&snapshot, start, now) {
                                frame.discontinuity = preceding_losses != seen_dropped;
                                frame.missing_source_context = missing_source_context;
                                missing_source_context = false;
                                seen_dropped = preceding_losses;
                                let ingested = engine.ingest(&frame);
                                current.timings.analysis.observe(processing.elapsed());
                                match ingested {
                                    Ok(()) => recorder.as_mut().map_or(Ok(()), |writer| {
                                        let writing = Instant::now();
                                        let result = writer.frame(&frame);
                                        current.timings.recorder.observe(writing.elapsed());
                                        result
                                    }),
                                    Err(error) => {
                                        current.analysis_error = Some(error.into());
                                        if recorder.is_some() {
                                            Err(io::Error::other(format!(
                                                "unrecordable normalized input: {error}"
                                            )))
                                        } else {
                                            Ok(())
                                        }
                                    }
                                }
                            } else {
                                missing_source_context = true;
                                current.timings.analysis.observe(processing.elapsed());
                                Ok(())
                            }
                        }
                        Input::Datagram(bytes, now) => recorder.as_mut().map_or(Ok(()), |writer| {
                            current
                                .timings
                                .queue_wait
                                .observe(Instant::now().saturating_duration_since(now));
                            let writing = Instant::now();
                            let result = writer.datagram(
                                now.saturating_duration_since(start)
                                    .as_micros()
                                    .min(u128::from(u64::MAX))
                                    as u64,
                                &bytes,
                            );
                            current.timings.recorder.observe(writing.elapsed());
                            result
                        }),
                    };
                    if let Err(error) = result {
                        current.recording_error = Some(error.to_string());
                        recording.store(false, Ordering::Relaxed);
                        if let Some(writer) = recorder.take() {
                            let recorded = writer.stats.clone();
                            current.recorded_frames = recorded.frames;
                            current.recorded_datagrams = recorded.datagrams;
                            capture = Some(
                                writer
                                    .finish(losses, current.recording_error.clone())
                                    .unwrap_or(recorded),
                            );
                        }
                    }
                    current.analysis = engine.diagnostics();
                    current.dropped_inputs = losses;
                    current.recording = recorder.is_some();
                    if let Some(writer) = &recorder {
                        current.recorded_frames = writer.stats.frames;
                        current.recorded_datagrams = writer.stats.datagrams;
                    }
                    if let Ok(mut status) = shared.try_write() {
                        *status = current.clone();
                    }
                }
                let losses = dropped.load(Ordering::Relaxed);
                recording.store(false, Ordering::Relaxed);
                if let Some(writer) = recorder {
                    capture = Some(writer.finish(losses, None)?);
                }
                current.recording = false;
                current.dropped_inputs = losses;
                *shared.write().unwrap_or_else(|e| e.into_inner()) = current.clone();
                Ok(RunReport {
                    analysis: engine.report(),
                    capture,
                    dropped_inputs: losses,
                    recording_error: current.recording_error,
                    analysis_error: current.analysis_error,
                    timings: current.timings,
                })
            })?;
        if let Err(error) = initialized
            .recv()
            .map_err(|_| io::Error::other("RIE initialization failed"))?
        {
            let _ = thread.join();
            return Err(error);
        }
        Ok(Self {
            feed: Some(feed),
            status,
            thread: Some(thread),
        })
    }

    pub fn feed(&self) -> Feed {
        self.feed.as_ref().expect("worker running").clone()
    }

    pub fn status(&self) -> Status {
        self.status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Stop after queued work and join even when a caller still holds a feed.
    pub fn finish(&mut self) -> io::Result<RunReport> {
        if let Some(feed) = self.feed.take() {
            let _ = feed.sender.send(Input::Stop);
        }
        self.thread
            .take()
            .ok_or_else(|| io::Error::other("worker already finished"))?
            .join()
            .map_err(|_| io::Error::other("race intelligence worker panicked"))?
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_queue_never_waits_and_counts_the_lost_observation() {
        let (sender, inbox) = mpsc::sync_channel(1);
        let dropped = Arc::new(AtomicU64::new(0));
        let feed = Feed {
            sender,
            dropped: dropped.clone(),
            recording: Arc::new(AtomicBool::new(false)),
        };
        feed.snapshot(Snapshot::default(), Instant::now());
        feed.snapshot(Snapshot::default(), Instant::now());
        assert_eq!(dropped.load(Ordering::Relaxed), 1);
        assert!(matches!(inbox.try_recv(), Ok(Input::Snapshot(_, _, 0))));
        assert!(inbox.try_recv().is_err());
        feed.snapshot(Snapshot::default(), Instant::now());
        assert!(matches!(inbox.try_recv(), Ok(Input::Snapshot(_, _, 1))));
    }
}

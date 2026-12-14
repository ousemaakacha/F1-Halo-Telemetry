pub mod acquisition;
pub mod adapter;
pub mod analysis;
pub mod bundle;
pub mod model;
pub mod quality;
pub mod raw_replay;
pub mod recorder_control;
pub mod recorder_diagnostics;
pub mod recording;
pub mod segmented;
pub mod storage;
pub mod synthetic;
pub mod track;
pub mod validation;

use crate::telemetry::Snapshot;
pub use acquisition::{AcquisitionDiagnostics, AcquisitionWindow};
use analysis::{Config, Diagnostics, Engine, Report};
use recording::CaptureStats;
use segmented::{RecordingOptions, SessionRecorder};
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
    Snapshot(Snapshot, Instant, u64, bool),
    Datagram(Vec<u8>, Instant),
    Attach(recorder_control::RecorderFeed),
    Stop,
}

#[derive(Clone)]
pub struct Feed {
    sender: SyncSender<Input>,
    dropped: Arc<AtomicU64>,
    recording: Arc<AtomicBool>,
    raw_udp: bool,
    controlled: Option<recorder_control::RecorderFeed>,
}

impl Feed {
    pub(crate) fn udp_diagnostics(&self) -> Option<crate::udp::diagnostics::Observer> {
        self.controlled.as_ref().map(|feed| {
            crate::udp::diagnostics::Observer::new(feed.udp_diagnostics.clone(), Instant::now())
        })
    }

    pub fn snapshot(&self, snapshot: Snapshot, now: Instant) {
        self.observation(snapshot, now, true);
    }

    pub fn observation(&self, snapshot: Snapshot, now: Instant, analyze: bool) {
        if self
            .sender
            .try_send(Input::Snapshot(
                snapshot,
                now,
                self.dropped.load(Ordering::Relaxed),
                analyze,
            ))
            .is_err()
            && analyze
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn datagram(&self, bytes: &[u8], now: Instant) {
        if (self
            .controlled
            .as_ref()
            .is_some_and(|feed| feed.wants_raw())
            || self.raw_udp && self.recording.load(Ordering::Relaxed))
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
    pub recorder: recorder_control::RecorderStatus,
    pub analysis: Diagnostics,
    pub dropped_inputs: u64,
    pub recording: bool,
    pub recorded_frames: u64,
    pub recorded_datagrams: u64,
    pub recorded_segments: usize,
    pub recorded_bytes: u64,
    pub segment_limit_bytes: u64,
    pub session_budget_bytes: u64,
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
    pub analysis_build: crate::runtime::BuildIdentity,
    pub capture_identity: Option<recording::CaptureIdentity>,
    pub capture_content: Option<recording::CaptureContent>,
    pub analysis: Report,
    pub capture: Option<CaptureStats>,
    pub dropped_inputs: u64,
    pub recording_error: Option<String>,
    pub analysis_error: Option<String>,
    pub timings: WorkerTimings,
    pub acquisition: Option<AcquisitionDiagnostics>,
    pub acquisition_window: Option<AcquisitionWindow>,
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
    pub recorder: Option<recorder_control::RecorderService>,
    clock: Instant,
    feed: Option<Feed>,
    status: Arc<RwLock<Status>>,
    thread: Option<JoinHandle<io::Result<RunReport>>>,
}

impl Worker {
    pub fn start_controlled(
        config: Config,
        path: Option<PathBuf>,
        preferences: recorder_control::Preferences,
        metadata: Option<serde_json::Value>,
    ) -> io::Result<Self> {
        let mut worker = Self::start_with_recording_metadata(
            config.clone(),
            None,
            preferences.options.clone(),
            metadata.clone(),
        )?;
        let feed = worker.feed.as_mut().unwrap();
        let service = recorder_control::RecorderService::start(
            preferences,
            config,
            metadata,
            path,
            feed.dropped.clone(),
            worker.clock,
        )?;
        let recording_feed = service.feed();
        feed.controlled = Some(recording_feed.clone());
        feed.sender
            .try_send(Input::Attach(recording_feed))
            .map_err(|_| io::Error::other("Cannot attach recorder"))?;
        worker.recorder = Some(service);
        Ok(worker)
    }
    pub fn start(config: Config, path: Option<PathBuf>) -> io::Result<Self> {
        Self::start_with_recording_options(config, path, RecordingOptions::default())
    }

    pub fn start_with_recording_options(
        config: Config,
        path: Option<PathBuf>,
        options: RecordingOptions,
    ) -> io::Result<Self> {
        Self::start_with_recording_metadata(config, path, options, None)
    }

    pub fn start_with_recording_metadata(
        config: Config,
        path: Option<PathBuf>,
        options: RecordingOptions,
        acquisition_config: Option<serde_json::Value>,
    ) -> io::Result<Self> {
        let recording_config = config.clone();
        let recording_limits = (options.segment_bytes, options.session_bytes);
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
            raw_udp: options.raw_udp,
            controlled: None,
        };
        let shared = status.clone();
        let start = Instant::now();
        let thread = thread::Builder::new()
            .name("f1-race-intelligence".into())
            .spawn(move || {
                let mut engine = engine;
                let recording_path = path.clone();
                let mut recorder = match path
                    .as_deref()
                    .map(|path| {
                        SessionRecorder::create_with_metadata(
                            path,
                            options,
                            recording_config,
                            acquisition_config,
                        )
                    })
                    .transpose()
                {
                    Ok(recorder) => recorder,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Err(io::Error::other("recorder initialization failed"));
                    }
                };
                let _ = ready.send(Ok(()));
                let mut capture_identity = recorder
                    .as_ref()
                    .zip(recording_path.as_ref())
                    .map(|(r, p)| recording::CaptureIdentity::from_manifest(p, &r.manifest));
                let mut current = Status {
                    recording: recorder.is_some(),
                    segment_limit_bytes: recording_limits.0,
                    session_budget_bytes: recording_limits.1,
                    ..Status::default()
                };
                let mut capture = None;
                let mut seen_dropped = 0;
                let mut missing_source_context = false;
                let mut acquisition = None;
                let mut acquisition_baseline = None;
                let mut acquisition_window = None;
                let mut controlled: Option<recorder_control::RecorderFeed> = None;
                while let Ok(input) = inbox.recv() {
                    let losses = dropped.load(Ordering::Relaxed);
                    let result = match input {
                        Input::Stop => break,
                        Input::Attach(feed) => {
                            controlled = Some(feed);
                            Ok(())
                        }
                        Input::Snapshot(snapshot, now, preceding_losses, analyze) => {
                            if let Some(feed) = &controlled {
                                feed.observe_analytical(&snapshot, now, analyze);
                            }
                            acquisition =
                                Some(AcquisitionDiagnostics::observe(&snapshot, start, now));
                            if recorder.is_some() && acquisition_baseline.is_none() {
                                acquisition_baseline = acquisition.clone();
                            }
                            current
                                .timings
                                .queue_wait
                                .observe(Instant::now().saturating_duration_since(now));
                            let processing = Instant::now();
                            if !analyze {
                                Ok(())
                            } else if let Some(mut frame) =
                                adapter::normalize(&snapshot, start, now)
                            {
                                frame.discontinuity = preceding_losses != seen_dropped;
                                frame.missing_source_context = missing_source_context;
                                missing_source_context = false;
                                seen_dropped = preceding_losses;
                                let ingested = engine.ingest(&frame);
                                if let Some(feed) = &controlled {
                                    match &ingested {
                                        Ok(()) if feed.recording() => feed.frame(frame.clone()),
                                        Err(error) => feed.fail(error),
                                        _ => (),
                                    }
                                }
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
                        Input::Datagram(bytes, now) => {
                            if let Some(feed) = &controlled {
                                feed.datagram(&bytes, now);
                            }
                            recorder.as_mut().map_or(Ok(()), |writer| {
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
                            })
                        }
                    };
                    if let Err(error) = result {
                        current.recording_error = Some(error.to_string());
                        recording.store(false, Ordering::Relaxed);
                        if let Some(writer) = recorder.take() {
                            acquisition_window = Some(AcquisitionWindow::between(
                                acquisition_baseline.take(),
                                acquisition.clone(),
                                0,
                                acquisition::micros(start, Instant::now()),
                            ));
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
                        current.recorded_segments = writer.manifest.segments.len();
                        current.recorded_bytes = writer.bytes_written();
                    }
                    if let Ok(mut status) = shared.try_write() {
                        *status = current.clone();
                    }
                }
                let losses = dropped.load(Ordering::Relaxed);
                recording.store(false, Ordering::Relaxed);
                if let Some(writer) = recorder {
                    acquisition_window = Some(AcquisitionWindow::between(
                        acquisition_baseline,
                        acquisition.clone(),
                        0,
                        acquisition::micros(start, Instant::now()),
                    ));
                    let mut stats = writer.stats.clone();
                    capture = Some(match writer.finish_with_manifest(losses, None) {
                        Ok((stats, manifest)) => {
                            capture_identity = recording_path
                                .as_ref()
                                .map(|p| recording::CaptureIdentity::from_manifest(p, &manifest));
                            stats
                        }
                        Err(error) => {
                            stats.complete = false;
                            stats.error = Some(error.to_string());
                            current.recording_error = stats.error.clone();
                            stats
                        }
                    });
                }
                current.recording = false;
                current.dropped_inputs = losses;
                if let Some(identity) = &mut capture_identity {
                    identity.source_epoch_start = acquisition_window
                        .as_ref()
                        .and_then(|v| v.baseline.as_ref())
                        .map(|v| v.source_epoch);
                    identity.source_epoch_end = acquisition.as_ref().map(|v| v.source_epoch);
                }
                *shared.write().unwrap_or_else(|e| e.into_inner()) = current.clone();
                let mut report = RunReport {
                    analysis_build: crate::runtime::identity().clone(),
                    capture_identity,
                    capture_content: capture.as_ref().map(CaptureStats::content),
                    analysis: engine.report(),
                    capture,
                    dropped_inputs: losses,
                    recording_error: current.recording_error,
                    analysis_error: current.analysis_error,
                    timings: current.timings,
                    acquisition,
                    acquisition_window,
                };
                if let Some(path) = recording_path {
                    let mut name = path.as_os_str().to_os_string();
                    name.push(".run.json");
                    if let Err(error) = save_report(Path::new(&name), &report) {
                        report.recording_error = Some(format!("diagnostic export: {error}"));
                    }
                }
                Ok(report)
            })?;
        if let Err(error) = initialized
            .recv()
            .map_err(|_| io::Error::other("RIE initialization failed"))?
        {
            let _ = thread.join();
            return Err(error);
        }
        Ok(Self {
            recorder: None,
            clock: start,
            feed: Some(feed),
            status,
            thread: Some(thread),
        })
    }

    pub fn feed(&self) -> Feed {
        self.feed.as_ref().expect("worker running").clone()
    }

    pub fn status(&self) -> Status {
        let mut status = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(recorder) = &self.recorder {
            status.recorder = recorder.status();
            status.recording = status.recorder.recording;
            status.recorded_bytes = status.recorder.bytes;
            status.recorded_segments = status.recorder.segments;
            status.recorded_frames = status.recorder.frames;
            status.recorded_datagrams = status.recorder.datagrams;
            status.recording_error = status.recorder.error.clone();
        }
        status
    }

    /// Stop after queued work and join even when a caller still holds a feed.
    pub fn finish(&mut self) -> io::Result<RunReport> {
        if let Some(feed) = self.feed.take() {
            let _ = feed.sender.send(Input::Stop);
        }
        let mut report = self
            .thread
            .take()
            .ok_or_else(|| io::Error::other("worker already finished"))?
            .join()
            .map_err(|_| io::Error::other("race intelligence worker panicked"))??;
        if let Some(recorder) = &mut self.recorder {
            report.capture = recorder.finish()?;
            report.recording_error = recorder.status().error;
        }
        Ok(report)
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
    fn metadata_only_updates_do_not_create_analytical_frames() {
        let mut worker = Worker::start(Default::default(), None).unwrap();
        let feed = worker.feed();
        let mut snapshot = Snapshot {
            header: Some(crate::telemetry::Header {
                format: 2026,
                session_uid: 123,
                ..Default::default()
            }),
            ..Default::default()
        };
        feed.snapshot(snapshot, Instant::now());
        for received in 1..=8 {
            snapshot.counters.received = received;
            feed.observation(snapshot, Instant::now(), false);
        }
        let report = worker.finish().unwrap();
        assert_eq!(report.analysis.diagnostics.frames, 1);
        assert_eq!(report.acquisition.unwrap().network.received, 8);
    }

    #[test]
    fn a_full_queue_never_waits_and_counts_the_lost_observation() {
        let (sender, inbox) = mpsc::sync_channel(1);
        let dropped = Arc::new(AtomicU64::new(0));
        let feed = Feed {
            sender,
            dropped: dropped.clone(),
            recording: Arc::new(AtomicBool::new(false)),
            raw_udp: true,
            controlled: None,
        };
        feed.snapshot(Snapshot::default(), Instant::now());
        // Losing a diagnostic-only publication must not invalidate physical telemetry.
        feed.observation(Snapshot::default(), Instant::now(), false);
        assert_eq!(dropped.load(Ordering::Relaxed), 0);
        feed.snapshot(Snapshot::default(), Instant::now());
        assert_eq!(dropped.load(Ordering::Relaxed), 1);
        assert!(matches!(
            inbox.try_recv(),
            Ok(Input::Snapshot(_, _, 0, true))
        ));
        assert!(inbox.try_recv().is_err());
        feed.snapshot(Snapshot::default(), Instant::now());
        assert!(matches!(
            inbox.try_recv(),
            Ok(Input::Snapshot(_, _, 1, true))
        ));
    }
}

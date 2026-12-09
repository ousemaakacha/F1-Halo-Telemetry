//! Disk recording is independent of the receiver, renderer and live analysis worker.
use super::{
    AcquisitionDiagnostics, AcquisitionWindow, RunReport,
    analysis::{Config, Engine},
    model::{Frame, Source},
    recording::{CaptureStats, Replay},
    save_report,
    segmented::{RecordingOptions, SessionRecorder, free_bytes},
};
use crate::telemetry::{Connection, Snapshot, sources::ActiveSource, state::DAMAGE_TTL};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const DISCONNECT_GRACE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Mode {
    Disabled,
    #[default]
    Manual,
    Automatic,
}

#[derive(Clone, Debug, Serialize)]
pub struct RecorderStatus {
    pub mode: Mode,
    pub recording: bool,
    pub state: String,
    pub path: Option<PathBuf>,
    pub last_saved: Option<PathBuf>,
    pub exported_report: Option<PathBuf>,
    pub duration_us: u64,
    pub bytes: u64,
    pub frames: u64,
    pub datagrams: u64,
    pub segments: usize,
    pub eligible_laps: u64,
    pub rejected_laps: u64,
    pub source: Option<Source>,
    pub error: Option<String>,
    pub last_save_error: Option<String>,
    pub warning: Option<String>,
    pub verified: bool,
    pub capture: Option<CaptureStats>,
    #[serde(skip)]
    pub(crate) last_save_started: Option<Instant>,
}
impl Default for RecorderStatus {
    fn default() -> Self {
        Self {
            mode: Mode::Manual,
            recording: false,
            state: "Idle".into(),
            path: None,
            last_saved: None,
            exported_report: None,
            duration_us: 0,
            bytes: 0,
            frames: 0,
            datagrams: 0,
            segments: 0,
            eligible_laps: 0,
            rejected_laps: 0,
            source: None,
            error: None,
            last_save_error: None,
            warning: None,
            verified: false,
            capture: None,
            last_save_started: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Preferences {
    pub mode: Mode,
    pub directory: PathBuf,
    pub options: RecordingOptions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SessionKey(u64, u64, u64, bool);

#[derive(Clone, Copy, Debug)]
struct Signal {
    key: Option<SessionKey>,
    valid: bool,
    ended: bool,
    paused: bool,
    received: Instant,
}
impl Signal {
    fn from_snapshot(snapshot: &Snapshot, now: Instant) -> Self {
        let session = snapshot.session;
        let live = snapshot.live_context;
        let live_source = snapshot
            .sources
            .analysis_active
            .unwrap_or(snapshot.sources.active)
            == ActiveSource::Swofty;
        let valid = snapshot.source != Connection::Demo
            && session.is_some_and(|s| s.fresh(now, DAMAGE_TTL) && s.value.session_type != 0)
            && snapshot
                .header
                .is_some_and(|h| h.session_uid != 0 || live_source);
        Self {
            key: snapshot.header.map(|h| {
                SessionKey(
                    snapshot.source_epoch,
                    h.session_uid,
                    snapshot.session_generation,
                    live_source,
                )
            }),
            valid,
            ended: snapshot.session_ended,
            paused: session.is_some_and(|s| s.value.paused) || live.is_some_and(|s| s.value.paused),
            received: snapshot.last_packet.unwrap_or(now),
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum Data {
    Frame(Frame, u64),
    Raw(Vec<u8>, Instant),
    Fault(String),
}

#[derive(Clone)]
pub struct RecorderFeed {
    sender: SyncSender<Data>,
    active: Arc<AtomicBool>,
    raw: Arc<AtomicBool>,
    in_flight: Arc<AtomicUsize>,
    losses: Arc<AtomicU64>,
    signal: Arc<Mutex<Option<Signal>>>,
    acquisition: Arc<Mutex<Option<AcquisitionDiagnostics>>>,
    clock: Instant,
}
impl RecorderFeed {
    pub fn recording(&self) -> bool {
        self.active.load(SeqCst)
    }
    pub fn fail(&self, error: &str) {
        self.send(|| Data::Fault(error.into()));
    }
    pub fn wants_raw(&self) -> bool {
        self.active.load(SeqCst) && self.raw.load(SeqCst)
    }
    fn send(&self, make: impl FnOnce() -> Data) {
        self.in_flight.fetch_add(1, SeqCst);
        if self.active.load(SeqCst) && self.sender.try_send(make()).is_err() {
            self.losses.fetch_add(1, SeqCst);
        }
        self.in_flight.fetch_sub(1, SeqCst);
    }
    pub fn frame(&self, frame: Frame) {
        self.send(|| Data::Frame(frame, self.losses.load(SeqCst)));
    }
    pub fn datagram(&self, bytes: &[u8], now: Instant) {
        if self.raw.load(SeqCst) {
            self.send(|| Data::Raw(bytes.to_vec(), now));
        }
    }
    pub fn observe(&self, snapshot: &Snapshot, now: Instant) {
        // Called on the RIE worker; this copy-only lock must not drop a one-shot SEND.
        *self.signal.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Signal::from_snapshot(snapshot, now));
        if let Ok(mut acquisition) = self.acquisition.try_lock() {
            *acquisition = Some(AcquisitionDiagnostics::observe(snapshot, self.clock, now));
        }
    }
}

enum Command {
    Configure(Preferences, Option<serde_json::Value>),
    Start(Option<PathBuf>),
    Stop,
    Export,
    OpenFolder,
    Quit,
}

pub struct RecorderService {
    commands: SyncSender<Command>,
    feed: RecorderFeed,
    status: Arc<RwLock<RecorderStatus>>,
    thread: Option<JoinHandle<io::Result<Option<CaptureStats>>>>,
}
impl RecorderService {
    pub fn start(
        preferences: Preferences,
        config: Config,
        metadata: Option<serde_json::Value>,
        initial_path: Option<PathBuf>,
        analysis_losses: Arc<AtomicU64>,
        clock: Instant,
    ) -> io::Result<Self> {
        let (sender, inbox) = mpsc::sync_channel(512);
        let (commands, controls) = mpsc::sync_channel(16);
        let (ready, initialized) = mpsc::sync_channel(1);
        let status = Arc::new(RwLock::new(RecorderStatus {
            mode: preferences.mode,
            ..Default::default()
        }));
        let feed = RecorderFeed {
            sender,
            active: Arc::new(AtomicBool::new(false)),
            raw: Arc::new(AtomicBool::new(false)),
            in_flight: Arc::new(AtomicUsize::new(0)),
            losses: Arc::new(AtomicU64::new(0)),
            signal: Arc::new(Mutex::new(None)),
            acquisition: Arc::new(Mutex::new(None)),
            clock,
        };
        let mut disk = Disk {
            preferences,
            config,
            metadata,
            clock,
            feed: feed.clone(),
            status: status.clone(),
            inbox,
            controls,
            current: None,
            auto_key: None,
            blocked_key: None,
            last_valid_session: None,
            analysis_losses,
            saves: Vec::new(),
        };
        let thread = thread::Builder::new()
            .name("f1-telemetry-recorder".into())
            .spawn(move || {
                if let Some(path) = initial_path {
                    disk.begin(Some(path), None);
                }
                let error = disk
                    .status
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .error
                    .clone();
                let _ = ready.send(error.clone());
                if let Some(error) = error {
                    return Err(io::Error::other(error));
                }
                disk.run()
            })?;
        if let Some(error) = initialized
            .recv()
            .map_err(|_| io::Error::other("Recorder initialization failed"))?
        {
            let _ = thread.join();
            return Err(io::Error::other(error));
        }
        Ok(Self {
            commands,
            feed,
            status,
            thread: Some(thread),
        })
    }
    pub fn feed(&self) -> RecorderFeed {
        self.feed.clone()
    }
    pub fn status(&self) -> RecorderStatus {
        self.status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    fn request(&self, command: Command) -> io::Result<()> {
        self.commands
            .try_send(command)
            .map_err(|error| io::Error::other(format!("Recorder busy or unavailable: {error}")))
    }
    pub fn configure(&self, preferences: Preferences) -> io::Result<()> {
        self.request(Command::Configure(preferences, None))
    }
    pub fn configure_with_metadata(
        &self,
        preferences: Preferences,
        metadata: serde_json::Value,
    ) -> io::Result<()> {
        self.request(Command::Configure(preferences, Some(metadata)))
    }
    pub fn start_manual(&self) -> io::Result<()> {
        self.request(Command::Start(None))
    }
    pub fn stop_manual(&self) -> io::Result<()> {
        self.request(Command::Stop)
    }
    pub fn export_report(&self) -> io::Result<()> {
        self.request(Command::Export)
    }
    pub fn open_folder(&self) -> io::Result<()> {
        self.request(Command::OpenFolder)
    }
    pub fn finish(&mut self) -> io::Result<Option<CaptureStats>> {
        // Shutdown may wait for the control barrier; interactive commands always use try_send.
        let _ = self.commands.send(Command::Quit);
        self.thread
            .take()
            .ok_or_else(|| io::Error::other("recorder already finished"))?
            .join()
            .map_err(|_| io::Error::other("recorder worker panicked"))?
    }
}
impl Drop for RecorderService {
    fn drop(&mut self) {
        if self.thread.is_some() {
            let _ = self.finish();
        }
    }
}

struct Capture {
    writer: SessionRecorder,
    engine: Engine,
    key: Option<SessionKey>,
    start: Instant,
    loss_baseline: u64,
    seen_losses: u64,
    acquisition_baseline: Option<AcquisitionDiagnostics>,
}
struct Disk {
    preferences: Preferences,
    config: Config,
    metadata: Option<serde_json::Value>,
    clock: Instant,
    feed: RecorderFeed,
    status: Arc<RwLock<RecorderStatus>>,
    inbox: Receiver<Data>,
    controls: Receiver<Command>,
    current: Option<Capture>,
    auto_key: Option<SessionKey>,
    blocked_key: Option<SessionKey>,
    last_valid_session: Option<Instant>,
    analysis_losses: Arc<AtomicU64>,
    saves: Vec<JoinHandle<()>>,
}
fn unique_path(directory: &Path, extension: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    directory.join(format!(
        "sessione-{}-{}-{}.{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        std::process::id(),
        NEXT.fetch_add(1, SeqCst),
        extension
    ))
}
fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}
impl Disk {
    fn error(&self, error: impl ToString) {
        let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
        status.error = Some(error.to_string());
        if !status.recording {
            status.state = "Error".into();
        }
    }
    fn begin(&mut self, explicit: Option<PathBuf>, key: Option<SessionKey>) {
        if self.current.is_some() || self.preferences.mode == Mode::Disabled {
            return;
        }
        let path = explicit.unwrap_or_else(|| unique_path(&self.preferences.directory, "f1rie"));
        let result = (|| {
            if !self.preferences.options.raw_udp && !self.preferences.options.normalized_frames {
                return Err(io::Error::other("Select raw UDP or normalized frames"));
            }
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)?;
            }
            let writer = SessionRecorder::create_with_metadata(
                &path,
                self.preferences.options.clone(),
                self.config.clone(),
                self.metadata.clone(),
            )?;
            Ok(Capture {
                writer,
                engine: Engine::new(self.config.clone()).map_err(io::Error::other)?,
                key,
                start: Instant::now(),
                loss_baseline: self.analysis_losses.load(SeqCst),
                seen_losses: 0,
                acquisition_baseline: self
                    .feed
                    .acquisition
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone(),
            })
        })();
        match result {
            Ok(capture) => {
                let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
                *status = RecorderStatus {
                    mode: self.preferences.mode,
                    recording: true,
                    state: "REC".into(),
                    path: Some(path),
                    last_saved: status.last_saved.clone(),
                    exported_report: None,
                    last_save_started: status.last_save_started,
                    ..Default::default()
                };
                self.feed.losses.store(0, SeqCst);
                self.feed
                    .raw
                    .store(self.preferences.options.raw_udp, SeqCst);
                self.current = Some(capture);
                self.feed.active.store(true, SeqCst);
            }
            Err(error) => {
                self.blocked_key = key;
                self.error(error);
            }
        }
    }
    fn data(&mut self, data: Data) -> io::Result<()> {
        let Some(capture) = self.current.as_mut() else {
            return Ok(());
        };
        match data {
            Data::Frame(mut frame, losses) => {
                let key = SessionKey(
                    frame.context.identity.source_epoch,
                    frame.context.identity.session_uid,
                    frame.context.identity.generation,
                    frame.context.identity.source == Source::Swofty,
                );
                if capture.key.is_some_and(|expected| key != expected) {
                    return Ok(());
                }
                frame.discontinuity |= losses != capture.seen_losses;
                capture.seen_losses = losses;
                capture.writer.frame(&frame)?;
                capture.engine.ingest(&frame).map_err(io::Error::other)?;
                let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
                status.source = Some(frame.context.identity.source);
                let diagnostics = capture.engine.diagnostics();
                status.eligible_laps = diagnostics.eligible_laps;
                status.rejected_laps = diagnostics.rejected_laps;
            }
            Data::Raw(bytes, now) => capture.writer.datagram(
                now.saturating_duration_since(self.clock)
                    .as_micros()
                    .min(u128::from(u64::MAX)) as u64,
                &bytes,
            )?,
            Data::Fault(error) => return Err(io::Error::other(error)),
        }
        Ok(())
    }
    fn close(&mut self, mut error: Option<String>) {
        self.feed.active.store(false, SeqCst);
        // A producer increments in_flight before checking active. Drain its accepted tail before closing.
        loop {
            while let Ok(data) = self.inbox.try_recv() {
                if let Err(e) = self.data(data) {
                    error.get_or_insert_with(|| e.to_string());
                }
            }
            if self.feed.in_flight.load(SeqCst) == 0 {
                match self.inbox.try_recv() {
                    Ok(data) => {
                        if let Err(e) = self.data(data) {
                            error.get_or_insert_with(|| e.to_string());
                        }
                    }
                    Err(_) => break,
                }
            } else {
                thread::yield_now();
            }
        }
        let Some(capture) = self.current.take() else {
            return;
        };
        {
            let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
            status.bytes = capture.writer.bytes_written();
            status.frames = capture.writer.stats.frames;
            status.datagrams = capture.writer.stats.datagrams;
            status.segments = capture.writer.manifest.segments.len();
        }
        let path = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .path
            .clone()
            .unwrap();
        let losses = self.feed.losses.load(SeqCst)
            + self
                .analysis_losses
                .load(SeqCst)
                .saturating_sub(capture.loss_baseline);
        let mut stats = capture.writer.stats.clone();
        match capture.writer.finish(losses, error.clone()) {
            Ok(final_stats) => stats = final_stats,
            Err(e) => {
                error = Some(e.to_string());
                stats.complete = false;
                stats.error = error.clone();
                stats.dropped_inputs = losses;
            }
        }
        let acquisition = self
            .feed
            .acquisition
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let acquisition_window = AcquisitionWindow::between(
            capture.acquisition_baseline,
            acquisition.clone(),
            super::acquisition::micros(self.clock, capture.start),
            super::acquisition::micros(self.clock, Instant::now()),
        );
        let report = RunReport {
            analysis: capture.engine.report(),
            capture: Some(stats),
            dropped_inputs: losses,
            recording_error: error,
            analysis_error: None,
            timings: Default::default(),
            acquisition,
            acquisition_window: Some(acquisition_window),
        };
        {
            let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
            status.recording = false;
            status.state = "Saving · verifying files".into();
            status.duration_us = capture
                .start
                .elapsed()
                .as_micros()
                .min(u128::from(u64::MAX)) as u64;
        }
        // Verification of a multi-GB capture must not delay the next session or live analysis.
        // Bound verification jobs if the user starts/stops repeatedly during a long scan.
        if self.saves.len() >= 2 {
            let previous = self.saves.remove(0);
            if previous.join().is_err() {
                self.error("Save verification worker panicked");
            }
        }
        let shared = self.status.clone();
        let started = capture.start;
        let job = thread::Builder::new()
            .name("f1-recorder-save".into())
            .spawn(move || finish_save(path, report, shared, started));
        match job {
            Ok(job) => self.saves.push(job),
            Err(e) => self.error(e),
        }
    }
    fn lifecycle(&mut self, now: Instant) {
        if self.preferences.mode != Mode::Automatic {
            return;
        }
        let signal = *self.feed.signal.lock().unwrap_or_else(|e| e.into_inner());
        let Some(signal) = signal else { return };
        if signal.valid {
            self.last_valid_session = Some(signal.received);
        }
        let last_valid = self.last_valid_session.unwrap_or(signal.received);
        let timed_out =
            !signal.paused && now.saturating_duration_since(last_valid) >= DISCONNECT_GRACE;
        if self.current.is_some() && (signal.ended || timed_out || signal.key != self.auto_key) {
            self.close(None);
            self.auto_key = None;
        }
        if signal.ended {
            self.blocked_key = signal.key;
        }
        if self.current.is_none()
            && signal.valid
            && now.saturating_duration_since(signal.received) <= DAMAGE_TTL
            && !signal.ended
            && !timed_out
            && signal.key != self.blocked_key
        {
            self.auto_key = signal.key;
            self.begin(None, signal.key);
        }
    }
    fn update(&self) {
        if let Some(capture) = &self.current {
            let path = self
                .status
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .path
                .clone()
                .unwrap();
            let low_space = free_bytes(&path).ok().is_some_and(|free| {
                free < capture
                    .writer
                    .manifest
                    .options
                    .min_free_bytes
                    .saturating_add(64 * 1024 * 1024)
            });
            let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
            status.bytes = capture.writer.bytes_written();
            status.frames = capture.writer.stats.frames;
            status.datagrams = capture.writer.stats.datagrams;
            status.segments = capture.writer.manifest.segments.len();
            status.duration_us = capture
                .start
                .elapsed()
                .as_micros()
                .min(u128::from(u64::MAX)) as u64;
            let budget = capture.writer.manifest.options.session_bytes;
            status.warning = if low_space {
                Some("Disk space is running low".into())
            } else if status.bytes >= budget - budget / 10 {
                Some("Session budget is above 90%".into())
            } else {
                None
            };
        }
    }
    fn export(&self) -> io::Result<()> {
        let status = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let output = unique_path(&self.preferences.directory, "report.json");
        fs::create_dir_all(&self.preferences.directory)?;
        if let Some(capture) = &self.current {
            save_report(
                &output,
                &serde_json::json!({"analysis":capture.engine.report(),"capture":capture.writer.stats,"finalized":false}),
            )?;
        } else {
            let path = status
                .last_saved
                .ok_or_else(|| io::Error::other("No saved recording; use Stop & Save first"))?;
            let report: serde_json::Value =
                serde_json::from_slice(&fs::read(sidecar(&path, ".run.json"))?)?;
            save_report(&output, &report)?;
        }
        self.status
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .exported_report = Some(output);
        Ok(())
    }
    fn run(&mut self) -> io::Result<Option<CaptureStats>> {
        let mut last_update = Instant::now();
        loop {
            let mut quit = false;
            while let Ok(command) = self.controls.try_recv() {
                match command {
                    Command::Quit => {
                        quit = true;
                        break;
                    }
                    Command::Configure(preferences, metadata) => {
                        if self.preferences.mode != preferences.mode {
                            self.close(None);
                            self.auto_key = None;
                            self.blocked_key = None;
                        }
                        self.preferences = preferences;
                        if let Some(metadata) = metadata {
                            self.metadata = Some(metadata);
                        }
                        self.status.write().unwrap_or_else(|e| e.into_inner()).mode =
                            self.preferences.mode;
                    }
                    Command::Start(path) if self.preferences.mode == Mode::Manual => {
                        self.begin(path, None)
                    }
                    Command::Stop if self.preferences.mode == Mode::Manual => self.close(None),
                    Command::Export => {
                        if let Err(e) = self.export() {
                            self.error(e);
                        }
                    }
                    Command::OpenFolder => {
                        if let Err(e) = open_folder(&self.preferences.directory) {
                            self.error(e);
                        }
                    }
                    _ => (),
                }
            }
            if quit {
                self.close(None);
                break;
            }
            self.lifecycle(Instant::now());
            match self.inbox.recv_timeout(Duration::from_millis(20)) {
                Ok(data) => {
                    if let Err(e) = self.data(data) {
                        self.blocked_key = self.auto_key;
                        self.close(Some(e.to_string()));
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.close(None);
                    break;
                }
                Err(_) => (),
            }
            if last_update.elapsed() >= Duration::from_secs(1) {
                self.update();
                last_update = Instant::now();
            }
            let mut index = 0;
            while index < self.saves.len() {
                if self.saves[index].is_finished() {
                    let job = self.saves.swap_remove(index);
                    if job.join().is_err() {
                        self.error("Save verification worker panicked");
                    }
                } else {
                    index += 1;
                }
            }
        }
        for job in self.saves.drain(..) {
            job.join()
                .map_err(|_| io::Error::other("save verification worker panicked"))?;
        }
        Ok(self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .capture
            .clone())
    }
}

fn finish_save(
    path: PathBuf,
    mut report: RunReport,
    shared: Arc<RwLock<RecorderStatus>>,
    started: Instant,
) {
    let result = (|| -> io::Result<bool> {
        let mut replay = Replay::open(&path)?;
        while replay.next_event()?.is_some() {}
        if replay.recovery.truncated_tail
            || replay.recovery.missing_manifest
            || !replay.recovery.missing_segments.is_empty()
            || !replay.recovery.unfinished_segments.is_empty()
            || replay.recovery.footer != report.capture
        {
            return Err(io::Error::other(
                "Recording finalization/integrity verification failed",
            ));
        }
        Ok(replay.complete())
    })();
    let verified = result.is_ok();
    if let Err(error) = &result {
        report.recording_error = Some(error.to_string());
        if let Some(capture) = &mut report.capture {
            capture.complete = false;
            capture.error = Some(error.to_string());
        }
    }
    let diagnostic = serde_json::json!({"integrity_verified":verified,"capture":report.capture,
        "acquisition":report.acquisition,"acquisition_window":report.acquisition_window,
        "recording_error":report.recording_error});
    let export = save_report(&sidecar(&path, ".diagnostics.json"), &diagnostic)
        .and_then(|_| save_report(&sidecar(&path, ".run.json"), &report));
    if let Err(error) = export {
        report.recording_error = Some(format!("Report/diagnostic export: {error}"));
    }
    if let Some(error) = &report.recording_error {
        if let Some(capture) = &mut report.capture {
            capture.complete = false;
            capture.error = Some(error.clone());
        }
        if let Err(mark) = super::segmented::mark_incomplete(&path, error) {
            report.recording_error = Some(format!("{error}; manifest: {mark}"));
        }
    }
    let bytes = super::segmented::capture_files(&path).ok().map(|files| {
        files
            .iter()
            .skip(1)
            .filter_map(|file| fs::metadata(file).ok())
            .map(|file| file.len())
            .sum()
    });
    let mut status = shared.write().unwrap_or_else(|e| e.into_inner());
    if status
        .last_save_started
        .is_none_or(|previous| started >= previous)
    {
        status.last_saved = Some(path.clone());
        status.last_save_started = Some(started);
        status.last_save_error = report.recording_error.clone();
    }
    if status.path.as_ref() == Some(&path) && !status.recording {
        status.verified = verified;
        if let Some(bytes) = bytes {
            status.bytes = bytes;
        }
        status.capture = report.capture;
        status.error = report.recording_error;
        status.state = if status.error.is_some() {
            "Save error"
        } else if status.capture.as_ref().is_some_and(|s| s.complete) {
            "Saved · verified"
        } else {
            "Saved · incomplete"
        }
        .into();
        if status
            .capture
            .as_ref()
            .is_some_and(|s| s.dropped_inputs > 0)
        {
            status.warning = Some("Recording contains queue losses".into());
        }
    }
}

fn open_folder(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(windows)]
    {
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{PCWSTR, w},
        };
        let path = crate::overlay::wide(&fs::canonicalize(path)?.to_string_lossy());
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(path.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        if result.0 as isize <= 32 {
            return Err(io::Error::other("Cannot open recordings folder"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        intelligence::{segmented::read_manifest, synthetic, validation},
        telemetry::{Header, SessionData, Timed},
    };

    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            let path = unique_path(&std::env::temp_dir(), "recorder-tests");
            fs::create_dir(&path).unwrap();
            Self(fs::canonicalize(path).unwrap())
        }
        fn preferences(&self, mode: Mode) -> Preferences {
            Preferences {
                mode,
                directory: self.0.join("captures"),
                options: RecordingOptions {
                    segment_bytes: 16_384,
                    session_bytes: 8 * 1024 * 1024,
                    min_free_bytes: 0,
                    raw_udp: false,
                    normalized_frames: true,
                },
            }
        }
        fn service(&self, mode: Mode) -> RecorderService {
            RecorderService::start(
                self.preferences(mode),
                Config::default(),
                Some(serde_json::json!({"synthetic":true})),
                None,
                Arc::new(AtomicU64::new(0)),
                Instant::now(),
            )
            .unwrap()
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            assert_eq!(
                self.0.parent().unwrap(),
                fs::canonicalize(std::env::temp_dir()).unwrap()
            );
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn wait(
        service: &RecorderService,
        predicate: impl Fn(&RecorderStatus) -> bool,
    ) -> RecorderStatus {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = service.status();
            if predicate(&status) {
                return status;
            }
            assert!(Instant::now() < deadline, "Recorder timed out: {status:?}");
            thread::sleep(Duration::from_millis(2));
        }
    }
    fn signal(now: Instant) -> Snapshot {
        Snapshot {
            source: Connection::Live,
            session_generation: 1,
            header: Some(Header {
                session_uid: 1,
                ..Default::default()
            }),
            session: Some(Timed {
                value: SessionData {
                    session_type: 18,
                    track_id: 0,
                    track_length_m: 1000,
                    ..Default::default()
                },
                received: now,
                overall_frame: 0,
            }),
            last_packet: Some(now),
            ..Default::default()
        }
    }

    #[test]
    fn manual_defaults_and_disabled_mode_never_open_capture_files() {
        let settings: crate::settings::Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.recording_mode, Mode::Manual);
        assert!(settings.recording.normalized_frames);
        let directory = Directory::new();
        for mode in [Mode::Manual, Mode::Disabled] {
            let mut service = directory.service(mode);
            assert!(!service.status().recording);
            service.feed().frame(synthetic::session()[0].clone());
            if mode == Mode::Disabled {
                service.start_manual().unwrap();
            }
            assert!(service.finish().unwrap().is_none());
            assert!(!directory.0.join("captures").exists());
        }
    }

    #[test]
    fn manual_stop_drains_rotates_verifies_and_replays_every_accepted_frame() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let path = wait(&service, |s| s.recording).path.unwrap();
        let frames: Vec<_> = synthetic::session().into_iter().take(100).collect();
        for frame in &frames {
            service.feed().frame(frame.clone());
        }
        service.stop_manual().unwrap();
        let status = wait(&service, |s| s.verified && !s.recording);
        assert_eq!(status.error, None);
        assert!(status.capture.as_ref().unwrap().complete);
        assert_eq!(status.capture.as_ref().unwrap().frames, 100);
        let manifest = read_manifest(&super::super::segmented::manifest_path(&path)).unwrap();
        assert!(manifest.segments.len() > 2);
        assert!(
            manifest
                .segments
                .iter()
                .all(|s| s.end_us.is_some() && s.stats.as_ref().unwrap().complete)
        );
        let mut replay = Replay::open(&path).unwrap();
        for expected in &frames {
            assert_eq!(replay.next_frame().unwrap().as_ref(), Some(expected));
        }
        assert!(replay.next_frame().unwrap().is_none());
        assert!(replay.complete());
        let offline = validation::analyze(&path, Default::default()).unwrap();
        let live: serde_json::Value =
            serde_json::from_slice(&fs::read(sidecar(&path, ".run.json")).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_value(offline.analysis).unwrap(),
            live["analysis"]
        );
        assert!(sidecar(&path, ".diagnostics.json").exists());
        service.export_report().unwrap();
        let exported = wait(&service, |s| s.exported_report.is_some())
            .exported_report
            .unwrap();
        assert!(exported.exists());
        service.finish().unwrap();
    }

    #[test]
    fn consecutive_recordings_keep_previous_files_and_do_not_reuse_the_analysis_prefix() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let first = wait(&service, |s| s.recording).path.unwrap();
        service.feed().frame(synthetic::session()[0].clone());
        service.stop_manual().unwrap();
        service.start_manual().unwrap();
        let second = wait(&service, |s| s.recording && s.path.as_ref() != Some(&first))
            .path
            .unwrap();
        service.feed().frame(synthetic::session()[1].clone());
        service.finish().unwrap();
        assert_ne!(first, second);
        for path in [&first, &second] {
            let report = validation::analyze(path, Default::default()).unwrap();
            assert!(report.capture_complete);
            assert_eq!(report.recovery.frames, 1);
        }
        assert_eq!(service.status().last_saved.as_ref(), Some(&second));
    }

    #[test]
    fn consecutive_captures_freeze_their_own_acquisition_window() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        let feed = service.feed();
        let now = Instant::now();
        let mut snapshot = signal(now);
        snapshot.counters.received = 100;
        feed.observe(&snapshot, now);
        service.start_manual().unwrap();
        let first = wait(&service, |s| s.recording).path.unwrap();
        snapshot.counters.received = 105;
        feed.observe(&snapshot, now + Duration::from_millis(1));
        feed.frame(synthetic::session()[0].clone());
        service.stop_manual().unwrap();
        wait(&service, |s| s.last_saved.as_ref() == Some(&first));
        service.start_manual().unwrap();
        let second = wait(&service, |s| s.recording && s.path.as_ref() != Some(&first))
            .path
            .unwrap();
        snapshot.counters.received = 108;
        feed.observe(&snapshot, now + Duration::from_millis(2));
        feed.frame(synthetic::session()[1].clone());
        service.finish().unwrap();
        for (path, baseline, delta) in [(first, 100, 5), (second, 105, 3)] {
            let report: serde_json::Value =
                serde_json::from_slice(&fs::read(sidecar(&path, ".run.json")).unwrap()).unwrap();
            assert_eq!(
                report["acquisition_window"]["baseline"]["network"]["received"],
                baseline
            );
            assert_eq!(
                report["acquisition_window"]["delta"]["network"]["received"],
                delta
            );
            assert_eq!(report["capture"]["frames"], 1);
        }
    }

    #[test]
    fn hud_fallback_does_not_change_the_automatic_recording_session_key() {
        let now = Instant::now();
        let mut snapshot = signal(now);
        let original = Signal::from_snapshot(&snapshot, now).key;
        snapshot.sources.active = ActiveSource::Swofty;
        snapshot.sources.analysis_active = Some(ActiveSource::Udp);
        assert_eq!(Signal::from_snapshot(&snapshot, now).key, original);
    }

    #[test]
    fn normal_shutdown_finalizes_queued_data_even_with_a_producer_still_alive() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let path = wait(&service, |s| s.recording).path.unwrap();
        let feed = service.feed();
        for frame in synthetic::session().into_iter().take(100) {
            feed.frame(frame);
        }
        let final_stats = service.finish().unwrap().unwrap();
        assert!(final_stats.complete);
        assert_eq!(final_stats.frames, 100);
        assert!(
            validation::analyze(&path, Default::default())
                .unwrap()
                .capture_complete
        );
        feed.frame(synthetic::session()[0].clone());
    }

    #[test]
    fn a_session_end_signal_is_not_lost_during_recorder_lock_contention() {
        let directory = Directory::new();
        let service = directory.service(Mode::Manual);
        let feed = service.feed();
        let guard = feed.signal.lock().unwrap();
        let producer = feed.clone();
        let (ready, waiting) = mpsc::sync_channel(1);
        let (done, completed) = mpsc::sync_channel(1);
        let worker = thread::spawn(move || {
            let now = Instant::now();
            let mut snapshot = signal(now);
            snapshot.session_ended = true;
            ready.send(()).unwrap();
            producer.observe(&snapshot, now);
            done.send(()).unwrap();
        });
        waiting.recv().unwrap();
        assert!(matches!(
            completed.recv_timeout(Duration::from_millis(20)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        drop(guard);
        completed.recv_timeout(Duration::from_secs(2)).unwrap();
        worker.join().unwrap();
        assert!(feed.signal.lock().unwrap().unwrap().ended);
    }

    #[test]
    fn automatic_start_end_and_new_session_use_distinct_recordings() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Automatic);
        service.start_manual().unwrap();
        let now = Instant::now();
        let mut snapshot = signal(now);
        let feed = service.feed();
        feed.observe(&snapshot, now);
        let first = wait(&service, |s| s.recording).path.unwrap();
        feed.frame(synthetic::session()[0].clone());
        snapshot.session_ended = true;
        feed.observe(&snapshot, now);
        wait(&service, |s| s.verified && !s.recording);
        snapshot.session_ended = false;
        snapshot.session_generation = 2;
        snapshot.last_packet = Some(Instant::now());
        feed.observe(&snapshot, Instant::now());
        let second = wait(&service, |s| s.recording && s.path.as_ref() != Some(&first))
            .path
            .unwrap();
        assert_ne!(first, second);
        service.finish().unwrap();
    }

    fn disk(directory: &Directory) -> Disk {
        let service = directory.service(Mode::Disabled);
        let (sender, inbox) = mpsc::sync_channel(512);
        let (_commands, controls) = mpsc::channel();
        let mut feed = service.feed();
        feed.sender = sender;
        Disk {
            preferences: directory.preferences(Mode::Automatic),
            config: Config::default(),
            metadata: None,
            clock: Instant::now(),
            feed,
            status: service.status.clone(),
            inbox,
            controls,
            current: None,
            auto_key: None,
            blocked_key: None,
            last_valid_session: None,
            analysis_losses: Arc::new(AtomicU64::new(0)),
            saves: Vec::new(),
        }
    }
    fn finish_disk(disk: &mut Disk) {
        disk.close(None);
        for save in disk.saves.drain(..) {
            save.join().unwrap();
        }
    }

    #[test]
    fn temporary_disconnect_pause_and_flashback_keep_the_current_recording() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now);
        let path = disk.status.read().unwrap().path.clone();
        disk.lifecycle(now + Duration::from_secs(2));
        assert!(disk.current.is_some());
        snapshot.counters.flashbacks = 1;
        snapshot.header.as_mut().unwrap().overall_frame = 10;
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now + Duration::from_secs(3));
        assert_eq!(disk.status.read().unwrap().path, path);
        snapshot.session.as_mut().unwrap().value.paused = true;
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now + Duration::from_secs(300));
        assert!(disk.current.is_some());
        assert_eq!(disk.status.read().unwrap().path, path);
        snapshot.session.as_mut().unwrap().value.paused = false;
        snapshot.session.as_mut().unwrap().received = now + Duration::from_secs(301);
        snapshot.last_packet = Some(now + Duration::from_secs(301));
        disk.feed.observe(&snapshot, now + Duration::from_secs(301));
        disk.lifecycle(now + Duration::from_secs(301));
        assert!(disk.current.is_some());
        finish_disk(&mut disk);
    }

    #[test]
    fn long_disconnect_finalizes_and_resume_or_restart_starts_a_new_file() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now);
        let first = disk.status.read().unwrap().path.clone();
        disk.lifecycle(now + DISCONNECT_GRACE);
        assert!(disk.current.is_none());
        snapshot.last_packet = Some(now + Duration::from_secs(31));
        snapshot.session.as_mut().unwrap().received = now + Duration::from_secs(31);
        disk.feed.observe(&snapshot, now + Duration::from_secs(31));
        disk.lifecycle(now + Duration::from_secs(31));
        let second = disk.status.read().unwrap().path.clone();
        assert_ne!(first, second);
        snapshot.session_generation += 1;
        disk.feed.observe(&snapshot, now + Duration::from_secs(31));
        disk.lifecycle(now + Duration::from_secs(31));
        assert_ne!(second, disk.status.read().unwrap().path);
        finish_disk(&mut disk);
    }

    #[test]
    fn raw_activity_without_session_metadata_cannot_keep_automatic_recording_open_forever() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now);
        assert!(disk.current.is_some());
        snapshot.session = None;
        snapshot.last_packet = Some(now + Duration::from_secs(2));
        disk.feed.observe(&snapshot, now + Duration::from_secs(2));
        disk.lifecycle(now + Duration::from_secs(2));
        assert!(disk.current.is_some());
        snapshot.last_packet = Some(now + DISCONNECT_GRACE);
        disk.feed.observe(&snapshot, now + DISCONNECT_GRACE);
        disk.lifecycle(now + DISCONNECT_GRACE);
        assert!(disk.current.is_none());
        finish_disk(&mut disk);
    }

    #[test]
    fn budget_write_error_and_report_export_collision_never_claim_complete() {
        for export_collision in [false, true] {
            let directory = Directory::new();
            let mut service = directory.service(Mode::Manual);
            if !export_collision {
                let mut preferences = directory.preferences(Mode::Manual);
                preferences.options.session_bytes = 24_576;
                service.configure(preferences).unwrap();
            }
            service.start_manual().unwrap();
            let path = wait(&service, |s| s.recording).path.unwrap();
            if export_collision {
                fs::write(sidecar(&path, ".run.json"), b"preserve existing report").unwrap();
            }
            for frame in synthetic::session().into_iter().take(100) {
                service.feed().frame(frame);
            }
            service.stop_manual().unwrap();
            service.finish().unwrap();
            let status = service.status();
            assert!(!status.recording);
            assert!(status.error.is_some());
            assert!(!status.capture.as_ref().unwrap().complete);
            assert!(
                !validation::analyze(&path, Default::default())
                    .unwrap()
                    .capture_complete
            );
            if export_collision {
                assert_eq!(
                    fs::read(sidecar(&path, ".run.json")).unwrap(),
                    b"preserve existing report"
                );
            }
        }
    }

    #[test]
    fn recording_loss_is_visible_and_live_analysis_losses_before_start_are_excluded() {
        let directory = Directory::new();
        let losses = Arc::new(AtomicU64::new(50));
        let mut service = RecorderService::start(
            directory.preferences(Mode::Manual),
            Config::default(),
            None,
            None,
            losses.clone(),
            Instant::now(),
        )
        .unwrap();
        service.start_manual().unwrap();
        wait(&service, |s| s.recording);
        service.feed().frame(synthetic::session()[0].clone());
        losses.fetch_add(3, SeqCst);
        service.feed.losses.fetch_add(2, SeqCst);
        service.stop_manual().unwrap();
        let stats = service.finish().unwrap().unwrap();
        assert_eq!(stats.dropped_inputs, 5);
        assert!(!stats.complete);
        assert!(service.status().verified);
    }

    #[test]
    fn raw_and_normalized_switches_are_independent_and_default_old_options_to_frames() {
        let old: RecordingOptions = serde_json::from_str(r#"{"raw_udp":false}"#).unwrap();
        assert!(old.normalized_frames);
        for frames_enabled in [false, true] {
            let directory = Directory::new();
            let mut preferences = directory.preferences(Mode::Manual);
            preferences.options.raw_udp = !frames_enabled;
            preferences.options.normalized_frames = frames_enabled;
            let clock = Instant::now();
            let mut service = RecorderService::start(
                preferences,
                Config::default(),
                None,
                None,
                Arc::new(AtomicU64::new(0)),
                clock,
            )
            .unwrap();
            service.start_manual().unwrap();
            let path = wait(&service, |s| s.recording).path.unwrap();
            service.feed().frame(synthetic::session()[0].clone());
            service.feed().datagram(&[1, 2, 3], Instant::now());
            service.stop_manual().unwrap();
            let stats = service.finish().unwrap().unwrap();
            assert!(stats.complete);
            assert_eq!(stats.frames, u64::from(frames_enabled));
            assert_eq!(stats.datagrams, u64::from(!frames_enabled));
            assert!(
                validation::analyze(&path, Default::default())
                    .unwrap()
                    .capture_complete
            );
        }
    }
}

//! Disk recording is independent of the receiver, renderer and live analysis worker.
pub mod v6c_auto_export;
use super::{
    AcquisitionDiagnostics, AcquisitionWindow, RunReport,
    analysis::{Config, Engine},
    model::{Frame, Source},
    recorder_diagnostics::{Event, Journal, Origin, Phase, Trace},
    recording::{CaptureIdentity, CaptureStats, Replay},
    save_report,
    segmented::{RecordingOptions, SessionRecorder, free_bytes},
};
use crate::telemetry::sources::AnalysisState;
use crate::telemetry::{Connection, Snapshot, sources::ActiveSource, state::DAMAGE_TTL};
use crate::udp::diagnostics::{Shared as UdpDiagnostics, Timestamp, micros};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, OnceLock, RwLock,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const DISCONNECT_GRACE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FailureKind {
    CaptureBudget,
    ArchiveBudget,
    FreeSpace,
    StorageInventory,
    Io,
    Finalization,
    Verification,
    Report,
}
impl FailureKind {
    fn classify(message: &str) -> Self {
        let text = message.to_lowercase();
        if text.contains("global archive budget") {
            Self::ArchiveBudget
        } else if text.contains("session disk budget") || text.contains("capture limit") {
            Self::CaptureBudget
        } else if text.contains("free disk space") {
            Self::FreeSpace
        } else if text.contains("inventory") {
            Self::StorageInventory
        } else if text.starts_with("finalization:") {
            Self::Finalization
        } else if text.contains("report/diagnostic") {
            Self::Report
        } else if text.contains("verification") {
            Self::Verification
        } else if text.contains("finalization") {
            Self::Finalization
        } else {
            Self::Io
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Mode {
    Disabled,
    #[default]
    Manual,
    Automatic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum RecordingProgress {
    #[default]
    WaitingForTelemetry,
    Recording,
    AnalysisLimited,
    SourceTransitionPending,
    NoAnalyticalFrames,
}
impl RecordingProgress {
    pub fn label(self) -> &'static str {
        match self {
            Self::WaitingForTelemetry => "Waiting for telemetry",
            Self::Recording => "Recording",
            Self::AnalysisLimited => "Analysis limited",
            Self::SourceTransitionPending => "Source transition pending",
            Self::NoAnalyticalFrames => "No analytical frames",
        }
    }
    fn observe(frames: u64, duration_us: u64, state: AnalysisState, receiving: bool) -> Self {
        if frames > 0 {
            return if state == AnalysisState::SwoftyLimited {
                Self::AnalysisLimited
            } else {
                Self::Recording
            };
        }
        if duration_us < 5_000_000
            || !receiving
            || matches!(
                state,
                AnalysisState::Waiting | AnalysisState::EaPaused | AnalysisState::SessionEnded
            )
        {
            Self::WaitingForTelemetry
        } else if state == AnalysisState::SourceTransitionPending {
            Self::SourceTransitionPending
        } else {
            Self::NoAnalyticalFrames
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RecorderStatus {
    pub phase: Phase,
    pub automatic_suspended: bool,
    pub source_epoch: Option<u64>,
    pub last_command: Option<Event>,
    pub error_kind: Option<FailureKind>,
    pub error_stage: Option<Phase>,
    pub capture_id: Option<String>,
    pub finalizing: bool,
    pub export_pending: bool,
    pub export_error: Option<String>,
    pub exported_capture_id: Option<String>,
    pub progress: RecordingProgress,
    pub capture_content: Option<super::recording::CaptureContent>,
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
            phase: Phase::Idle,
            automatic_suspended: false,
            source_epoch: None,
            last_command: None,
            error_kind: None,
            error_stage: None,
            capture_id: None,
            finalizing: false,
            export_pending: false,
            export_error: None,
            exported_capture_id: None,
            progress: RecordingProgress::default(),
            capture_content: None,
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
    pub storage: super::storage::Options,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SessionKey(u64, u64, u64, bool);

// Diagnostic projection only. SessionKey equality and lifecycle policy remain authoritative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct SessionKeyDiagnostic {
    source_epoch: u64,
    session_uid: u64,
    session_generation: u64,
    live_source: bool,
}
impl From<SessionKey> for SessionKeyDiagnostic {
    fn from(key: SessionKey) -> Self {
        Self {
            source_epoch: key.0,
            session_uid: key.1,
            session_generation: key.2,
            live_source: key.3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum ObservationKind {
    NewEaPacket,
    RepublishedSnapshot,
    RepeatedEaContext,
    CachedSignal,
    LiveObservation,
    Unavailable,
}

#[derive(Clone, Copy, Debug)]
struct Observation {
    sequence: u64,
    observed: Instant,
    processed: Instant,
    ea_received: Option<Instant>,
    session_received: Option<Instant>,
    ea_accepted: u64,
    kind: ObservationKind,
    republished: bool,
    new_ea_receipt: bool,
    analytical_ingest_requested: bool,
    received_fallback: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
struct LifecycleEvaluation {
    sequence: u64,
    evaluated: Timestamp,
    observation_sequence: u64,
    key: Option<SessionKeyDiagnostic>,
    valid_at_observation: bool,
    signal_age_us: u64,
    blocked_key_before: Option<SessionKeyDiagnostic>,
    explicit_block_before: bool,
}

#[derive(Clone, Copy, Debug)]
struct Signal {
    key: Option<SessionKey>,
    valid: bool,
    ended: bool,
    paused: bool,
    received: Instant,
    provider_restarts: u64,
    observation: Observation,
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
            provider_restarts: snapshot.sources.live_reader.provider_restarts,
            observation: Observation {
                sequence: 0,
                observed: now,
                processed: Instant::now(),
                // A Swofty snapshot also has last_packet; it must never attest an EA receipt.
                ea_received: snapshot.last_packet.filter(|_| {
                    !live_source
                        && snapshot.source != Connection::Demo
                        && snapshot
                            .header
                            .is_some_and(|h| matches!(h.format, 2025 | 2026))
                }),
                session_received: session.map(|s| s.received),
                ea_accepted: snapshot.counters.accepted,
                kind: ObservationKind::Unavailable,
                republished: false,
                new_ea_receipt: false,
                analytical_ingest_requested: true,
                received_fallback: snapshot.last_packet.is_none(),
            },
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
    pub(crate) udp_diagnostics: UdpDiagnostics,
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
        self.observe_analytical(snapshot, now, true);
    }
    pub(crate) fn observe_analytical(&self, snapshot: &Snapshot, now: Instant, analyze: bool) {
        // Called on the RIE worker; this copy-only lock must not drop a one-shot SEND.
        {
            let mut current = self.signal.lock().unwrap_or_else(|e| e.into_inner());
            let mut signal = Signal::from_snapshot(snapshot, now);
            let o = &mut signal.observation;
            o.sequence = current.map_or(1, |s| s.observation.sequence.saturating_add(1));
            let repeated_ea = o.ea_received.is_some()
                && current.is_some_and(|s| {
                    s.observation.ea_received == o.ea_received
                        && s.observation.ea_accepted == o.ea_accepted
                });
            o.analytical_ingest_requested = analyze;
            o.republished = repeated_ea && !analyze;
            o.new_ea_receipt = o.ea_received.is_some() && !repeated_ea;
            o.kind = if o.ea_received.is_some_and(|at| {
                now.saturating_duration_since(at) > crate::telemetry::state::FAST_TTL
            }) {
                ObservationKind::CachedSignal
            } else if o.new_ea_receipt {
                ObservationKind::NewEaPacket
            } else if signal.key.is_some_and(|key| key.3) {
                ObservationKind::LiveObservation
            } else if o.republished {
                ObservationKind::RepublishedSnapshot
            } else if o.ea_received.is_some() {
                ObservationKind::RepeatedEaContext
            } else {
                ObservationKind::Unavailable
            };
            *current = Some(signal);
        }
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

struct Envelope {
    id: u64,
    origin: Origin,
    capture_id: Option<String>,
    requested: Instant,
    command: Command,
}

pub struct RecorderService {
    commands: SyncSender<Envelope>,
    journal: Journal,
    pub storage: super::storage::Service,
    feed: RecorderFeed,
    status: Arc<RwLock<RecorderStatus>>,
    thread: Option<JoinHandle<io::Result<Option<CaptureStats>>>>,
    v6c_request: Arc<OnceLock<PathBuf>>,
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
        let journal = Journal::new(clock);
        let v6c_request = Arc::new(OnceLock::new());
        let storage = super::storage::Service::start(
            preferences.directory.clone(),
            preferences.storage.clone(),
        )?;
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
            udp_diagnostics: UdpDiagnostics::new(clock),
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
            pending_export: None,
            journal: journal.clone(),
            command_context: None,
            explicit_block: None,
            last_evaluation: None,
            captures_opened: 0,
            lifecycle_start_attempts: 0,
            storage: storage.handle.clone(),
            v6c_request: v6c_request.clone(),
            v6c_observer: None,
            v6c_finished: false,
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
            journal,
            storage,
            feed,
            status,
            thread: Some(thread),
            v6c_request,
        })
    }
    /// One-shot diagnostics only. The disk worker opens the new reason log.
    /// No settings, lifecycle state or command journal entries are changed.
    pub fn enable_v6c_auto_export(&self, new_reason_log: PathBuf) -> io::Result<()> {
        self.v6c_request
            .set(new_reason_log)
            .map_err(|_| io::Error::other("V6-C observer already requested"))
    }
    pub fn feed(&self) -> RecorderFeed {
        self.feed.clone()
    }
    pub fn status(&self) -> RecorderStatus {
        let mut status = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        status.last_command = self.journal.latest();
        status
    }
    fn request(&self, command: Command) -> io::Result<()> {
        self.request_from(command, Origin::Api)
    }
    pub fn command_diagnostics(&self) -> Trace {
        self.journal.snapshot()
    }
    fn request_from(&self, command: Command, origin: Origin) -> io::Result<()> {
        let requested = Instant::now();
        let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
        let id = self.journal.next_id();
        let kind = match &command {
            Command::Start(_) => "Start",
            Command::Stop => "Stop",
            Command::Configure(..) => "Configure",
            Command::Export => "Export",
            Command::OpenFolder => "OpenFolder",
            Command::Quit => "Quit",
        };
        let mut event = command_event(id, origin, &status, "requested", kind);
        self.journal.record(event.clone());
        if matches!(command, Command::Stop) && status.phase.closing() {
            event.stage = "accepted_noop".into();
            event.detail = "Stop already in progress".into();
            self.journal.record(event);
            return Ok(());
        }
        if matches!(command, Command::Start(_)) && status.phase.busy() {
            event.stage = "rejected".into();
            event.detail = "Recorder operation in progress".into();
            self.journal.record(event);
            return Err(io::Error::other("Recorder operation in progress"));
        }
        let next_phase = match command {
            Command::Start(_) if status.mode == Mode::Manual && !status.recording => {
                Some(Phase::Starting)
            }
            Command::Stop if status.recording || status.phase == Phase::Starting => {
                Some(Phase::StopRequested)
            }
            _ => None,
        };
        let envelope = Envelope {
            id,
            origin,
            capture_id: status.capture_id.clone(),
            requested,
            command,
        };
        match self.commands.try_send(envelope) {
            Ok(()) => {
                if let Some(phase) = next_phase {
                    status.phase = phase;
                    status.state = format!("{phase:?}");
                }
                if next_phase == Some(Phase::Starting) {
                    status.capture_id = None;
                    status.path = None;
                    status.exported_report = None;
                    status.exported_capture_id = None;
                    status.verified = false;
                }
                event.phase = status.phase;
                event.stage = "enqueued".into();
                self.journal.record(event);
                Ok(())
            }
            Err(error) => {
                event.stage = "enqueue_failed".into();
                event.detail = error.to_string();
                self.journal.record(event);
                Err(io::Error::other(format!(
                    "Recorder busy or unavailable: {error}"
                )))
            }
        }
    }
    pub fn start_from(&self, origin: Origin) -> io::Result<()> {
        self.request_from(Command::Start(None), origin)
    }
    pub fn stop_from(&self, origin: Origin) -> io::Result<()> {
        self.request_from(Command::Stop, origin)
    }
    pub fn toggle(&self, origin: Origin) -> io::Result<()> {
        let status = self.status();
        if status.phase.closing() {
            return self.stop_from(origin);
        }
        if status.recording || status.phase == Phase::Starting {
            self.stop_from(origin)
        } else if status.mode == Mode::Manual {
            self.start_from(origin)
        } else {
            let id = self.journal.next_id();
            self.journal
                .record(command_event(id, origin, &status, "requested", "Toggle"));
            self.journal.record(command_event(
                id,
                origin,
                &status,
                "rejected",
                "Manual Start requires applied Manual mode",
            ));
            Ok(())
        }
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
    pub fn export_from(&self, origin: Origin) -> io::Result<()> {
        self.request_from(Command::Export, origin)
    }
    pub fn open_folder_from(&self, origin: Origin) -> io::Result<()> {
        self.request_from(Command::OpenFolder, origin)
    }
    pub fn open_folder(&self) -> io::Result<()> {
        self.request(Command::OpenFolder)
    }
    pub fn finish(&mut self) -> io::Result<Option<CaptureStats>> {
        // Shutdown may wait for the control barrier; interactive commands always use try_send.
        let status = self.status();
        let id = self.journal.next_id();
        self.journal.record(command_event(
            id,
            Origin::Shutdown,
            &status,
            "requested",
            "Quit",
        ));
        let result = self.commands.send(Envelope {
            id,
            origin: Origin::Shutdown,
            capture_id: status.capture_id,
            requested: Instant::now(),
            command: Command::Quit,
        });
        self.journal.record(command_event(
            id,
            Origin::Shutdown,
            &self.status(),
            if result.is_ok() {
                "enqueued"
            } else {
                "enqueue_failed"
            },
            "Quit",
        ));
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
    identity: CaptureIdentity,
    writer: SessionRecorder,
    engine: Engine,
    key: Option<SessionKey>,
    start: Instant,
    loss_baseline: u64,
    seen_losses: u64,
    acquisition_baseline: Option<AcquisitionDiagnostics>,
    storage_lease: Option<super::storage::Lease>,
}
struct SaveJob {
    path: PathBuf,
    capture_id: String,
    thread: JoinHandle<()>,
}
struct Disk {
    preferences: Preferences,
    config: Config,
    metadata: Option<serde_json::Value>,
    clock: Instant,
    feed: RecorderFeed,
    status: Arc<RwLock<RecorderStatus>>,
    inbox: Receiver<Data>,
    controls: Receiver<Envelope>,
    current: Option<Capture>,
    auto_key: Option<SessionKey>,
    blocked_key: Option<SessionKey>,
    last_valid_session: Option<Instant>,
    analysis_losses: Arc<AtomicU64>,
    saves: Vec<SaveJob>,
    pending_export: Option<(PathBuf, String)>,
    journal: Journal,
    command_context: Option<(u64, Origin, Instant)>,
    explicit_block: Option<Signal>,
    last_evaluation: Option<LifecycleEvaluation>,
    captures_opened: u64,
    lifecycle_start_attempts: u64,
    storage: super::storage::Handle,
    v6c_request: Arc<OnceLock<PathBuf>>,
    v6c_observer: Option<v6c_auto_export::Observer>,
    v6c_finished: bool,
}
fn command_event(
    id: u64,
    origin: Origin,
    status: &RecorderStatus,
    stage: &str,
    detail: &str,
) -> Event {
    Event {
        command_id: id,
        timestamp_us: 0,
        unix_ms: None,
        origin,
        mode: status.mode,
        capture_id: status.capture_id.clone(),
        source_epoch: status.source_epoch,
        stage: stage.into(),
        phase: status.phase,
        detail: detail.into(),
        latency_us: None,
    }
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
    fn transition(&self, phase: Phase) {
        self.storage.phase(phase);
        let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
        status.phase = phase;
        if phase == Phase::Starting {
            status.capture_id = None;
            status.path = None;
            status.exported_report = None;
            status.exported_capture_id = None;
            status.verified = false;
            status.source_epoch = None;
        }
        status.state = if phase == Phase::Recording {
            "REC".into()
        } else {
            format!("{phase:?}")
        };
        let (id, origin, _) = self
            .command_context
            .unwrap_or_else(|| (self.journal.next_id(), Origin::Lifecycle, Instant::now()));
        let event = command_event(id, origin, &status, "transition", &format!("{phase:?}"));
        drop(status);
        self.journal.record(event);
    }
    fn error(&self, error: impl ToString) {
        let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
        status.error = Some(error.to_string());
        status.error_kind = Some(FailureKind::classify(&error.to_string()));
        status.error_stage = Some(status.phase);
        if !status.recording {
            status.state = "Error".into();
            status.phase = Phase::Error;
        }
    }
    fn begin(&mut self, explicit: Option<PathBuf>, key: Option<SessionKey>) {
        let previous = self.command_context;
        if previous.is_none() {
            let id = self.journal.next_id();
            self.command_context = Some((
                id,
                if self.preferences.mode == Mode::Automatic {
                    Origin::Lifecycle
                } else {
                    Origin::Api
                },
                Instant::now(),
            ));
            let status = self.status.read().unwrap_or_else(|e| e.into_inner());
            self.journal.record(command_event(
                id,
                self.command_context.unwrap().1,
                &status,
                "worker_received",
                "Start",
            ));
        }
        if self
            .command_context
            .is_some_and(|(_, origin, _)| origin == Origin::Lifecycle)
        {
            self.lifecycle_start_attempts = self.lifecycle_start_attempts.saturating_add(1);
        }
        self.begin_inner(explicit, key);
        self.command_context = previous;
    }
    fn begin_inner(&mut self, explicit: Option<PathBuf>, key: Option<SessionKey>) {
        if self.current.is_some()
            || self.preferences.mode == Mode::Disabled
            || self
                .status
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .finalizing
        {
            return;
        }
        if self.status.read().unwrap_or_else(|e| e.into_inner()).phase == Phase::StopRequested {
            self.transition(Phase::Idle);
            return;
        }
        self.transition(Phase::Starting);
        // A failed new capture must never leave the preceding capture implicitly selected.
        {
            let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
            status.path = None;
            status.capture_id = None;
            status.exported_report = None;
            status.exported_capture_id = None;
        }
        let path = explicit.unwrap_or_else(|| unique_path(&self.preferences.directory, "f1rie"));
        let result = (|| {
            if !self.preferences.options.raw_udp && !self.preferences.options.normalized_frames {
                return Err(io::Error::other("Select raw UDP or normalized frames"));
            }
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)?;
            }
            let storage_lease = self.storage.prepare(&path, &self.preferences.storage)?;
            let mut options = self.preferences.options.clone();
            options.min_free_bytes = options
                .min_free_bytes
                .max(self.preferences.storage.reserve_bytes);
            let mut writer = SessionRecorder::create_with_metadata(
                &path,
                options,
                self.config.clone(),
                self.metadata.clone(),
            )?;
            writer.set_archive_guard(storage_lease.guard.clone());
            Ok(Capture {
                identity: CaptureIdentity::from_manifest(&path, &writer.manifest),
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
                storage_lease: Some(storage_lease),
            })
        })();
        match result {
            Ok(capture) => {
                self.captures_opened = self.captures_opened.saturating_add(1);
                let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
                let stop_requested = status.phase == Phase::StopRequested;
                *status = RecorderStatus {
                    phase: if stop_requested {
                        Phase::StopRequested
                    } else {
                        Phase::Recording
                    },
                    source_epoch: capture.key.map(|key| key.0).or_else(|| {
                        capture
                            .acquisition_baseline
                            .as_ref()
                            .map(|v| v.source_epoch)
                    }),
                    capture_id: capture.identity.capture_id.clone(),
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
                self.storage.phase(if stop_requested {
                    Phase::StopRequested
                } else {
                    Phase::Recording
                });
                self.feed.active.store(!stop_requested, SeqCst);
                let (id, origin, _) = self
                    .command_context
                    .unwrap_or_else(|| (self.journal.next_id(), Origin::Lifecycle, Instant::now()));
                self.journal.record(command_event(
                    id,
                    origin,
                    &status,
                    "accepted",
                    "Capture opened",
                ));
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
        let previous = self.command_context;
        if previous.is_none() {
            let id = self.journal.next_id();
            self.command_context = Some((id, Origin::Lifecycle, Instant::now()));
            let status = self.status.read().unwrap_or_else(|e| e.into_inner());
            self.journal.record(command_event(
                id,
                Origin::Lifecycle,
                &status,
                "worker_received",
                "Close",
            ));
        }
        self.close_inner(error.take());
        self.command_context = previous;
    }
    fn close_inner(&mut self, mut error: Option<String>) {
        if self.current.is_none() {
            let status = self.status.read().unwrap_or_else(|e| e.into_inner());
            let cancelled = !status.finalizing
                && matches!(status.phase, Phase::Starting | Phase::StopRequested);
            drop(status);
            if cancelled {
                self.transition(Phase::Idle);
            }
            return;
        }
        if let Some(message) = &error {
            let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
            status.error_kind = Some(FailureKind::classify(message));
            status.error_stage = Some(status.phase);
        }
        self.transition(Phase::Draining);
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
        let mut identity = capture.identity;
        self.transition(Phase::Finalizing);
        match capture.writer.finish_with_manifest(losses, error.clone()) {
            Ok((final_stats, manifest)) => {
                stats = final_stats;
                identity = CaptureIdentity::from_manifest(&path, &manifest);
            }
            Err(e) => {
                error = Some(format!("Finalization: {e}"));
                self.status
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .error_stage = Some(Phase::Finalizing);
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
        identity.source_epoch_start = acquisition_window.baseline.as_ref().map(|v| v.source_epoch);
        identity.source_epoch_end = acquisition.as_ref().map(|v| v.source_epoch);
        let capture_id = identity
            .capture_id
            .clone()
            .expect("session recorders assign an ID");
        let report = RunReport {
            analysis_build: crate::runtime::identity().clone(),
            capture_identity: Some(identity),
            capture_content: Some(stats.content()),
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
            status.finalizing = true;
            status.phase = Phase::Verifying;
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
            self.complete_save(previous);
        }
        let shared = self.status.clone();
        let started = capture.start;
        let saved_path = path.clone();
        self.storage.phase(Phase::Verifying);
        let journal = self.journal.clone();
        let operation = self
            .command_context
            .unwrap_or_else(|| (journal.next_id(), Origin::Lifecycle, Instant::now()));
        journal.record(command_event(
            operation.0,
            operation.1,
            &self.status.read().unwrap_or_else(|e| e.into_inner()),
            "transition",
            "Verifying",
        ));
        let job = thread::Builder::new()
            .name("f1-recorder-save".into())
            .spawn(move || {
                finish_save(
                    path,
                    report,
                    shared,
                    started,
                    SaveContext {
                        journal,
                        operation,
                        storage_lease: capture.storage_lease,
                    },
                )
            });
        match job {
            Ok(job) => self.saves.push(SaveJob {
                path: saved_path,
                capture_id,
                thread: job,
            }),
            Err(e) => {
                self.status
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .finalizing = false;
                self.error(e);
            }
        }
    }
    fn lifecycle(&mut self, now: Instant) {
        if self.preferences.mode != Mode::Automatic {
            return;
        }
        let signal = *self.feed.signal.lock().unwrap_or_else(|e| e.into_inner());
        let Some(signal) = signal else { return };
        self.last_evaluation = Some(LifecycleEvaluation {
            sequence: self
                .last_evaluation
                .map_or(1, |e| e.sequence.saturating_add(1)),
            evaluated: Timestamp::observe(self.clock, now),
            observation_sequence: signal.observation.sequence,
            key: signal.key.map(Into::into),
            valid_at_observation: signal.valid,
            signal_age_us: now
                .saturating_duration_since(signal.received)
                .as_micros()
                .min(u128::from(u64::MAX)) as u64,
            blocked_key_before: self.blocked_key.map(Into::into),
            explicit_block_before: self.explicit_block.is_some(),
        });
        if let Some(mut blocked) = self.explicit_block {
            if let (Some(previous), Some(current)) = (blocked.key, signal.key) {
                if current.0 != previous.0 {
                    self.explicit_block = None;
                    self.blocked_key = None;
                } else if previous.3
                    && current.3
                    && (previous.1 != current.1
                        || blocked.provider_restarts != signal.provider_restarts)
                {
                    // A provider restart is not evidence that the game started another session.
                    blocked.key = signal.key;
                    blocked.provider_restarts = signal.provider_restarts;
                    self.explicit_block = Some(blocked);
                    self.blocked_key = signal.key;
                } else if signal.valid && current != previous {
                    self.explicit_block = None;
                    self.blocked_key = None;
                }
            }
            let suspended = self.explicit_block.is_some();
            self.status
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .automatic_suspended = suspended;
            if suspended {
                return;
            }
        }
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
            let acquisition = self
                .feed
                .acquisition
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let state = acquisition
                .as_ref()
                .map_or(AnalysisState::Waiting, |v| v.sources.analysis_state);
            let receiving = acquisition.as_ref().is_some_and(|v| {
                capture.acquisition_baseline.as_ref().map_or(
                    v.sources.live_frames > 0 || v.network.received > 0,
                    |start| {
                        start.source_epoch == v.source_epoch
                            && (v.sources.live_frames > start.sources.live_frames
                                || v.network.received > start.network.received)
                    },
                )
            });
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
            status.progress =
                RecordingProgress::observe(status.frames, status.duration_us, state, receiving);
            status.warning = if low_space {
                Some("Disk space is running low".into())
            } else if status.bytes >= budget - budget / 10 {
                Some("Session budget is above 90%".into())
            } else if capture
                .storage_lease
                .as_ref()
                .is_some_and(|lease| lease.guard.budget_warning(status.bytes))
            {
                Some("Global archive budget is above 90%; automatic cleanup is disabled".into())
            } else if status.progress == RecordingProgress::SourceTransitionPending {
                Some("Live data received; EA context retained. Stop & Save, then Reset acquisition to start a new source epoch.".into())
            } else if status.progress == RecordingProgress::NoAnalyticalFrames {
                Some("Telemetry received, but no analytical frames recorded. Check session and source diagnostics.".into())
            } else {
                None
            };
        }
    }
    fn runtime_diagnostics(&self, now: Instant) -> serde_json::Value {
        // Export observes existing state only; it must not evaluate or rearm the lifecycle.
        let signal = *self.feed.signal.lock().unwrap_or_else(|e| e.into_inner());
        let status = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let current_signal = signal.map(|s| {
            let o = s.observation;
            let age = |at: Instant| now.saturating_duration_since(at).as_micros().min(u128::from(u64::MAX)) as u64;
            let ea_fresh = o.ea_received.is_some_and(|at| now.saturating_duration_since(at) <= crate::telemetry::state::FAST_TTL);
            let session_fresh = o.session_received.is_some_and(|at| now.saturating_duration_since(at) <= DAMAGE_TTL);
            serde_json::json!({
                "key": s.key.map(SessionKeyDiagnostic::from),
                "observation_sequence": o.sequence,
                "observed_monotonic_us": micros(self.clock, o.observed),
                "processed_monotonic_us": micros(self.clock, o.processed),
                "observation_age_us": age(o.observed),
                "observation_kind": o.kind,
                "republished_snapshot": o.republished,
                "new_ea_receipt": o.new_ea_receipt,
                "analytical_ingest_requested": o.analytical_ingest_requested,
                "ea_original_received_monotonic_us": o.ea_received.map(|at| micros(self.clock, at)),
                "ea_age_us": o.ea_received.map(age),
                "ea_accepted_at_observation": o.ea_accepted,
                "ea_fresh_at_observation": o.ea_received.is_some_and(|at| o.observed.saturating_duration_since(at) <= crate::telemetry::state::FAST_TTL),
                "ea_fresh_at_export": ea_fresh,
                "cached_ea_at_export": o.ea_received.is_some() && !ea_fresh,
                "session_original_received_monotonic_us": o.session_received.map(|at| micros(self.clock, at)),
                "session_age_us": o.session_received.map(age),
                "session_fresh_at_export": session_fresh,
                "valid_at_observation": s.valid,
                "valid_at_export": s.valid && session_fresh,
                "policy_received_monotonic_us": micros(self.clock, s.received),
                "policy_received_uses_observation_fallback": o.received_fallback,
                "signal_age_us": age(s.received), "ended": s.ended, "paused": s.paused,
                "provider_restarts": s.provider_restarts,
            })
        });
        serde_json::json!({
            "schema_version": 1,
            "scope": "current_runtime_at_export_not_historical_capture",
            "observed": Timestamp::observe(self.clock, now),
            "build": crate::runtime::identity(),
            "recorder": {
                "applied_mode": self.preferences.mode, "phase": status.phase,
                "verified": status.verified, "recording": status.recording, "finalizing": status.finalizing,
                "automatic_suspended": status.automatic_suspended,
                "selected_capture_id": status.capture_id,
                "current_signal": current_signal,
                "blocked_key": self.blocked_key.map(SessionKeyDiagnostic::from),
                "explicit_block": self.explicit_block.is_some(),
                "explicit_block_key": self.explicit_block.and_then(|s| s.key).map(SessionKeyDiagnostic::from),
                "active_capture_key": self.current.as_ref().and_then(|c| c.key).map(SessionKeyDiagnostic::from),
                "last_lifecycle_evaluation": self.last_evaluation,
                "captures_opened": self.captures_opened,
                "lifecycle_start_attempts": self.lifecycle_start_attempts,
                "analysis_queue_dropped_inputs": self.analysis_losses.load(SeqCst),
            },
            "udp": self.feed.udp_diagnostics.snapshot(now),
        })
    }
    fn write_export(
        &self,
        report: serde_json::Value,
        capture_id: &str,
        finalized: bool,
    ) -> io::Result<()> {
        self.write_export_observed(report, capture_id, finalized, None)
            .map(|_| ())
    }

    fn write_export_observed(
        &self,
        mut report: serde_json::Value,
        capture_id: &str,
        finalized: bool,
        mut observer: Option<&mut v6c_auto_export::Observer>,
    ) -> io::Result<Option<PathBuf>> {
        let output = unique_path(&self.preferences.directory, "report.json");
        let _mutation = if self.current.is_none() {
            Some(self.storage.mutation()?)
        } else {
            None
        };
        fs::create_dir_all(&self.preferences.directory)?;
        report["export"] = serde_json::json!({"capture_id":capture_id,"exported_unix_ms":crate::runtime::unix_ms(),"exporting_build":crate::runtime::identity(),"finalized":finalized});
        report["recorder_commands"] = serde_json::to_value(self.journal.snapshot())?;
        report["runtime_diagnostics"] = self.runtime_diagnostics(Instant::now());
        if let Some(observer) = observer.as_mut() {
            let Some(evidence) =
                observer.prepare(&report["runtime_diagnostics"], &report["recorder_commands"])?
            else {
                return Ok(None);
            };
            report["v6c_diagnostic_export"] = evidence;
        }
        // Reserve headroom for the second snapshot, taken after storage I/O.
        let bytes = serde_json::to_vec_pretty(&report)?.len() as u64
            + if observer.is_some() { 65536 } else { 0 };
        if let Some(capture) = &self.current {
            if let Some(lease) = &capture.storage_lease {
                lease.guard.check(capture.writer.bytes_written(), bytes)?;
            }
        } else {
            self.storage
                .artifact_space(&output, bytes, &self.preferences.storage)?;
        }
        if let Some(observer) = observer.as_mut() {
            report["runtime_diagnostics"] = self.runtime_diagnostics(Instant::now());
            report["recorder_commands"] = serde_json::to_value(self.journal.snapshot())?;
            let Some(evidence) =
                observer.prepare(&report["runtime_diagnostics"], &report["recorder_commands"])?
            else {
                return Ok(None);
            };
            report["v6c_diagnostic_export"] = evidence;
            report["export"]["exported_unix_ms"] = serde_json::json!(crate::runtime::unix_ms());
            if serde_json::to_vec_pretty(&report)?.len() as u64 > bytes {
                return Err(io::Error::other(
                    "V6-C diagnostic report exceeded its storage reservation",
                ));
            }
        }
        save_report(&output, &report)?;
        if let Some(observer) = observer {
            observer.completed(&output, &report["runtime_diagnostics"])?;
        }
        let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
        status.exported_report = Some(output.clone());
        status.exported_capture_id = Some(capture_id.into());
        status.export_pending = false;
        status.export_error = None;
        Ok(Some(output))
    }

    fn export_saved(&self, path: &Path, capture_id: &str) -> io::Result<()> {
        self.write_export(Self::load_saved_report(path, capture_id)?, capture_id, true)
    }

    fn load_saved_report(path: &Path, capture_id: &str) -> io::Result<serde_json::Value> {
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(sidecar(path, ".run.json"))?)?;
        let diagnostic: serde_json::Value =
            serde_json::from_slice(&fs::read(sidecar(path, ".diagnostics.json"))?)?;
        let manifest = super::segmented::read_manifest(&super::segmented::manifest_path(path))?;
        if diagnostic["integrity_verified"] != true
            || diagnostic
                .pointer("/capture_identity/capture_id")
                .and_then(|v| v.as_str())
                != Some(capture_id)
            || diagnostic["capture"] != report["capture"]
            || serde_json::to_value(&manifest.stats)? != report["capture"]
        {
            return Err(io::Error::other(
                "Selected capture finalization reports do not match its verified manifest",
            ));
        }
        if report
            .pointer("/capture_identity/capture_id")
            .and_then(|v| v.as_str())
            != Some(capture_id)
        {
            return Err(io::Error::other(
                "Report capture ID does not match the selected recording",
            ));
        }
        Ok(report)
    }

    fn observe_v6c_export(&mut self) {
        if self.v6c_finished {
            return;
        }
        if self.v6c_observer.is_none() {
            let Some(path) = self.v6c_request.get() else {
                return;
            };
            match v6c_auto_export::Observer::open(path) {
                Ok(observer) => self.v6c_observer = Some(observer),
                Err(error) => {
                    self.v6c_finished = true;
                    self.status
                        .write()
                        .unwrap_or_else(|e| e.into_inner())
                        .export_error = Some(format!("V6-C reason log: {error}"));
                    return;
                }
            }
        }
        let mut observer = self.v6c_observer.take().unwrap();
        let runtime = self.runtime_diagnostics(Instant::now());
        let result = (|| -> io::Result<()> {
            if observer.poll(&runtime, &serde_json::to_value(self.journal.snapshot())?)? {
                let status = self
                    .status
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                let path = status
                    .path
                    .ok_or_else(|| io::Error::other("V6-C selected capture path unavailable"))?;
                let id = status
                    .capture_id
                    .ok_or_else(|| io::Error::other("V6-C selected capture ID unavailable"))?;
                let report = Self::load_saved_report(&path, &id)?;
                self.write_export_observed(report, &id, true, Some(&mut observer))?;
            }
            Ok(())
        })();
        if let Err(error) = result {
            observer.gate.terminal = true;
            let _ = observer.note(&format!("diagnostic_error:{error}"), &runtime);
            self.status
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .export_error = Some(format!("V6-C diagnostics: {error}"));
        }
        self.v6c_finished = observer.gate.terminal;
        self.v6c_observer = Some(observer);
    }

    fn export(&mut self) -> io::Result<()> {
        let status = self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        // A newer explicit request supersedes a pending one; never silently select last_saved.
        self.pending_export = None;
        if let Some(capture) = &self.current {
            self.write_export(serde_json::json!({"analysis":capture.engine.report(),"analysis_build":crate::runtime::identity(),"capture":capture.writer.stats,"capture_identity":capture.identity,"capture_content":capture.writer.stats.content(),"finalized":false}),capture.identity.capture_id.as_deref().unwrap(),false)
        } else {
            let path = status.path.ok_or_else(|| {
                io::Error::other("No recording selected; record and use Stop & Save first")
            })?;
            let id = status
                .capture_id
                .ok_or_else(|| io::Error::other("Selected recording has no capture ID"))?;
            if self
                .saves
                .iter()
                .any(|job| job.path == path && job.capture_id == id)
                || status.finalizing
            {
                self.pending_export = Some((path, id));
                let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
                status.export_pending = true;
                status.export_error = None;
                status.exported_report = None;
                status.exported_capture_id = None;
                Ok(())
            } else {
                self.export_saved(&path, &id)
            }
        }
    }

    fn complete_save(&mut self, job: SaveJob) {
        let saved = job.thread.join().is_ok();
        if !saved {
            self.error("Save verification worker panicked");
        }
        if self
            .pending_export
            .as_ref()
            .is_some_and(|(p, id)| *p == job.path && *id == job.capture_id)
        {
            self.pending_export = None;
            let result = if saved {
                self.export_saved(&job.path, &job.capture_id)
            } else {
                Err(io::Error::other("Selected capture save worker failed"))
            };
            if let Err(error) = result {
                let mut status = self.status.write().unwrap_or_else(|e| e.into_inner());
                status.export_pending = false;
                status.export_error = Some(error.to_string());
            }
        }
    }
    fn run(&mut self) -> io::Result<Option<CaptureStats>> {
        let mut last_update = Instant::now();
        loop {
            let mut quit = false;
            while let Ok(envelope) = self.controls.try_recv() {
                self.command_context = Some((envelope.id, envelope.origin, envelope.requested));
                let status = self
                    .status
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                let mut event =
                    command_event(envelope.id, envelope.origin, &status, "worker_received", "");
                event.latency_us = Some(
                    envelope
                        .requested
                        .elapsed()
                        .as_micros()
                        .min(u128::from(u64::MAX)) as u64,
                );
                self.journal.record(event.clone());
                if matches!(envelope.command, Command::Stop)
                    && envelope.capture_id.is_some()
                    && self
                        .current
                        .as_ref()
                        .is_some_and(|c| c.identity.capture_id != envelope.capture_id)
                {
                    event.stage = "rejected".into();
                    event.detail = "Capture ID changed".into();
                    self.journal.record(event);
                    if status.phase == Phase::StopRequested {
                        self.transition(Phase::Recording);
                    }
                    self.command_context = None;
                    continue;
                }
                event.stage = if matches!(envelope.command, Command::Start(_))
                    && self.preferences.mode != Mode::Manual
                {
                    "rejected"
                } else {
                    "accepted"
                }
                .into();
                self.journal.record(event.clone());
                match envelope.command {
                    Command::Quit => {
                        quit = true;
                        break;
                    }
                    Command::Configure(preferences, metadata) => {
                        if preferences.storage != self.preferences.storage
                            && self.explicit_block.is_none()
                        {
                            self.blocked_key = None;
                        }
                        if self.preferences.mode != preferences.mode {
                            self.close(None);
                            self.auto_key = None;
                            if self.explicit_block.is_none() {
                                self.blocked_key = None;
                            }
                        }
                        self.preferences = preferences;
                        if let Err(error) = self.storage.configure(
                            self.preferences.directory.clone(),
                            self.preferences.storage.clone(),
                        ) {
                            self.error(error);
                        }
                        if let Some(metadata) = metadata {
                            self.metadata = Some(metadata);
                        }
                        self.status.write().unwrap_or_else(|e| e.into_inner()).mode =
                            self.preferences.mode;
                    }
                    Command::Start(path) if self.preferences.mode == Mode::Manual => {
                        self.begin(path, None)
                    }
                    Command::Stop => {
                        if self.preferences.mode == Mode::Automatic
                            && (self.current.is_some() || self.auto_key.is_some())
                        {
                            let mut signal =
                                *self.feed.signal.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(signal) = signal.as_mut() {
                                signal.key = self.auto_key.or(signal.key);
                            }
                            self.explicit_block = signal;
                            self.blocked_key = signal.and_then(|s| s.key);
                            self.status
                                .write()
                                .unwrap_or_else(|e| e.into_inner())
                                .automatic_suspended = true;
                        }
                        self.close(None);
                        self.auto_key = None;
                    }
                    Command::Export => {
                        if let Err(e) = self.export() {
                            self.status
                                .write()
                                .unwrap_or_else(|e| e.into_inner())
                                .export_error = Some(e.to_string());
                        }
                    }
                    Command::OpenFolder => {
                        if let Err(e) = open_folder(&self.preferences.directory) {
                            self.error(e);
                        }
                    }
                    _ => {
                        event.stage = "rejected".into();
                        event.detail = "Manual Start requires Manual mode".into();
                        self.journal.record(event);
                        if self.current.is_none()
                            && !self
                                .status
                                .read()
                                .unwrap_or_else(|e| e.into_inner())
                                .finalizing
                        {
                            self.transition(Phase::Idle);
                        }
                    }
                }
                self.command_context = None;
            }
            if quit {
                self.close(None);
                break;
            }
            self.lifecycle(Instant::now());
            // Observe the evaluation above; never invoke lifecycle on behalf of diagnostics.
            self.observe_v6c_export();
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
                if self.saves[index].thread.is_finished() {
                    let job = self.saves.swap_remove(index);
                    self.complete_save(job);
                } else {
                    index += 1;
                }
            }
        }
        for job in std::mem::take(&mut self.saves) {
            self.complete_save(job);
        }
        Ok(self
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .capture
            .clone())
    }
}

struct SaveContext {
    journal: Journal,
    operation: (u64, Origin, Instant),
    storage_lease: Option<super::storage::Lease>,
}
fn finish_save(
    path: PathBuf,
    mut report: RunReport,
    shared: Arc<RwLock<RecorderStatus>>,
    started: Instant,
    context: SaveContext,
) {
    let SaveContext {
        journal,
        operation,
        storage_lease,
    } = context;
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
        report.recording_error = Some(match report.recording_error.take() {
            Some(previous) => format!("{previous}; additional verification: {error}"),
            None => format!("Verification: {error}"),
        });
        if let Some(capture) = &mut report.capture {
            capture.complete = false;
            capture.error = Some(error.to_string());
        }
    }
    let diagnostic = serde_json::json!({"recorder_commands":journal.snapshot(),"integrity_verified":verified,"capture":report.capture,"capture_content":report.capture_content,"capture_identity":report.capture_identity,"analysis_build":report.analysis_build,
        "acquisition":report.acquisition,"acquisition_window":report.acquisition_window,
        "recording_error":report.recording_error});
    let export = (|| -> io::Result<()> {
        let metadata_bytes = serde_json::to_vec_pretty(&diagnostic)?.len() as u64
            + serde_json::to_vec_pretty(&report)?.len() as u64;
        if let Some(lease) = &storage_lease {
            let data_bytes = super::segmented::capture_files(&path)?
                .iter()
                .map(fs::metadata)
                .collect::<io::Result<Vec<_>>>()?
                .iter()
                .map(|m| m.len())
                .sum();
            lease.guard.check_finalization(data_bytes, metadata_bytes)?;
        }
        if free_bytes(&path)? < metadata_bytes.saturating_add(super::recording::FOOTER_RESERVE) {
            return Err(io::Error::other(
                "insufficient free disk space during report finalization",
            ));
        }
        save_report(&sidecar(&path, ".run.json"), &report)?;
        save_report(&sidecar(&path, ".diagnostics.json"), &diagnostic)
    })();
    if let Err(error) = export {
        report.recording_error = Some(match report.recording_error.take() {
            Some(previous) => format!("{previous}; Report/diagnostic export: {error}"),
            None => format!("Report/diagnostic export: {error}"),
        });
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
    drop(storage_lease);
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
        status.finalizing = false;
        status.phase = if report.recording_error.is_some() {
            Phase::Error
        } else {
            Phase::Saved
        };
        status.verified = verified;
        if let Some(bytes) = bytes {
            status.bytes = bytes;
        }
        status.capture = report.capture;
        status.capture_content = report.capture_content;
        status.error = report.recording_error;
        status.error_kind = status.error.as_deref().map(FailureKind::classify);
        if status.error_kind.is_some() && status.error_stage.is_none() {
            status.error_stage = Some(Phase::Verifying);
        }
        status.state = if status.error.is_some() {
            "Save error"
        } else if status.capture.as_ref().is_some_and(|s| s.complete) {
            "Saved · verified"
        } else {
            "Saved · incomplete"
        }
        .into();
        let mut event = command_event(
            operation.0,
            operation.1,
            &status,
            "completed",
            &status.state,
        );
        event.latency_us = Some(operation.2.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
        journal.record(event);
        if status
            .capture
            .as_ref()
            .is_some_and(|s| s.dropped_inputs > 0)
        {
            status.warning = Some("Recording contains queue losses".into());
        } else if matches!(
            status.capture_content,
            Some(
                super::recording::CaptureContent::Empty | super::recording::CaptureContent::RawOnly
            )
        ) {
            status.warning = Some("No analytical frames saved; file integrity does not establish an analytical dataset.".into());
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
                storage: super::super::storage::Options {
                    budget_bytes: None,
                    reserve_bytes: 0,
                },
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
    fn explicit_automatic_stop_and_hotkey_cover_udp_swofty_mixed_pause_and_no_new_frames() {
        for source in [ActiveSource::Udp, ActiveSource::Swofty, ActiveSource::Mixed] {
            let directory = Directory::new();
            let mut service = directory.service(Mode::Automatic);
            let mut snapshot = signal(Instant::now());
            snapshot.sources.active = source;
            snapshot.sources.analysis_active = Some(source);
            let feed = service.feed();
            feed.observe(&snapshot, Instant::now());
            let started = wait(&service, |s| s.recording);
            let first = started.path.clone().unwrap();
            let mut frame = synthetic::session()[0].clone();
            frame.context.identity.source = match source {
                ActiveSource::Swofty => Source::Swofty,
                ActiveSource::Mixed => Source::Mixed,
                _ => Source::Udp,
            };
            frame.context.identity.source_epoch = snapshot.source_epoch;
            frame.context.identity.session_uid = 1;
            frame.context.identity.generation = 1;
            feed.frame(frame);
            snapshot.session.as_mut().unwrap().value.paused = true;
            feed.observe(&snapshot, Instant::now());
            service.toggle(Origin::Hotkey).unwrap();
            service.stop_from(Origin::Ui).unwrap();
            let saved = wait(&service, |s| s.phase == Phase::Saved && s.verified);
            assert!(saved.automatic_suspended);
            assert_eq!(saved.capture.as_ref().unwrap().frames, 1);
            assert_eq!(saved.capture.as_ref().unwrap().datagrams, 0);
            assert!(saved.capture.as_ref().unwrap().complete);
            service.toggle(Origin::Hotkey).unwrap();
            snapshot.session.as_mut().unwrap().value.paused = false;
            for _ in 0..5 {
                feed.observe(&snapshot, Instant::now());
                thread::sleep(Duration::from_millis(25));
            }
            assert_eq!(service.status().path, Some(first.clone()));
            assert!(!service.status().recording);
            // Metadata and HUD availability do not define a new analytical session.
            snapshot.session.as_mut().unwrap().value.track_id = 1;
            snapshot.session.as_mut().unwrap().value.session_type = 0;
            snapshot.sources.active = ActiveSource::Waiting;
            feed.observe(&snapshot, Instant::now());
            thread::sleep(Duration::from_millis(40));
            assert!(service.status().automatic_suspended);
            assert!(!service.status().recording);
            snapshot.session.as_mut().unwrap().value.session_type = 18;
            snapshot.sources.active = source;
            if source == ActiveSource::Swofty {
                snapshot.sources.live_reader.provider_restarts += 1;
                snapshot.header.as_mut().unwrap().session_uid = 2;
                snapshot.session_generation += 1;
                feed.observe(&snapshot, Instant::now());
                thread::sleep(Duration::from_millis(60));
                assert!(
                    !service.status().recording,
                    "provider restart bypassed explicit stop"
                );
            }
            snapshot.session_generation += 1;
            feed.observe(&snapshot, Instant::now());
            wait(&service, |s| s.recording && s.path.as_ref() != Some(&first));
            service.stop_from(Origin::Ui).unwrap();
            wait(&service, |s| s.phase == Phase::Saved);
            snapshot.source_epoch += 1;
            feed.observe(&snapshot, Instant::now());
            wait(&service, |s| s.recording && !s.automatic_suspended);
            service.finish().unwrap();
            let trace = service.command_diagnostics();
            assert!(
                trace
                    .events
                    .iter()
                    .any(|e| e.origin == Origin::Hotkey && e.stage == "worker_received")
            );
            assert!(
                trace
                    .events
                    .iter()
                    .any(|e| e.stage == "completed" && e.phase == Phase::Saved)
            );
        }
    }

    #[test]
    fn automatic_stop_without_any_frame_saves_empty_capture_and_does_not_restart() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Automatic);
        service
            .feed()
            .observe(&signal(Instant::now()), Instant::now());
        wait(&service, |s| s.recording);
        service.stop_manual().unwrap();
        let saved = wait(&service, |s| s.phase == Phase::Saved);
        assert_eq!(saved.capture.unwrap().frames, 0);
        assert!(saved.verified && saved.automatic_suspended);
        service.export_report().unwrap();
        let export = wait(&service, |s| s.exported_report.is_some());
        assert_eq!(export.exported_capture_id, export.capture_id);
        service.finish().unwrap();
    }

    #[test]
    fn stop_during_queued_start_cancels_without_opening_or_selecting_previous_capture() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        let (queued, inbox) = mpsc::sync_channel(16);
        let worker = std::mem::replace(&mut service.commands, queued);
        service.start_manual().unwrap();
        assert_eq!(service.status().phase, Phase::Starting);
        service.stop_manual().unwrap();
        assert_eq!(service.status().phase, Phase::StopRequested);
        service.stop_manual().unwrap();
        for command in inbox.try_iter() {
            worker.send(command).unwrap();
        }
        service.commands = worker;
        wait(&service, |s| s.phase == Phase::Idle);
        assert!(service.status().path.is_none());
        assert!(!service.feed().recording());
        service.finish().unwrap();
    }

    #[test]
    fn stale_stop_target_is_rejected_without_leaving_current_capture_closing() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let started = wait(&service, |s| s.recording);
        service.status.write().unwrap().phase = Phase::StopRequested;
        let id = service.journal.next_id();
        service
            .commands
            .send(Envelope {
                id,
                origin: Origin::Api,
                capture_id: Some("previous-capture".into()),
                requested: Instant::now(),
                command: Command::Stop,
            })
            .unwrap();
        wait(&service, |s| s.phase == Phase::Recording);
        assert_eq!(service.status().capture_id, started.capture_id);
        assert!(service.feed().recording());
        assert!(
            service
                .command_diagnostics()
                .events
                .iter()
                .any(|e| e.command_id == id
                    && e.stage == "rejected"
                    && e.detail == "Capture ID changed")
        );
        service.stop_manual().unwrap();
        wait(&service, |s| s.phase == Phase::Saved && s.verified);
        service.finish().unwrap();
    }

    #[test]
    fn full_and_disconnected_control_queues_are_reported_without_false_state_transitions() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        let (queued, inbox) = mpsc::sync_channel(1);
        let worker = std::mem::replace(&mut service.commands, queued);
        service
            .configure(directory.preferences(Mode::Manual))
            .unwrap();
        assert!(service.stop_manual().is_err());
        assert_eq!(service.status().phase, Phase::Idle);
        assert_eq!(
            service.command_diagnostics().events.back().unwrap().stage,
            "enqueue_failed"
        );
        drop(inbox);
        assert!(service.start_manual().is_err());
        assert_eq!(service.status().phase, Phase::Idle);
        service.commands = worker;
        service.finish().unwrap();
    }

    #[test]
    fn archive_budget_failure_blocks_automatic_retry_until_configuration_changes() {
        let directory = Directory::new();
        let mut preferences = directory.preferences(Mode::Automatic);
        preferences.storage.budget_bytes = Some(64 * 1024);
        let mut service = RecorderService::start(
            preferences.clone(),
            Config::default(),
            None,
            None,
            Arc::new(AtomicU64::new(0)),
            Instant::now(),
        )
        .unwrap();
        service
            .feed()
            .observe(&signal(Instant::now()), Instant::now());
        let status = wait(&service, |s| s.phase == Phase::Error);
        assert_eq!(status.error_kind, Some(FailureKind::ArchiveBudget));
        let count = service
            .command_diagnostics()
            .events
            .iter()
            .filter(|e| e.detail == "Start")
            .count();
        thread::sleep(Duration::from_millis(100));
        assert_eq!(
            count,
            service
                .command_diagnostics()
                .events
                .iter()
                .filter(|e| e.detail == "Start")
                .count()
        );
        preferences.storage.budget_bytes = None;
        service.configure(preferences).unwrap();
        wait(&service, |s| s.recording);
        service.stop_manual().unwrap();
        wait(&service, |s| s.phase == Phase::Saved);
        service.finish().unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn manifest_finalization_io_failure_keeps_primary_error_and_recoverable_segment() {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let path = wait(&service, |s| s.recording).path.unwrap();
        service.feed().frame(synthetic::session()[0].clone());
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .open(super::super::segmented::manifest_path(&path))
            .unwrap();
        service.stop_manual().unwrap();
        let failed = wait(&service, |s| s.phase == Phase::Error && !s.finalizing);
        assert_eq!(failed.error_kind, Some(FailureKind::Finalization));
        assert!(!failed.capture.unwrap().complete);
        assert!(path.exists());
        assert!(failed.error.unwrap().starts_with("Finalization:"));
        drop(locked);
        service.finish().unwrap();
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
        assert!(
            service.start_manual().is_err(),
            "Start must not overlap a closing capture"
        );
        wait(&service, |s| s.phase == Phase::Saved);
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
            pending_export: None,
            journal: Journal::new(Instant::now()),
            command_context: None,
            explicit_block: None,
            last_evaluation: None,
            captures_opened: 0,
            lifecycle_start_attempts: 0,
            storage: service.storage.handle.clone(),
            v6c_request: Arc::new(OnceLock::new()),
            v6c_observer: None,
            v6c_finished: false,
        }
    }
    fn finish_disk(disk: &mut Disk) {
        disk.close(None);
        for save in std::mem::take(&mut disk.saves) {
            disk.complete_save(save);
        }
    }

    #[test]
    fn export_waits_for_selected_capture_instead_of_using_previous_saved_report() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        disk.begin(None, None);
        disk.data(Data::Frame(synthetic::session()[0].clone(), 0))
            .unwrap();
        let id_a = disk
            .current
            .as_ref()
            .unwrap()
            .identity
            .capture_id
            .clone()
            .unwrap();
        finish_disk(&mut disk);
        disk.export().unwrap();
        let exported_a = disk.status.read().unwrap().exported_report.clone().unwrap();
        let a: serde_json::Value = serde_json::from_slice(&fs::read(exported_a).unwrap()).unwrap();
        assert_eq!(a["capture_identity"]["capture_id"], id_a);
        disk.begin(None, None);
        let id_b = disk
            .current
            .as_ref()
            .unwrap()
            .identity
            .capture_id
            .clone()
            .unwrap();
        assert_ne!(id_a, id_b);
        disk.export().unwrap();
        let live = disk.status.read().unwrap().exported_report.clone().unwrap();
        let live: serde_json::Value = serde_json::from_slice(&fs::read(live).unwrap()).unwrap();
        assert_eq!(live["export"]["capture_id"], id_b);
        assert_eq!(live["export"]["finalized"], false);
        disk.data(Data::Frame(synthetic::session()[1].clone(), 0))
            .unwrap();
        disk.close(None);
        // Completion has not been consumed by the disk loop, even if its worker has already finished.
        disk.export().unwrap();
        assert!(disk.status.read().unwrap().export_pending);
        assert!(disk.status.read().unwrap().exported_report.is_none());
        finish_disk(&mut disk);
        let exported_b = disk.status.read().unwrap().exported_report.clone().unwrap();
        let b: serde_json::Value = serde_json::from_slice(&fs::read(&exported_b).unwrap()).unwrap();
        assert_eq!(b["capture_identity"]["capture_id"], id_b);
        assert_eq!(b["export"]["capture_id"], id_b);
        assert_eq!(b["export"]["finalized"], true);
        assert_eq!(b["capture"]["frames"], 1);
        assert_eq!(
            b["capture_identity"]["recorder_build"]["build_id"],
            crate::runtime::identity().build_id
        );
        assert_eq!(
            b["analysis_build"]["algorithm_version"],
            crate::intelligence::analysis::ALGORITHM_VERSION
        );
        disk.export().unwrap();
        let repeated = disk.status.read().unwrap().exported_report.clone().unwrap();
        assert_ne!(repeated, exported_b);
        let repeated: serde_json::Value =
            serde_json::from_slice(&fs::read(repeated).unwrap()).unwrap();
        assert_eq!(repeated["capture_identity"], b["capture_identity"]);
        assert_eq!(repeated["analysis"], b["analysis"]);
        let mut restarted = super::tests::disk(&directory);
        assert!(restarted.export().is_err());
        assert!(restarted.status.read().unwrap().exported_report.is_none());
    }

    #[test]
    fn failed_start_or_finalization_never_exports_the_previous_capture() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        disk.begin(None, None);
        finish_disk(&mut disk);
        disk.export().unwrap();
        let previous = disk.status.read().unwrap().path.clone().unwrap();
        disk.begin(Some(previous), None);
        assert!(disk.current.is_none());
        assert!(disk.status.read().unwrap().capture_id.is_none());
        assert!(disk.export().is_err());
        disk.begin(None, None);
        let selected = disk.status.read().unwrap().path.clone().unwrap();
        // An owned directory blocks the sidecar write without changing any source capture.
        fs::create_dir(sidecar(&selected, ".diagnostics.json")).unwrap();
        disk.close(None);
        disk.export().unwrap();
        assert!(disk.status.read().unwrap().export_pending);
        finish_disk(&mut disk);
        let status = disk.status.read().unwrap();
        assert_eq!(status.state, "Save error");
        assert!(status.export_error.is_some());
        assert!(status.exported_report.is_none());
        assert!(!status.finalizing);
        assert!(!status.export_pending);
    }

    #[test]
    fn empty_incomplete_and_mismatched_capture_exports_remain_explicit() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        disk.begin(None, None);
        finish_disk(&mut disk);
        disk.export().unwrap();
        let empty = disk.status.read().unwrap().exported_report.clone().unwrap();
        let empty: serde_json::Value = serde_json::from_slice(&fs::read(empty).unwrap()).unwrap();
        assert_eq!(empty["capture_content"], "Empty");
        assert_eq!(empty["capture"]["complete"], true);
        disk.begin(None, None);
        let selected = disk
            .current
            .as_ref()
            .unwrap()
            .identity
            .capture_id
            .clone()
            .unwrap();
        disk.close(Some("Explicit synthetic input interruption".into()));
        finish_disk(&mut disk);
        disk.export().unwrap();
        let incomplete = disk.status.read().unwrap().exported_report.clone().unwrap();
        let incomplete: serde_json::Value =
            serde_json::from_slice(&fs::read(incomplete).unwrap()).unwrap();
        assert_eq!(incomplete["capture_identity"]["capture_id"], selected);
        assert_eq!(incomplete["capture"]["complete"], false);
        let path = disk.status.read().unwrap().path.clone().unwrap();
        let mut mismatched = incomplete;
        mismatched["capture_identity"]["capture_id"] = serde_json::json!("other-capture");
        // Corrupt only this owned temporary test report; export must fail before creating an output.
        fs::write(
            sidecar(&path, ".run.json"),
            serde_json::to_vec(&mismatched).unwrap(),
        )
        .unwrap();
        assert!(
            disk.export()
                .unwrap_err()
                .to_string()
                .contains("capture ID")
        );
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
        finish_disk(&mut disk);
        snapshot.last_packet = Some(now + Duration::from_secs(31));
        snapshot.session.as_mut().unwrap().received = now + Duration::from_secs(31);
        disk.feed.observe(&snapshot, now + Duration::from_secs(31));
        disk.lifecycle(now + Duration::from_secs(31));
        let second = disk.status.read().unwrap().path.clone();
        assert_ne!(first, second);
        snapshot.session_generation += 1;
        disk.feed.observe(&snapshot, now + Duration::from_secs(31));
        disk.lifecycle(now + Duration::from_secs(31));
        finish_disk(&mut disk);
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
            let content = stats.content();
            assert_eq!(
                content,
                if frames_enabled {
                    super::super::recording::CaptureContent::AnalyticalFrames
                } else {
                    super::super::recording::CaptureContent::RawOnly
                }
            );
            let manifest = super::super::segmented::read_manifest(
                &super::super::segmented::manifest_path(&path),
            )
            .unwrap();
            assert_eq!(manifest.capture_content, Some(content));
            assert!(
                validation::analyze(&path, Default::default())
                    .unwrap()
                    .capture_complete
            );
        }
    }

    #[test]
    fn empty_capture_is_physically_complete_and_explicitly_without_analytical_frames() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Manual);
        service.start_manual().unwrap();
        let path = wait(&service, |s| s.recording).path.unwrap();
        service.finish().unwrap();
        let report = validation::analyze(&path, Default::default()).unwrap();
        assert!(report.capture_complete);
        assert_eq!(
            report.capture_content,
            super::super::recording::CaptureContent::Empty
        );
        assert_eq!(
            report.session_manifest.unwrap().capture_content,
            Some(report.capture_content)
        );
        assert!(
            service
                .status()
                .warning
                .unwrap()
                .contains("No analytical frames")
        );
    }

    #[test]
    fn diagnostic_signal_preserves_complete_key_and_original_ea_receive_time() {
        let directory = Directory::new();
        let disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        snapshot.header.as_mut().unwrap().format = 2025;
        snapshot.source_epoch = 9;
        snapshot.session_generation = 12;
        snapshot.counters.accepted = 1;
        disk.feed.observe(&snapshot, now);
        let first = disk.runtime_diagnostics(now);
        let signal = &first["recorder"]["current_signal"];
        assert_eq!(
            signal["key"],
            serde_json::json!({"source_epoch":9,"session_uid":1,"session_generation":12,"live_source":false})
        );
        assert_eq!(signal["observation_kind"], "NewEaPacket");
        assert_eq!(signal["new_ea_receipt"], true);
        let original = signal["ea_original_received_monotonic_us"].clone();
        disk.feed
            .observe_analytical(&snapshot, now + Duration::from_millis(100), false);
        let repeated = disk.runtime_diagnostics(now + Duration::from_millis(100));
        let repeated = &repeated["recorder"]["current_signal"];
        assert_eq!(repeated["observation_kind"], "RepublishedSnapshot");
        assert_eq!(repeated["observation_sequence"], 2);
        assert_eq!(repeated["new_ea_receipt"], false);
        assert_eq!(repeated["ea_original_received_monotonic_us"], original);
        assert_eq!(repeated["ea_age_us"], 100_000);
        disk.feed.observe(&snapshot, now + Duration::from_secs(3));
        let cached = disk.runtime_diagnostics(now + Duration::from_secs(3));
        let cached = &cached["recorder"]["current_signal"];
        assert_eq!(cached["observation_kind"], "CachedSignal");
        assert_eq!(cached["ea_original_received_monotonic_us"], original);
        assert_eq!(cached["ea_fresh_at_export"], false);
        assert_eq!(cached["valid_at_export"], false);
        assert_eq!(cached["ea_age_us"], 3_000_000);
        // A newly received packet may already be stale when a delayed analytical worker sees it.
        snapshot.last_packet = Some(now + Duration::from_secs(4));
        snapshot.counters.accepted += 1;
        disk.feed.observe(&snapshot, now + Duration::from_secs(7));
        let delayed = disk.runtime_diagnostics(now + Duration::from_secs(7));
        let delayed = &delayed["recorder"]["current_signal"];
        assert_eq!(delayed["observation_kind"], "CachedSignal");
        assert_eq!(delayed["new_ea_receipt"], true);
        assert_eq!(delayed["republished_snapshot"], false);
    }

    #[test]
    fn diagnostic_missing_or_live_signal_never_invents_an_ea_receipt_from_fallback() {
        let directory = Directory::new();
        let disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        snapshot.last_packet = None;
        disk.feed.observe(&snapshot, now);
        let missing = disk.runtime_diagnostics(now);
        let missing = &missing["recorder"]["current_signal"];
        assert!(missing["ea_original_received_monotonic_us"].is_null());
        assert_eq!(missing["policy_received_uses_observation_fallback"], true);
        snapshot.last_packet = Some(now);
        snapshot.header.as_mut().unwrap().format = 2026;
        snapshot.sources.analysis_active = Some(ActiveSource::Swofty);
        disk.feed.observe(&snapshot, now);
        let live = disk.runtime_diagnostics(now);
        assert_eq!(
            live["recorder"]["current_signal"]["key"]["live_source"],
            true
        );
        assert!(live["recorder"]["current_signal"]["ea_original_received_monotonic_us"].is_null());
        assert_eq!(
            live["recorder"]["current_signal"]["observation_kind"],
            "LiveObservation"
        );
    }

    #[test]
    fn diagnostic_export_tracks_actual_evaluation_without_running_extra_lifecycle() {
        let directory = Directory::new();
        let mut disk = disk(&directory);
        let now = Instant::now();
        let mut snapshot = signal(now);
        disk.feed.observe(&snapshot, now);
        disk.lifecycle(now);
        let evaluated = disk.last_evaluation.unwrap();
        assert_eq!(evaluated.sequence, 1);
        snapshot.session_generation += 1;
        disk.feed.observe(&snapshot, now + Duration::from_millis(1));
        disk.export().unwrap();
        let path = disk.status.read().unwrap().exported_report.clone().unwrap();
        let report: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let recorder = &report["runtime_diagnostics"]["recorder"];
        assert_eq!(
            recorder["last_lifecycle_evaluation"]["observation_sequence"],
            1
        );
        assert_eq!(recorder["current_signal"]["observation_sequence"], 2);
        assert_eq!(
            recorder["last_lifecycle_evaluation"]["key"]["session_generation"],
            1
        );
        assert_eq!(recorder["current_signal"]["key"]["session_generation"], 2);
        assert_eq!(disk.last_evaluation.unwrap().sequence, 1);
        assert_eq!(disk.captures_opened, 1);
        disk.preferences.mode = Mode::Disabled;
        disk.lifecycle(now);
        assert_eq!(disk.last_evaluation.unwrap().sequence, 1);
        finish_disk(&mut disk);
    }

    #[test]
    fn v6c_foreground_observer_exports_once_without_commands_or_capture_mutations() {
        // All telemetry, capture and protection below belong to this temporary fixture.
        let directory = Directory::new();
        let mut service = directory.service(Mode::Automatic);
        let log = directory.0.join("v6c-reasons.jsonl");
        service.enable_v6c_auto_export(log.clone()).unwrap();
        assert!(service.enable_v6c_auto_export(log.clone()).is_err());
        let feed = service.feed();
        let mut udp =
            crate::udp::diagnostics::Observer::new(feed.udp_diagnostics.clone(), Instant::now());
        let mut snapshot = signal(Instant::now());
        snapshot.header.as_mut().unwrap().format = 2026;
        snapshot.counters.accepted = 1;
        snapshot.counters.received = 1;
        udp.received(&snapshot, snapshot.header, snapshot.last_packet.unwrap());
        feed.observe(&snapshot, Instant::now());
        wait(&service, |s| s.recording);
        feed.frame(synthetic::session()[0].clone());
        service.stop_from(Origin::Hotkey).unwrap();
        let saved = wait(&service, |s| s.phase == Phase::Saved && s.verified);
        let path = saved.path.clone().unwrap();
        let manifest = read_manifest(&super::super::segmented::manifest_path(&path)).unwrap();
        service
            .storage
            .handle
            .protect(vec![manifest.recording_id])
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !service
            .storage
            .handle
            .status()
            .catalog
            .sessions
            .iter()
            .any(|s| s.protected)
        {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
        let original: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_file())
            .map(|p| {
                let b = fs::read(&p).unwrap();
                (p, b)
            })
            .collect();
        let journal_before = serde_json::to_value(service.command_diagnostics()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let now = Instant::now();
            snapshot.last_packet = Some(now);
            snapshot.session.as_mut().unwrap().received = now;
            snapshot.counters.accepted += 1;
            snapshot.counters.received += 1;
            udp.received(&snapshot, snapshot.header, now);
            feed.observe(&snapshot, now);
            thread::sleep(Duration::from_millis(30));
            if fs::read_to_string(&log)
                .unwrap_or_default()
                .contains("f0_captured")
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "F0 not observed: {}",
                fs::read_to_string(&log).unwrap_or_default()
            );
        }
        thread::sleep(Duration::from_millis(550)); // Fixture silence, never a live diagnostic timer.
        udp.tick(Instant::now());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !fs::read_to_string(&log).unwrap().contains("f1_captured") {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
        assert!(service.status().exported_report.is_none());
        let deadline = Instant::now() + Duration::from_secs(5);
        while service.status().exported_report.is_none() {
            let now = Instant::now();
            snapshot.last_packet = Some(now);
            snapshot.session.as_mut().unwrap().received = now;
            snapshot.counters.accepted += 1;
            snapshot.counters.received += 1;
            udp.received(&snapshot, snapshot.header, now);
            feed.observe(&snapshot, now);
            thread::sleep(Duration::from_millis(30));
            assert!(
                Instant::now() < deadline,
                "F2 not observed: {}",
                fs::read_to_string(&log).unwrap()
            );
        }
        let status = service.status();
        let output = status.exported_report.clone().unwrap();
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        assert!(status.automatic_suspended && status.verified && !status.recording);
        assert_eq!(status.phase, Phase::Saved);
        assert_eq!(status.capture_id, saved.capture_id);
        assert_eq!(status.exported_capture_id, saved.capture_id);
        assert_eq!(
            report["runtime_diagnostics"]["recorder"]["captures_opened"],
            1
        );
        assert_eq!(
            report["runtime_diagnostics"]["recorder"]["lifecycle_start_attempts"],
            1
        );
        assert_eq!(
            report["runtime_diagnostics"]["recorder"]["current_signal"]["ea_fresh_at_export"],
            true
        );
        assert_eq!(report["v6c_diagnostic_export"]["phase"], "F2");
        assert_eq!(report["recorder_commands"], journal_before);
        assert_eq!(
            serde_json::to_value(service.command_diagnostics()).unwrap(),
            journal_before
        );
        for (p, bytes) in original {
            assert_eq!(fs::read(p).unwrap(), bytes);
        }
        let count = || {
            fs::read_dir(path.parent().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.path().to_string_lossy().ends_with(".report.json"))
                .count()
        };
        assert_eq!(count(), 1);
        let now = Instant::now();
        snapshot.last_packet = Some(now);
        snapshot.session.as_mut().unwrap().received = now;
        snapshot.counters.accepted += 1;
        snapshot.counters.received += 1;
        udp.received(&snapshot, snapshot.header, now);
        feed.observe(&snapshot, now);
        thread::sleep(Duration::from_millis(50));
        assert_eq!(count(), 1);
        assert_eq!(service.status().capture_id, saved.capture_id);
        service.finish().unwrap();
    }

    #[test]
    fn diagnostic_saved_exports_refresh_runtime_and_journal_preserving_protected_history() {
        let directory = Directory::new();
        let mut service = directory.service(Mode::Automatic);
        let feed = service.feed();
        let now = Instant::now();
        let mut snapshot = signal(now);
        snapshot.header.as_mut().unwrap().format = 2025;
        snapshot.counters.accepted = 1;
        feed.observe(&snapshot, now);
        wait(&service, |s| s.recording);
        let mut frame = synthetic::session()[0].clone();
        frame.context.identity.source = Source::Udp;
        frame.context.identity.session_uid = 1;
        frame.context.identity.generation = 1;
        frame.context.identity.source_epoch = 0;
        feed.frame(frame);
        service.stop_from(Origin::Ui).unwrap();
        let saved = wait(&service, |s| s.phase == Phase::Saved && s.verified);
        let path = saved.path.clone().unwrap();
        let manifest = read_manifest(&super::super::segmented::manifest_path(&path)).unwrap();
        // Only this synthetic temporary registry is changed by the test.
        service
            .storage
            .handle
            .protect(vec![manifest.recording_id])
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !service
            .storage
            .handle
            .status()
            .catalog
            .sessions
            .iter()
            .any(|s| s.protected)
        {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
        service.export_report().unwrap();
        let first_path = wait(&service, |s| s.exported_report.is_some())
            .exported_report
            .unwrap();
        let first: serde_json::Value =
            serde_json::from_slice(&fs::read(&first_path).unwrap()).unwrap();
        let before: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_file())
            .map(|p| {
                let b = fs::read(&p).unwrap();
                (p, b)
            })
            .collect();
        snapshot.last_packet = Some(Instant::now());
        snapshot.session.as_mut().unwrap().received = snapshot.last_packet.unwrap();
        snapshot.counters.accepted += 1;
        feed.observe(&snapshot, Instant::now());
        thread::sleep(Duration::from_millis(45));
        service.export_report().unwrap();
        let repeated = wait(&service, |s| {
            s.exported_report.as_ref().is_some_and(|p| p != &first_path)
        });
        let repeated_path = repeated.exported_report.unwrap();
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(&repeated_path).unwrap()).unwrap();
        assert_ne!(first_path, repeated_path);
        for key in [
            "analysis",
            "acquisition",
            "acquisition_window",
            "capture",
            "capture_identity",
            "analysis_build",
        ] {
            assert_eq!(first[key], report[key], "historical field {key}");
        }
        let recorder = &report["runtime_diagnostics"]["recorder"];
        assert_eq!(recorder["applied_mode"], "Automatic");
        assert_eq!(recorder["phase"], "Saved");
        assert_eq!(recorder["automatic_suspended"], true);
        assert_eq!(recorder["explicit_block"], true);
        assert_eq!(recorder["blocked_key"], recorder["current_signal"]["key"]);
        assert_eq!(
            recorder["last_lifecycle_evaluation"]["observation_sequence"],
            2
        );
        assert_eq!(recorder["captures_opened"], 1);
        assert_eq!(recorder["lifecycle_start_attempts"], 1);
        assert_eq!(recorder["selected_capture_id"], saved.capture_id.unwrap());
        assert_eq!(report["recorder_commands"]["omitted_events"], 0);
        assert!(
            report["recorder_commands"]["events"]
                .as_array()
                .unwrap()
                .len()
                > first["recorder_commands"]["events"]
                    .as_array()
                    .unwrap()
                    .len()
        );
        let events = report["recorder_commands"]["events"].as_array().unwrap();
        let export_id = &events
            .iter()
            .rev()
            .find(|e| e["detail"] == "Export" && e["stage"] == "requested")
            .unwrap()["command_id"];
        assert!(
            events
                .iter()
                .any(|e| &e["command_id"] == export_id && e["stage"] == "worker_received")
        );
        for (original, bytes) in before {
            assert_eq!(fs::read(original).unwrap(), bytes);
        }
        assert_eq!(service.status().capture_id, repeated.capture_id);
        assert!(!service.status().recording);
        let mut legacy = report.clone();
        legacy
            .as_object_mut()
            .unwrap()
            .remove("runtime_diagnostics");
        assert_eq!(legacy["analysis"], report["analysis"]);
        // Legacy field-oriented JSON readers continue to ignore the optional extension.
        #[derive(Deserialize)]
        struct LegacySelection {
            capture: CaptureStats,
        }
        let old: LegacySelection = serde_json::from_value(legacy).unwrap();
        let new: LegacySelection = serde_json::from_value(report).unwrap();
        assert_eq!(
            serde_json::to_value(old.capture).unwrap(),
            serde_json::to_value(new.capture).unwrap()
        );
        service.finish().unwrap();
    }

    #[test]
    fn recorder_progress_distinguishes_waiting_silent_pause_and_live_source_transition() {
        assert_eq!(
            RecordingProgress::observe(0, 4_999_999, AnalysisState::SourceTransitionPending, true),
            RecordingProgress::WaitingForTelemetry
        );
        assert_eq!(
            RecordingProgress::observe(0, 6_000_000, AnalysisState::EaPaused, true),
            RecordingProgress::WaitingForTelemetry
        );
        assert_eq!(
            RecordingProgress::observe(
                0,
                6_000_000,
                AnalysisState::EaTemporarilyUnavailable,
                false
            ),
            RecordingProgress::WaitingForTelemetry
        );
        assert_eq!(
            RecordingProgress::observe(0, 6_000_000, AnalysisState::SourceTransitionPending, true),
            RecordingProgress::SourceTransitionPending
        );
        assert_eq!(
            RecordingProgress::observe(0, 6_000_000, AnalysisState::SwoftyLimited, true),
            RecordingProgress::NoAnalyticalFrames
        );
        assert_eq!(
            RecordingProgress::observe(1, 6_000_000, AnalysisState::SwoftyLimited, true),
            RecordingProgress::AnalysisLimited
        );
        assert_eq!(
            RecordingProgress::observe(1, 6_000_000, AnalysisState::MixedCompatible, true),
            RecordingProgress::Recording
        );
    }
}

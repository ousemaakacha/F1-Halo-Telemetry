pub mod diagnostics;

use crate::{
    game_data::BatteryCatalog,
    intelligence::{self, Feed, Worker},
    settings::Settings,
    telemetry::{
        CapacitySource, Connection, ErsCapacity, ParseError, Snapshot, TelemetryState, demo, parse,
        sources::SourceManager,
    },
};
use std::{
    io,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    sync::{Arc, RwLock, mpsc},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub type SharedSnapshot = Arc<RwLock<Snapshot>>;
type CatalogSession = (u64, Option<u64>, u64);

enum Command {
    Source {
        endpoint: SocketAddr,
        demo: bool,
        epoch: u64,
    },
    Stop,
}

pub struct Receiver {
    pub shared: SharedSnapshot,
    pub intelligence: Worker,
    commands: mpsc::Sender<Command>,
    thread: Option<JoinHandle<()>>,
}

impl Receiver {
    pub fn start(
        settings: &Settings,
        demo: bool,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        Self::start_with_references(settings, demo, None, wake)
    }

    pub fn start_with_references(
        settings: &Settings,
        demo: bool,
        reference_directory: Option<PathBuf>,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        Self::start_with_intelligence(settings, demo, reference_directory, None, wake)
    }

    pub fn start_with_intelligence(
        settings: &Settings,
        demo: bool,
        reference_directory: Option<PathBuf>,
        recording_path: Option<PathBuf>,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        let endpoint = settings.endpoint()?;
        let intelligence = Worker::start_controlled(
            Default::default(),
            recording_path,
            intelligence::recorder_control::Preferences {
                mode: settings.recording_mode,
                directory: settings.recording_directory.clone(),
                options: settings.recording.clone(),
                storage: settings.storage.clone(),
            },
            Some(serde_json::to_value(settings).map_err(|e| e.to_string())?),
        )
        .map_err(|e| e.to_string())?;
        let analysis = intelligence.feed();
        let shared = Arc::new(RwLock::new(Snapshot::default()));
        let copy = shared.clone();
        let (commands, inbox) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("f1-telemetry".into())
            .spawn(move || {
                receive_loop(
                    endpoint,
                    demo,
                    reference_directory,
                    copy,
                    inbox,
                    wake,
                    analysis,
                )
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            shared,
            intelligence,
            commands,
            thread: Some(thread),
        })
    }

    pub fn source(&self, settings: &Settings, demo: bool) -> Result<(), String> {
        let endpoint = settings.endpoint()?;
        // Clear synchronously; a queued publication from the previous source must
        // never restore its ERS value or Straight Mode alert after this returns.
        let mut current = self.shared.write().unwrap_or_else(|e| e.into_inner());
        let epoch = current.source_epoch.wrapping_add(1);
        self.commands
            .send(Command::Source {
                endpoint,
                demo,
                epoch,
            })
            .map_err(|e| e.to_string())?;
        *current = Snapshot {
            source_epoch: epoch,
            ..Default::default()
        };
        Ok(())
    }

    pub fn finish(&mut self) -> Result<intelligence::RunReport, String> {
        let _ = self.commands.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| "telemetry worker panicked".to_owned())?;
        }
        self.intelligence.finish().map_err(|e| e.to_string())
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn publish(
    shared: &SharedSnapshot,
    publication: (Snapshot, Snapshot, bool),
    wake: &impl Fn(),
    analysis: &Feed,
) {
    let (snapshot, analytical, analyze) = publication;
    // The render thread uses try_read and never waits for this short copy.
    let mut current = shared.write().unwrap_or_else(|e| e.into_inner());
    if current.source_epoch != snapshot.source_epoch {
        return;
    }
    *current = snapshot;
    drop(current);
    analysis.observation(analytical, Instant::now(), analyze);
    wake();
}

fn receive_loop(
    mut endpoint: SocketAddr,
    mut is_demo: bool,
    reference_directory: Option<PathBuf>,
    shared: SharedSnapshot,
    commands: mpsc::Receiver<Command>,
    wake: impl Fn(),
    analysis: Feed,
) {
    let new_state = |demo: bool| {
        reference_directory.clone().filter(|_| !demo).map_or_else(
            TelemetryState::default,
            TelemetryState::with_time_trial_references,
        )
    };
    let mut state = new_state(is_demo);
    let mut socket: Option<UdpSocket> = None;
    let mut buffer = [0u8; 65535];
    let mut next_bind = Instant::now();
    let mut demo_start = Instant::now();
    let mut demo_frame = 0u32;
    let pacer = Pacer::new();
    let mut next_demo = Instant::now();
    let mut catalog = None;
    let mut catalog_session = None;
    let mut catalog_job: Option<(CatalogSession, JoinHandle<BatteryCatalog>)> = None;
    let mut sources = SourceManager::new(Instant::now());
    let mut last_fusion = Instant::now();
    let mut fast_socket = false;
    let mut diagnostic = analysis.udp_diagnostics();
    loop {
        let wait = if is_demo {
            Duration::ZERO
        } else if socket.is_none() && !sources.active(Instant::now()) {
            Duration::from_millis(100)
        } else {
            Duration::ZERO
        };
        let command = if wait.is_zero() {
            commands.try_recv().ok()
        } else {
            commands.recv_timeout(wait).ok()
        };
        match command {
            Some(Command::Stop) => break,
            Some(Command::Source {
                endpoint: address,
                demo,
                epoch,
            }) => {
                endpoint = address;
                is_demo = demo;
                socket = None;
                state = new_state(is_demo);
                state.snapshot.source_epoch = epoch;
                if let Some(observer) = &mut diagnostic {
                    observer.source_reset(epoch, Instant::now());
                }
                catalog = None;
                catalog_session = None;
                sources = SourceManager::new(Instant::now());
                fast_socket = false;
                next_bind = Instant::now();
                demo_start = Instant::now();
                demo_frame = 0;
                next_demo = demo_start;
                publish(
                    &shared,
                    (state.snapshot, state.snapshot, true),
                    &wake,
                    &analysis,
                );
                continue;
            }
            None => (),
        }
        if is_demo {
            pacer.wait_until(next_demo);
            let now = Instant::now();
            next_demo += Duration::from_nanos(16_666_667);
            if now.saturating_duration_since(next_demo) > Duration::from_millis(100) {
                next_demo = now + Duration::from_nanos(16_666_667);
            }
            demo_frame = demo_frame.wrapping_add(1);
            for packet in demo::sample(demo_start.elapsed().as_secs_f32(), demo_frame) {
                if packet.header().packet_id != 10 || demo_frame % 6 == 1 {
                    state.apply(packet, now);
                }
            }
            state.snapshot.source = Connection::Demo;
            state.snapshot.ers_capacity = Some(ErsCapacity {
                joules: demo::DEMO_ERS_CAPACITY,
                year: 2026,
                source: CapacitySource::Demo,
            });
            state.snapshot.ers_deploy_limit_joules = Some(demo::DEMO_DEPLOY_LIMIT);
            publish(
                &shared,
                (state.snapshot, state.snapshot, true),
                &wake,
                &analysis,
            );
            continue;
        }
        let now = Instant::now();
        if let Some(observer) = &mut diagnostic {
            observer.tick(now);
        }
        if catalog_job
            .as_ref()
            .is_some_and(|(_, job)| job.is_finished())
        {
            let (session, job) = catalog_job.take().unwrap();
            let result = job.join().unwrap_or_default();
            if catalog_session == Some(session) {
                catalog = Some(result);
                state.snapshot.ers_capacity =
                    catalog.as_ref().and_then(|c| c.resolve(&state.snapshot));
                state.snapshot.ers_deploy_limit_joules = catalog
                    .as_ref()
                    .and_then(|c| c.resolve_deploy_limit(&state.snapshot));
                publish(
                    &shared,
                    sources.snapshots(&state.snapshot, now),
                    &wake,
                    &analysis,
                );
            }
        }
        let source_changed = sources.poll(now);
        if source_changed
            || (sources.active(now)
                && now.saturating_duration_since(last_fusion) >= Duration::from_millis(16))
        {
            publish(
                &shared,
                sources.snapshots(&state.snapshot, now),
                &wake,
                &analysis,
            );
            last_fusion = now;
        }
        if socket.is_none() {
            if now < next_bind {
                if sources.active(now) {
                    pacer.wait_until(sources.next_poll());
                }
                continue;
            }
            match UdpSocket::bind(endpoint).and_then(|s| {
                s.set_read_timeout(Some(Duration::from_millis(50)))?;
                Ok(s)
            }) {
                Ok(s) => {
                    socket = Some(s);
                    fast_socket = false;
                    state.snapshot.source = Connection::Listening;
                    state.snapshot.socket_error = 0;
                }
                Err(e) => {
                    state.snapshot.source = Connection::BindError;
                    state.snapshot.socket_error = e.raw_os_error().unwrap_or(-1);
                    next_bind = now + Duration::from_secs(1);
                }
            }
            publish(
                &shared,
                sources.snapshots(&state.snapshot, now),
                &wake,
                &analysis,
            );
            continue;
        }
        let fast = sources.active(now);
        if fast != fast_socket {
            if let Some(socket) = &socket {
                // Reuse the high-resolution timer while polling the independent feed.
                let _ = socket.set_nonblocking(fast);
            }
            fast_socket = fast;
        }
        match socket.as_ref().unwrap().recv_from(&mut buffer) {
            Ok((size, sender)) => {
                let received = Instant::now();
                analysis.datagram(&buffer[..size], received);
                state.snapshot.counters.received += 1;
                let mut accepted_header = None;
                let changed = match parse(&buffer[..size]) {
                    Ok(packet) => {
                        let header = packet.header();
                        let accepted = state.snapshot.counters.accepted;
                        let changed = state.apply(packet, received);
                        if state.snapshot.counters.accepted > accepted {
                            accepted_header = Some(header);
                        }
                        if changed {
                            state.snapshot.udp_local = sender.ip().is_loopback();
                        }
                        changed
                    }
                    Err(error @ (ParseError::Format(_) | ParseError::Version(_))) => {
                        state.snapshot.last_parse_error = Some(error);
                        state.snapshot.last_error_packet_id = buffer[..size].get(6).copied();
                        state.snapshot.motion = None;
                        state.snapshot.radar_active = None;
                        state.snapshot.counters.unsupported += 1;
                        state.snapshot.source = Connection::Unsupported;
                        state.invalidate_time_trial();
                        state.invalidate_race_gaps();
                        state.snapshot.lap_distance_m = None;
                        state.snapshot.lap_clock = None;
                        for id in [1, 2, 3, 7] {
                            state.invalidate_race_alerts(id);
                        }
                        true
                    }
                    Err(error) => {
                        state.snapshot.last_parse_error = Some(error);
                        state.snapshot.last_error_packet_id = buffer[..size].get(6).copied();
                        state.snapshot.counters.malformed += 1;
                        if size > 6 && buffer[6] == 2 {
                            state.snapshot.radar_active = None;
                            state.invalidate_time_trial();
                            state.invalidate_race_gaps();
                            state.snapshot.lap_distance_m = None;
                            state.snapshot.lap_clock = None;
                        }
                        if size > 6 {
                            if buffer[6] == 0 {
                                state.snapshot.motion = None;
                            }
                            if buffer[6] == 4 {
                                state.snapshot.driver_names = None;
                            }
                            state.invalidate_race_alerts(buffer[6]);
                        }
                        true
                    }
                };
                if let Some(observer) = &mut diagnostic {
                    observer.received_observed(
                        &state.snapshot,
                        accepted_header,
                        received,
                        Instant::now(),
                    );
                }
                if changed {
                    let snapshot = &mut state.snapshot;
                    let class_known = snapshot.formula.is_some()
                        || snapshot.aero.is_some_and(|a| a.value.regulations_2026);
                    if class_known {
                        let session = (
                            snapshot.source_epoch,
                            snapshot.header.map(|h| h.session_uid),
                            snapshot.counters.restarts,
                        );
                        if catalog_session != Some(session) {
                            catalog = None;
                            catalog_session = Some(session);
                        }
                        if catalog.is_none() && catalog_job.is_none() {
                            let job =
                                thread::Builder::new()
                                    .name("f1-ers-catalog".into())
                                    .spawn(|| {
                                        // Asset discovery/decompression runs once per session on this
                                        // worker, never on the render thread or for each packet.
                                        BatteryCatalog::discover()
                                    });
                            match job {
                                Ok(job) => catalog_job = Some((session, job)),
                                Err(_) => catalog = Some(BatteryCatalog::default()),
                            }
                        }
                    }
                    snapshot.ers_capacity = catalog.as_ref().and_then(|c| c.resolve(snapshot));
                    snapshot.ers_deploy_limit_joules = catalog
                        .as_ref()
                        .and_then(|c| c.resolve_deploy_limit(snapshot));
                    publish(
                        &shared,
                        sources.snapshots(&state.snapshot, received),
                        &wake,
                        &analysis,
                    );
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) =>
            {
                if sources.active(Instant::now()) {
                    pacer.wait_until(sources.next_poll());
                }
            }
            Err(e) => {
                state.snapshot.source = Connection::BindError;
                state.snapshot.socket_error = e.raw_os_error().unwrap_or(-1);
                socket = None;
                next_bind = Instant::now() + Duration::from_secs(1);
                publish(
                    &shared,
                    sources.snapshots(&state.snapshot, Instant::now()),
                    &wake,
                    &analysis,
                );
            }
        }
    }
}

/// Cached high-resolution waitable timer on Windows; std::thread::sleep elsewhere.
/// Absolute deadlines avoid accumulating wakeup jitter in demo and test traffic.
pub struct Pacer {
    #[cfg(windows)]
    timer: Option<windows::Win32::Foundation::HANDLE>,
}

impl Default for Pacer {
    fn default() -> Self {
        Self::new()
    }
}
impl Pacer {
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            timer: unsafe {
                use windows::Win32::System::Threading::*;
                CreateWaitableTimerExW(
                    None,
                    None,
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS.0,
                )
                .ok()
            },
        }
    }
    pub fn wait_until(&self, deadline: Instant) {
        let delay = deadline.saturating_duration_since(Instant::now());
        if delay.is_zero() {
            return;
        }
        #[cfg(windows)]
        if let Some(timer) = self.timer {
            use windows::Win32::System::Threading::*;
            let due = -((delay.as_nanos() / 100).clamp(1, i64::MAX as u128) as i64);
            unsafe {
                if SetWaitableTimer(timer, &due, 0, None, None, false).is_ok() {
                    WaitForSingleObject(timer, INFINITE);
                    return;
                }
            }
        }
        thread::sleep(delay);
    }
}

#[cfg(windows)]
impl Drop for Pacer {
    fn drop(&mut self) {
        if let Some(timer) = self.timer {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(timer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publication_sends_the_timing_domain_to_rie_and_the_live_fallback_to_huds() {
        let now = Instant::now();
        let live = crate::telemetry::sources::swofty::parse_live(include_bytes!(
            "../../tests/fixtures/swofty-live-v1.bin"
        ))
        .unwrap();
        let mut udp = live.snapshot(now);
        udp.live_context = None;
        udp.header.as_mut().unwrap().format = 2026;
        udp.header.as_mut().unwrap().session_uid = 456;
        let mut sources = SourceManager::new(now);
        sources.accept(live, now);
        let mut analysis = Worker::start(Default::default(), None).unwrap();
        let feed = analysis.feed();
        let shared = Arc::new(RwLock::new(Snapshot::default()));
        publish(&shared, sources.snapshots(&udp, now), &|| (), &feed);
        let later = now + Duration::from_secs(2);
        let mut bytes = *include_bytes!("../../tests/fixtures/swofty-live-v1.bin");
        bytes[16..24].copy_from_slice(&901u64.to_le_bytes());
        bytes[473] = 16;
        sources.accept(
            crate::telemetry::sources::swofty::parse_live(&bytes).unwrap(),
            later,
        );
        publish(&shared, sources.snapshots(&udp, later), &|| (), &feed);
        assert_eq!(
            shared.read().unwrap().sources.active,
            crate::telemetry::sources::ActiveSource::Swofty
        );
        drop(feed);
        let report = analysis.finish().unwrap();
        assert_eq!(report.analysis.diagnostics.frames, 1);
        assert_eq!(report.analysis.diagnostics.context_changes, 1);
        assert_eq!(
            report.analysis.sessions[0].context.identity.session_uid,
            456
        );
        assert_eq!(
            report.analysis.sessions[0].context.identity.source,
            crate::intelligence::model::Source::Udp
        );
    }

    #[test]
    fn disabled_and_stopped_recorders_keep_the_receiver_and_live_analysis_running() {
        use crate::intelligence::recorder_control::{Mode, Preferences};
        let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let settings = Settings {
            port,
            recording_mode: Mode::Disabled,
            ..Default::default()
        };
        let mut receiver = Receiver::start(&settings, true, || ()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while receiver.intelligence.status().analysis.frames < 3 {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        let before = receiver.intelligence.status().analysis.frames;
        let recorder = receiver.intelligence.recorder.as_ref().unwrap();
        assert!(!recorder.status().recording);
        recorder
            .configure(Preferences {
                mode: Mode::Manual,
                directory: settings.recording_directory.clone(),
                options: settings.recording.clone(),
                storage: settings.storage.clone(),
            })
            .unwrap();
        while receiver.intelligence.status().analysis.frames < before + 3 {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        let report = receiver.finish().unwrap();
        assert!(report.analysis.diagnostics.frames > before);
        assert!(report.capture.is_none());
        assert_eq!(report.recording_error, None);
    }

    #[test]
    fn receiver_diagnostics_observe_silence_rejections_and_return_without_synthetic_frames() {
        use crate::intelligence::recorder_control::Mode;
        use crate::telemetry::Packet;
        use diagnostics::State;
        let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let root = std::env::temp_dir().join(format!(
            "udp-diagnostics-{}-{}",
            std::process::id(),
            crate::runtime::unix_ms().unwrap()
        ));
        std::fs::create_dir(&root).unwrap();
        let settings = Settings {
            port,
            recording_mode: Mode::Disabled,
            recording_directory: root.clone(),
            ..Default::default()
        };
        let mut receiver = Receiver::start(&settings, false, || ()).unwrap();
        let trace = receiver
            .intelligence
            .recorder
            .as_ref()
            .unwrap()
            .feed()
            .udp_diagnostics;
        let wait_for = |predicate: &dyn Fn() -> bool| {
            let deadline = Instant::now() + Duration::from_secs(5);
            while !predicate() {
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait_for(&|| receiver.shared.read().unwrap().source == Connection::Listening);
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut buffer = [0; 65535];
        let packet = |frame| {
            demo::sample(2.0 + frame as f32 * 0.1, frame)
                .into_iter()
                .find(|p| matches!(p, Packet::Telemetry(..)))
                .unwrap()
        };
        let length = demo::encode(packet(120), &mut buffer);
        sender
            .send_to(&buffer[..length], ("127.0.0.1", port))
            .unwrap();
        wait_for(&|| trace.snapshot(Instant::now()).accepted == 1);
        let before = trace.snapshot(Instant::now());
        sender
            .send_to(&buffer[..length], ("127.0.0.1", port))
            .unwrap(); // duplicate
        sender.send_to(&[1, 2, 3], ("127.0.0.1", port)).unwrap(); // malformed
        wait_for(&|| trace.snapshot(Instant::now()).received == 3);
        // Existing parser invalidations are analytical inputs. Isolate the subsequent silence.
        thread::sleep(Duration::from_millis(40));
        let analytical_frames = receiver.intelligence.status().analysis.frames;
        wait_for(&|| trace.snapshot(Instant::now()).state == State::Stale);
        let stale = trace.snapshot(Instant::now());
        assert_eq!((stale.received, stale.accepted), (3, 1));
        assert_eq!(stale.parser_network.duplicates, 1);
        assert_eq!(stale.parser_network.malformed, 1);
        assert_eq!(
            stale.last_accepted.unwrap().received.monotonic_us,
            before.last_accepted.unwrap().received.monotonic_us
        );
        assert_eq!(
            receiver.intelligence.status().analysis.frames,
            analytical_frames
        );
        let length = demo::encode(packet(121), &mut buffer);
        sender
            .send_to(&buffer[..length], ("127.0.0.1", port))
            .unwrap();
        wait_for(&|| trace.snapshot(Instant::now()).accepted == 2);
        let returned = trace.snapshot(Instant::now());
        assert_eq!(returned.state, State::Ready);
        assert_eq!(returned.source_epoch, before.source_epoch);
        let gap = returned.last_gap.unwrap();
        assert!(gap.accepted_to_accepted_us > 500_000);
        assert!(gap.same_session);
        assert_eq!(returned.session_reset_count, 0);
        assert!(receiver.finish().unwrap().capture.is_none());
        drop(receiver);
        assert_eq!(root.parent().unwrap(), std::env::temp_dir());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_previous_source_cannot_publish_after_a_synchronous_reset() {
        let analysis = Worker::start(Default::default(), None).unwrap();
        let feed = analysis.feed();
        let shared = Arc::new(RwLock::new(Snapshot {
            source_epoch: 2,
            ..Default::default()
        }));
        let old = Snapshot {
            source_epoch: 1,
            source: Connection::Demo,
            ..Default::default()
        };
        publish(
            &shared,
            (old, old, true),
            &|| panic!("old source woke renderer"),
            &feed,
        );
        assert_eq!(shared.read().unwrap().source, Connection::Waiting);
        let current = Snapshot {
            source_epoch: 2,
            source: Connection::Listening,
            ..Default::default()
        };
        publish(&shared, (current, current, true), &|| (), &feed);
        assert_eq!(shared.read().unwrap().source, Connection::Listening);
        drop(feed);
    }
}

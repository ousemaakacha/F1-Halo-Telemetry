mod instance;
mod panel;

use crate::{
    audio::RadarAudio,
    diagnostics::{Diagnostics, EventLog},
    graphics::{Graphics, Surface},
    hud::{self, halo::Halo},
    input::{
        HotkeyBinding,
        rear_view::{self, RearInput},
        register_window_hotkeys, replace_window_hotkeys,
    },
    overlay::{self, Action, FrameTimer, Overlay, Wake},
    settings::{self, FpsLimit, Settings},
    telemetry::{Snapshot, protocol::PACKET_SLOTS, radar::ProximityAlert},
    udp::Receiver,
};
use std::{
    mem::size_of,
    path::PathBuf,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, ProcessStatus::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, w},
};

#[derive(Default)]
pub struct Options {
    pub demo: bool,
    pub edit: bool,
    pub no_settings: bool,
    pub config: Option<PathBuf>,
    pub quit_after: Option<Duration>,
    pub diagnostics: Option<PathBuf>,
    pub record_telemetry: Option<PathBuf>,
    pub recorder_panel: bool,
    pub recording_options: Option<PathBuf>,
    pub intelligence_report: Option<PathBuf>,
    pub v6c_auto_export: Option<PathBuf>,
    pub fps: Option<FpsLimit>,
    pub recreate_after: Option<Duration>,
}

impl Options {
    pub fn parse() -> Result<Self, String> {
        Self::parse_arguments(std::env::args().skip(1))
    }
    fn parse_arguments(arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        let mut args = arguments;
        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--demo" => options.demo = true,
                "--recorder-panel" => options.recorder_panel = true,
                "--v6c-auto-export" => options.v6c_auto_export = Some(args.next().ok_or("--v6c-auto-export requires a new reason-log path")?.into()),
                "--edit" => options.edit = true,
                "--no-settings" => options.no_settings = true,
                "--config" => options.config = Some(args.next().ok_or("--config requires a path")?.into()),
                "--diagnostics" => options.diagnostics = Some(args.next().ok_or("--diagnostics requires a path")?.into()),
                "--record-telemetry" => options.record_telemetry = Some(args.next().ok_or("--record-telemetry requires a new file path")?.into()),
                "--recording-options" => options.recording_options = Some(args.next().ok_or("--recording-options requires a JSON path")?.into()),
                "--intelligence-report" => options.intelligence_report = Some(args.next().ok_or("--intelligence-report requires a new file path")?.into()),
                "--quit-after" | "--recreate-device-after" => {
                    let seconds: f64 = args.next().ok_or("Missing duration in seconds")?.parse().map_err(|_| "Invalid duration")?;
                    if !seconds.is_finite() || !(0.1..=86400.0).contains(&seconds) { return Err("Duration: 0.1–86400 seconds".into()); }
                    let duration = Some(Duration::from_secs_f64(seconds));
                    if argument == "--quit-after" { options.quit_after = duration; } else { options.recreate_after = duration; }
                }
                "--fps" => options.fps = Some(match args.next().as_deref() {
                    Some("60") => FpsLimit::Fps60, Some("120") => FpsLimit::Fps120,
                    Some("adaptive") => FpsLimit::Adaptive, _ => return Err("--fps: use 60, 120 or adaptive".into()),
                }),
                "--help" | "-h" => return Err("F1 Halo Telemetry\n\n--demo\n--edit\n--no-settings\n--config <settings.json>\n--fps <60|120|adaptive>\n--quit-after <seconds>\n--diagnostics <output.json>\n--record-telemetry <new-capture.f1rie>\n--intelligence-report <new-report.json>\n--v6c-auto-export <new-reason-log.jsonl> (opt-in V6-C observer)\n--recorder-panel (opens controls; does not start recording)\n--recording-options <options.json>\n--recreate-device-after <seconds> (test resource recreation)".into()),
                _ => return Err(format!("Unknown option: {argument}")),
            }
        }
        if options.v6c_auto_export.is_some() && options.demo {
            return Err("--v6c-auto-export requires real telemetry; --demo is incompatible".into());
        }
        Ok(options)
    }
}

struct ComApartment;
impl ComApartment {
    fn new() -> Result<Self, String> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|e| e.to_string())?;
        }
        Ok(Self)
    }
}
impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

pub fn run(options: Options) -> Result<(), String> {
    let _ = crate::runtime::identity();
    let Some(_instance) =
        instance::SingleInstance::acquire(w!("Local\\F1HaloTelemetry.SingleInstance"))
            .map_err(|e| e.to_string())?
    else {
        panel::Panel::show_existing();
        return Ok(());
    };
    // SAFETY: DPI mode is set before creating any HWND. ERROR_ACCESS_DENIED is
    // harmless if a manifest or the host has already selected per-monitor mode.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let _com = ComApartment::new()?;
    let config = options
        .config
        .clone()
        .unwrap_or_else(settings::default_path);
    let existed = config.exists();
    let mut settings = Settings::load(&config)?;
    if let Some(path) = &options.recording_options {
        settings.recording =
            crate::intelligence::validation::read_json(path).map_err(|e| e.to_string())?;
        settings.recording.validate().map_err(|e| e.to_string())?;
    }
    if let Some(fps) = options.fps {
        settings.fps = fps;
    }
    if !existed {
        default_layout(&mut settings);
    }
    Overlay::register().map_err(|e| e.to_string())?;
    let panel = panel::Panel::new().map_err(|e| e.to_string())?;
    let overlays = [
        Overlay::new(
            0,
            settings
                .halo
                .with_global_visibility(options.demo || options.edit),
        )
        .map_err(|e| e.to_string())?,
        Overlay::new(
            1,
            settings
                .tyres
                .with_global_visibility(options.demo || options.edit),
        )
        .map_err(|e| e.to_string())?,
        Overlay::new(
            2,
            settings
                .radar
                .with_global_visibility(options.demo || options.edit),
        )
        .map_err(|e| e.to_string())?,
        Overlay::new(
            3,
            settings
                .turns
                .with_global_visibility(options.demo || options.edit),
        )
        .map_err(|e| e.to_string())?,
    ];
    settings.halo = overlays[0].layout(settings.halo);
    settings.tyres = overlays[1].layout(settings.tyres);
    settings.radar = overlays[2].layout(settings.radar);
    settings.turns = overlays[3].layout(settings.turns);
    let wake = Wake::new().map_err(|e| e.to_string())?;
    let worker_wake = wake.clone();
    let receiver = Receiver::start_with_intelligence(
        &settings,
        options.demo,
        Some(config.with_extension("tt-laps")),
        options.record_telemetry.clone(),
        move || worker_wake.set(),
    )?;
    if let Some(path) = &options.v6c_auto_export {
        receiver
            .intelligence
            .recorder
            .as_ref()
            .ok_or("V6-C recorder service unavailable")?
            .enable_v6c_auto_export(path.clone())
            .map_err(|error| error.to_string())?;
    }
    let timer = FrameTimer::new().map_err(|e| e.to_string())?;
    let mut app = App {
        panel,
        overlays,
        graphics: None,
        surfaces: [None, None, None, None],
        radar_audio: RadarAudio::new()?,
        radar_alert: ProximityAlert::default(),
        radar_identity: None,
        halo: None,
        tyres: None,
        settings,
        event_log: EventLog::new(config.with_file_name("session-events.jsonl")),
        config,
        receiver,
        wake,
        timer,
        diagnostics: Diagnostics::default(),
        snapshot: Snapshot::default(),
        f1_tv_panel: hud::halo::PanelSelection::default(),
        demo: options.demo,
        edit: false,
        overlays_visible: true,
        session_active: false,
        time_trial: false,
        rear_hidden: false,
        rear_input: RearInput::default(),
        dirty: true,
        next_frame: Instant::now(),
        graphics_retry: Instant::now(),
        graphics_error: None,
        hotkeys: [None; 3],
        quit: false,
        start: Instant::now(),
        options,
        usage: ProcessUsage::new(),
        last_status: Instant::now(),
        last_counters: [0; PACKET_SLOTS],
        source_marker: Default::default(),
        rates: [0.0; PACKET_SLOTS],
        peak_memory: 0,
        first_memory: 0,
        previous_live: false,
        forced_recreation: false,
        fresh_mask: u32::MAX,
        monitor_hz: 60,
        race_foreground: None,
    };
    app.create_graphics()?;
    app.monitor_hz = overlay::monitor_refresh(app.overlays[0].hwnd);
    app.panel.populate(&app.settings, app.demo);
    if app.options.recorder_panel {
        app.panel.show_recorder();
    }
    let (bindings, mut hotkey_errors) = register_window_hotkeys(
        app.panel.hwnd,
        [
            &app.settings.hotkey,
            &app.settings.visibility_hotkey,
            &app.settings.recording_hotkey,
        ],
    );
    app.hotkeys = bindings;
    if let Err(error) = app.rear_input.register(app.panel.hwnd) {
        hotkey_errors.push(format!("PlayStation input unavailable: {error}"));
    }
    if !app.options.no_settings {
        app.panel.show();
    }
    if app.options.edit {
        app.set_edit(true)?;
    }
    if !hotkey_errors.is_empty() {
        app.panel.result(&hotkey_errors.join(" · "));
    }
    if !existed {
        app.settings.save(&app.config)?;
    }
    app.log_event("startup");
    let result = app.event_loop();
    if let Err(error) = &result {
        app.event_log
            .record("fatal_error", serde_json::json!({ "message": error }));
    }
    app.log_event("shutdown");
    result?;
    if let Some(path) = app.options.diagnostics.clone() {
        app.export(&path)?;
    }
    let intelligence = app.receiver.finish()?;
    if let Some(path) = &app.options.intelligence_report {
        crate::intelligence::save_report(path, &intelligence).map_err(|e| e.to_string())?;
    }
    for binding in app.hotkeys.into_iter().flatten() {
        unsafe {
            let _ = UnregisterHotKey(Some(app.panel.hwnd), binding.id);
        }
    }
    Ok(())
}

fn default_layout(settings: &mut Settings) {
    let work = overlay::work_area(POINT { x: 0, y: 0 });
    let dpi = overlay::monitor_dpi(POINT {
        x: work.left,
        y: work.top,
    }) as f32
        / 96.0;
    settings.halo.x =
        work.left + ((work.right - work.left) as f32 - hud::halo::WIDTH * dpi) as i32 / 2;
    settings.halo.y = work.bottom - (hud::halo::HEIGHT * dpi) as i32 - (36.0 * dpi) as i32;
    settings.tyres.x = work.left + (28.0 * dpi) as i32;
    settings.tyres.y = work.bottom - (hud::tyres::HEIGHT * dpi) as i32 - (36.0 * dpi) as i32;
    settings.radar.x = work.right - (hud::radar::WIDTH * dpi) as i32 - (28.0 * dpi) as i32;
    settings.radar.y = work.bottom - (hud::radar::HEIGHT * dpi) as i32 - (36.0 * dpi) as i32;
    settings.turns.x = work.left + (28.0 * dpi) as i32;
    settings.turns.y =
        work.bottom - ((hud::tyres::HEIGHT + hud::turns::HEIGHT + 56.0) * dpi) as i32;
}

struct App {
    panel: panel::Panel,
    overlays: [Overlay; 4],
    // Surfaces are explicitly released before replacing their shared device.
    graphics: Option<Graphics>,
    surfaces: [Option<Surface>; 4],
    radar_audio: RadarAudio,
    radar_alert: ProximityAlert,
    radar_identity: Option<(u64, u64, u64, u64)>,
    halo: Option<Halo>,
    tyres: Option<hud::tyres::Tyres>,
    settings: Settings,
    config: PathBuf,
    receiver: Receiver,
    wake: std::sync::Arc<Wake>,
    timer: FrameTimer,
    diagnostics: Diagnostics,
    event_log: EventLog,
    snapshot: Snapshot,
    f1_tv_panel: hud::halo::PanelSelection,
    demo: bool,
    edit: bool,
    overlays_visible: bool,
    session_active: bool,
    time_trial: bool,
    rear_hidden: bool,
    rear_input: RearInput,
    dirty: bool,
    next_frame: Instant,
    graphics_retry: Instant,
    graphics_error: Option<String>,
    hotkeys: [Option<HotkeyBinding>; 3],
    quit: bool,
    start: Instant,
    options: Options,
    usage: ProcessUsage,
    last_status: Instant,
    last_counters: [u64; PACKET_SLOTS],
    source_marker: (
        crate::telemetry::sources::ActiveSource,
        crate::telemetry::sources::FeedStatus,
        crate::telemetry::sources::FeedStatus,
    ),
    rates: [f64; PACKET_SLOTS],
    peak_memory: u64,
    first_memory: u64,
    previous_live: bool,
    forced_recreation: bool,
    fresh_mask: u32,
    monitor_hz: u32,
    race_foreground: Option<HWND>,
}

impl App {
    fn create_graphics(&mut self) -> Result<(), String> {
        self.surfaces = [None, None, None, None];
        self.halo = None;
        self.tyres = None;
        self.graphics = None;
        let graphics = Graphics::new().map_err(|e| e.to_string())?;
        let halo = Halo::new(&graphics).map_err(|e| e.to_string())?;
        let tyres = hud::tyres::Tyres::new(&graphics).map_err(|e| e.to_string())?;
        for (index, overlay) in self.overlays.iter().enumerate() {
            let (width, height) = overlay.size();
            self.surfaces[index] = Some(
                graphics
                    .surface(overlay.hwnd, width, height)
                    .map_err(|e| e.to_string())?,
            );
        }
        self.graphics = Some(graphics);
        self.halo = Some(halo);
        self.tyres = Some(tyres);
        self.graphics_error = None;
        self.dirty = true;
        Ok(())
    }

    fn event_loop(&mut self) -> Result<(), String> {
        let handles = [self.wake.handle(), self.timer.handle()];
        loop {
            let mut message = MSG::default();
            // A bounded message batch keeps a busy input queue from starving the HUD.
            for _ in 0..256 {
                if !unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                    break;
                }
                if message.message == WM_QUIT {
                    self.quit = true;
                    break;
                }
                if !self.panel.visible()
                    || !unsafe { IsDialogMessageW(self.panel.hwnd, &message) }.as_bool()
                {
                    unsafe {
                        let _ = TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
            }
            while let Some(action) = overlay::pop() {
                if let Err(error) = self.action(action) {
                    self.panel.result(&error);
                }
            }
            if self.quit {
                break;
            }
            if let Ok(snapshot) = self.receiver.shared.try_read() {
                self.snapshot = *snapshot;
            }
            let now = Instant::now();
            if self
                .options
                .quit_after
                .is_some_and(|duration| now.duration_since(self.start) >= duration)
            {
                break;
            }
            if !self.forced_recreation
                && self
                    .options
                    .recreate_after
                    .is_some_and(|duration| now.duration_since(self.start) >= duration)
            {
                self.forced_recreation = true;
                self.create_graphics()?;
                self.diagnostics.device_recreations += 1;
                self.log_event("graphics_test_recreated");
            }
            let mask = self.snapshot.freshness_mask(now);
            if mask != self.fresh_mask {
                self.fresh_mask = mask;
                self.dirty = true;
            }
            let poll_controller = self.update_controller(now);
            self.update_session_visibility(now)?;
            self.update_radar_audio(now);
            if self.graphics.is_none() && now >= self.graphics_retry {
                match self.create_graphics() {
                    Ok(()) => {
                        self.diagnostics.device_recreations += 1;
                        self.log_event("graphics_recovered");
                    }
                    Err(error) => {
                        self.graphics_error = Some(error);
                        self.log_event("graphics_recovery_failed");
                        self.graphics_retry = now + Duration::from_secs(1);
                    }
                }
            }
            let visible = self
                .settings
                .effective_layouts(self.huds_visible(), self.rear_hidden, self.time_trial)
                .iter()
                .any(|layout| layout.visible);
            if self.dirty && visible && self.graphics.is_some() && now >= self.next_frame {
                match self.render(now) {
                    Ok(()) => self.dirty = false,
                    Err(error) => {
                        self.diagnostics.presentation_failures += 1;
                        self.graphics_error = Some(error);
                        self.log_event("graphics_error");
                        self.surfaces = [None, None, None, None];
                        self.halo = None;
                        self.tyres = None;
                        self.graphics = None;
                        self.graphics_retry = Instant::now() + Duration::from_millis(500);
                    }
                }
                let hz = self.settings.fps.hz(self.monitor_hz);
                let period = Duration::from_secs_f64(1.0 / hz as f64);
                self.next_frame = if now.saturating_duration_since(self.next_frame) > period {
                    now + period
                } else {
                    self.next_frame + period
                };
            } else if !visible {
                self.dirty = false;
            }
            if now.duration_since(self.last_status) >= Duration::from_secs(1) {
                self.update_status(now);
            }
            let mut deadline = now + Duration::from_millis(250);
            if let Some(alert) = self
                .snapshot
                .race_alert(now)
                .filter(|_| self.settings.halo_model == crate::settings::HaloModel::Shift)
            {
                deadline = deadline
                    .min(alert.received + crate::telemetry::ALERT_TTL + Duration::from_millis(1));
                if let Some(session) = self.snapshot.session {
                    deadline = deadline.min(
                        session.received
                            + crate::telemetry::state::DAMAGE_TTL
                            + Duration::from_millis(1),
                    );
                }
            }
            if poll_controller {
                deadline = deadline.min(now + rear_view::POLL_INTERVAL);
            }
            if self.dirty && visible && self.graphics.is_some() {
                deadline = deadline.min(self.next_frame);
            }
            if self.graphics.is_none() {
                deadline = deadline.min(self.graphics_retry);
            }
            if let Some(duration) = self.options.quit_after {
                deadline = deadline.min(self.start + duration);
            }
            for (received, ttl) in [
                (
                    self.snapshot.lap_distance_m.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.session.map(|v| v.received),
                    crate::telemetry::state::DAMAGE_TTL,
                ),
                (
                    self.snapshot.motion.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.radar_active.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.driver_names.map(|v| v.received),
                    crate::telemetry::state::PARTICIPANTS_TTL,
                ),
                (
                    self.snapshot.telemetry.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.status.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.aero.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.damage.map(|v| v.received),
                    crate::telemetry::state::DAMAGE_TTL,
                ),
                (
                    self.snapshot.gap_behind.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.race_gaps.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
                (
                    self.snapshot.time_trial.map(|v| v.received),
                    crate::telemetry::state::FAST_TTL,
                ),
            ] {
                if let Some(expiry) = received
                    .map(|r| r + ttl + Duration::from_millis(1))
                    .filter(|e| *e > now)
                {
                    deadline = deadline.min(expiry);
                }
            }
            self.timer
                .arm(deadline.saturating_duration_since(Instant::now()))
                .map_err(|e| e.to_string())?;
            let result = unsafe {
                MsgWaitForMultipleObjectsEx(
                    Some(&handles),
                    INFINITE,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                )
            };
            if result == WAIT_OBJECT_0 {
                self.dirty = true;
            }
            if result == WAIT_FAILED {
                return Err(windows::core::Error::from_thread().to_string());
            }
        }
        self.usage.update();
        Ok(())
    }

    fn render(&mut self, now: Instant) -> Result<(), String> {
        if !self.huds_visible() {
            return Ok(());
        }
        let start = Instant::now();
        if let Some(sample) = self.graphics.as_mut().and_then(Graphics::begin_gpu_sample) {
            self.diagnostics.gpu_sample(sample);
        }
        let layouts =
            self.settings
                .effective_layouts(self.huds_visible(), self.rear_hidden, self.time_trial);
        for (index, layout) in layouts.into_iter().enumerate() {
            if !layout.visible {
                continue;
            }
            let (width, height) = self.overlays[index].size();
            let surface = self.surfaces[index].as_mut().unwrap();
            surface.resize(width, height).map_err(|e| e.to_string())?;
            let (base_width, base_height) = hud::dimensions(index);
            let painter = surface
                .begin(base_width, base_height)
                .map_err(|e| e.to_string())?;
            if index == 0 {
                self.halo.as_ref().unwrap().draw(
                    &painter,
                    &self.snapshot,
                    &self.settings,
                    self.edit,
                    self.f1_tv_panel.mode(&self.snapshot),
                    now,
                );
            } else if index == 1 {
                self.tyres.as_ref().unwrap().draw(
                    &painter,
                    &self.snapshot,
                    &self.settings,
                    self.edit,
                    now,
                );
            } else if index == 2 {
                hud::radar::draw(&painter, &self.snapshot, &self.settings, self.edit, now);
            } else {
                hud::turns::draw(&painter, &self.snapshot, &self.settings, self.edit, now);
            }
            surface.present().map_err(|e| e.to_string())?;
        }
        if let Some(graphics) = &mut self.graphics {
            graphics.end_gpu_sample();
        }
        let live = self.snapshot.driving(now);
        self.diagnostics.frame(
            start,
            start.elapsed(),
            self.snapshot.telemetry.filter(|_| live).map(|t| t.received),
            live && self.previous_live,
        );
        self.previous_live = live;
        Ok(())
    }

    fn huds_visible(&self) -> bool {
        self.overlays_visible && (self.edit || self.demo || self.session_active)
    }

    fn update_radar_audio(&mut self, now: Instant) {
        let identity = (
            self.snapshot.source_epoch,
            self.snapshot.session_generation,
            self.snapshot.counters.flashbacks,
            self.snapshot.counters.restarts,
        );
        if self.radar_identity != Some(identity) {
            self.radar_alert = ProximityAlert::default();
            self.radar_identity = Some(identity);
        }
        let enabled = !self.edit
            && self.huds_visible()
            && self.settings.radar.visible
            && self.settings.radar_volume_percent > 0.0;
        let contacts = if enabled {
            self.snapshot
                .radar_contacts(now, self.settings.radar_radius_m)
        } else {
            None
        };
        self.radar_audio.volume(if contacts.is_some() {
            self.settings.radar_volume_percent
        } else {
            0.0
        });
        if self
            .radar_alert
            .update(contacts.as_ref(), self.settings.radar_radius_m, now)
        {
            self.radar_audio.play();
        }
    }

    fn update_session_visibility(&mut self, now: Instant) -> Result<(), String> {
        let active = self.snapshot.on_track(now);
        let time_trial = self
            .f1_tv_panel
            .mode(&self.snapshot)
            .hides_tyres(&self.snapshot);
        if active != self.session_active || time_trial != self.time_trial {
            self.session_active = active;
            self.time_trial = time_trial;
            self.apply_layouts()?;
            self.dirty = true;
            self.next_frame = now;
            self.previous_live = false;
            self.log_event("session_visibility");
        }
        Ok(())
    }

    fn apply_layouts(&self) -> Result<(), String> {
        for (overlay, layout) in self.overlays.iter().zip(self.settings.effective_layouts(
            self.huds_visible(),
            self.rear_hidden,
            self.time_trial,
        )) {
            overlay
                .apply_layout(layout)
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn update_controller(&mut self, now: Instant) -> bool {
        let source = self.rear_input.source;
        let axes = self.rear_input.poll(now);
        if source != self.rear_input.source {
            self.log_event("controller_source_changed");
        }
        if self.rear_input.take_toggle() {
            self.log_event("controller_toggle");
            if let Err(error) = self.set_overlays_visible(!self.overlays_visible) {
                self.panel.result(&error);
            }
        }
        let eligible = (self.settings.hide_halo_rear_view || self.settings.hide_halo_side_view)
            && !self.edit
            && !self.demo
            && self.snapshot.driving(now)
            && self.rear_input.game_focused();
        let hidden = rear_view::held(
            self.rear_hidden,
            eligible,
            axes,
            self.settings.hide_halo_rear_view,
            self.settings.hide_halo_side_view,
        );
        if hidden != self.rear_hidden {
            let previous = self.rear_hidden;
            self.rear_hidden = hidden;
            let layout =
                self.settings
                    .effective_layouts(self.huds_visible(), hidden, self.time_trial)[0];
            if let Err(error) = self.overlays[0].apply_layout(layout) {
                self.rear_hidden = previous;
                self.panel.result(&format!("Halo visibility: {error}"));
            } else {
                self.dirty = true;
                self.next_frame = now;
                self.previous_live = false;
                self.log_event("rear_view_visibility");
            }
        }
        axes.is_some()
    }

    fn set_overlays_visible(&mut self, visible: bool) -> Result<(), String> {
        self.settings.halo = self.overlays[0].layout(self.settings.halo);
        self.settings.tyres = self.overlays[1].layout(self.settings.tyres);
        self.settings.radar = self.overlays[2].layout(self.settings.radar);
        self.settings.turns = self.overlays[3].layout(self.settings.turns);
        let previous = self.overlays_visible;
        self.overlays_visible = visible;
        if let Err(error) = self.apply_layouts() {
            self.overlays_visible = previous;
            let _ = self.apply_layouts();
            return Err(error);
        }
        self.dirty = visible;
        self.next_frame = Instant::now();
        self.previous_live = false;
        self.log_event("manual_visibility");
        self.panel.result(if visible {
            "HUDs enabled: shown automatically on track, hidden in menus. Demo and Edit remain visible."
        } else {
            "HUDs hidden. Telemetry continues; use the hotkey or double-press the controller shortcut to show them."
        });
        Ok(())
    }

    fn apply_view_filters(&mut self) -> Result<(), String> {
        let mut next = self.settings.clone();
        next.hide_halo_rear_view = self.panel.checked(panel::REAR_VIEW);
        next.hide_halo_side_view = self.panel.checked(panel::SIDE_VIEW);
        let result = (|| {
            self.overlays[0]
                .apply_layout(
                    next.effective_layouts(self.huds_visible(), false, self.time_trial)[0],
                )
                .map_err(|error| error.to_string())?;
            next.save(&self.config)
        })();
        if let Err(error) = result {
            let _ = self.apply_layouts();
            self.panel
                .check(panel::REAR_VIEW, self.settings.hide_halo_rear_view);
            self.panel
                .check(panel::SIDE_VIEW, self.settings.hide_halo_side_view);
            return Err(error);
        }
        self.settings = next;
        self.rear_hidden = false;
        self.dirty = true;
        self.next_frame = Instant::now();
        self.previous_live = false;
        self.log_event("view_filter_settings");
        self.panel.result("View hiding applied and saved.");
        Ok(())
    }

    fn set_edit(&mut self, edit: bool) -> Result<(), String> {
        if edit {
            let foreground = unsafe { GetForegroundWindow() };
            if foreground != self.panel.hwnd && !self.overlays.iter().any(|o| o.hwnd == foreground)
            {
                self.race_foreground = Some(foreground);
            }
        }
        for overlay in &self.overlays {
            overlay.set_edit(edit).map_err(|e| e.to_string())?;
        }
        self.edit = edit;
        self.apply_layouts()?;
        self.dirty = true;
        if !edit {
            let foreground = unsafe { GetForegroundWindow() };
            let overlay_had_focus = self.overlays.iter().any(|o| o.hwnd == foreground);
            if let Some(hwnd) = self
                .race_foreground
                .take()
                .filter(|h| overlay_had_focus && unsafe { IsWindow(Some(*h)).as_bool() })
            {
                unsafe {
                    let _ = SetForegroundWindow(hwnd);
                }
            }
        }
        self.panel.result(if edit { "EDIT: drag HUDs; resize at corners. Wheel: scale; Shift+wheel: background. Hotkey for Race Mode." }
            else { "RACE: HUDs pass clicks through. The game keeps focus. Press the hotkey to edit." });
        Ok(())
    }

    fn sync_layout(&mut self) -> Result<(), String> {
        self.settings.halo = self.overlays[0].layout(self.settings.halo);
        self.settings.tyres = self.overlays[1].layout(self.settings.tyres);
        self.settings.radar = self.overlays[2].layout(self.settings.radar);
        self.settings.turns = self.overlays[3].layout(self.settings.turns);
        self.monitor_hz = overlay::monitor_refresh(self.overlays[0].hwnd);
        self.apply_layouts()?;
        self.settings.halo = self.overlays[0].layout(self.settings.halo);
        self.settings.tyres = self.overlays[1].layout(self.settings.tyres);
        self.settings.radar = self.overlays[2].layout(self.settings.radar);
        self.settings.turns = self.overlays[3].layout(self.settings.turns);
        self.panel.populate_layout(&self.settings);
        self.settings.save(&self.config)?;
        self.dirty = true;
        Ok(())
    }

    fn configure_recorder(&self) -> Result<(), String> {
        if let Some(recorder) = &self.receiver.intelligence.recorder {
            recorder
                .configure_with_metadata(
                    crate::intelligence::recorder_control::Preferences {
                        mode: self.settings.recording_mode,
                        directory: self.settings.recording_directory.clone(),
                        options: self.settings.recording.clone(),
                        storage: self.settings.storage.clone(),
                    },
                    serde_json::to_value(&self.settings).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn apply(&mut self) -> Result<(), String> {
        let mut s = self.panel.read(&self.settings)?;
        let demo = self.panel.checked(panel::DEMO);
        let source_changed = (s.bind_ip.as_str(), s.port, demo)
            != (
                self.settings.bind_ip.as_str(),
                self.settings.port,
                self.demo,
            );
        let text = [
            s.hotkey.clone(),
            s.visibility_hotkey.clone(),
            s.recording_hotkey.clone(),
        ];
        let old_layouts = [
            self.overlays[0].layout(self.settings.halo),
            self.overlays[1].layout(self.settings.tyres),
            self.overlays[2].layout(self.settings.radar),
            self.overlays[3].layout(self.settings.turns),
        ];
        let rear_hidden = self.rear_hidden
            && (s.hide_halo_rear_view, s.hide_halo_side_view)
                == (
                    self.settings.hide_halo_rear_view,
                    self.settings.hide_halo_side_view,
                );
        let bindings = replace_window_hotkeys(
            self.panel.hwnd,
            self.hotkeys,
            [&text[0], &text[1], &text[2]],
            || {
                for (overlay, layout) in self.overlays.iter().zip(s.effective_layouts(
                    self.overlays_visible
                        && (self.edit || demo || (!source_changed && self.session_active)),
                    rear_hidden,
                    !source_changed && self.time_trial,
                )) {
                    overlay
                        .apply_layout(layout)
                        .map_err(|error| error.to_string())?;
                }
                s.halo = self.overlays[0].layout(s.halo);
                s.tyres = self.overlays[1].layout(s.tyres);
                s.radar = self.overlays[2].layout(s.radar);
                s.turns = self.overlays[3].layout(s.turns);
                s.save(&self.config)?;
                if source_changed {
                    if let Err(error) = self.receiver.source(&s, demo) {
                        return match self.settings.save(&self.config) {
                            Ok(()) => Err(error),
                            Err(restore) => Err(format!("{error}; restoring settings: {restore}")),
                        };
                    }
                }
                Ok(())
            },
        );
        match bindings {
            Ok(bindings) => self.hotkeys = bindings,
            Err(error) => {
                for (index, (overlay, layout)) in self.overlays.iter().zip(old_layouts).enumerate()
                {
                    let _ = overlay.apply_layout(layout.with_global_visibility(
                        self.huds_visible()
                            && !(index == 0 && self.rear_hidden || index == 1 && self.time_trial),
                    ));
                }
                return Err(error);
            }
        }
        self.rear_hidden = rear_hidden;
        self.settings = s;
        self.configure_recorder()?;
        self.radar_alert = ProximityAlert::default();
        self.demo = demo;
        if source_changed {
            self.snapshot = Snapshot::default();
            self.session_active = false;
            self.time_trial = false;
        }
        self.monitor_hz = overlay::monitor_refresh(self.overlays[0].hwnd);
        self.panel.populate_layout(&self.settings);
        self.log_event("settings_applied");
        self.panel.result("Settings applied and saved.");
        self.dirty = true;
        Ok(())
    }

    fn halo_profile(&mut self, save: bool) -> Result<(), String> {
        let old_layout = self.overlays[0].layout(self.settings.halo);
        let mut next = self.settings.clone();
        next.halo = old_layout;
        let name = self.panel.text(panel::HALO_PROFILE);
        let name = if save {
            self.panel.halo_profile(old_layout)?.apply(&mut next.halo);
            next.save_halo_profile(&name)?
        } else {
            next.load_halo_profile(&name)?
        };
        next.validate()?;
        let result = (|| {
            self.overlays[0]
                .apply_layout(
                    next.effective_layouts(self.huds_visible(), self.rear_hidden, self.time_trial)
                        [0],
                )
                .map_err(|error| error.to_string())?;
            next.halo = self.overlays[0].layout(next.halo);
            if save {
                // Store the actual geometry after DPI/work-area clamping.
                next.save_halo_profile(&name)?;
            }
            next.save(&self.config)
        })();
        if let Err(error) = result {
            let _ = self.overlays[0].apply_layout(
                old_layout.with_global_visibility(self.huds_visible() && !self.rear_hidden),
            );
            return Err(error);
        }
        self.settings = next;
        self.monitor_hz = overlay::monitor_refresh(self.overlays[0].hwnd);
        self.panel.populate_halo_geometry(&self.settings);
        self.panel.populate_profiles(&self.settings);
        self.panel.result(&format!(
            "Profile «{name}» {}. Halo position and scale applied.",
            if save { "saved" } else { "loaded" }
        ));
        self.dirty = true;
        self.next_frame = Instant::now();
        self.previous_live = false;
        Ok(())
    }

    fn action(&mut self, action: Action) -> Result<(), String> {
        match action {
            Action::Dirty => self.dirty = true,
            Action::ControllerInput(device, state) => {
                let source = self.rear_input.source;
                self.rear_input.receive(device, state, Instant::now());
                if source != self.rear_input.source {
                    self.log_event("controller_source_changed");
                }
            }
            Action::ControllerRemoved(device) => {
                self.rear_input.remove(device);
                self.log_event("controller_removed");
            }
            Action::Quit => self.quit = true,
            Action::Hotkey(id) => {
                if self.hotkeys[0].is_some_and(|binding| binding.id == id) {
                    self.set_edit(!self.edit)?;
                } else if self.hotkeys[2].is_some_and(|binding| binding.id == id) {
                    if let Some(recorder) = &self.receiver.intelligence.recorder {
                        recorder
                            .toggle(crate::intelligence::recorder_diagnostics::Origin::Hotkey)
                            .map_err(|e| e.to_string())?;
                    }
                } else if self.hotkeys[1].is_some_and(|binding| binding.id == id) {
                    self.set_overlays_visible(!self.overlays_visible)?;
                }
            }
            Action::ToggleEdit => self.set_edit(!self.edit)?,
            Action::ClosePanel => self.panel.hide(),
            Action::PanelDpi(dpi, rect) => self.panel.change_dpi(dpi, rect),
            Action::PanelScroll(vertical, code, position) => {
                self.panel.scroll(vertical, code, position)
            }
            Action::PanelWheel(delta) => {
                for _ in 0..3 {
                    self.panel.scroll(true, if delta > 0 { 0 } else { 1 }, 0);
                }
            }
            Action::ContextMenu => self.panel.context_menu(
                self.edit,
                self.demo,
                self.overlays_visible,
                (self.settings.halo_model == crate::settings::HaloModel::Replica)
                    .then(|| self.f1_tv_panel.mode(&self.snapshot)),
            ),
            Action::LayoutChanged(index) => {
                let _ = index;
                self.sync_layout()?;
            }
            Action::DisplayChanged => {
                self.panel.change_dpi(
                    unsafe { GetDpiForWindow(self.panel.hwnd) },
                    overlay::window_rect(self.panel.hwnd),
                );
                self.apply_layouts()?;
                self.sync_layout()?;
            }
            Action::Wheel(index, delta, opacity) => {
                let layout = match index {
                    0 => &mut self.settings.halo,
                    1 => &mut self.settings.tyres,
                    2 => &mut self.settings.radar,
                    _ => &mut self.settings.turns,
                };
                if opacity {
                    layout.opacity = (layout.opacity + delta as f32 / 120.0 * 0.05).clamp(0.0, 1.0);
                } else {
                    layout.scale = (layout.scale + delta as f32 / 120.0 * 0.05).clamp(0.35, 3.0);
                }
                self.apply_layouts()?;
                self.sync_layout()?;
            }
            Action::CycleTyres => self.cycle_tyres()?,
            Action::Command(command) => match command {
                command if self.panel.navigate(command) => (),
                panel::APPLY => self.apply()?,
                panel::REC_TOGGLE => {
                    let status = self.receiver.intelligence.status().recorder;
                    if status.recording || status.phase.busy() {
                        if let Some(recorder) = &self.receiver.intelligence.recorder {
                            recorder
                                .toggle(crate::intelligence::recorder_diagnostics::Origin::Ui)
                                .map_err(|e| e.to_string())?;
                            self.panel.result(
                                "Stop & Save requested. Live telemetry and analysis continue.",
                            );
                        }
                    } else {
                        let updated = self.panel.read_recorder(&self.settings)?;
                        updated.save(&self.config)?;
                        self.settings = updated;
                        self.configure_recorder()?;
                        if let Some(recorder) = &self.receiver.intelligence.recorder {
                            if self.settings.recording_mode
                                == crate::intelligence::recorder_control::Mode::Manual
                            {
                                recorder
                                    .start_from(
                                        crate::intelligence::recorder_diagnostics::Origin::Ui,
                                    )
                                    .map_err(|e| e.to_string())?;
                                self.panel.result(
                                    "Recording requested. Status updates when the file is open.",
                                );
                            } else {
                                self.panel.result("Recorder mode applied. Automatic follows observed sessions; Manual enables Start.");
                            }
                        }
                    }
                }
                panel::REC_FOLDER => {
                    if let Some(recorder) = &self.receiver.intelligence.recorder {
                        recorder
                            .open_folder_from(crate::intelligence::recorder_diagnostics::Origin::Ui)
                            .map_err(|e| e.to_string())?;
                    }
                }
                panel::STORAGE_REFRESH
                | panel::STORAGE_PROTECT
                | panel::STORAGE_DELETE
                | panel::STORAGE_FOLDER
                | panel::STORAGE_REPORT => {
                    if let Some(recorder) = &self.receiver.intelligence.recorder {
                        let storage = &recorder.storage.handle;
                        let selected = self.panel.storage_selection();
                        match command {
                            panel::STORAGE_REFRESH => storage.refresh(),
                            panel::STORAGE_PROTECT => storage.protect(selected),
                            panel::STORAGE_FOLDER => storage.open_folder(),
                            panel::STORAGE_REPORT => selected
                                .first()
                                .cloned()
                                .ok_or_else(|| std::io::Error::other("Select a capture"))
                                .and_then(|id| storage.open_report(id)),
                            _ => {
                                let status = storage.status();
                                if let Some(preview) = status
                                    .preview
                                    .as_ref()
                                    .filter(|p| panel::same_ids(&p.capture_ids, &selected))
                                {
                                    if self
                                        .panel
                                        .confirm_storage_delete(&status.catalog.root, preview)
                                    {
                                        storage.delete(preview.token)
                                    } else {
                                        Ok(())
                                    }
                                } else {
                                    storage.preview(selected)
                                }
                            }
                        }
                        .map_err(|e| e.to_string())?;
                    }
                }
                panel::REC_EXPORT => {
                    if let Some(recorder) = &self.receiver.intelligence.recorder {
                        recorder
                            .export_from(crate::intelligence::recorder_diagnostics::Origin::Ui)
                            .map_err(|e| e.to_string())?;
                    }
                    self.panel.result(
                        "Session report export requested; the path appears in Telemetry Recorder.",
                    );
                }
                panel::REC_RESET => {
                    let status = self.receiver.intelligence.status().recorder;
                    if status.recording || status.phase.busy() {
                        self.panel
                            .result("Stop & Save before resetting acquisition.");
                    } else {
                        self.receiver.source(&self.settings, self.demo)?;
                        self.snapshot = Snapshot::default();
                        self.session_active = false;
                        self.dirty = true;
                        self.next_frame = Instant::now();
                        self.panel
                            .result("Acquisition reset. Waiting for fresh telemetry.");
                    }
                }
                panel::REAR_VIEW | panel::SIDE_VIEW => self.apply_view_filters()?,
                panel::SAVE_PROFILE => self.halo_profile(true)?,
                panel::LOAD_PROFILE => self.halo_profile(false)?,
                panel::F1_TV_AUTO | panel::F1_TV_RACE | panel::F1_TV_TT => {
                    let mode = match command {
                        panel::F1_TV_RACE => hud::halo::LeftPanel::Race,
                        panel::F1_TV_TT => hud::halo::LeftPanel::TimeTrial,
                        _ => hud::halo::LeftPanel::Auto,
                    };
                    self.f1_tv_panel.select(mode, &self.snapshot);
                    self.dirty = true;
                    self.next_frame = Instant::now();
                }
                panel::EDIT => self.set_edit(!self.edit)?,
                panel::TOGGLE_OVERLAYS => self.set_overlays_visible(!self.overlays_visible)?,
                panel::SHOW => {
                    if self.panel.visible() {
                        self.panel.hide();
                    } else {
                        self.panel.populate(&self.settings, self.demo);
                        self.panel.show();
                    }
                }
                panel::LAYOUT => {
                    let (halo_visible, tyres_visible, radar_visible, turns_visible) = (
                        self.settings.halo.visible,
                        self.settings.tyres.visible,
                        self.settings.radar.visible,
                        self.settings.turns.visible,
                    );
                    let defaults = Settings::default();
                    self.settings.halo = defaults.halo;
                    self.settings.tyres = defaults.tyres;
                    self.settings.radar = defaults.radar;
                    self.settings.turns = defaults.turns;
                    self.settings.halo.visible = halo_visible;
                    self.settings.tyres.visible = tyres_visible;
                    self.settings.radar.visible = radar_visible;
                    self.settings.turns.visible = turns_visible;
                    default_layout(&mut self.settings);
                    self.apply_layouts()?;
                    self.sync_layout()?;
                }
                panel::RESET => {
                    let mut defaults = Settings::default();
                    default_layout(&mut defaults);
                    defaults.halo_profiles = self.settings.halo_profiles.clone();
                    defaults.active_halo_profile = self.settings.active_halo_profile.clone();
                    self.panel.populate(&defaults, false);
                    self.panel.result(
                        "Defaults loaded into the panel. Choose Apply and save to use them.",
                    );
                }
                panel::EXPORT => {
                    let path = self
                        .config
                        .parent()
                        .unwrap_or(std::path::Path::new("."))
                        .join("diagnostics.json");
                    self.export(&path)?;
                    self.panel
                        .result(&format!("Diagnostics: {}", path.display()));
                }
                panel::EXIT => self.quit = true,
                panel::CYCLE => self.cycle_tyres()?,
                panel::TOGGLE_HALO
                | panel::TOGGLE_TYRES
                | panel::TOGGLE_RADAR
                | panel::TOGGLE_TURNS
                | panel::TURNS => {
                    let layout = match command {
                        panel::TOGGLE_HALO => &mut self.settings.halo,
                        panel::TOGGLE_TYRES => &mut self.settings.tyres,
                        panel::TOGGLE_RADAR => &mut self.settings.radar,
                        _ => &mut self.settings.turns,
                    };
                    layout.visible = if command == panel::TURNS {
                        self.panel.checked(panel::TURNS)
                    } else {
                        !layout.visible
                    };
                    self.apply_layouts()?;
                    self.sync_layout()?;
                }
                panel::TOGGLE_DEMO => {
                    let demo = !self.demo;
                    self.receiver.source(&self.settings, demo)?;
                    self.demo = demo;
                    self.snapshot = Snapshot::default();
                    self.session_active = false;
                    self.time_trial = false;
                    self.apply_layouts()?;
                    self.panel.check(panel::DEMO, self.demo);
                    self.dirty = true;
                }
                _ => (),
            },
        }
        Ok(())
    }

    fn cycle_tyres(&mut self) -> Result<(), String> {
        self.settings.tyre_mode = self.settings.tyre_mode.next();
        self.settings.save(&self.config)?;
        self.panel.populate(&self.settings, self.demo);
        self.dirty = true;
        Ok(())
    }

    fn update_status(&mut self, now: Instant) {
        self.usage.update();
        self.peak_memory = self.peak_memory.max(self.usage.memory);
        if self.first_memory == 0 {
            self.first_memory = self.usage.memory;
        }
        let elapsed = now.duration_since(self.last_status).as_secs_f64();
        for i in 0..PACKET_SLOTS {
            self.rates[i] = self.snapshot.counters.per_packet[i]
                .saturating_sub(self.last_counters[i]) as f64
                / elapsed;
        }
        self.last_counters = self.snapshot.counters.per_packet;
        self.last_status = now;
        let sources = self.snapshot.sources;
        let marker = (sources.active, sources.official, sources.bridge);
        if marker != self.source_marker {
            self.source_marker = marker;
            self.log_event("telemetry_sources_changed");
        }
        if !self.panel.visible() {
            return;
        }
        self.panel.session_status(
            &format!(
                "{} · {}",
                sources.active.label(),
                self.snapshot.connection(now).label()
            ),
            self.usage.cpu,
            self.usage.memory,
            if !self.overlays_visible {
                "HUDs hidden manually"
            } else if self.edit {
                "HUDs: Edit Mode"
            } else if self.demo {
                "HUDs: Demo"
            } else if self.session_active {
                "HUDs: automatically on track"
            } else {
                "HUDs: waiting for track"
            },
        );
        self.panel.battery_status(
            &self
                .snapshot
                .ers_capacity
                .map(|c| {
                    let source = match c.source {
                        crate::telemetry::CapacitySource::GameFiles => "game vehicle files",
                        crate::telemetry::CapacitySource::Demo => "simulated demo",
                        crate::telemetry::CapacitySource::Swofty => "Swofty Live API",
                    };
                    if c.year == 0 {
                        return format!(
                            "Automatic ERS capacity: {:.2} MJ · {source}",
                            c.joules / 1_000_000.0
                        );
                    }
                    format!(
                        "Automatic ERS capacity: {:.2} MJ · {} · {source}",
                        c.joules / 1_000_000.0,
                        c.year
                    )
                })
                .unwrap_or_else(|| {
                    "Automatic ERS capacity unavailable: waiting for compatible car data / files"
                        .into()
                }),
        );
        let summary = self.diagnostics.summary(self.usage.memory, self.usage.cpu);
        let format = |v: Option<f64>| v.map(|v| format!("{v:.2}")).unwrap_or_else(|| "n/a".into());
        let c = self.snapshot.counters;
        let adapter = self
            .graphics
            .as_ref()
            .map(|g| g.adapter_name.as_str())
            .unwrap_or("device unavailable");
        let intelligence = self.receiver.intelligence.status();
        self.panel.recorder_status(&intelligence.recorder);
        if self.panel.storage_visible() {
            if let Some(recorder) = &self.receiver.intelligence.recorder {
                self.panel.storage_status(
                    &recorder.storage.handle.status(),
                    self.settings.recording.session_bytes,
                    &intelligence.recorder,
                );
            }
        }
        let udp_error = self
            .snapshot
            .last_parse_error
            .map(|error| {
                let packet = self
                    .snapshot
                    .last_error_packet_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "unknown".into());
                format!("packet {packet}: {error}")
            })
            .unwrap_or_else(|| "none".into());
        let text = format!(
            "{}  |  {}:{}  |  {}\r\nRPM {} / {} · shift from 12500 RPM · rev lights {}%\r\nUDP Hz: Telemetry {:.1} · Status {:.1} · Damage {:.1} · Aero {:.1}   |   Errors {} / format {} / reordered {}\r\nDraw CPU p95 {} ms · interval p95 {} ms · RX→Present p95 {} ms · GPU p95 {} ms\r\nCPU {:.2}% · RAM {:.1} MB · frames {} · recreations {}   |   {}\r\nRIE: valid laps {} · rejected {} · queue losses {} · recording {} · {}\r\nLast rejected lap: {}\r\nLast rejected UDP: {}\r\nRIE aligned inputs {} / {} · aligned positions {} / {} observations\r\nRIE unique inputs {} · duplicates {} · associated {} / {} unique driving lap samples\r\nRIE recorder: {} segments · {:.1} MiB / {:.1} MiB budget (segment {:.1} MiB)\r\nRIE mean: queue {} µs · analysis {} µs · recorder {} µs (excludes final sync)\r\nValidation: experimental deterministic core; accuracy requires independent labels. Coach / strategy / engineer radio unavailable.\r\nLast analysis error: {}",
            &format!(
                "{} · Swofty {:?}, v{:?}, {:.1} Hz · rejected {}",
                sources.active.label(),
                sources.bridge,
                sources.bridge_version,
                sources.live_hz,
                sources.rejected
            ),
            self.settings.bind_ip,
            self.settings.port,
            adapter,
            self.snapshot
                .telemetry
                .map(|t| t.value.rpm.to_string())
                .unwrap_or_else(|| "--".into()),
            self.snapshot
                .status
                .map(|s| s.value.max_rpm.to_string())
                .unwrap_or_else(|| "--".into()),
            self.snapshot
                .telemetry
                .map(|t| t.value.rev_percent.to_string())
                .unwrap_or_else(|| "--".into()),
            self.rates[6],
            self.rates[7],
            self.rates[10],
            self.rates[16],
            c.malformed,
            c.unsupported,
            c.reordered,
            format(summary.draw_cpu_ms_p95),
            format(summary.frame_interval_ms_p95),
            format(summary.receive_to_present_submit_ms_p95),
            format(summary.gpu_ms_p95),
            self.usage.cpu,
            self.usage.memory as f64 / 1_048_576.0,
            summary.render_samples,
            summary.device_recreations,
            self.graphics_error.as_deref().unwrap_or(
                "Submission latency only; optical latency and game FPS are not measured."
            ),
            intelligence.analysis.eligible_laps,
            intelligence.analysis.rejected_laps,
            intelligence.dropped_inputs,
            intelligence.recording,
            intelligence
                .recording_error
                .as_deref()
                .unwrap_or(&intelligence.recorder.state),
            intelligence.analysis.last_rejection.unwrap_or("none"),
            udp_error,
            intelligence.analysis.aligned_input_observations,
            intelligence.analysis.lap_observations,
            intelligence.analysis.aligned_position_observations,
            intelligence.analysis.lap_observations,
            intelligence.analysis.unique_input_samples,
            intelligence.analysis.duplicate_input_observations,
            intelligence.analysis.associated_input_lap_samples,
            intelligence.analysis.driving_unique_lap_samples,
            intelligence.recorded_segments,
            intelligence.recorded_bytes as f64 / 1_048_576.0,
            intelligence.session_budget_bytes as f64 / 1_048_576.0,
            intelligence.segment_limit_bytes as f64 / 1_048_576.0,
            format(intelligence.timings.queue_wait.mean_us()),
            format(intelligence.timings.analysis.mean_us()),
            format(intelligence.timings.recorder.mean_us()),
            intelligence.analysis_error.as_deref().unwrap_or("none")
        );
        self.panel.diagnostics(&format!(
            "{}\r\n{}\r\n{text}",
            crate::runtime::label(),
            sources.preflight()
        ));
    }

    fn log_event(&mut self, event: &str) {
        let now = Instant::now();
        let age = |received| now.saturating_duration_since(received).as_millis();
        self.event_log.record(event, serde_json::json!({
            "elapsed_seconds": now.saturating_duration_since(self.start).as_secs_f64(),
            "demo": self.demo, "edit": self.edit,
            "overlays_enabled": self.overlays_visible,
            "visible": self.settings.effective_layouts(self.huds_visible(), self.rear_hidden, self.time_trial).map(|l| l.visible),
            "session_active": self.session_active,
            "connection": self.snapshot.connection(now).label(),
            "telemetry_sources": self.snapshot.sources,
            "telemetry_age_ms": self.snapshot.telemetry.map(|v| age(v.received)),
            "lap_age_ms": self.snapshot.lap_status.map(|v| age(v.received)),
            "status_age_ms": self.snapshot.status.map(|v| age(v.received)),
            "session_age_ms": self.snapshot.session.map(|v| age(v.received)),
            "session_type": self.snapshot.session.map(|v| v.value.session_type),
            "session_paused": self.snapshot.session.map(|v| v.value.paused),
            "network_paused": self.snapshot.status.map(|v| v.value.paused),
            "spectating": self.snapshot.session.map(|v| v.value.spectating),
            "result_status": self.snapshot.lap_status.map(|v| v.value),
            "driver_status": self.snapshot.driver_status.map(|v| v.value),
            "rear_view_hidden": self.rear_hidden,
            "rear_view_enabled": self.settings.hide_halo_rear_view,
            "side_view_enabled": self.settings.hide_halo_side_view,
            "controller_source": self.rear_input.source,
            "controller_axes": self.rear_input.last_axes,
            "controller_samples": self.rear_input.raw_samples,
            "received_packets": self.snapshot.counters.received,
            "malformed_packets": self.snapshot.counters.malformed,
            "time_trial_reference_error": self.snapshot.time_trial_reference_error,
            "unsupported_packets": self.snapshot.counters.unsupported,
            "session_count": self.snapshot.counters.sessions,
            "flashbacks": self.snapshot.counters.flashbacks,
            "socket_error": self.snapshot.socket_error,
            "radar_audio_failed": self.radar_audio.failed(),
            "graphics_error": self.graphics_error,
            "presentation_failures": self.diagnostics.presentation_failures,
            "device_recreations": self.diagnostics.device_recreations,
        }));
    }

    fn export(&mut self, path: &std::path::Path) -> Result<(), String> {
        self.usage.update();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let c = self.snapshot.counters;
        let now = Instant::now();
        let mut report = serde_json::json!({
            "application": crate::APPLICATION_NAME, "version": env!("CARGO_PKG_VERSION"),
            "halo_model": self.settings.halo_model,
            "active_halo_profile": self.settings.active_halo_profile,
            "source": if self.demo { "demo" } else { self.snapshot.sources.active.label() },
            "connection_state": self.snapshot.connection(now).label(),
            "socket_error": self.snapshot.socket_error,
            "source_epoch": self.snapshot.source_epoch,
            "ers_capacity": self.snapshot.ers_capacity.map(|c| serde_json::json!({
                "joules": c.joules, "year": c.year,
                "source": match c.source { crate::telemetry::CapacitySource::GameFiles => "game_files", crate::telemetry::CapacitySource::Demo => "demo", crate::telemetry::CapacitySource::Swofty => "swofty_live" }
            })),
            "ers_energy_joules": self.snapshot.status.map(|s| s.value.ers_joules),
            "ers_deploy_mode": self.snapshot.status.map(|s| s.value.deploy_mode),
            "fuel_margin_laps": self.snapshot.status.map(|s| s.value.fuel_remaining_laps),
            "gear": self.snapshot.telemetry.map(|t| t.value.gear),
            "speed_kmh": self.snapshot.telemetry.map(|t| t.value.speed_kmh),
            "gap_behind_ms": self.snapshot.gap_behind_ms(now),
            "lap_history": self.snapshot.lap_history.map(|h| serde_json::json!({
                "completed_laps": h.value.completed_laps,
                "last_lap_ms": h.value.last_lap_ms,
                "best_before_last_ms": h.value.best_before_last_ms,
            })),
            "background_opacity": { "halo": self.settings.halo.opacity, "tyres": self.settings.tyres.opacity, "radar": self.settings.radar.opacity, "turns": self.settings.turns.opacity },
            "straight_mode": self.snapshot.aero.map(|a| serde_json::json!({
                "active": a.value.straight, "available": a.value.available,
                "activation_distance_m": a.value.activation_distance_m,
                "regulations_2026": a.value.regulations_2026,
            })),
            "ers_percent": self.snapshot.status.and_then(|s| crate::telemetry::ers_percent(
                s.value.ers_joules, self.snapshot.ers_capacity.map(|c| c.joules))),
            "overlays_visible": self.overlays_visible,
            "rear_view_hidden": self.rear_hidden,
            "rear_view_enabled": self.settings.hide_halo_rear_view,
            "controller": { "raw_registered": self.rear_input.raw_registered,
                "raw_samples": self.rear_input.raw_samples, "source": self.rear_input.source,
                "right_stick_down": self.rear_input.last_axes.map(|axes| axes[1]),
                "right_stick_horizontal": self.rear_input.last_axes.map(|axes| axes[0]) },
            "elapsed_seconds": self.start.elapsed().as_secs_f64(),
            "adapter": self.graphics.as_ref().map(|g| &g.adapter_name),
            "fps_limit_hz": self.settings.fps.hz(self.monitor_hz),
            "metrics": self.diagnostics.summary(self.usage.memory, self.usage.average_cpu()),
            "process_cpu_percent_last_sample": self.usage.cpu,
            "memory_first_sample_bytes": self.first_memory, "memory_peak_sample_bytes": self.peak_memory,
            "network": { "received": c.received, "accepted": c.accepted, "malformed": c.malformed,
                "unsupported": c.unsupported, "reordered": c.reordered, "duplicates": c.duplicates,
                "sessions": c.sessions, "flashbacks": c.flashbacks, "restarts": c.restarts,
                "per_packet": c.per_packet },
            "window_checks": self.overlays.iter().map(|o| {
                let style = unsafe { GetWindowLongPtrW(o.hwnd, GWL_EXSTYLE) } as u32;
                let r = overlay::window_rect(o.hwnd);
                serde_json::json!({ "no_activate": style & WS_EX_NOACTIVATE.0 != 0,
                    "transparent_style": style & WS_EX_TRANSPARENT.0 != 0,
                    "topmost": style & WS_EX_TOPMOST.0 != 0, "visible": unsafe { IsWindowVisible(o.hwnd) }.as_bool(), "width": r.right-r.left, "height": r.bottom-r.top })
            }).collect::<Vec<_>>(),
        });
        report["race_intelligence"] =
            serde_json::to_value(self.receiver.intelligence.status()).map_err(|e| e.to_string())?;
        report["last_udp_error"] = self
            .snapshot
            .last_parse_error
            .map(|error| {
                serde_json::json!({
                    "packet_id": self.snapshot.last_error_packet_id, "message": error.to_string()
                })
            })
            .unwrap_or(serde_json::Value::Null);
        report["radar"] = serde_json::json!({
            "motion_age_ms": self.snapshot.motion.map(|m| now.saturating_duration_since(m.received).as_millis()),
            "range_m": self.settings.radar_radius_m, "volume_percent": self.settings.radar_volume_percent,
            "contacts": self.snapshot.radar_contacts(now, self.settings.radar_radius_m).map(|cars| cars.iter().flatten().count()),
            "audio_failed": self.radar_audio.failed()
        });
        report["side_view_enabled"] = self.settings.hide_halo_side_view.into();
        report["time_trial_reference_error"] = self.snapshot.time_trial_reference_error.into();
        report["time_trial"] = serde_json::json!(self.snapshot.time_trial(now));
        report["running_build"] = serde_json::json!(crate::runtime::identity());
        report["telemetry_sources"] = serde_json::json!(self.snapshot.sources);
        report["udp_local"] = serde_json::json!(self.snapshot.udp_local);
        report["swofty_live"] = self.snapshot.live_context.map(|context| {
            let value = context.value;
            let end = value.track_name.iter().position(|&b| b == 0).unwrap_or(value.track_name.len());
            serde_json::json!({"vehicle_id": value.vehicle, "track_name": std::str::from_utf8(&value.track_name[..end]).ok().filter(|s| !s.is_empty()), "official_turn": value.turn, "hud_visible": value.visibility_available.then_some(value.visible)})
        }).unwrap_or(serde_json::Value::Null);
        report["current_turn"] = serde_json::json!(self.snapshot.current_turn(now));
        report["current_corner"] = serde_json::json!(
            self.snapshot
                .current_corner(now)
                .map(|(number, name)| { serde_json::json!({"number": number, "name": name}) })
        );
        report["engine_rpm"] = serde_json::json!(self.snapshot.telemetry.map(|t| t.value.rpm));
        report["ers_harvested_this_lap_mguk_joules"] =
            serde_json::json!(self.snapshot.status.map(|s| s.value.harvested_mguk_joules));
        report["udp_format"] = serde_json::json!(
            self.snapshot
                .header
                .map(|h| h.format)
                .filter(|f| matches!(f, 2025 | 2026))
        );
        report["swofty_track"] =
            serde_json::json!(self.snapshot.swofty_track.map(|track| serde_json::json!({
                "id": track.id, "game_id": track.game_id, "key": track.key(),
            })));
        report["ers_harvest_limit_per_lap_joules"] =
            serde_json::json!(self.snapshot.status.map(|s| s.value.harvest_limit_joules));
        report["ers_deployed_this_lap_joules"] =
            serde_json::json!(self.snapshot.status.map(|s| s.value.deployed_joules));
        report["ers_deploy_limit_per_lap_joules"] =
            serde_json::json!(self.snapshot.ers_deploy_limit_joules);
        report["max_rpm"] = serde_json::json!(self.snapshot.status.map(|s| s.value.max_rpm));
        report["rev_lights_percent"] =
            serde_json::json!(self.snapshot.telemetry.map(|t| t.value.rev_percent));
        report["event_log"] = serde_json::json!({
            "path": self.event_log.path, "error": self.event_log.error,
        });
        report["automatic_visibility"] = serde_json::json!({
            "session_active": self.session_active,
            "session_type": self.snapshot.session.map(|s| s.value.session_type),
            "spectating": self.snapshot.session.map(|s| s.value.spectating),
            "driver_status": self.snapshot.driver_status.map(|s| s.value),
        });
        std::fs::write(
            path,
            serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
}

struct ProcessUsage {
    last: Instant,
    ticks: u64,
    cpu: f64,
    memory: u64,
    start: Instant,
    initial_ticks: u64,
}
impl ProcessUsage {
    fn new() -> Self {
        let now = Instant::now();
        let ticks = process_ticks();
        Self {
            last: now,
            ticks,
            cpu: 0.0,
            memory: 0,
            start: now,
            initial_ticks: ticks,
        }
    }
    fn average_cpu(&self) -> f64 {
        process_ticks().saturating_sub(self.initial_ticks) as f64
            / 10_000_000.0
            / self.start.elapsed().as_secs_f64()
            / std::thread::available_parallelism()
                .map(|v| v.get())
                .unwrap_or(1) as f64
            * 100.0
    }
    fn update(&mut self) {
        let now = Instant::now();
        let ticks = process_ticks();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        if elapsed >= 0.5 {
            self.cpu = ticks.saturating_sub(self.ticks) as f64
                / 10_000_000.0
                / elapsed
                / std::thread::available_parallelism()
                    .map(|v| v.get())
                    .unwrap_or(1) as f64
                * 100.0;
            self.ticks = ticks;
            self.last = now;
        }
        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        if unsafe {
            GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut counters,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            )
        }
        .is_ok()
        {
            self.memory = counters.WorkingSetSize as u64;
        }
    }
}

fn process_ticks() -> u64 {
    let (mut created, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    if unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    }
    .is_err()
    {
        return 0;
    }
    let ticks = |v: FILETIME| (v.dwHighDateTime as u64) << 32 | v.dwLowDateTime as u64;
    ticks(kernel) + ticks(user)
}

pub fn show_error(message: &str) {
    let text = overlay::wide(message);
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            w!("F1 Halo Telemetry"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(test)]
mod diagnostic_option_tests {
    use super::Options;
    #[test]
    fn v6c_diagnostics_require_explicit_opt_in_path_and_real_source() {
        let parse =
            |arguments: &[&str]| Options::parse_arguments(arguments.iter().map(|s| s.to_string()));
        assert!(parse(&[]).unwrap().v6c_auto_export.is_none());
        assert_eq!(
            parse(&["--v6c-auto-export", "C:\\path with spaces\\new.jsonl"])
                .unwrap()
                .v6c_auto_export
                .unwrap()
                .to_str(),
            Some("C:\\path with spaces\\new.jsonl")
        );
        assert!(parse(&["--v6c-auto-export"]).is_err());
        assert!(parse(&["--demo", "--v6c-auto-export", "new.jsonl"]).is_err());
    }
}

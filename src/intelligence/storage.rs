//! Archive inventory and manual operations live on a separate, bounded worker.
//! No automatic retention or deletion is performed.
mod platform;
#[cfg(test)]
mod tests;
use super::{
    recorder_diagnostics::Phase,
    recording::Replay,
    segmented::{free_bytes, read_manifest},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, OnceLock, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub const FINALIZATION_MARGIN: u64 = 64 * 1024 * 1024;
const MAX_FILES: usize = 20_000;
const REGISTRY: &str = ".f1rie-protection.json";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub budget_bytes: Option<u64>,
    pub reserve_bytes: u64,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            budget_bytes: Some(20 * 1024 * 1024 * 1024),
            reserve_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}
impl Options {
    fn preflight(&self, used: u64, free: u64) -> io::Result<()> {
        if free < self.reserve_bytes.saturating_add(FINALIZATION_MARGIN) {
            return Err(invalid(
                "insufficient free disk space for recording and finalization",
            ));
        }
        if self.budget_bytes.is_some_and(|limit| {
            used.saturating_add(FINALIZATION_MARGIN)
                .saturating_add(8192)
                > limit
        }) {
            return Err(invalid(
                "global archive budget reached; new capture blocked",
            ));
        }
        Ok(())
    }
    pub fn validate(&self) -> io::Result<()> {
        if self
            .budget_bytes
            .is_some_and(|v| !(64 * 1024..=1024u64.pow(4)).contains(&v))
            || self.reserve_bytes > 1024u64.pow(4)
        {
            return Err(invalid("Invalid archive budget or reserve"));
        }
        Ok(())
    }
}
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}
fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}
fn read_json(path: &Path) -> io::Result<serde_json::Value> {
    let file = File::open(path)?;
    if file.metadata()?.len() > 8 * 1024 * 1024 {
        return Err(invalid("Metadata exceeds 8 MiB scan bound"));
    }
    Ok(serde_json::from_reader(
        BufReader::new(file).take(8 * 1024 * 1024 + 1),
    )?)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileStamp {
    pub name: String,
    pub bytes: u64,
    pub identity: String,
    pub modified_ns: u128,
    pub links: u64,
    pub reparse: bool,
    pub locked: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Session {
    pub capture_id: String,
    pub root: PathBuf,
    pub created_unix_ms: u64,
    pub duration_us: Option<u64>,
    pub tracks: Vec<String>,
    pub game_modes: Vec<u64>,
    pub sources: Vec<String>,
    pub algorithm: String,
    pub frames: u64,
    pub laps: Option<u64>,
    pub bytes: u64,
    pub segments: usize,
    pub complete: bool,
    pub verified: bool,
    pub protected: bool,
    pub protection_locked: bool,
    pub phase: Option<Phase>,
    pub dependencies: Vec<String>,
    pub files: Vec<FileStamp>,
    pub deletion_block: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Catalog {
    pub revision: u64,
    pub root: PathBuf,
    pub measured_unix_ms: Option<u64>,
    pub scan_us: u64,
    pub used_bytes: u64,
    pub free_bytes: Option<u64>,
    pub protected_bytes: u64,
    pub unprotected_bytes: u64,
    pub incomplete_bytes: u64,
    pub unclassified_bytes: u64,
    pub reclaimable_bytes: u64,
    pub metadata_bytes: u64,
    pub files: usize,
    pub sessions: Vec<Session>,
    pub unclassified: Vec<FileStamp>,
    pub errors: Vec<String>,
    pub budget_bytes: Option<u64>,
    pub reserve_bytes: u64,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    schema_version: u32,
    protected: BTreeSet<String>,
}
fn compiled_protections() -> &'static (BTreeSet<String>, BTreeSet<String>) {
    static PROTECTION: OnceLock<(BTreeSet<String>, BTreeSet<String>)> = OnceLock::new();
    PROTECTION.get_or_init(|| {
        let seed: serde_json::Value = serde_json::from_str(include_str!(
            "../../validation/protected-datasets-v7.3.json"
        ))
        .expect("compiled protection registry");
        let ids = seed["captures"]
            .as_array()
            .expect("capture list")
            .iter()
            .filter_map(|v| v["capture_id"].as_str().map(str::to_owned))
            .collect();
        let paths = seed["files"]
            .as_array()
            .expect("file protection list")
            .iter()
            .filter_map(|v| v["path"].as_str().map(|p| normalized(Path::new(p))))
            .collect();
        (ids, paths)
    })
}
fn locked_ids() -> &'static BTreeSet<String> {
    &compiled_protections().0
}
fn normalized(path: &Path) -> String {
    path.to_string_lossy()
        .trim_start_matches("\\\\?\\")
        .replace('/', "\\")
        .to_lowercase()
}
fn locked_paths() -> &'static BTreeSet<String> {
    &compiled_protections().1
}
fn registry(root: &Path) -> io::Result<Registry> {
    let path = root.join(REGISTRY);
    if !path.exists() {
        return Ok(Registry {
            schema_version: 1,
            ..Default::default()
        });
    }
    let stamp = platform::stamp(&path)?;
    if stamp.reparse || stamp.links != 1 {
        return Err(invalid("Unsafe protection registry"));
    }
    let value: Registry = serde_json::from_value(read_json(&path)?)?;
    if value.schema_version != 1 {
        return Err(invalid("Unsupported protection registry"));
    }
    Ok(value)
}
fn write_registry(root: &Path, value: &Registry) -> io::Result<()> {
    let _anchor = platform::anchor(root)?;
    let target = root.join(REGISTRY);
    if target.exists() {
        let stamp = platform::stamp(&target)?;
        if stamp.reparse || stamp.links != 1 {
            return Err(invalid("Unsafe protection registry"));
        }
    }
    let temporary = root.join(format!(
        ".protection-{}-{}.tmp",
        std::process::id(),
        crate::runtime::unix_ms().unwrap_or(0)
    ));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    drop(file);
    crate::settings::replace_file(&temporary, &target)
}

fn check_locked_protection(file: &File, ids: &[String]) -> io::Result<()> {
    if file.metadata()?.len() > 8 * 1024 * 1024 {
        return Err(invalid("Protection registry exceeds metadata bound"));
    }
    let value: Registry = serde_json::from_reader(BufReader::new(file).take(8 * 1024 * 1024 + 1))?;
    if value.schema_version != 1 || ids.iter().any(|id| value.protected.contains(id)) {
        return Err(invalid("Protection changed before cleanup; files retained"));
    }
    Ok(())
}

pub fn scan(
    root: &Path,
    options: &Options,
    revision: u64,
    active: Option<(PathBuf, Phase)>,
) -> io::Result<Catalog> {
    let started = Instant::now();
    options.validate()?;
    let _configured_anchor = platform::anchor(root)?;
    let root = fs::canonicalize(root)?;
    let _anchor = platform::anchor(&root)?;
    let protection = registry(&root)?;
    let locked = locked_ids();
    let paths = locked_paths();
    let mut catalog = Catalog {
        revision,
        root: root.clone(),
        measured_unix_ms: crate::runtime::unix_ms(),
        budget_bytes: options.budget_bytes,
        reserve_bytes: options.reserve_bytes,
        ..Default::default()
    };
    catalog.free_bytes = free_bytes(&root.join("probe")).ok();
    let mut files = BTreeMap::new();
    let mut unique = BTreeSet::new();
    for mut stamp in walk_files(&root)? {
        stamp.locked = paths.contains(&normalized(&root.join(&stamp.name)));
        if unique.insert(stamp.identity.clone()) {
            catalog.used_bytes = catalog.used_bytes.saturating_add(stamp.bytes);
        }
        files.insert(stamp.name.clone(), stamp);
    }
    catalog.files = files.len();
    let manifests: Vec<_> = files
        .keys()
        .filter(|n| n.ends_with(".f1rie.manifest.json") && Path::new(n).components().count() == 1)
        .cloned()
        .collect();
    let mut owned = BTreeMap::<String, BTreeSet<String>>::new();
    for name in manifests {
        if files[&name].reparse {
            continue;
        }
        let manifest = match read_manifest(&root.join(&name)) {
            Ok(v) => v,
            Err(e) => {
                catalog.errors.push(format!("{name}: {e}"));
                continue;
            }
        };
        let base = root.join(name.trim_end_matches(".manifest.json"));
        let phase = active
            .as_ref()
            .and_then(|(path, phase)| (path.file_name() == base.file_name()).then_some(*phase));
        let mut group = vec![name.clone()];
        group.extend(manifest.segments.iter().map(|s| s.file.clone()));
        for suffix in [".run.json", ".diagnostics.json", ".commands.json"] {
            let file = sidecar(&base, suffix);
            if let Some(name) = file
                .file_name()
                .and_then(|v| v.to_str())
                .filter(|n| files.contains_key(*n))
            {
                group.push(name.into());
            }
        }
        let mut missing = Vec::new();
        let mut stamps = Vec::new();
        for name in group {
            if let Some(stamp) = files.get(&name) {
                owned
                    .entry(name)
                    .or_default()
                    .insert(manifest.recording_id.clone());
                stamps.push(stamp.clone());
            } else {
                missing.push(name);
            }
        }
        let diagnostic = read_json(&sidecar(&base, ".diagnostics.json")).ok();
        let integrity_verified = diagnostic.as_ref().is_some_and(|v| {
            v["integrity_verified"] == true
                && v.pointer("/capture_identity/capture_id")
                    .and_then(|v| v.as_str())
                    == Some(&manifest.recording_id)
        });
        let report = read_json(&sidecar(&base, ".run.json")).ok();
        let report_matches = report.as_ref().is_some_and(|v| {
            v.pointer("/capture_identity/capture_id")
                .and_then(|v| v.as_str())
                == Some(&manifest.recording_id)
        });
        let verified = integrity_verified
            && report_matches
            && diagnostic
                .as_ref()
                .zip(report.as_ref())
                .is_some_and(|(diagnostic, report)| {
                    diagnostic["capture"] == report["capture"]
                        && serde_json::to_value(&manifest.stats).ok().as_ref()
                            == Some(&report["capture"])
                });
        let mut tracks = BTreeSet::new();
        let mut sources = BTreeSet::new();
        let mut modes = BTreeSet::new();
        if report_matches {
            if let Some(sessions) = report
                .as_ref()
                .and_then(|r| r.pointer("/analysis/sessions"))
                .and_then(|v| v.as_array())
            {
                for session in sessions {
                    if let Some(value) = session
                        .pointer("/context/track_id")
                        .and_then(|v| v.as_i64())
                    {
                        tracks.insert(format!("EA {value}"));
                    }
                    if let Some(value) = session
                        .pointer("/context/mod_track")
                        .filter(|v| !v.is_null())
                    {
                        tracks.insert(value.to_string());
                    }
                    if let Some(value) = session
                        .pointer("/context/identity/source")
                        .and_then(|v| v.as_str())
                    {
                        sources.insert(value.to_owned());
                    }
                    if let Some(value) = session
                        .pointer("/context/session_type")
                        .and_then(|v| v.as_u64())
                    {
                        modes.insert(value);
                    }
                }
            }
        }
        let protection_locked =
            locked.contains(&manifest.recording_id) || stamps.iter().any(|f| f.locked);
        let protected = protection_locked || protection.protected.contains(&manifest.recording_id);
        let deletion_block = if protected {
            Some("Protected dataset".into())
        } else if phase.is_some_and(|p| p == Phase::Recording || p.busy()) {
            Some("Capture active or finalizing".into())
        } else if !missing.is_empty() {
            Some("Missing associated files".into())
        } else if !verified || !report_matches || manifest.finalized_unix_ms.is_none() {
            Some("Manifest/report integrity not established".into())
        } else if stamps.iter().any(|f| f.reparse || f.links != 1) {
            Some("Reparse point or hard link".into())
        } else {
            None
        };
        let bytes = stamps.iter().map(|f| f.bytes).sum();
        let laps = report.filter(|_| report_matches).and_then(|r| {
            r.pointer("/analysis/diagnostics/rejected_laps")
                .and_then(|v| v.as_u64())
                .zip(
                    r.pointer("/analysis/diagnostics/eligible_laps")
                        .and_then(|v| v.as_u64()),
                )
                .map(|(a, b)| a + b)
        });
        catalog.sessions.push(Session {
            capture_id: manifest.recording_id,
            root: base,
            created_unix_ms: manifest.created_unix_ms,
            duration_us: manifest
                .finalized_unix_ms
                .and_then(|end| end.checked_sub(manifest.created_unix_ms))
                .map(|ms| ms.saturating_mul(1000)),
            tracks: tracks.into_iter().collect(),
            game_modes: modes.into_iter().collect(),
            sources: sources.into_iter().collect(),
            algorithm: manifest.algorithm_version,
            frames: manifest.stats.frames,
            laps,
            bytes,
            segments: manifest.segments.len(),
            complete: manifest.stats.complete,
            verified,
            protected,
            protection_locked,
            phase,
            dependencies: missing,
            files: stamps,
            deletion_block,
        });
    }
    // Export names are independent of capture names; associate them by Capture ID only.
    for (name, stamp) in &files {
        if owned.contains_key(name) || name == REGISTRY {
            continue;
        }
        if name.ends_with(".report.json") && !stamp.reparse {
            if let Ok(value) = read_json(&root.join(name)) {
                if let Some(id) = value
                    .pointer("/capture_identity/capture_id")
                    .and_then(|v| v.as_str())
                {
                    if let Some(session) = catalog.sessions.iter_mut().find(|s| s.capture_id == id)
                    {
                        session.files.push(stamp.clone());
                        session.bytes += stamp.bytes;
                        owned.entry(name.clone()).or_default().insert(id.into());
                    }
                }
            }
        }
    }
    let unresolved = files
        .keys()
        .any(|name| name.ends_with(".json") && name != REGISTRY && !owned.contains_key(name));
    let mut identities = BTreeMap::<String, usize>::new();
    for session in &catalog.sessions {
        *identities.entry(session.capture_id.clone()).or_default() += 1;
    }
    let mut physical = BTreeMap::<String, (u64, bool, bool, bool)>::new();
    for session in &mut catalog.sessions {
        // Exports are associated after the initial manifest group is built.
        if session.files.iter().any(|file| file.locked) {
            session.protected = true;
            session.protection_locked = true;
            session.deletion_block = Some("Protected dataset".into());
        }
        if session
            .files
            .iter()
            .any(|file| file.reparse || file.links != 1)
        {
            session.deletion_block = Some("Reparse point or hard link".into());
        }
        if identities[&session.capture_id] > 1 {
            session.deletion_block = Some("Duplicate Capture ID requires manual review".into());
        }
        if unresolved && session.deletion_block.is_none() {
            session.deletion_block = Some("Unresolved metadata dependencies in archive".into());
        }
        if session
            .files
            .iter()
            .any(|f| owned.get(&f.name).is_some_and(|ids| ids.len() > 1))
        {
            session.deletion_block = Some("File shared by captures".into());
        }
        let mut session_unique = BTreeSet::new();
        session.bytes = 0;
        for file in &session.files {
            if session_unique.insert(file.identity.clone()) {
                session.bytes += file.bytes;
            }
            let value = physical
                .entry(file.identity.clone())
                .or_insert((file.bytes, false, false, true));
            value.1 |= session.protected;
            value.2 |= !session.complete;
            value.3 &= session.deletion_block.is_none();
        }
    }
    let mut counted: BTreeSet<_> = physical.keys().cloned().collect();
    for (bytes, protected, incomplete, reclaimable) in physical.into_values() {
        if protected {
            catalog.protected_bytes += bytes;
        } else {
            catalog.unprotected_bytes += bytes;
        }
        if incomplete {
            catalog.incomplete_bytes += bytes;
        }
        if reclaimable {
            catalog.reclaimable_bytes += bytes;
        }
    }
    for (name, file) in files {
        if !owned.contains_key(&name) && counted.insert(file.identity.clone()) {
            if name == REGISTRY {
                catalog.metadata_bytes += file.bytes;
            } else {
                if file.locked {
                    catalog.protected_bytes += file.bytes;
                } else {
                    catalog.unclassified_bytes += file.bytes;
                }
                catalog.unclassified.push(file);
            }
        }
    }
    catalog
        .sessions
        .sort_by_key(|s| std::cmp::Reverse(s.created_unix_ms));
    catalog.errors.truncate(128);
    catalog.scan_us = started.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
    Ok(catalog)
}

#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: u64,
    pub revision: u64,
    pub capture_ids: Vec<String>,
    pub files: Vec<FileStamp>,
    pub bytes: u64,
    pub irreversible: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub catalog: Arc<Catalog>,
    pub preview: Option<Preview>,
    pub busy: bool,
    pub result: Option<String>,
}
struct Shared {
    status: RwLock<Status>,
    root: Mutex<PathBuf>,
    options: Mutex<Options>,
    exclusive: AtomicBool,
    activity: Mutex<Activity>,
}
#[derive(Clone, Default)]
struct Activity {
    capture: Option<(PathBuf, Phase)>,
    ledger: Option<Guard>,
}
#[derive(Clone)]
pub struct Handle {
    shared: Arc<Shared>,
    commands: mpsc::SyncSender<Request>,
}
pub struct Service {
    pub handle: Handle,
    thread: Option<JoinHandle<()>>,
}
enum Request {
    Refresh,
    Configure(PathBuf, Options),
    Protect(Vec<String>),
    Preview(Vec<String>),
    Delete(u64),
    Open(Option<String>),
    Quit,
}
pub struct Lease {
    handle: Handle,
    pub guard: Guard,
}
pub struct Mutation {
    shared: Arc<Shared>,
}
impl Drop for Mutation {
    fn drop(&mut self) {
        self.shared.exclusive.store(false, SeqCst);
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        *self
            .handle
            .shared
            .activity
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Activity::default();
        self.handle.shared.exclusive.store(false, SeqCst);
        let _ = self.handle.refresh();
    }
}
#[derive(Clone)]
pub struct Guard {
    other_bytes: Arc<AtomicU64>,
    valid: Arc<AtomicBool>,
    limit: Arc<AtomicU64>,
    reserve: Arc<AtomicU64>,
    clock: Instant,
    updated_us: Arc<AtomicU64>,
}
impl Guard {
    pub fn check(&self, current_bytes: u64, additional: u64) -> io::Result<()> {
        self.check_total(
            current_bytes,
            additional.saturating_add(FINALIZATION_MARGIN),
        )
    }
    pub fn check_finalization(&self, current_bytes: u64, additional: u64) -> io::Result<()> {
        self.check_total(current_bytes, additional)
    }
    fn check_total(&self, current_bytes: u64, additional: u64) -> io::Result<()> {
        let limit = self.limit.load(SeqCst);
        let elapsed = self.clock.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        if limit != 0
            && (!self.valid.load(SeqCst)
                || elapsed.saturating_sub(self.updated_us.load(SeqCst)) > 15_000_000)
        {
            return Err(invalid(
                "Storage inventory unavailable; capture stopped safely",
            ));
        }
        if limit != 0 && {
            self.other_bytes
                .load(SeqCst)
                .saturating_add(current_bytes)
                .saturating_add(additional)
                > limit
        } {
            return Err(invalid("global archive budget reached; files retained"));
        }
        Ok(())
    }
    pub fn reserve_bytes(&self) -> u64 {
        self.reserve.load(SeqCst)
    }
    pub fn budget_warning(&self, current_bytes: u64) -> bool {
        let limit = self.limit.load(SeqCst);
        limit != 0
            && self.other_bytes.load(SeqCst).saturating_add(current_bytes) >= limit - limit / 10
    }
}
impl Service {
    pub fn start(root: PathBuf, options: Options) -> io::Result<Self> {
        options.validate()?;
        let (commands, inbox) = mpsc::sync_channel(8);
        let shared = Arc::new(Shared {
            status: RwLock::new(Status {
                catalog: Arc::new(Catalog {
                    root: std::path::absolute(&root)?,
                    budget_bytes: options.budget_bytes,
                    reserve_bytes: options.reserve_bytes,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            root: Mutex::new(root),
            options: Mutex::new(options),
            exclusive: AtomicBool::new(false),
            activity: Mutex::new(Activity::default()),
        });
        let handle = Handle { shared, commands };
        let worker = handle.clone();
        let thread = thread::Builder::new()
            .name("f1-storage".into())
            .spawn(move || worker.run(inbox))?;
        Ok(Self {
            handle,
            thread: Some(thread),
        })
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.handle.commands.send(Request::Quit);
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}
impl Handle {
    pub fn status(&self) -> Status {
        self.shared
            .status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    fn request(&self, request: Request) -> io::Result<()> {
        self.commands
            .try_send(request)
            .map_err(|e| invalid(format!("Storage worker busy or unavailable: {e}")))
    }
    pub fn refresh(&self) -> io::Result<()> {
        self.request(Request::Refresh)
    }
    pub fn protect(&self, ids: Vec<String>) -> io::Result<()> {
        self.request(Request::Protect(ids))
    }
    pub fn preview(&self, ids: Vec<String>) -> io::Result<()> {
        self.request(Request::Preview(ids))
    }
    pub fn delete(&self, token: u64) -> io::Result<()> {
        self.request(Request::Delete(token))
    }
    pub fn open_folder(&self) -> io::Result<()> {
        self.request(Request::Open(None))
    }
    pub fn open_report(&self, id: String) -> io::Result<()> {
        self.request(Request::Open(Some(id)))
    }
    pub fn configure(&self, root: PathBuf, options: Options) -> io::Result<()> {
        self.request(Request::Configure(root, options))
    }
    pub fn mutation(&self) -> io::Result<Mutation> {
        self.shared
            .exclusive
            .compare_exchange(false, true, SeqCst, SeqCst)
            .map_err(|_| invalid("Storage mutation blocked by capture or cleanup"))?;
        Ok(Mutation {
            shared: self.shared.clone(),
        })
    }
    pub fn artifact_space(&self, path: &Path, bytes: u64, options: &Options) -> io::Result<()> {
        let root = path.parent().unwrap_or(Path::new("."));
        if options.budget_bytes.is_some_and(|budget| {
            usage(root, None).map_or(true, |used| used.saturating_add(bytes) > budget)
        }) {
            return Err(invalid(
                "global archive budget reached or inventory unavailable",
            ));
        }
        if free_bytes(path)? < options.reserve_bytes.saturating_add(bytes) {
            return Err(invalid("insufficient free disk space for export"));
        }
        Ok(())
    }
    pub fn prepare(&self, path: &Path, options: &Options) -> io::Result<Lease> {
        options.validate()?;
        if self
            .shared
            .exclusive
            .compare_exchange(false, true, SeqCst, SeqCst)
            .is_err()
        {
            return Err(invalid("Storage operation or capture already active"));
        }
        let result = (|| {
            let root = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            fs::create_dir_all(root)?;
            let root = fs::canonicalize(root)?;
            let _anchor = platform::anchor(&root)?;
            let total = usage(&root, None)?;
            options.preflight(total, free_bytes(path)?)?;
            let guard = Guard {
                other_bytes: Arc::new(AtomicU64::new(total)),
                valid: Arc::new(AtomicBool::new(true)),
                limit: Arc::new(AtomicU64::new(options.budget_bytes.unwrap_or(0))),
                reserve: Arc::new(AtomicU64::new(options.reserve_bytes)),
                clock: Instant::now(),
                updated_us: Arc::new(AtomicU64::new(0)),
            };
            *self
                .shared
                .activity
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Activity {
                ledger: Some(guard.clone()),
                capture: Some((
                    root.join(
                        path.file_name()
                            .ok_or_else(|| invalid("Capture filename missing"))?,
                    ),
                    Phase::Starting,
                )),
            };
            Ok(Lease {
                handle: self.clone(),
                guard,
            })
        })();
        if result.is_err() {
            self.shared.exclusive.store(false, SeqCst);
        }
        result
    }
    pub fn phase(&self, phase: Phase) {
        if let Some((_, current)) = self
            .shared
            .activity
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .capture
            .as_mut()
        {
            *current = phase;
        }
    }
    fn refresh_now(&self) -> io::Result<()> {
        let options = self
            .shared
            .options
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let Activity {
            capture: active,
            ledger,
        } = self
            .shared
            .activity
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let root = active
            .as_ref()
            .and_then(|v| v.0.parent())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| {
                self.shared
                    .root
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone()
            });
        let revision = self.status().catalog.revision + 1;
        let catalog = match scan(&root, &options, revision, active.clone()) {
            Ok(catalog) => catalog,
            Err(error) => {
                if let Some(ledger) = ledger {
                    ledger.valid.store(false, SeqCst);
                }
                return Err(error);
            }
        };
        if let Some(ledger) = ledger {
            let used = match usage(&catalog.root, active.as_ref().map(|v| v.0.as_path())) {
                Ok(used) => used,
                Err(error) => {
                    ledger.valid.store(false, SeqCst);
                    return Err(error);
                }
            };
            ledger.other_bytes.store(used, SeqCst);
            ledger.updated_us.store(
                ledger.clock.elapsed().as_micros().min(u128::from(u64::MAX)) as u64,
                SeqCst,
            );
            ledger.valid.store(true, SeqCst);
        }
        self.shared
            .status
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .catalog = Arc::new(catalog);
        Ok(())
    }
    fn preview_now(&self, ids: Vec<String>) -> io::Result<()> {
        if ids.is_empty() {
            return Err(invalid("Select captures explicitly"));
        }
        self.refresh_now()?;
        let status = self.status();
        let catalog = &status.catalog;
        let mut files = BTreeMap::new();
        let mut selected = BTreeSet::new();
        for id in ids {
            let session = catalog
                .sessions
                .iter()
                .find(|s| s.capture_id == id)
                .ok_or_else(|| invalid("Unknown Capture ID"))?;
            if let Some(reason) = &session.deletion_block {
                return Err(invalid(format!("{id}: {reason}")));
            }
            selected.insert(id);
            for file in &session.files {
                files.insert(file.name.clone(), file.clone());
            }
        }
        let files: Vec<_> = files.into_values().collect();
        if files.len() > 128
            || selected.len() > 32
            || files.iter().map(|f| f.name.len()).sum::<usize>() > 16000
        {
            return Err(invalid(
                "Selection exceeds safe confirmation size; select fewer captures",
            ));
        }
        let preview = Preview {
            token: catalog.revision,
            revision: catalog.revision,
            capture_ids: selected.into_iter().collect(),
            bytes: files.iter().map(|f| f.bytes).sum(),
            files,
            irreversible: true,
        };
        self.shared
            .status
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .preview = Some(preview);
        Ok(())
    }
    fn delete_now(&self, token: u64) -> io::Result<String> {
        if self
            .shared
            .exclusive
            .compare_exchange(false, true, SeqCst, SeqCst)
            .is_err()
        {
            return Err(invalid(
                "Cleanup blocked while a capture or storage mutation is active",
            ));
        }
        let result = (|| {
            let previous = self.status();
            let preview = previous
                .preview
                .filter(|p| p.token == token)
                .ok_or_else(|| invalid("Deletion preview expired"))?;
            let root = previous.catalog.root.clone();
            let _anchor = platform::anchor(&root)?;
            self.preview_now(preview.capture_ids.clone())?;
            let fresh = self
                .status()
                .preview
                .ok_or_else(|| invalid("Deletion preview unavailable"))?;
            if fresh.files != preview.files || fresh.bytes != preview.bytes {
                return Err(invalid("Files changed after preview; review a new preview"));
            }
            let registry_path = root.join(REGISTRY);
            if !registry_path.exists() {
                write_registry(
                    &root,
                    &Registry {
                        schema_version: 1,
                        ..Default::default()
                    },
                )?;
            }
            let registry_guard = platform::lock(&registry_path, false)?;
            // An external writer may replace the registry after the fresh preview.
            check_locked_protection(&registry_guard, &fresh.capture_ids)?;
            let mut guards = Vec::new();
            let mut anchors = Vec::new();
            for file in &fresh.files {
                if Path::new(&file.name)
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
                {
                    return Err(invalid("Ambiguous cleanup path"));
                }
                let path = root.join(&file.name);
                let parent = path
                    .parent()
                    .ok_or_else(|| invalid("Missing cleanup parent"))?;
                anchors.push(platform::anchor(parent)?);
                if !fs::canonicalize(parent)?.starts_with(&root) {
                    return Err(invalid("Cleanup path outside archive"));
                }
                let guard = platform::lock(&path, true)?;
                let mut stamp = platform::stamp_file(&guard, &path)?;
                stamp.name = file.name.clone();
                stamp.locked = file.locked;
                if stamp != *file {
                    return Err(invalid("File identity changed before cleanup"));
                }
                guards.push((path, guard));
            }
            for id in &fresh.capture_ids {
                let session = previous
                    .catalog
                    .sessions
                    .iter()
                    .find(|s| &s.capture_id == id)
                    .ok_or_else(|| invalid("Capture disappeared"))?;
                let mut replay = Replay::open(&session.root)?;
                while replay.next_event()?.is_some() {}
                if replay.recovery.truncated_tail
                    || replay.recovery.missing_manifest
                    || !replay.recovery.missing_segments.is_empty()
                    || !replay.recovery.unfinished_segments.is_empty()
                {
                    return Err(invalid(
                        "Capture integrity could not be verified before cleanup",
                    ));
                }
            }
            let mut errors = Vec::new();
            let free_before = free_bytes(&root.join("probe")).ok();
            for (path, file) in &guards {
                if let Err(error) = platform::delete(file) {
                    errors.push(format!("{}: {error}", path.display()));
                }
            }
            drop(guards);
            drop(registry_guard);
            let remaining: Vec<_> = fresh
                .files
                .iter()
                .filter(|f| root.join(&f.name).exists())
                .map(|f| f.name.clone())
                .collect();
            let removed: u64 = fresh
                .files
                .iter()
                .filter(|f| !root.join(&f.name).exists())
                .map(|f| f.bytes)
                .sum();
            let free_after = free_bytes(&root.join("probe")).ok();
            Ok(format!(
                "Removed files: {removed} logical bytes. Volume free before/after: {free_before:?}/{free_after:?}. Remaining: {}. Errors: {}",
                remaining.join(", "),
                errors.join("; ")
            ))
        })();
        self.shared.exclusive.store(false, SeqCst);
        self.shared
            .status
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .preview = None;
        let _ = self.refresh_now();
        result
    }
    fn run(&self, inbox: mpsc::Receiver<Request>) {
        let _ = self.refresh_now();
        loop {
            let request = match inbox.recv_timeout(Duration::from_secs(5)) {
                Ok(Request::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(request) => request,
                Err(_) => Request::Refresh,
            };
            self.shared
                .status
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .busy = true;
            let result = (|| -> io::Result<Option<String>> {
                match request {
                    Request::Refresh => {
                        self.refresh_now()?;
                        Ok(None)
                    }
                    Request::Configure(root, options) => {
                        options.validate()?;
                        if let Some(ledger) = self
                            .shared
                            .activity
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .ledger
                            .as_ref()
                        {
                            ledger
                                .limit
                                .store(options.budget_bytes.unwrap_or(0), SeqCst);
                            ledger.reserve.store(options.reserve_bytes, SeqCst);
                        }
                        *self.shared.root.lock().unwrap_or_else(|e| e.into_inner()) = root;
                        *self
                            .shared
                            .options
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) = options;
                        self.shared
                            .status
                            .write()
                            .unwrap_or_else(|e| e.into_inner())
                            .preview = None;
                        self.refresh_now()?;
                        Ok(None)
                    }
                    Request::Protect(ids) => {
                        let root = fs::canonicalize(
                            self.shared
                                .root
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .clone(),
                        )?;
                        let mut value = registry(&root)?;
                        let status = self.status();
                        for id in ids {
                            if !status.catalog.sessions.iter().any(|s| s.capture_id == id) {
                                return Err(invalid("Unknown Capture ID"));
                            }
                            value.protected.insert(id);
                        }
                        write_registry(&root, &value)?;
                        self.shared
                            .status
                            .write()
                            .unwrap_or_else(|e| e.into_inner())
                            .preview = None;
                        self.refresh_now()?;
                        Ok(Some("Selected captures protected".into()))
                    }
                    Request::Preview(ids) => {
                        self.preview_now(ids)?;
                        Ok(Some("Review file list; deletion is irreversible".into()))
                    }
                    Request::Delete(token) => self.delete_now(token).map(Some),
                    Request::Quit => Ok(None),
                    Request::Open(id) => {
                        let status = self.status();
                        let path = if let Some(id) = id {
                            let mut rows = status
                                .catalog
                                .sessions
                                .iter()
                                .filter(|s| s.capture_id == id);
                            let row = rows.next().ok_or_else(|| invalid("Capture not found"))?;
                            if rows.next().is_some() {
                                return Err(invalid("Ambiguous Capture ID"));
                            }
                            let path = sidecar(&row.root, ".run.json");
                            if !path.is_file() {
                                return Err(invalid("Existing report unavailable"));
                            }
                            path
                        } else {
                            status.catalog.root.clone()
                        };
                        open_path(&path)?;
                        Ok(None)
                    }
                }
            })();
            let mut status = self
                .shared
                .status
                .write()
                .unwrap_or_else(|e| e.into_inner());
            status.busy = false;
            match result {
                Ok(Some(result)) => status.result = Some(result),
                Ok(None) => (),
                Err(error) => {
                    status.result = Some(error.to_string());
                }
            }
        }
    }
}
fn usage(root: &Path, exclude: Option<&Path>) -> io::Result<u64> {
    let mut seen = BTreeSet::new();
    let mut bytes = 0u64;
    let base = exclude
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy());
    for stamp in walk_files(root)? {
        if base
            .as_ref()
            .is_some_and(|base| stamp.name == **base || stamp.name.starts_with(&format!("{base}.")))
        {
            continue;
        }
        if seen.insert(stamp.identity) {
            bytes = bytes.saturating_add(stamp.bytes);
        }
    }
    Ok(bytes)
}
fn walk_files(root: &Path) -> io::Result<Vec<FileStamp>> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    let mut directories = 0;
    while let Some(directory) = pending.pop() {
        directories += 1;
        if directories > 512 {
            return Err(invalid("Archive directory scan bound reached"));
        }
        let _anchor = platform::anchor(&directory)?;
        for entry in fs::read_dir(&directory)? {
            if files.len() + pending.len() >= MAX_FILES {
                return Err(invalid("Archive exceeds 20000 entries"));
            }
            let entry = entry?;
            let path = entry.path();
            let mut stamp = match platform::stamp(&path) {
                Ok(stamp) => stamp,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            let file_type = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            if file_type.is_dir() && !stamp.reparse {
                if path
                    .strip_prefix(root)
                    .map_err(io::Error::other)?
                    .components()
                    .count()
                    > 16
                {
                    return Err(invalid("Archive depth bound reached"));
                }
                pending.push(path);
            } else {
                stamp.name = path
                    .strip_prefix(root)
                    .map_err(io::Error::other)?
                    .to_string_lossy()
                    .into_owned();
                files.push(stamp);
            }
        }
    }
    Ok(files)
}

#[cfg(windows)]
fn open_path(path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        core::{PCWSTR, w},
    };
    let wide: Vec<_> = fs::canonicalize(path)?
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    if unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    }
    .0 as isize
        <= 32
    {
        return Err(invalid("Cannot open archive item"));
    }
    Ok(())
}
#[cfg(not(windows))]
fn open_path(_path: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Open archive items is Windows-only",
    ))
}

pub fn timestamp(unix_ms: u64) -> String {
    // Gregorian civil date from Unix days; display explicitly in UTC.
    let days = (unix_ms / 86_400_000) as i64 + 719468;
    let era = days / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    let seconds = unix_ms / 1000;
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

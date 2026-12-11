//! Bounded session storage. Only the RIE worker opens, rotates, flushes or hashes files.
use super::{
    analysis::{ALGORITHM_VERSION, Config},
    model::Frame,
    recording::{CaptureStats, DEFAULT_CAPTURE_LIMIT, FOOTER_RESERVE, Recorder},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct RecordingOptions {
    pub segment_bytes: u64,
    pub session_bytes: u64,
    pub min_free_bytes: u64,
    pub raw_udp: bool,
    pub normalized_frames: bool,
}

impl Default for RecordingOptions {
    fn default() -> Self {
        Self {
            segment_bytes: DEFAULT_CAPTURE_LIMIT,
            session_bytes: 4 * 1024 * 1024 * 1024,
            min_free_bytes: 64 * 1024 * 1024,
            raw_udp: true,
            normalized_frames: true,
        }
    }
}

impl RecordingOptions {
    pub fn validate(&self) -> io::Result<()> {
        if !(8192..=1024 * 1024 * 1024).contains(&self.segment_bytes)
            || self.session_bytes < self.segment_bytes + FOOTER_RESERVE
            || self.session_bytes > 1024 * 1024 * 1024 * 1024
            || self.min_free_bytes > 1024 * 1024 * 1024 * 1024
        {
            return Err(io::Error::other("invalid recording segment/session budget"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Segment {
    pub index: usize,
    pub file: String,
    pub start_us: u64,
    pub end_us: Option<u64>,
    pub bytes: Option<u64>,
    pub fnv1a64: Option<String>,
    pub stats: Option<CaptureStats>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SessionManifest {
    #[serde(default)]
    pub recorder_build: Option<crate::runtime::BuildIdentity>,
    #[serde(default)]
    pub finalized_unix_ms: Option<u64>,
    #[serde(default)]
    pub capture_content: Option<super::recording::CaptureContent>,
    pub schema_version: u32,
    pub recording_id: String,
    pub application_version: String,
    pub algorithm_version: String,
    pub executable_fnv1a64: String,
    pub created_unix_ms: u64,
    pub options: RecordingOptions,
    pub analysis_config: Config,
    #[serde(default)]
    pub acquisition_config: Option<serde_json::Value>,
    pub segments: Vec<Segment>,
    pub stats: CaptureStats,
}

pub fn manifest_path(capture: &Path) -> PathBuf {
    let mut name = capture.as_os_str().to_os_string();
    name.push(".manifest.json");
    name.into()
}

pub(super) fn file_fingerprint(path: &Path) -> io::Result<(u64, String)> {
    let mut file = File::open(path)?;
    let mut hash = 0xcbf29ce484222325u64;
    let mut bytes = 0;
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        for &byte in &buffer[..n] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    Ok((bytes, format!("{hash:016x}")))
}

fn write_manifest(path: &Path, manifest: &SessionManifest) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
    let mut owned = false;
    let result = (|| {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        owned = true;
        file.write_all(&serde_json::to_vec_pretty(manifest)?)?;
        file.sync_all()?;
        drop(file);
        replace_manifest(&temporary, path)
    })();
    if result.is_err() && owned {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(windows)]
fn replace_manifest(from: &Path, to: &Path) -> io::Result<()> {
    use std::{
        mem::{align_of, size_of},
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    };
    use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::*};
    let destination = std::path::absolute(to)?;
    let name: Vec<u16> = destination.as_os_str().encode_wide().collect();
    if name.len() > 32767 {
        return Err(io::Error::other(
            "Manifest path exceeds Windows length bound",
        ));
    }
    let bytes = size_of::<FILE_RENAME_INFO>() + name.len() * size_of::<u16>();
    // Word-aligned backing storage includes the variable-length UTF-16 filename.
    assert!(align_of::<usize>() >= align_of::<FILE_RENAME_INFO>());
    let mut buffer = vec![0usize; bytes.div_ceil(size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // Documented FileRenameInfoEx flags: replace existing + POSIX semantics.
    // Existing readers retain their old object; new opens see the new manifest.
    unsafe {
        info.write(FILE_RENAME_INFO {
            Anonymous: FILE_RENAME_INFO_0 { Flags: 0x1 | 0x2 },
            RootDirectory: HANDLE::default(),
            FileNameLength: (name.len() * 2) as u32,
            FileName: [0],
        });
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            name.len(),
        );
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .access_mode(FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0 | DELETE.0)
        .share_mode(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)
        .open(from)?;
    // SAFETY: the initialized, aligned buffer remains live and covers bytes bytes.
    let result = unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileRenameInfoEx,
            info.cast(),
            bytes as u32,
        )
    };
    match result {
        Ok(()) => file.sync_all(),
        Err(error) if matches!(error.code().0 as u32, 0x80070001 | 0x80070032 | 0x80070057) => {
            drop(file);
            crate::settings::replace_file(from, to)
        }
        Err(error) => Err(io::Error::other(error)),
    }
}
#[cfg(not(windows))]
fn replace_manifest(from: &Path, to: &Path) -> io::Result<()> {
    crate::settings::replace_file(from, to)
}

#[cfg(windows)]
pub(crate) fn free_bytes(path: &Path) -> io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::PCWSTR};
    let parent = fs::canonicalize(
        path.parent()
            .filter(|v| !v.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    let wide: Vec<_> = parent.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut available = 0;
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut available), None, None) }
        .map_err(io::Error::other)?;
    Ok(available)
}

#[cfg(not(windows))]
pub(crate) fn free_bytes(_path: &Path) -> io::Result<u64> {
    Ok(u64::MAX)
}

pub struct SessionRecorder {
    root: PathBuf,
    manifest_path: PathBuf,
    pub manifest: SessionManifest,
    writer: Option<Recorder>,
    closed_bytes: u64,
    last_us: u64,
    last_space_check_us: u64,
    pub stats: CaptureStats,
    archive_guard: Option<super::storage::Guard>,
}

impl SessionRecorder {
    pub fn set_archive_guard(&mut self, guard: super::storage::Guard) {
        self.archive_guard = Some(guard);
    }
    pub fn bytes_written(&self) -> u64 {
        self.closed_bytes + self.writer.as_ref().map_or(0, |v| v.bytes)
    }
    pub fn create(path: &Path, options: RecordingOptions, config: Config) -> io::Result<Self> {
        Self::create_with_metadata(path, options, config, None)
    }

    pub fn create_with_metadata(
        path: &Path,
        options: RecordingOptions,
        config: Config,
        acquisition_config: Option<serde_json::Value>,
    ) -> io::Result<Self> {
        options.validate()?;
        config.validate().map_err(io::Error::other)?;
        if path.file_name().and_then(|v| v.to_str()).is_none() {
            return Err(io::Error::other("recording requires a Unicode filename"));
        }
        if path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "recording already exists",
            ));
        }
        let manifest_path = manifest_path(path);
        // Reserve both names exclusively; a recording never replaces user data.
        let manifest_file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&manifest_path)?;
        drop(manifest_file);
        let created = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let id = format!("{:x}-{:x}", created.as_nanos(), std::process::id());
        let runtime = crate::runtime::identity();
        let executable_fnv1a64 = runtime.executable_fnv1a64.clone().ok_or_else(|| {
            io::Error::other(
                runtime
                    .fingerprint_error
                    .clone()
                    .unwrap_or_else(|| "Executable fingerprint unavailable".into()),
            )
        })?;
        let mut recorder = Self {
            root: path.into(),
            manifest_path,
            manifest: SessionManifest {
                recorder_build: Some(runtime.clone()),
                finalized_unix_ms: None,
                capture_content: None,
                schema_version: 2,
                recording_id: id,
                application_version: env!("CARGO_PKG_VERSION").into(),
                algorithm_version: ALGORITHM_VERSION.into(),
                executable_fnv1a64,
                created_unix_ms: created.as_millis().min(u128::from(u64::MAX)) as u64,
                options,
                analysis_config: config,
                acquisition_config,
                segments: Vec::new(),
                stats: CaptureStats::default(),
            },
            writer: None,
            closed_bytes: 0,
            last_us: 0,
            last_space_check_us: 0,
            stats: CaptureStats::default(),
            archive_guard: None,
        };
        if let Err(error) = recorder.open_segment(0) {
            if recorder.writer.is_none() && recorder.manifest.segments.is_empty() {
                let _ = fs::remove_file(&recorder.manifest_path);
            }
            return Err(error);
        }
        Ok(recorder)
    }

    fn open_segment(&mut self, at_us: u64) -> io::Result<()> {
        if self.manifest.segments.len() >= 4096 {
            return Err(io::Error::other("session segment count limit reached"));
        }
        let reserve = self
            .manifest
            .options
            .min_free_bytes
            .max(self.archive_guard.as_ref().map_or(0, |g| g.reserve_bytes()));
        if free_bytes(&self.root)? < reserve + FOOTER_RESERVE {
            return Err(io::Error::other("insufficient free disk space"));
        }
        let index = self.manifest.segments.len();
        let file = if index == 0 {
            self.root
                .file_name()
                .unwrap()
                .to_str()
                .ok_or_else(|| io::Error::other("recording filename is not Unicode"))?
                .to_owned()
        } else {
            format!(
                "{}.part{index:06}.f1rie",
                self.root.file_name().unwrap().to_string_lossy()
            )
        };
        let path = self.root.with_file_name(&file);
        let mut writer = Recorder::create_segment(
            &path,
            self.manifest.options.segment_bytes,
            Some(self.manifest.recording_id.clone()),
            Some(index),
        )?;
        writer.begin_at(at_us);
        self.manifest.segments.push(Segment {
            index,
            file,
            start_us: at_us,
            end_us: None,
            bytes: None,
            fnv1a64: None,
            stats: None,
        });
        self.writer = Some(writer);
        write_manifest(&self.manifest_path, &self.manifest)
    }

    fn close_segment(&mut self, losses: u64, error: Option<String>) -> io::Result<()> {
        if let Some(writer) = self.writer.take() {
            let (stats, bytes, hash) = writer.finish_segment(losses, error)?;
            let segment = self.manifest.segments.last_mut().unwrap();
            self.closed_bytes += bytes;
            segment.end_us = Some(self.last_us.max(segment.start_us));
            segment.bytes = Some(bytes);
            segment.fnv1a64 = Some(hash);
            segment.stats = Some(stats);
        }
        Ok(())
    }

    fn append(&mut self, kind: u8, at_us: u64, payload: &[u8]) -> io::Result<()> {
        if let Some(guard) = &self.archive_guard {
            guard.check(
                self.bytes_written(),
                payload.len() as u64 + 17 + FOOTER_RESERVE,
            )?;
        }
        if at_us < self.last_us || payload.len() > 1_048_576 {
            return Err(io::Error::other("record size or timestamp out of range"));
        }
        if !self.writer.as_ref().unwrap().fits(payload.len()) {
            self.close_segment(0, None)?;
            // The closed segment is durable before a new segment is advertised.
            write_manifest(&self.manifest_path, &self.manifest)?;
            if self.closed_bytes + payload.len() as u64 + 17 + FOOTER_RESERVE + 1024
                > self.manifest.options.session_bytes
            {
                return Err(io::Error::other(
                    "session disk budget reached; segments retained",
                ));
            }
            self.open_segment(at_us)?;
            if !self.writer.as_ref().unwrap().fits(payload.len()) {
                return Err(io::Error::other("record exceeds segment capacity"));
            }
        }
        let writer = self.writer.as_mut().unwrap();
        if self.closed_bytes + writer.bytes + payload.len() as u64 + 17 + FOOTER_RESERVE
            > self.manifest.options.session_bytes
        {
            return Err(io::Error::other(
                "session disk budget reached; segments retained",
            ));
        }
        if at_us.saturating_sub(self.last_space_check_us) >= 1_000_000 {
            self.last_space_check_us = at_us;
            let reserve = self
                .manifest
                .options
                .min_free_bytes
                .max(self.archive_guard.as_ref().map_or(0, |g| g.reserve_bytes()));
            if free_bytes(&self.root)? < reserve + payload.len() as u64 + FOOTER_RESERVE {
                return Err(io::Error::other("insufficient free disk space"));
            }
        }
        writer.record(kind, at_us, payload, false)?;
        if kind == 1 {
            writer.stats.frames += 1;
            self.stats.frames += 1;
        }
        if kind == 2 {
            writer.stats.datagrams += 1;
            self.stats.datagrams += 1;
        }
        self.last_us = at_us;
        Ok(())
    }

    pub fn frame(&mut self, frame: &Frame) -> io::Result<()> {
        if !self.manifest.options.normalized_frames {
            return Ok(());
        }
        if let Some(error) = &self.stats.error {
            return Err(io::Error::other(error.clone()));
        }
        let result = (|| {
            frame.validate().map_err(io::Error::other)?;
            self.append(1, frame.captured_us, &serde_json::to_vec(frame)?)
        })();
        if let Err(error) = &result {
            self.stats.error = Some(error.to_string());
        }
        result
    }

    pub fn datagram(&mut self, at_us: u64, bytes: &[u8]) -> io::Result<()> {
        if !self.manifest.options.raw_udp {
            return Ok(());
        }
        if let Some(error) = &self.stats.error {
            return Err(io::Error::other(error.clone()));
        }
        let result = if bytes.len() > 65_535 {
            Err(io::Error::other("datagram too large"))
        } else {
            self.append(2, at_us, bytes)
        };
        if let Err(error) = &result {
            self.stats.error = Some(error.to_string());
        }
        result
    }

    pub fn finish(self, dropped_inputs: u64, error: Option<String>) -> io::Result<CaptureStats> {
        self.finish_with_manifest(dropped_inputs, error)
            .map(|v| v.0)
    }

    pub fn finish_with_manifest(
        mut self,
        dropped_inputs: u64,
        error: Option<String>,
    ) -> io::Result<(CaptureStats, SessionManifest)> {
        let error = error.or_else(|| self.stats.error.clone());
        self.stats.dropped_inputs = dropped_inputs;
        self.stats.complete = error.is_none() && dropped_inputs == 0;
        self.stats.error = error.clone();
        let closed = self.close_segment(dropped_inputs, error);
        if let Err(error) = &closed {
            self.stats.complete = false;
            self.stats.error = Some(error.to_string());
        }
        self.manifest.stats = self.stats.clone();
        self.manifest.finalized_unix_ms = crate::runtime::unix_ms();
        self.manifest.capture_content = Some(self.stats.content());
        write_manifest(&self.manifest_path, &self.manifest)?;
        closed?;
        Ok((self.stats, self.manifest))
    }
}

pub(crate) fn mark_incomplete(capture: &Path, error: &str) -> io::Result<()> {
    let path = manifest_path(capture);
    let mut manifest = read_manifest(&path)?;
    manifest.stats.complete = false;
    manifest.stats.error = Some(error.into());
    write_manifest(&path, &manifest)
}

pub fn read_manifest(path: &Path) -> io::Result<SessionManifest> {
    let file = File::open(path)?;
    if file.metadata()?.len() > 4 * 1024 * 1024 {
        return Err(io::Error::other("session manifest too large"));
    }
    let manifest: SessionManifest =
        serde_json::from_reader(BufReader::new(file).take(4 * 1024 * 1024 + 1))?;
    manifest.options.validate()?;
    manifest
        .analysis_config
        .validate()
        .map_err(io::Error::other)?;
    if manifest.schema_version != 2
        || manifest.recorder_build.as_ref().is_some_and(|b| {
            b.application_version != manifest.application_version
                || b.algorithm_version != manifest.algorithm_version
                || b.schema_version != manifest.schema_version
                || b.executable_fnv1a64.as_deref() != Some(manifest.executable_fnv1a64.as_str())
        })
        || manifest.recording_id.is_empty()
        || manifest.segments.is_empty()
        || manifest.segments.len() > 4096
        || manifest
            .capture_content
            .is_some_and(|content| content != manifest.stats.content())
        || (manifest.stats.complete
            && (manifest.stats.dropped_inputs != 0 || manifest.stats.error.is_some()))
    {
        return Err(io::Error::other("invalid session manifest"));
    }
    let mut previous_end = None;
    let mut names = std::collections::BTreeSet::new();
    for (index, segment) in manifest.segments.iter().enumerate() {
        let name = Path::new(&segment.file);
        if index != segment.index
            || segment.file.contains(['/', '\\', ':'])
            || name.components().count() != 1
            || name.file_name().and_then(|v| v.to_str()) != Some(segment.file.as_str())
            || !names.insert(&segment.file)
            || segment.end_us.is_some_and(|end| end < segment.start_us)
            || previous_end.is_some_and(|end| segment.start_us < end)
            || segment
                .bytes
                .is_some_and(|n| n > manifest.options.segment_bytes)
        {
            return Err(io::Error::other("invalid session segment order or path"));
        }
        if segment.stats.is_some() != segment.bytes.is_some()
            || segment.stats.is_some() != segment.fnv1a64.is_some()
            || segment.stats.is_some() != segment.end_us.is_some()
        {
            return Err(io::Error::other("inconsistent segment metadata"));
        }
        previous_end = segment.end_us;
    }
    if manifest.stats.complete
        && manifest
            .segments
            .iter()
            .any(|v| v.stats.as_ref().is_none_or(|v| !v.complete))
    {
        return Err(io::Error::other(
            "complete manifest has unfinished segments",
        ));
    }
    Ok(manifest)
}

/// Manifest first, followed by every declared segment, including missing paths.
pub fn capture_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    let sidecar = if path
        .file_name()
        .is_some_and(|v| v.to_string_lossy().ends_with(".manifest.json"))
    {
        Some(path.to_path_buf())
    } else {
        let candidate = manifest_path(path);
        candidate.exists().then_some(candidate)
    };
    if let Some(sidecar) = sidecar {
        let manifest = read_manifest(&sidecar)?;
        let mut files = vec![sidecar.clone()];
        files.extend(
            manifest
                .segments
                .iter()
                .map(|segment| sidecar.with_file_name(&segment.file)),
        );
        Ok(files)
    } else {
        Ok(vec![path.to_path_buf()])
    }
}

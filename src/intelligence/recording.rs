use super::model::{Frame, SCHEMA_VERSION};
use super::segmented::{SessionManifest, file_fingerprint, manifest_path, read_manifest};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const MAGIC: &[u8; 8] = b"F1RIE\0\x01\0";
const MAX_RECORD: usize = 1_048_576;
const RECORD_HEADER: usize = 17;
pub(super) const FOOTER_RESERVE: u64 = 4096;
pub const DEFAULT_CAPTURE_LIMIT: u64 = 256 * 1024 * 1024;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

// FNV-1a detects accidental corruption; the capture is not authenticated.
fn checksum(kind: u8, at_us: u64, payload: &[u8]) -> u32 {
    std::iter::once(kind)
        .chain(at_us.to_le_bytes())
        .chain(payload.iter().copied())
        .fold(0x811c9dc5u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
        })
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CaptureHeader {
    #[serde(default)]
    pub recorder_build: Option<crate::runtime::BuildIdentity>,
    pub schema_version: u32,
    pub application_version: String,
    pub created_unix_ms: u64,
    #[serde(default)]
    pub recording_id: Option<String>,
    #[serde(default)]
    pub segment_index: Option<usize>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct CaptureStats {
    pub frames: u64,
    pub datagrams: u64,
    pub dropped_inputs: u64,
    pub complete: bool,
    pub error: Option<String>,
}

/// Content and physical integrity are separate: an empty file can be complete.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum CaptureContent {
    Empty,
    RawOnly,
    AnalyticalFrames,
}

impl CaptureContent {
    pub fn from_counts(frames: u64, datagrams: u64) -> Self {
        if frames > 0 {
            Self::AnalyticalFrames
        } else if datagrams > 0 {
            Self::RawOnly
        } else {
            Self::Empty
        }
    }
}

impl CaptureStats {
    pub fn content(&self) -> CaptureContent {
        CaptureContent::from_counts(self.frames, self.datagrams)
    }
}

pub struct Recorder {
    writer: BufWriter<File>,
    limit: u64,
    pub(super) bytes: u64,
    last_us: u64,
    last_flush_us: u64,
    hash64: u64,
    pub stats: CaptureStats,
}

impl Recorder {
    pub fn create(path: &Path, limit: u64) -> io::Result<Self> {
        Self::create_segment(path, limit, None, None)
    }

    pub(super) fn create_segment(
        path: &Path,
        limit: u64,
        recording_id: Option<String>,
        segment_index: Option<usize>,
    ) -> io::Result<Self> {
        if limit < 8192 {
            return Err(invalid("capture limit must be at least 8192 bytes"));
        }
        let file = OpenOptions::new().create_new(true).write(true).open(path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(MAGIC)?;
        let mut recorder = Self {
            writer,
            limit,
            bytes: 8,
            last_us: 0,
            last_flush_us: 0,
            hash64: hash64(0xcbf29ce484222325, MAGIC),
            stats: CaptureStats::default(),
        };
        let header = CaptureHeader {
            recorder_build: Some(crate::runtime::identity().clone()),
            schema_version: SCHEMA_VERSION,
            application_version: env!("CARGO_PKG_VERSION").into(),
            created_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                .min(u128::from(u64::MAX)) as u64,
            recording_id,
            segment_index,
        };
        recorder.record(0, 0, &serde_json::to_vec(&header)?, false)?;
        recorder.writer.flush()?;
        Ok(recorder)
    }

    pub(super) fn fits(&self, size: usize) -> bool {
        self.bytes + RECORD_HEADER as u64 + size as u64 + FOOTER_RESERVE <= self.limit
    }

    pub(super) fn begin_at(&mut self, at_us: u64) {
        self.last_us = at_us;
        self.last_flush_us = at_us;
    }

    pub(super) fn record(
        &mut self,
        kind: u8,
        at_us: u64,
        payload: &[u8],
        footer: bool,
    ) -> io::Result<()> {
        if payload.len() > MAX_RECORD || at_us < self.last_us {
            return Err(invalid("record size or timestamp out of range"));
        }
        let size = RECORD_HEADER as u64 + payload.len() as u64;
        if self.bytes + size + if footer { 0 } else { FOOTER_RESERVE } > self.limit {
            return Err(io::Error::new(
                io::ErrorKind::FileTooLarge,
                "capture size limit reached",
            ));
        }
        self.writer.write_all(&[kind])?;
        self.writer
            .write_all(&(payload.len() as u32).to_le_bytes())?;
        self.writer.write_all(&at_us.to_le_bytes())?;
        self.writer
            .write_all(&checksum(kind, at_us, payload).to_le_bytes())?;
        self.writer.write_all(payload)?;
        self.hash64 = hash64(self.hash64, &[kind]);
        self.hash64 = hash64(self.hash64, &(payload.len() as u32).to_le_bytes());
        self.hash64 = hash64(self.hash64, &at_us.to_le_bytes());
        self.hash64 = hash64(self.hash64, &checksum(kind, at_us, payload).to_le_bytes());
        self.hash64 = hash64(self.hash64, payload);
        self.bytes += size;
        self.last_us = at_us;
        if at_us.saturating_sub(self.last_flush_us) >= 1_000_000 {
            self.writer.flush()?;
            self.last_flush_us = at_us;
        }
        Ok(())
    }

    pub fn frame(&mut self, frame: &Frame) -> io::Result<()> {
        frame.validate().map_err(invalid)?;
        self.record(1, frame.captured_us, &serde_json::to_vec(frame)?, false)?;
        self.stats.frames += 1;
        Ok(())
    }

    pub fn datagram(&mut self, at_us: u64, bytes: &[u8]) -> io::Result<()> {
        if bytes.len() > 65_535 {
            return Err(invalid("datagram too large"));
        }
        self.record(2, at_us, bytes, false)?;
        self.stats.datagrams += 1;
        Ok(())
    }

    pub fn finish(self, dropped_inputs: u64, error: Option<String>) -> io::Result<CaptureStats> {
        self.finish_segment(dropped_inputs, error).map(|v| v.0)
    }

    pub(super) fn finish_segment(
        mut self,
        dropped_inputs: u64,
        error: Option<String>,
    ) -> io::Result<(CaptureStats, u64, String)> {
        self.stats.dropped_inputs = dropped_inputs;
        self.stats.complete = error.is_none() && dropped_inputs == 0;
        self.stats.error = error;
        self.record(3, self.last_us, &serde_json::to_vec(&self.stats)?, true)?;
        self.writer.flush()?;
        self.writer.get_ref().sync_all()?;
        Ok((self.stats, self.bytes, format!("{:016x}", self.hash64)))
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct CaptureIdentity {
    pub recorder_application_version: Option<String>,
    pub recorder_algorithm_version: Option<String>,
    pub recorder_executable_fnv1a64: Option<String>,
    pub capture_id: Option<String>,
    pub recording_path: PathBuf,
    pub manifest_path: Option<PathBuf>,
    pub started_unix_ms: Option<u64>,
    pub finalized_unix_ms: Option<u64>,
    pub source_epoch_start: Option<u64>,
    pub source_epoch_end: Option<u64>,
    pub recorder_build: Option<crate::runtime::BuildIdentity>,
}
impl CaptureIdentity {
    pub fn from_manifest(path: &Path, manifest: &SessionManifest) -> Self {
        let path = std::env::current_dir().unwrap_or_default().join(path);
        Self {
            recorder_application_version: Some(manifest.application_version.clone()),
            recorder_algorithm_version: Some(manifest.algorithm_version.clone()),
            recorder_executable_fnv1a64: Some(manifest.executable_fnv1a64.clone())
                .filter(|v| !v.is_empty()),
            capture_id: Some(manifest.recording_id.clone()),
            manifest_path: Some(manifest_path(&path)),
            recording_path: path,
            started_unix_ms: Some(manifest.created_unix_ms),
            finalized_unix_ms: manifest.finalized_unix_ms,
            recorder_build: manifest.recorder_build.clone(),
            ..Default::default()
        }
    }
}

fn hash64(previous: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(previous, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Recovery {
    pub frames: u64,
    pub datagrams: u64,
    pub truncated_tail: bool,
    pub footer: Option<CaptureStats>,
    pub missing_segments: Vec<usize>,
    pub unfinished_segments: Vec<usize>,
    pub missing_manifest: bool,
}

type Record = (u8, u64, Vec<u8>);

pub struct Replay {
    path: PathBuf,
    reader: BufReader<File>,
    pub header: CaptureHeader,
    current_header: CaptureHeader,
    pub recovery: Recovery,
    last_us: u64,
    ended: bool,
    pending: Option<Frame>,
    manifest: Option<SessionManifest>,
    segment_index: usize,
    segment_frames: u64,
    segment_datagrams: u64,
    pending_discontinuity: bool,
    pending_raw_discontinuity: bool,
    fully_scanned: bool,
}

#[derive(Clone, Debug)]
// Keep streaming frames on the stack instead of allocating a Box for every replay observation.
#[allow(clippy::large_enum_variant)]
pub enum ReplayEvent {
    Frame(Frame),
    Datagram {
        captured_us: u64,
        bytes: Vec<u8>,
        discontinuity: bool,
    },
}

fn read_record(reader: &mut impl Read, recovery: &mut Recovery) -> io::Result<Option<Record>> {
    let mut header = [0; RECORD_HEADER];
    match reader.read(&mut header[..1])? {
        0 => return Ok(None),
        1 => (),
        _ => unreachable!(),
    }
    if let Err(error) = reader.read_exact(&mut header[1..]) {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            recovery.truncated_tail = true;
            return Ok(None);
        }
        return Err(error);
    }
    let size = u32::from_le_bytes(header[1..5].try_into().unwrap()) as usize;
    if size > MAX_RECORD {
        return Err(invalid("record exceeds safety limit"));
    }
    let at_us = u64::from_le_bytes(header[5..13].try_into().unwrap());
    let hash = u32::from_le_bytes(header[13..17].try_into().unwrap());
    let mut payload = vec![0; size];
    if let Err(error) = reader.read_exact(&mut payload) {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            recovery.truncated_tail = true;
            return Ok(None);
        }
        return Err(error);
    }
    if checksum(header[0], at_us, &payload) != hash {
        return Err(invalid("record checksum mismatch"));
    }
    Ok(Some((header[0], at_us, payload)))
}

impl Replay {
    pub fn open(path: &Path) -> io::Result<Self> {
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
            let mut missing = Vec::new();
            let mut first = None;
            for segment in &manifest.segments {
                let part = sidecar.with_file_name(&segment.file);
                if part.exists() {
                    if first.is_none() {
                        first = Some((segment.index, part));
                    }
                } else {
                    missing.push(segment.index);
                }
            }
            let (index, part) = first.ok_or_else(|| invalid("no session segments available"))?;
            let mut replay = Self::open_single(&part)?;
            replay.path = sidecar;
            replay.segment_index = index;
            replay.pending_discontinuity = index != 0;
            replay.pending_raw_discontinuity = index != 0;
            replay.recovery.missing_segments = missing;
            replay.recovery.missing_manifest = false;
            replay.manifest = Some(manifest);
            replay.verify_segment(&part)?;
            return Ok(replay);
        }
        Self::open_single(path)
    }

    fn open_single(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        if file.metadata()?.len() > 1024 * 1024 * 1024 {
            return Err(invalid("capture exceeds 1 GiB import limit"));
        }
        let mut reader = BufReader::new(file);
        let mut magic = [0; 8];
        reader.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(invalid("unsupported capture format"));
        }
        let mut recovery = Recovery::default();
        let Some((0, 0, payload)) = read_record(&mut reader, &mut recovery)? else {
            return Err(invalid("missing capture header"));
        };
        let header: CaptureHeader = serde_json::from_slice(&payload)?;
        if !(1..=SCHEMA_VERSION).contains(&header.schema_version) {
            return Err(invalid("unsupported capture schema"));
        }
        if header.recording_id.is_some() != header.segment_index.is_some() {
            return Err(invalid("partial segment identity"));
        }
        recovery.missing_manifest = header.recording_id.is_some();
        let missing_prefix = header.segment_index.is_some_and(|index| index > 0);
        Ok(Self {
            path: path.into(),
            reader,
            current_header: header.clone(),
            header,
            recovery,
            last_us: 0,
            ended: false,
            pending: None,
            manifest: None,
            segment_index: 0,
            segment_frames: 0,
            segment_datagrams: 0,
            pending_discontinuity: missing_prefix,
            pending_raw_discontinuity: missing_prefix,
            fully_scanned: true,
        })
    }

    fn verify_segment(&self, path: &Path) -> io::Result<()> {
        if let Some(manifest) = &self.manifest {
            let segment = &manifest.segments[self.segment_index];
            if self.current_header.recording_id.as_ref() != Some(&manifest.recording_id)
                || self.current_header.segment_index != Some(segment.index)
                || self.current_header.application_version != manifest.application_version
                || self.current_header.recorder_build != manifest.recorder_build
            {
                return Err(invalid("session segment identity mismatch"));
            }
            if let Some(expected) = segment.bytes {
                let (bytes, hash) = file_fingerprint(path)?;
                if bytes != expected || segment.fnv1a64.as_ref() != Some(&hash) {
                    return Err(invalid("session segment integrity mismatch"));
                }
            }
        }
        Ok(())
    }

    fn advance_segment(&mut self, finished: bool) -> io::Result<bool> {
        let Some(manifest) = &self.manifest else {
            return Ok(false);
        };
        if !finished {
            self.recovery.unfinished_segments.push(self.segment_index);
            self.pending_discontinuity = true;
            self.pending_raw_discontinuity = true;
        }
        let next = (self.segment_index + 1..manifest.segments.len())
            .find(|index| !self.recovery.missing_segments.contains(index));
        let Some(index) = next else { return Ok(false) };
        if index != self.segment_index + 1 {
            self.pending_discontinuity = true;
            self.pending_raw_discontinuity = true;
        }
        let part = self.path.with_file_name(&manifest.segments[index].file);
        let segment = Self::open_single(&part)?;
        self.reader = segment.reader;
        self.current_header = segment.header;
        self.segment_index = index;
        self.segment_frames = self.recovery.frames;
        self.segment_datagrams = self.recovery.datagrams;
        self.verify_segment(&part)?;
        Ok(true)
    }

    /// One normalized frame per call: callers control pause, stepping and pacing.
    pub fn next_frame(&mut self) -> io::Result<Option<Frame>> {
        while let Some(event) = self.next_event()? {
            if let ReplayEvent::Frame(frame) = event {
                return Ok(Some(frame));
            }
        }
        Ok(None)
    }

    /// Raw replay and normalized replay deliberately consume different observations.
    pub fn next_event(&mut self) -> io::Result<Option<ReplayEvent>> {
        if let Some(frame) = self.pending.take() {
            return Ok(Some(ReplayEvent::Frame(frame)));
        }
        if self.ended {
            return Ok(None);
        }
        loop {
            let Some((kind, at_us, payload)) = read_record(&mut self.reader, &mut self.recovery)?
            else {
                if self.advance_segment(false)? {
                    continue;
                }
                self.ended = true;
                return Ok(None);
            };
            if at_us < self.last_us {
                return Err(invalid("record clock reversed"));
            }
            self.last_us = at_us;
            match kind {
                1 => {
                    let mut frame: Frame = serde_json::from_slice(&payload)?;
                    frame.validate().map_err(invalid)?;
                    if frame.captured_us != at_us {
                        return Err(invalid("frame timestamp mismatch"));
                    }
                    self.recovery.frames += 1;
                    if self.pending_discontinuity {
                        frame.discontinuity = true;
                        self.pending_discontinuity = false;
                    }
                    return Ok(Some(ReplayEvent::Frame(frame)));
                }
                2 => {
                    if payload.len() > 65_535 {
                        return Err(invalid("invalid raw datagram"));
                    }
                    self.recovery.datagrams += 1;
                    return Ok(Some(ReplayEvent::Datagram {
                        captured_us: at_us,
                        bytes: payload,
                        discontinuity: std::mem::take(&mut self.pending_raw_discontinuity),
                    }));
                }
                3 => {
                    let footer: CaptureStats = serde_json::from_slice(&payload)?;
                    if footer.frames != self.recovery.frames - self.segment_frames
                        || footer.datagrams != self.recovery.datagrams - self.segment_datagrams
                        || (footer.complete
                            && (footer.dropped_inputs != 0 || footer.error.is_some()))
                    {
                        return Err(invalid("capture counts mismatch"));
                    }
                    let mut extra = [0];
                    if self.reader.read(&mut extra)? != 0 {
                        return Err(invalid("data after capture footer"));
                    }
                    self.recovery.footer = Some(footer);
                    if self
                        .manifest
                        .as_ref()
                        .and_then(|v| v.segments[self.segment_index].stats.as_ref())
                        .is_some_and(|expected| self.recovery.footer.as_ref() != Some(expected))
                    {
                        return Err(invalid("session segment footer mismatch"));
                    }
                    if self.advance_segment(true)? {
                        continue;
                    }
                    if let Some(manifest) = &self.manifest {
                        if self.recovery.missing_segments.is_empty()
                            && self.recovery.unfinished_segments.is_empty()
                            && self.fully_scanned
                            && (manifest.stats.frames != self.recovery.frames
                                || manifest.stats.datagrams != self.recovery.datagrams)
                        {
                            return Err(invalid("session manifest counts mismatch"));
                        }
                        self.recovery.footer = Some(manifest.stats.clone());
                    }
                    self.ended = true;
                    return Ok(None);
                }
                _ => return Err(invalid("unsupported record kind")),
            }
        }
    }

    pub fn rewind(&mut self) -> io::Result<()> {
        *self = Self::open(&self.path)?;
        Ok(())
    }

    /// Positions the cursor only. Rebuild analysis from the prefix after seeking.
    pub fn seek_to_us(&mut self, target_us: u64) -> io::Result<()> {
        self.rewind()?;
        if let Some(manifest) = &self.manifest {
            let index = manifest
                .segments
                .partition_point(|segment| segment.start_us <= target_us)
                .saturating_sub(1);
            if index > self.segment_index && !self.recovery.missing_segments.contains(&index) {
                let part = self.path.with_file_name(&manifest.segments[index].file);
                let segment = Self::open_single(&part)?;
                self.reader = segment.reader;
                self.current_header = segment.header;
                self.segment_index = index;
                self.fully_scanned = false;
                self.verify_segment(&part)?;
            }
        }
        while let Some(frame) = self.next_frame()? {
            if frame.captured_us >= target_us {
                self.pending = Some(frame);
                break;
            }
        }
        Ok(())
    }

    pub fn complete(&self) -> bool {
        self.ended
            && !self.recovery.truncated_tail
            && self.fully_scanned
            && self.recovery.missing_segments.is_empty()
            && self.recovery.unfinished_segments.is_empty()
            && !self.recovery.missing_manifest
            && self.recovery.footer.as_ref().is_some_and(|v| v.complete)
    }

    pub fn session_manifest(&self) -> Option<&SessionManifest> {
        self.manifest.as_ref()
    }

    pub fn capture_identity(&self) -> CaptureIdentity {
        if let Some(manifest) = &self.manifest {
            return CaptureIdentity::from_manifest(
                &self.path.with_file_name(&manifest.segments[0].file),
                manifest,
            );
        }
        CaptureIdentity {
            recorder_application_version: self
                .header
                .recorder_build
                .as_ref()
                .map(|b| b.application_version.clone()),
            recorder_algorithm_version: self
                .header
                .recorder_build
                .as_ref()
                .map(|b| b.algorithm_version.clone()),
            recorder_executable_fnv1a64: self
                .header
                .recorder_build
                .as_ref()
                .and_then(|b| b.executable_fnv1a64.clone()),
            capture_id: self.header.recording_id.clone(),
            recording_path: std::env::current_dir().unwrap_or_default().join(&self.path),
            started_unix_ms: Some(self.header.created_unix_ms),
            recorder_build: self.header.recorder_build.clone(),
            ..Default::default()
        }
    }
}

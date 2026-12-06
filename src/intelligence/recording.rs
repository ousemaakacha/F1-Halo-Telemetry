use super::model::{Frame, SCHEMA_VERSION};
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
const FOOTER_RESERVE: u64 = 4096;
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
    pub schema_version: u32,
    pub application_version: String,
    pub created_unix_ms: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct CaptureStats {
    pub frames: u64,
    pub datagrams: u64,
    pub dropped_inputs: u64,
    pub complete: bool,
    pub error: Option<String>,
}

pub struct Recorder {
    writer: BufWriter<File>,
    limit: u64,
    bytes: u64,
    last_us: u64,
    last_flush_us: u64,
    pub stats: CaptureStats,
}

impl Recorder {
    pub fn create(path: &Path, limit: u64) -> io::Result<Self> {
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
            stats: CaptureStats::default(),
        };
        let header = CaptureHeader {
            schema_version: SCHEMA_VERSION,
            application_version: env!("CARGO_PKG_VERSION").into(),
            created_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                .min(u128::from(u64::MAX)) as u64,
        };
        recorder.record(0, 0, &serde_json::to_vec(&header)?, false)?;
        recorder.writer.flush()?;
        Ok(recorder)
    }

    fn record(&mut self, kind: u8, at_us: u64, payload: &[u8], footer: bool) -> io::Result<()> {
        if payload.len() > MAX_RECORD || at_us < self.last_us {
            return Err(invalid("record size or timestamp out of range"));
        }
        let size = RECORD_HEADER as u64 + payload.len() as u64;
        if self.bytes + size + if footer { 0 } else { FOOTER_RESERVE } > self.limit {
            return Err(io::Error::other("capture size limit reached"));
        }
        self.writer.write_all(&[kind])?;
        self.writer
            .write_all(&(payload.len() as u32).to_le_bytes())?;
        self.writer.write_all(&at_us.to_le_bytes())?;
        self.writer
            .write_all(&checksum(kind, at_us, payload).to_le_bytes())?;
        self.writer.write_all(payload)?;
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

    pub fn finish(
        mut self,
        dropped_inputs: u64,
        error: Option<String>,
    ) -> io::Result<CaptureStats> {
        self.stats.dropped_inputs = dropped_inputs;
        self.stats.complete = error.is_none() && dropped_inputs == 0;
        self.stats.error = error;
        self.record(3, self.last_us, &serde_json::to_vec(&self.stats)?, true)?;
        self.writer.flush()?;
        self.writer.get_ref().sync_all()?;
        Ok(self.stats)
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Recovery {
    pub frames: u64,
    pub datagrams: u64,
    pub truncated_tail: bool,
    pub footer: Option<CaptureStats>,
}

type Record = (u8, u64, Vec<u8>);

pub struct Replay {
    path: PathBuf,
    reader: BufReader<File>,
    pub header: CaptureHeader,
    pub recovery: Recovery,
    last_us: u64,
    ended: bool,
    pending: Option<Frame>,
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
        if header.schema_version != SCHEMA_VERSION {
            return Err(invalid("unsupported capture schema"));
        }
        Ok(Self {
            path: path.into(),
            reader,
            header,
            recovery,
            last_us: 0,
            ended: false,
            pending: None,
        })
    }

    /// One normalized frame per call: callers control pause, stepping and pacing.
    pub fn next_frame(&mut self) -> io::Result<Option<Frame>> {
        if let Some(frame) = self.pending.take() {
            return Ok(Some(frame));
        }
        if self.ended {
            return Ok(None);
        }
        loop {
            let Some((kind, at_us, payload)) = read_record(&mut self.reader, &mut self.recovery)?
            else {
                self.ended = true;
                return Ok(None);
            };
            if at_us < self.last_us {
                return Err(invalid("record clock reversed"));
            }
            self.last_us = at_us;
            match kind {
                1 => {
                    let frame: Frame = serde_json::from_slice(&payload)?;
                    frame.validate().map_err(invalid)?;
                    if frame.captured_us != at_us {
                        return Err(invalid("frame timestamp mismatch"));
                    }
                    self.recovery.frames += 1;
                    return Ok(Some(frame));
                }
                2 => {
                    if payload.len() > 65_535 {
                        return Err(invalid("invalid raw datagram"));
                    }
                    self.recovery.datagrams += 1;
                }
                3 => {
                    let footer: CaptureStats = serde_json::from_slice(&payload)?;
                    if footer.frames != self.recovery.frames
                        || footer.datagrams != self.recovery.datagrams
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
            && self.recovery.footer.as_ref().is_some_and(|v| v.complete)
    }
}

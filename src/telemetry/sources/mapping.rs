//! The only unsafe reader code. No game-process handles or writable mappings.
use super::FeedStatus;
use super::reader_diagnostics::{ReadFailure, ReadRejection, ReaderDiagnostics};
#[cfg(windows)]
use super::swofty::u64_at;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::{
    Win32::{
        Foundation::{CloseHandle, GetLastError, HANDLE},
        System::Memory::*,
    },
    core::PCWSTR,
};

#[cfg(windows)]
struct Mapping {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    size: usize,
}

#[cfg(windows)]
impl Mapping {
    fn open(name: &str, size: usize) -> Result<Self, (i32, ReadFailure)> {
        let name: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: NUL-terminated name lives across the call; request read access only.
        let handle = unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())) }
            .map_err(|e| {
                let code = e.code().0 & 0xffff;
                (
                    code,
                    if code == 2 {
                        ReadFailure::MappingNotFound
                    } else {
                        ReadFailure::MappingOpenFailed
                    },
                )
            })?;
        // SAFETY: Map exactly the validated ABI capacity, never a speculative pointer.
        // Windows fails the call when the section is smaller than this view.
        let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, size) };
        if view.Value.is_null() {
            let error = unsafe { GetLastError().0 as i32 };
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err((error, ReadFailure::MappingViewFailed));
        }
        Ok(Self { handle, view, size })
    }

    fn copy(&self, out: &mut [u8]) -> Result<(), ReadFailure> {
        self.copy_checked(out, || {})
    }

    fn copy_checked(
        &self,
        out: &mut [u8],
        mut before_verify: impl FnMut(),
    ) -> Result<(), ReadFailure> {
        use std::sync::atomic::{AtomicU64, Ordering, fence};
        assert_eq!(out.len(), self.size);
        assert!(self.size >= 24);
        // SAFETY: section views are page-aligned and held until Drop. seq is aligned
        // at byte 8. The external writer's documented seqlock brackets every write.
        // Volatile byte loads cannot be elided or widened beyond the mapped extent.
        // No references to the concurrently written body are ever constructed.
        unsafe {
            let base = self.view.Value.cast::<u8>();
            let seq = &*base.add(8).cast::<AtomicU64>();
            let mut inconsistent = false;
            for _ in 0..4 {
                let before = seq.load(Ordering::Acquire);
                if before & 1 != 0 {
                    continue;
                }
                for (i, byte) in out.iter_mut().enumerate() {
                    *byte = base.add(i).read_volatile();
                }
                before_verify();
                fence(Ordering::SeqCst);
                if before == seq.load(Ordering::Acquire) && u64_at(out, 8) == before {
                    return Ok(());
                }
                inconsistent = true;
            }
            Err(if inconsistent {
                ReadFailure::SnapshotInconsistent
            } else {
                ReadFailure::SnapshotBusy
            })
        }
    }
}

#[cfg(windows)]
impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: both resources were created together, remain owned by this object,
        // and no pointer or view escapes it. Unmap before closing the section handle.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

pub(super) struct FeedReader {
    #[cfg(windows)]
    mapping: Option<Mapping>,
    name: &'static str,
    buffer: Vec<u8>,
    next_open: Instant,
    last_progress: Instant,
    sequence: Option<u64>,
    pub status: FeedStatus,
    pub error: i32,
    pub(super) diagnostics: ReaderDiagnostics,
    start: Instant,
}

impl FeedReader {
    pub fn new(name: &'static str, size: usize, now: Instant) -> Self {
        Self {
            #[cfg(windows)]
            mapping: None,
            name,
            buffer: vec![0; size],
            next_open: now,
            last_progress: now,
            sequence: None,
            status: FeedStatus::Missing,
            error: 0,
            diagnostics: ReaderDiagnostics {
                expected_envelope_version: if size == super::swofty::OFFICIAL_SIZE {
                    2
                } else {
                    1
                },
                expected_bytes: size,
                supported_struct_version_max: if size == super::swofty::OFFICIAL_SIZE {
                    2
                } else {
                    super::swofty::SUPPORTED_LIVE_VERSION_MAX
                },
                ..Default::default()
            },
            start: now,
        }
    }

    pub fn reject(&mut self, status: FeedStatus, reason: ReadRejection, now: Instant) {
        self.failure(reason, now);
        self.diagnostics.last_validation_failure = Some(reason);
        self.status = status;
        #[cfg(windows)]
        {
            self.mapping = None;
        }
        // ABI mismatches persist across frames; still reopen periodically to discover a new publisher.
        self.next_open = now
            + Duration::from_secs(if status == FeedStatus::Incompatible {
                10
            } else {
                1
            });
        self.sequence = None;
    }

    pub(super) fn failure(&mut self, reason: ReadRejection, now: Instant) {
        self.diagnostics.rejected_reads += 1;
        self.diagnostics.rejection_counts[reason.reason as usize] += 1;
        self.diagnostics.last_rejected_us = Some(self.micros(now));
        self.diagnostics.last_rejection = Some(reason);
    }
    fn micros(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.start)
            .as_micros()
            .min(u128::from(u64::MAX)) as u64
    }
    pub(super) fn validated(&mut self, now: Instant) {
        self.diagnostics.validated_snapshots += 1;
        self.diagnostics.last_validated_us = Some(self.micros(now));
    }
    pub(super) fn accepted_frame(&mut self, now: Instant) {
        self.diagnostics.last_accepted_frame_us = Some(self.micros(now));
    }
    pub(super) fn diagnostics(&self, now: Instant) -> ReaderDiagnostics {
        let mut result = self.diagnostics;
        #[cfg(windows)]
        if self.mapping.is_none() && now < self.next_open {
            result.retry_in_us = Some(
                self.next_open
                    .saturating_duration_since(now)
                    .as_micros()
                    .min(u128::from(u64::MAX)) as u64,
            );
        }
        result.age_since_validated_us = result
            .last_validated_us
            .map(|us| self.micros(now).saturating_sub(us));
        result.age_since_accepted_frame_us = result
            .last_accepted_frame_us
            .map(|us| self.micros(now).saturating_sub(us));
        result
    }

    pub fn poll(&mut self, now: Instant) -> Option<&[u8]> {
        #[cfg(not(windows))]
        {
            let _ = (
                now,
                self.name,
                &self.buffer,
                self.next_open,
                self.last_progress,
                self.sequence,
                self.error,
            );
            None
        }
        #[cfg(windows)]
        {
            if self.mapping.is_none() {
                if now < self.next_open {
                    return None;
                }
                self.next_open = now + Duration::from_secs(1);
                self.diagnostics.open_attempts += 1;
                match Mapping::open(self.name, self.buffer.len()) {
                    Ok(mapping) => {
                        if self.diagnostics.successful_opens > 0 {
                            self.diagnostics.reconnections += 1;
                        }
                        self.diagnostics.successful_opens += 1;
                        self.mapping = Some(mapping);
                        self.last_progress = now;
                        self.sequence = None;
                        self.error = 0;
                    }
                    Err((error, reason)) => {
                        self.failure(ReadRejection::condition(reason), now);
                        self.error = error;
                        if !matches!(
                            self.status,
                            FeedStatus::Stale | FeedStatus::Incompatible | FeedStatus::Invalid
                        ) {
                            self.status = if error == 2 {
                                FeedStatus::Missing
                            } else {
                                FeedStatus::MappingError
                            };
                        }
                        return None;
                    }
                }
            }
            let coherent = self.mapping.as_ref().unwrap().copy(&mut self.buffer);
            match coherent {
                Ok(()) => {
                    let seq = u64_at(&self.buffer, 8);
                    if self.sequence != Some(seq) {
                        self.diagnostics.coherent_changed_snapshots += 1;
                        self.diagnostics.observed_envelope_version =
                            Some(u32::from_le_bytes(self.buffer[..4].try_into().unwrap()));
                        self.diagnostics.header_declared_bytes =
                            Some(u32::from_le_bytes(self.buffer[4..8].try_into().unwrap()));
                        let offset = if self.buffer.len() == super::swofty::OFFICIAL_SIZE {
                            24
                        } else {
                            40
                        };
                        self.diagnostics.observed_struct_version = self
                            .buffer
                            .get(offset..offset + 4)
                            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()));
                        self.sequence = Some(seq);
                        self.last_progress = now;
                        self.status = FeedStatus::Ready;
                        return Some(&self.buffer);
                    }
                    self.diagnostics.duplicate_snapshots += 1;
                }
                Err(reason) => {
                    self.status = FeedStatus::Busy;
                    self.diagnostics.busy_reads += u64::from(reason == ReadFailure::SnapshotBusy);
                    self.diagnostics.inconsistent_reads +=
                        u64::from(reason == ReadFailure::SnapshotInconsistent);
                    self.failure(ReadRejection::condition(reason), now);
                }
            }
            if now.saturating_duration_since(self.last_progress) > super::super::state::FAST_TTL {
                self.reject(
                    FeedStatus::Stale,
                    ReadRejection::condition(ReadFailure::StaleSnapshot),
                    now,
                );
            }
            None
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::Win32::Foundation::INVALID_HANDLE_VALUE;

    #[test]
    fn reads_seqlock_rejects_busy_and_reopens_a_restarted_mapping() {
        let name = format!("Local\\F1HaloMappingTest-{}", std::process::id());
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let now = Instant::now();
        unsafe {
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                24,
                PCWSTR(wide.as_ptr()),
            )
            .unwrap();
            let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, 24);
            let p = view.Value.cast::<u64>();
            p.add(1).write_volatile(2);
            p.add(2).write_volatile(42);
            let map = Mapping::open(&name, 24).unwrap();
            let mut out = [0; 24];
            assert!(map.copy(&mut out).is_ok());
            assert_eq!(u64_at(&out, 16), 42);
            p.add(1).write_volatile(3);
            assert_eq!(map.copy(&mut out), Err(ReadFailure::SnapshotBusy));
            p.add(1).write_volatile(4);
            assert_eq!(
                map.copy_checked(&mut out, || {
                    // Force the publisher to advance between copying and verifying, on this owned test mapping.
                    let current = p.add(1).read_volatile();
                    p.add(1).write_volatile(current + 2);
                }),
                Err(ReadFailure::SnapshotInconsistent)
            );
            drop(map);
            UnmapViewOfFile(view).unwrap();
            CloseHandle(handle).unwrap();
            assert!(Mapping::open(&name, 24).is_err());
        }
        let mut reader = FeedReader::new(OFFICIAL_TEST_NAME, 24, now);
        assert!(reader.poll(now).is_none());
        reader.reject(
            FeedStatus::Incompatible,
            ReadRejection::condition(ReadFailure::UnsupportedEnvelopeVersion),
            now,
        );
        assert!(reader.poll(now + Duration::from_millis(10)).is_none());
        assert_eq!(reader.status, FeedStatus::Incompatible);
    }
    const OFFICIAL_TEST_NAME: &str = "Local\\F1HaloMappingTestAbsent";

    #[test]
    fn persistent_abi_mismatch_waits_ten_seconds_then_discovers_restarted_provider() {
        let name: &'static str =
            Box::leak(format!("Local\\F1HaloAbiRetryTest-{}", std::process::id()).into_boxed_str());
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let now = Instant::now();
        let fixture = include_bytes!("../../../tests/fixtures/swofty-live-v1-sdk10.bin");
        unsafe {
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                fixture.len() as u32,
                PCWSTR(wide.as_ptr()),
            )
            .unwrap();
            assert_ne!(
                GetLastError(),
                windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            );
            let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, fixture.len());
            assert!(!view.Value.is_null());
            let mut future = *fixture;
            future[40..44].copy_from_slice(&11u32.to_le_bytes());
            std::ptr::copy_nonoverlapping(future.as_ptr(), view.Value.cast::<u8>(), future.len());
            let mut reader = FeedReader::new(name, fixture.len(), now);
            let reason = super::super::swofty::explain(reader.poll(now).unwrap(), fixture.len(), 1)
                .unwrap_err();
            assert_eq!(reason.reason, ReadFailure::UnsupportedStructVersion);
            reader.reject(FeedStatus::Incompatible, reason, now);
            for tick in 1..100 {
                assert!(
                    reader
                        .poll(now + Duration::from_millis(tick * 100))
                        .is_none()
                );
            }
            assert_eq!(reader.diagnostics.open_attempts, 1);
            assert_eq!(
                reader.diagnostics(now + Duration::from_secs(1)).retry_in_us,
                Some(9_000_000)
            );
            // The incompatible reader released its handle, so the replacement is a new object.
            UnmapViewOfFile(view).unwrap();
            CloseHandle(handle).unwrap();
            let replacement = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                fixture.len() as u32,
                PCWSTR(wide.as_ptr()),
            )
            .unwrap();
            assert_ne!(
                GetLastError(),
                windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            );
            let view = MapViewOfFile(replacement, FILE_MAP_WRITE, 0, 0, fixture.len());
            assert!(!view.Value.is_null());
            std::ptr::copy_nonoverlapping(fixture.as_ptr(), view.Value.cast::<u8>(), fixture.len());
            let resumed = now + Duration::from_secs(10);
            assert!(super::super::swofty::parse_live(reader.poll(resumed).unwrap()).is_ok());
            assert_eq!(reader.diagnostics.open_attempts, 2);
            assert_eq!(reader.diagnostics.reconnections, 1);
            assert_eq!(reader.diagnostics(resumed).retry_in_us, None);
            drop(reader);
            UnmapViewOfFile(view).unwrap();
            CloseHandle(replacement).unwrap();
        }
    }

    #[test]
    fn invalid_initializing_and_stale_mappings_recover_with_bounded_reopens() {
        let name: &'static str = Box::leak(
            format!("Local\\F1HaloReaderRecovery-{}", std::process::id()).into_boxed_str(),
        );
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let now = Instant::now();
        let fixture = include_bytes!("../../../tests/fixtures/swofty-live-v1-sdk9.bin");
        unsafe {
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                fixture.len() as u32,
                PCWSTR(wide.as_ptr()),
            )
            .unwrap();
            assert_ne!(
                GetLastError(),
                windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            );
            let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, fixture.len());
            assert!(!view.Value.is_null());
            let base = view.Value.cast::<u8>();
            let mut reader = FeedReader::new(name, fixture.len(), now);
            let zeros = reader.poll(now).unwrap();
            let reason = super::super::swofty::explain(zeros, fixture.len(), 1).unwrap_err();
            assert_eq!(reason.reason, ReadFailure::HeaderNotInitialized);
            reader.reject(FeedStatus::Initializing, reason, now);
            assert!(reader.poll(now + Duration::from_millis(900)).is_none());
            assert_eq!(reader.diagnostics.open_attempts, 1);
            std::ptr::copy_nonoverlapping(fixture.as_ptr(), base, fixture.len());
            assert!(
                super::super::swofty::parse_live(
                    reader.poll(now + Duration::from_secs(1)).unwrap()
                )
                .is_ok()
            );
            reader.validated(now + Duration::from_secs(1));
            assert_eq!(reader.diagnostics.reconnections, 1);
            assert!(reader.poll(now + Duration::from_millis(1600)).is_none());
            assert_eq!(reader.status, FeedStatus::Stale);
            UnmapViewOfFile(view).unwrap();
            CloseHandle(handle).unwrap();
            let replacement = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                fixture.len() as u32,
                PCWSTR(wide.as_ptr()),
            )
            .unwrap();
            assert_ne!(
                GetLastError(),
                windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            );
            let view = MapViewOfFile(replacement, FILE_MAP_WRITE, 0, 0, fixture.len());
            std::ptr::copy_nonoverlapping(fixture.as_ptr(), view.Value.cast::<u8>(), fixture.len());
            assert!(reader.poll(now + Duration::from_millis(2500)).is_none());
            assert!(reader.poll(now + Duration::from_millis(2600)).is_some());
            assert_eq!(reader.diagnostics.successful_opens, 3);
            drop(reader);
            UnmapViewOfFile(view).unwrap();
            CloseHandle(replacement).unwrap();
        }
    }
}

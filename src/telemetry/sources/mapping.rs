//! The only unsafe reader code. No game-process handles or writable mappings.
use super::FeedStatus;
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
    fn open(name: &str, size: usize) -> Result<Self, i32> {
        let name: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: NUL-terminated name lives across the call; request read access only.
        let handle = unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())) }
            .map_err(|e| e.code().0 & 0xffff)?;
        // SAFETY: Map exactly the validated ABI capacity, never a speculative pointer.
        // Windows fails the call when the section is smaller than this view.
        let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, size) };
        if view.Value.is_null() {
            let error = unsafe { GetLastError().0 as i32 };
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err(error);
        }
        Ok(Self { handle, view, size })
    }

    fn copy(&self, out: &mut [u8]) -> bool {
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
            for _ in 0..4 {
                let before = seq.load(Ordering::Acquire);
                if before & 1 != 0 {
                    continue;
                }
                for (i, byte) in out.iter_mut().enumerate() {
                    *byte = base.add(i).read_volatile();
                }
                fence(Ordering::SeqCst);
                if before == seq.load(Ordering::Acquire) && u64_at(out, 8) == before {
                    return true;
                }
            }
        }
        false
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
        }
    }

    pub fn reject(&mut self, status: FeedStatus, now: Instant) {
        self.status = status;
        #[cfg(windows)]
        {
            self.mapping = None;
        }
        self.next_open = now + Duration::from_secs(1);
        self.sequence = None;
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
                match Mapping::open(self.name, self.buffer.len()) {
                    Ok(mapping) => {
                        self.mapping = Some(mapping);
                        self.last_progress = now;
                        self.sequence = None;
                        self.error = 0;
                    }
                    Err(error) => {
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
            if coherent {
                let seq = u64_at(&self.buffer, 8);
                if self.sequence != Some(seq) {
                    self.sequence = Some(seq);
                    self.last_progress = now;
                    self.status = FeedStatus::Ready;
                    return Some(&self.buffer);
                }
            } else {
                self.status = FeedStatus::Busy;
            }
            if now.saturating_duration_since(self.last_progress) > super::super::state::FAST_TTL {
                self.reject(FeedStatus::Stale, now);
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
            assert!(map.copy(&mut out));
            assert_eq!(u64_at(&out, 16), 42);
            p.add(1).write_volatile(3);
            assert!(!map.copy(&mut out));
            drop(map);
            UnmapViewOfFile(view).unwrap();
            CloseHandle(handle).unwrap();
            assert!(Mapping::open(&name, 24).is_err());
        }
        let mut reader = FeedReader::new(OFFICIAL_TEST_NAME, 24, now);
        assert!(reader.poll(now).is_none());
        reader.reject(FeedStatus::Incompatible, now);
        assert!(reader.poll(now + Duration::from_millis(10)).is_none());
        assert_eq!(reader.status, FeedStatus::Incompatible);
    }
    const OFFICIAL_TEST_NAME: &str = "Local\\F1HaloMappingTestAbsent";
}

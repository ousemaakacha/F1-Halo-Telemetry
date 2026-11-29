use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
};
use windows::{
    Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC},
    core::PCWSTR,
};

pub struct RadarAudio {
    sender: Option<SyncSender<()>>,
    volume: Arc<AtomicU32>,
    worker: Option<JoinHandle<()>>,
    failed: Arc<AtomicU32>,
}

impl RadarAudio {
    pub fn new() -> Result<Self, String> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let volume = Arc::new(AtomicU32::new(0));
        let failed = Arc::new(AtomicU32::new(0));
        let (level, error) = (volume.clone(), failed.clone());
        let worker = thread::Builder::new()
            .name("radar-audio".into())
            .spawn(move || {
                while receiver.recv().is_ok() {
                    let volume = f32::from_bits(level.load(Ordering::Relaxed));
                    if volume <= 0.0 {
                        continue;
                    }
                    let wav = chime(volume);
                    // SND_SYNC retains the in-memory WAV only on this worker, for 100 ms.
                    let ok = unsafe {
                        PlaySoundW(
                            PCWSTR(wav.as_ptr().cast()),
                            None,
                            SND_MEMORY | SND_SYNC | SND_NODEFAULT,
                        )
                    };
                    error.store(u32::from(!ok.as_bool()), Ordering::Relaxed);
                }
            })
            .map_err(|e| format!("Radar audio worker: {e}"))?;
        Ok(Self {
            sender: Some(sender),
            volume,
            worker: Some(worker),
            failed,
        })
    }

    pub fn volume(&self, percent: f32) {
        self.volume.store(
            (percent.clamp(0.0, 100.0) / 100.0).to_bits(),
            Ordering::Relaxed,
        );
    }

    pub fn play(&self) {
        if let Some(sender) = &self.sender {
            let _ = sender.try_send(());
        }
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed) != 0
    }
}

impl Drop for RadarAudio {
    fn drop(&mut self) {
        self.volume(0.0);
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn chime(volume: f32) -> Vec<u16> {
    const RATE: u32 = 22050;
    const SAMPLES: usize = 2205;
    let mut bytes = Vec::with_capacity(44 + SAMPLES * 2);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + SAMPLES as u32 * 2).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(b"\x02\0\x10\0data");
    bytes.extend_from_slice(&(SAMPLES as u32 * 2).to_le_bytes());
    for i in 0..SAMPLES {
        let t = i as f32 / RATE as f32;
        let envelope = (t / 0.012).min(1.0) * ((0.1 - t) / 0.035).clamp(0.0, 1.0);
        let sample = ((t * 660.0 * std::f32::consts::TAU).sin()
            * envelope
            * volume
            * 0.35
            * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    // Keep the PCWSTR passed to WinMM naturally aligned while it reads the binary WAV.
    bytes
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cue_is_valid_short_pcm_and_volume_only_scales_its_samples() {
        let bytes = |level| {
            chime(level)
                .into_iter()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>()
        };
        let full = bytes(1.0);
        let quiet = bytes(0.15);
        let muted = bytes(0.0);
        assert_eq!(&full[..4], b"RIFF");
        assert_eq!(&full[8..16], b"WAVEfmt ");
        assert_eq!(&full[36..40], b"data");
        assert_eq!(full.len(), 44 + 2205 * 2);
        assert_eq!(&quiet[..44], &full[..44]);
        assert!(muted[44..].iter().all(|b| *b == 0));
        let peak = |b: &[u8]| {
            b[44..]
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
                .max()
                .unwrap()
        };
        assert!(peak(&quiet) < peak(&full) / 6);
        assert_eq!(&full[44..46], &[0, 0]);
    }
}

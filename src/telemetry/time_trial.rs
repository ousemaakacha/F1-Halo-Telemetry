use super::{LapData, LapHistory, LapTiming, Snapshot, state::FAST_TTL};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};

const MAX_SAMPLES: usize = 65_536;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TimeTrialReading {
    pub current_ms: u32,
    pub invalid: bool,
    pub sectors_ms: [Option<u32>; 3],
    pub sector_deltas_ms: [Option<i64>; 3],
    pub delta_ms: Option<i64>,
    pub reference_ms: Option<u32>,
    pub session_best_ms: Option<u32>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct Sample {
    distance_m: f32,
    millis: u32,
}

#[derive(Clone, Default, Deserialize, Serialize)]
struct RecordedLap {
    number: u8,
    samples: Vec<Sample>,
    complete: bool,
    invalid: bool,
    total_ms: u32,
    sectors_ms: [Option<u32>; 3],
}

impl RecordedLap {
    fn valid_reference(&self, track_length_m: u16) -> bool {
        let Some(first) = self.samples.first() else {
            return false;
        };
        let Some(last) = self.samples.last() else {
            return false;
        };
        self.complete
            && !self.invalid
            && self.total_ms > 0
            && (2..=MAX_SAMPLES + 1).contains(&self.samples.len())
            && first.distance_m == 0.0
            && first.millis == 0
            && last.distance_m == f32::from(track_length_m)
            && last.millis == self.total_ms
            && self.sectors_ms.into_iter().try_fold(0u32, |total, sector| {
                total.checked_add(sector.filter(|&time| time > 0)?)
            }) == Some(self.total_ms)
            && self.samples.iter().all(|sample| {
                sample.distance_m.is_finite()
                    && (0.0..=f32::from(track_length_m)).contains(&sample.distance_m)
                    && sample.millis <= self.total_ms
            })
            && self.samples.windows(2).all(|pair| {
                pair[0].distance_m <= pair[1].distance_m && pair[0].millis <= pair[1].millis
            })
    }

    fn time_at(&self, distance: f32) -> Option<i64> {
        let upper = self.samples.partition_point(|p| p.distance_m < distance);
        let right = self.samples.get(upper)?;
        if right.distance_m == distance {
            return Some(i64::from(right.millis));
        }
        let left = self.samples.get(upper.checked_sub(1)?)?;
        let fraction =
            f64::from(distance - left.distance_m) / f64::from(right.distance_m - left.distance_m);
        Some(
            (f64::from(left.millis) + fraction * f64::from(right.millis - left.millis)).round()
                as i64,
        )
    }
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
struct ReferenceKey {
    format: u16,
    game_year: u8,
    track_id: i8,
    track_length_m: u16,
    swofty_id: u32,
    swofty_key: Option<String>,
    formula: u8,
    team_id: u16,
    visual_compound: u8,
}

impl ReferenceKey {
    fn from_snapshot(snapshot: &Snapshot) -> Option<Self> {
        let header = snapshot.header?;
        let session = snapshot.session?.value;
        let player = usize::from(header.player);
        let team_id = *snapshot.driver_names?.value.team_ids.get(player)?;
        let visual_compound = *snapshot.status?.value.visual_compounds.get(player)?;
        if session.session_type != 18
            || session.track_length_m == 0
            || (session.track_id < 0 && snapshot.swofty_track.is_none())
            || team_id == u16::MAX
            || visual_compound == 0
        {
            return None;
        }
        Some(Self {
            format: header.format,
            game_year: header.game_year,
            track_id: session.track_id,
            track_length_m: session.track_length_m,
            swofty_id: snapshot.swofty_track.map_or(0, |track| track.id),
            swofty_key: snapshot
                .swofty_track
                .and_then(|track| track.key().map(str::to_owned)),
            formula: session.formula,
            team_id,
            visual_compound,
        })
    }

    fn path(&self, directory: &Path) -> PathBuf {
        let track_key = self
            .swofty_key
            .as_deref()
            .unwrap_or("")
            .bytes()
            .fold(0xcbf29ce484222325u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
            });
        directory.join(format!(
            "{}-{}-{}-{}-{}-{track_key:016x}-{}-{}-{}.json",
            self.format,
            self.game_year,
            self.track_id,
            self.track_length_m,
            self.swofty_id,
            self.formula,
            self.team_id,
            self.visual_compound,
        ))
    }
}

#[derive(Deserialize, Serialize)]
struct SavedReference {
    version: u8,
    key: ReferenceKey,
    lap: RecordedLap,
}

#[derive(Default)]
pub(crate) struct TimeTrialTracker {
    current: RecordedLap,
    best: Option<RecordedLap>,
    previous_best: Option<RecordedLap>,
    reference: Option<RecordedLap>,
    session_best_ms: Option<u32>,
    previous: Option<(u8, LapTiming, Instant)>,
    history_aligned: bool,
    reference_directory: Option<PathBuf>,
    reference_key: Option<ReferenceKey>,
    saved_best: Option<RecordedLap>,
    previous_saved_best: Option<RecordedLap>,
    pub reference_error: bool,
}

impl TimeTrialTracker {
    pub fn with_references(directory: PathBuf) -> Self {
        Self {
            reference_directory: Some(directory),
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        let reference_directory = self.reference_directory.take();
        *self = Self {
            reference_directory,
            ..Self::default()
        };
    }

    pub fn context(&mut self, snapshot: &Snapshot) {
        let Some(directory) = self.reference_directory.as_ref() else {
            return;
        };
        let Some(key) = ReferenceKey::from_snapshot(snapshot) else {
            return;
        };
        if self.reference_key.as_ref() == Some(&key) {
            return;
        }
        let loaded = Self::load_reference(&key.path(directory), &key);
        if self.reference_key.is_some() {
            self.reset();
        }
        match loaded {
            Ok(lap) => self.saved_best = lap,
            Err(_) => self.reference_error = true,
        }
        self.reference_key = Some(key);
        if self.reference.is_none() {
            self.reference = self.best_reference();
        }
    }

    fn load_reference(path: &Path, key: &ReferenceKey) -> io::Result<Option<RecordedLap>> {
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if metadata.len() > 8 * 1024 * 1024 {
            return Err(io::Error::other("TT reference file is too large"));
        }
        let mut saved: SavedReference = serde_json::from_slice(&fs::read(path)?)?;
        if saved.version != 1 || saved.key != *key || !saved.lap.valid_reference(key.track_length_m)
        {
            return Err(io::Error::other("Invalid TT reference"));
        }
        // Archived laps belong to another session and cannot be contradicted by its history indices.
        saved.lap.number = 0;
        Ok(Some(saved.lap))
    }

    fn write_reference(&self, lap: Option<&RecordedLap>) -> io::Result<()> {
        let (Some(directory), Some(key)) = (&self.reference_directory, &self.reference_key) else {
            return Ok(());
        };
        let path = key.path(directory);
        let Some(lap) = lap else {
            return match fs::remove_file(path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                result => result,
            };
        };
        let saved = SavedReference {
            version: 1,
            key: key.clone(),
            lap: lap.clone(),
        };
        fs::create_dir_all(directory)?;
        let temp = path.with_extension("json.tmp");
        let mut file = fs::File::create(&temp)?;
        file.write_all(&serde_json::to_vec(&saved)?)?;
        file.sync_all()?;
        drop(file);
        crate::settings::replace_file(&temp, &path)
    }

    fn save_reference(&mut self, history: LapHistory, history_best: Option<u32>) {
        let Some(best) = self.best.as_ref() else {
            return;
        };
        if self.reference_key.is_none()
            || best.number > history.completed_laps
            || history_best != Some(best.total_ms)
            || self
                .saved_best
                .as_ref()
                .is_some_and(|saved| saved.total_ms <= best.total_ms)
        {
            return;
        }
        let result = self.write_reference(Some(best));
        self.reference_error = result.is_err();
        if result.is_ok() {
            self.previous_saved_best = self.saved_best.replace(best.clone());
        }
    }

    fn best_reference(&self) -> Option<RecordedLap> {
        // Only a valid trace recorded in this session can drive its live delta.
        self.best.clone()
    }

    pub fn interrupt(&mut self) {
        // TT can keep the UDP lap number fixed; preserve its history index across interruptions.
        self.current = RecordedLap {
            number: self.current.number,
            ..RecordedLap::default()
        };
        self.reference = None;
        self.previous = None;
    }

    pub fn history(&mut self, history: LapHistory) {
        if !self.history_aligned
            && history.completed_laps > 0
            && self
                .previous
                .is_none_or(|(_, timing, _)| history.last_lap_ms == Some(timing.last_ms))
        {
            // TT can keep lap number 1 when joining a session with completed laps.
            let offset = history
                .completed_laps
                .saturating_add(1)
                .saturating_sub(self.current.number);
            for lap in std::iter::once(&mut self.current)
                .chain(self.best.iter_mut())
                .chain(self.previous_best.iter_mut())
                .chain(self.reference.iter_mut().filter(|lap| lap.number > 0))
                .chain(self.saved_best.iter_mut().filter(|lap| lap.number > 0))
                .chain(
                    self.previous_saved_best
                        .iter_mut()
                        .filter(|lap| lap.number > 0),
                )
            {
                lap.number = lap.number.saturating_add(offset);
            }
            self.history_aligned = true;
        }
        let history_best = [history.best_before_last_ms, history.last_lap_ms]
            .into_iter()
            .flatten()
            .min();
        // History can invalidate a finish whose final invalidation packet was lost.
        let history_in_range = self.history_aligned || history.completed_laps < self.current.number;
        let contradicted = |lap: &RecordedLap| {
            history_in_range
                && lap.number > 0
                && lap.number <= history.completed_laps
                && ((lap.number == history.completed_laps
                    && history.last_lap_ms != Some(lap.total_ms))
                    || history_best.is_none_or(|best| lap.total_ms < best))
        };
        if self.best.as_ref().is_some_and(contradicted) {
            self.best = self.previous_best.take().filter(|lap| !contradicted(lap));
        }
        if self.reference.as_ref().is_some_and(contradicted) {
            // Do not substitute another lap in the middle of the current lap.
            self.reference = None;
        }
        if self.saved_best.as_ref().is_some_and(contradicted) {
            self.saved_best = self
                .previous_saved_best
                .take()
                .filter(|lap| !contradicted(lap));
            self.reference_error = self.write_reference(self.saved_best.as_ref()).is_err();
        }
        self.session_best_ms = [history_best, self.best.as_ref().map(|lap| lap.total_ms)]
            .into_iter()
            .flatten()
            .min();
        self.save_reference(history, history_best);
    }

    pub fn update(
        &mut self,
        lap: LapData,
        track_length_m: u16,
        now: Instant,
    ) -> Option<TimeTrialReading> {
        let Some(timing) = lap.timing else {
            self.interrupt();
            return None;
        };
        if lap.current_lap == 0 || lap.result_status != 2 || !(1..=4).contains(&lap.driver_status) {
            self.interrupt();
            return None;
        }
        if self
            .previous
            .is_some_and(|(_, _, received)| now.saturating_duration_since(received) > FAST_TTL)
        {
            self.interrupt();
        }
        let crossed_line = self.previous.is_some_and(|(number, old, _)| {
            old.sector == 2
                && timing.sector == 0
                && timing.current_ms < old.current_ms
                && timing.distance_m < old.distance_m
                && timing.last_ms >= old.current_ms
                && (lap.current_lap == number || lap.current_lap == number.saturating_add(1))
        });
        let started = self.previous.is_some_and(|(_, old, _)| {
            old.distance_m < 0.0 && timing.distance_m >= 0.0 && timing.sector == 0
        });
        let new_lap = self.previous.is_none_or(|(number, old, _)| {
            // The UDP lap counter can advance before or after the timing line.
            (number != lap.current_lap
                && (lap.current_lap < number || lap.current_lap > self.current.number)
                && !(old.sector == 2
                    && timing.sector == 2
                    && lap.current_lap == number.saturating_add(1)))
                || timing.current_ms < old.current_ms
                || started
                || crossed_line
        });
        if new_lap {
            let number = if crossed_line {
                self.current.number.saturating_add(1).max(lap.current_lap)
            } else {
                self.current.number.max(lap.current_lap)
            };
            if crossed_line {
                self.finish(timing.last_ms, track_length_m);
            }
            self.current = RecordedLap {
                number,
                complete: crossed_line
                    || started
                    || (timing.current_ms == 0 && timing.distance_m == 0.0),
                ..RecordedLap::default()
            };
            if self.current.complete {
                // Crossing the timing line defines distance zero and elapsed time zero.
                self.current.samples.push(Sample {
                    distance_m: 0.0,
                    millis: 0,
                });
            }
            // Freeze the identity and trace until the next lap, including late history updates.
            self.reference = self.best_reference();
        } else if self.previous.is_some_and(|(_, old, _)| {
            timing.distance_m < old.distance_m || timing.sector < old.sector
        }) {
            self.current.complete = false;
        }
        self.current.invalid |= timing.invalid;
        self.current.sectors_ms[..2].copy_from_slice(&timing.sectors_ms);
        if timing.distance_m >= 0.0 {
            if self.current.samples.len() >= MAX_SAMPLES {
                self.current.complete = false;
            } else if self.current.samples.last().is_none_or(|last| {
                timing.distance_m >= last.distance_m
                    && timing.current_ms >= last.millis
                    && (timing.distance_m != last.distance_m || timing.current_ms != last.millis)
            }) {
                self.current.samples.push(Sample {
                    distance_m: timing.distance_m,
                    millis: timing.current_ms,
                });
            }
        }
        self.previous = Some((lap.current_lap, timing, now));
        let sectors_ms = live_sectors(timing);
        let reference = self.reference.as_ref();
        Some(TimeTrialReading {
            current_ms: timing.current_ms,
            invalid: self.current.invalid,
            sectors_ms,
            sector_deltas_ms: std::array::from_fn(|i| {
                // Only compare completed splits, not an unfinished sector with a full sector.
                if i >= usize::from(timing.sector) {
                    return None;
                }
                Some(i64::from(sectors_ms[i]?) - i64::from(reference?.sectors_ms[i]?))
            }),
            delta_ms: reference
                .and_then(|lap| lap.time_at(timing.distance_m))
                .map(|time| i64::from(timing.current_ms) - time),
            reference_ms: reference.map(|lap| lap.total_ms),
            session_best_ms: self.session_best_ms,
        })
    }

    fn finish(&mut self, total_ms: u32, track_length_m: u16) {
        if !self.current.complete || self.current.invalid || total_ms == 0 || track_length_m == 0 {
            return;
        }
        let Some(last) = self.current.samples.last() else {
            return;
        };
        if last.distance_m > f32::from(track_length_m) || last.millis > total_ms {
            return;
        }
        let [Some(s1), Some(s2), _] = self.current.sectors_ms else {
            return;
        };
        let Some(s3) = total_ms.checked_sub(s1 + s2).filter(|&time| time > 0) else {
            return;
        };
        self.current.samples.push(Sample {
            distance_m: f32::from(track_length_m),
            millis: total_ms,
        });
        self.current.total_ms = total_ms;
        self.current.sectors_ms[2] = Some(s3);
        self.session_best_ms = Some(
            self.session_best_ms
                .map_or(total_ms, |old| old.min(total_ms)),
        );
        if self
            .best
            .as_ref()
            .is_none_or(|best| total_ms < best.total_ms)
        {
            self.previous_best = self.best.take();
            self.best = Some(std::mem::take(&mut self.current));
        }
    }
}

fn live_sectors(timing: LapTiming) -> [Option<u32>; 3] {
    let [s1, s2] = timing.sectors_ms;
    match timing.sector {
        0 => [Some(timing.current_ms), None, None],
        1 => [
            s1,
            s1.and_then(|s1| timing.current_ms.checked_sub(s1)),
            None,
        ],
        2 => [
            s1,
            s2,
            s1.zip(s2)
                .and_then(|(s1, s2)| timing.current_ms.checked_sub(s1 + s2)),
        ],
        _ => [None; 3],
    }
}

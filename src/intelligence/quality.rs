use super::{
    analysis::Config,
    model::{Channel, Frame, Source},
};
use serde::Serialize;

const NAMES: [&str; 13] = [
    "lap",
    "inputs",
    "position",
    "steering",
    "dynamics",
    "wheels",
    "tyre_temperatures",
    "tyre_state",
    "tyre_wear",
    "resources_and_assists",
    "setup",
    "conditions",
    "history",
];

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub struct ChannelQuality {
    pub observations: u64,
    pub available: u64,
    /// Distinct source/frame/receive stamps, not a claim of statistical independence.
    pub unique_source_samples: u64,
    pub duplicate_observations: u64,
    pub aligned_observations: u64,
    pub unavailable: u64,
    pub missing_lap_clock: u64,
    pub different_source: u64,
    pub different_frame: u64,
    pub stale: u64,
    pub receive_skew: u64,
    pub source_observations: [u64; 5],
    pub age_total_us: u64,
    pub age_max_us: u64,
    pub receive_skew_total_us: u64,
    pub receive_skew_max_us: u64,
    pub missing_intervals: u64,
    pub max_sample_interval_us: u64,
    pub associated_unique_lap_samples: u64,
    pub late_associated_unique_lap_samples: u64,
    pub game_clock_skew_samples: u64,
    pub game_clock_skew_total_us: u64,
    pub game_clock_skew_max_us: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct QualityReport {
    pub channels: Vec<NamedQuality>,
    pub association_buffer_samples: usize,
    pub driving_unique_lap_samples: u64,
    pub source_sample_dedup_capacity: usize,
    pub source_observation_order: [Source; 5],
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct NamedQuality {
    pub channel: &'static str,
    pub counts: ChannelQuality,
    pub alignment_required: bool,
    pub sample_gap_budget_us: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub source: Source,
    pub frame: u32,
    pub received_us: u64,
}

impl Stamp {
    pub fn from<T>(channel: &Channel<T>, now_us: u64) -> Self {
        Self {
            source: channel.source,
            frame: channel.frame,
            received_us: now_us.saturating_sub(channel.age_us),
        }
    }
    pub fn associates(self, other: Self, now_us: u64, config: &Config) -> bool {
        self.source == other.source
            && self.frame == other.frame
            && self.received_us.abs_diff(other.received_us) <= config.max_alignment_us
            && now_us.saturating_sub(self.received_us.min(other.received_us)) <= config.max_gap_us
    }
}

#[derive(Clone, Copy, Default)]
struct Pending {
    stamp: Option<Stamp>,
    associated: [bool; 3],
}

pub(crate) struct QualityTracker {
    counts: [ChannelQuality; 13],
    last: [Option<Stamp>; 13],
    seen: [[Option<Stamp>; 64]; 13],
    seen_next: [usize; 13],
    last_source: [[Option<Stamp>; 5]; 13],
    pending: [Pending; 64],
    next: usize,
    driving_lap_samples: u64,
    fast_gap_us: u64,
}

impl Default for QualityTracker {
    fn default() -> Self {
        Self {
            counts: [ChannelQuality::default(); 13],
            last: [None; 13],
            seen: [[None; 64]; 13],
            seen_next: [0; 13],
            last_source: [[None; 5]; 13],
            pending: [Pending::default(); 64],
            next: 0,
            driving_lap_samples: 0,
            fast_gap_us: 250_000,
        }
    }
}

impl QualityTracker {
    pub fn reset_stamps(&mut self) {
        self.last = [None; 13];
        self.seen = [[None; 64]; 13];
        self.seen_next = [0; 13];
        self.last_source = [[None; 5]; 13];
        self.pending = [Pending::default(); 64];
        self.next = 0;
    }

    pub fn report(&self) -> QualityReport {
        QualityReport {
            channels: NAMES
                .iter()
                .zip(self.counts)
                .enumerate()
                .map(|(i, (&channel, counts))| NamedQuality {
                    channel,
                    counts,
                    alignment_required: i <= 6,
                    sample_gap_budget_us: self.gap_budget(i),
                })
                .collect(),
            association_buffer_samples: 64,
            driving_unique_lap_samples: self.driving_lap_samples,
            source_sample_dedup_capacity: 64,
            source_observation_order: [
                Source::Udp,
                Source::Swofty,
                Source::Mixed,
                Source::Demo,
                Source::Synthetic,
            ],
        }
    }

    pub fn input_counts(&self) -> ChannelQuality {
        self.counts[1]
    }
    pub fn driving_lap_samples(&self) -> u64 {
        self.driving_lap_samples
    }

    fn gap_budget(&self, index: usize) -> u64 {
        match index {
            7 | 9 => 500_000,
            8 | 10 | 11 => 2_000_000,
            12 => 5_000_000,
            _ => self.fast_gap_us,
        }
    }

    pub fn observe(&mut self, frame: &Frame, config: &Config) {
        self.fast_gap_us = config.max_gap_us;
        let now = frame.captured_us;
        let stamp = |source, frame_id, age| Stamp {
            source,
            frame: frame_id,
            received_us: now.saturating_sub(age),
        };
        macro_rules! key {
            ($channel:expr) => {
                $channel
                    .as_ref()
                    .map(|v| stamp(v.source, v.frame, v.age_us))
            };
        }
        let channels = [
            key!(frame.lap),
            key!(frame.inputs),
            key!(frame.position_m),
            key!(frame.extra.steering),
            key!(frame.extra.dynamics),
            key!(frame.extra.wheels),
            key!(frame.extra.tyres),
            key!(frame.extra.tyre_state),
            key!(frame.extra.tyre_wear_pct),
            key!(frame.extra.resources),
            key!(frame.extra.setup),
            key!(frame.extra.conditions),
            key!(frame.extra.history),
        ];
        for (i, key) in channels.into_iter().enumerate() {
            let gap_budget = self.gap_budget(i);
            let counts = &mut self.counts[i];
            counts.observations += 1;
            let Some(key) = key else {
                counts.unavailable += 1;
                continue;
            };
            counts.available += 1;
            let source_index = match key.source {
                Source::Udp => 0,
                Source::Swofty => 1,
                Source::Mixed => 2,
                Source::Demo => 3,
                Source::Synthetic => 4,
            };
            counts.source_observations[source_index] += 1;
            let age = now.saturating_sub(key.received_us);
            counts.age_total_us = counts.age_total_us.saturating_add(age);
            counts.age_max_us = counts.age_max_us.max(age);
            if self.last[i] == Some(key) || self.seen[i].contains(&Some(key)) {
                counts.duplicate_observations += 1;
            } else {
                counts.unique_source_samples += 1;
                if let Some(previous) = self.last_source[i][source_index]
                    .filter(|old| key.received_us >= old.received_us)
                {
                    let interval = key.received_us - previous.received_us;
                    counts.max_sample_interval_us = counts.max_sample_interval_us.max(interval);
                    if interval > gap_budget {
                        counts.missing_intervals += 1;
                    }
                }
                self.seen[i][self.seen_next[i]] = Some(key);
                self.seen_next[i] = (self.seen_next[i] + 1) % 64;
                self.last_source[i][source_index] = Some(key);
            }
            self.last[i] = Some(key);
            if i > 6 {
                continue;
            }
            let Some(lap) = channels[0] else {
                counts.missing_lap_clock += 1;
                continue;
            };
            if lap.source == Source::Udp && key.source == Source::Udp {
                let packet_id = match i {
                    0 => 2,
                    1 | 3 | 6 => 6,
                    2 | 4 => 0,
                    5 => 13,
                    _ => unreachable!(),
                };
                if let Some((lap_time, channel_time)) = frame.extra.udp_packet_game_time_s[2]
                    .zip(frame.extra.udp_packet_game_time_s[packet_id])
                {
                    let delta = ((lap_time - channel_time).abs() * 1_000_000.0)
                        .round()
                        .min(u64::MAX as f64) as u64;
                    counts.game_clock_skew_samples += 1;
                    counts.game_clock_skew_total_us =
                        counts.game_clock_skew_total_us.saturating_add(delta);
                    counts.game_clock_skew_max_us = counts.game_clock_skew_max_us.max(delta);
                }
            }
            let skew = lap.received_us.abs_diff(key.received_us);
            counts.receive_skew_total_us = counts.receive_skew_total_us.saturating_add(skew);
            counts.receive_skew_max_us = counts.receive_skew_max_us.max(skew);
            if age > config.max_gap_us || now.saturating_sub(lap.received_us) > config.max_gap_us {
                counts.stale += 1;
            } else if lap.source != key.source {
                counts.different_source += 1;
            } else if lap.frame != key.frame {
                counts.different_frame += 1;
            } else if skew > config.max_alignment_us {
                counts.receive_skew += 1;
            } else {
                counts.aligned_observations += 1;
            }
        }
        if let Some(lap) = channels[0]
            .filter(|v| frame.driving && now.saturating_sub(v.received_us) <= config.max_gap_us)
        {
            if !self.pending.iter().any(|v| v.stamp == Some(lap)) {
                self.pending[self.next] = Pending {
                    stamp: Some(lap),
                    associated: [false; 3],
                };
                self.driving_lap_samples += 1;
                self.next = (self.next + 1) % self.pending.len();
            }
        }
        for pending in &mut self.pending {
            let Some(lap) = pending.stamp else { continue };
            for (slot, index) in [1, 2, 3].into_iter().enumerate() {
                if !pending.associated[slot]
                    && channels[index].is_some_and(|key| lap.associates(key, now, config))
                {
                    pending.associated[slot] = true;
                    self.counts[index].associated_unique_lap_samples += 1;
                    self.counts[index].late_associated_unique_lap_samples +=
                        u64::from(channels[0] != Some(lap));
                }
            }
        }
    }
}

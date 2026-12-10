//! Explicit byte reads of the public SDK ABI and this project's Live envelope.
//! Offsets are independently asserted against the pinned C SDK by bridge.h.
use super::LiveContext;
use super::reader_diagnostics::{ReadFailure, ReadRejection};
use crate::telemetry::{
    CapacitySource, CarStatus, CarTelemetry, Connection, Damage, ErsCapacity, GapReading, GapTrend,
    Header, Participants, RaceControl, SessionData, Snapshot, TimeTrialReading, Timed,
    protocol::CAR_COUNT,
};
use std::time::Instant;

// SDK v1.10.135 (Live table 10): C-verified legacy ABI; the 64-car wide API is not used.
pub const SUPPORTED_LIVE_VERSION_MAX: u32 = 10;

#[cfg(test)]
mod validation_tests {
    use super::*;
    #[test]
    fn refusals_identify_actual_envelope_layout_and_index_conditions() {
        let fixture = include_bytes!("../../../tests/fixtures/swofty-live-v1-sdk9.bin");
        for (offset, value, reason) in [
            (0, 2, ReadFailure::UnsupportedEnvelopeVersion),
            (4, 123, ReadFailure::InvalidMappingSize),
            (40, 11, ReadFailure::UnsupportedStructVersion),
            (44, 448, ReadFailure::IncompatibleStructSize),
            (60, 33, ReadFailure::InvalidSessionCounts),
            (68, 32, ReadFailure::InvalidPlayer),
            (72, 32, ReadFailure::InvalidWatched),
            (480 + 544 + 16, 31, ReadFailure::InvalidVehicle),
        ] {
            let mut bytes = fixture.to_vec();
            bytes[offset..offset + 4].copy_from_slice(&u32::to_le_bytes(value));
            let failure = explain(&bytes, BRIDGE_SIZE, 1).unwrap_err();
            assert_eq!(failure.reason, reason);
            assert_eq!(failure.offset, Some(offset));
            assert_eq!(failure.observed, Some(u64::from(value)));
        }
        assert_eq!(
            explain(&[0; BRIDGE_SIZE], BRIDGE_SIZE, 1)
                .unwrap_err()
                .reason,
            ReadFailure::HeaderNotInitialized
        );
        let mut bytes = fixture.to_vec();
        bytes[8] = 3;
        assert_eq!(
            explain(&bytes, BRIDGE_SIZE, 1).unwrap_err().reason,
            ReadFailure::SnapshotBusy
        );
        for (offset, value, reason) in [
            (24, 3, ReadFailure::InvalidOfficialSession),
            (48, 25, ReadFailure::InvalidSessionCounts),
            (52, 24, ReadFailure::InvalidPlayer),
        ] {
            let mut bytes = *include_bytes!("../../../tests/fixtures/swofty-v2.bin");
            bytes[offset..offset + 4].copy_from_slice(&u32::to_le_bytes(value));
            let failure = explain(&bytes, OFFICIAL_SIZE, 2).unwrap_err();
            assert_eq!(failure.reason, reason);
            assert_eq!(failure.offset, Some(offset));
            assert_eq!(failure.observed, Some(u64::from(value)));
        }
    }
}

#[cfg(not(any(test, feature = "test-sources")))]
pub const OFFICIAL_NAME: &str = "Local\\SwoftyTelemetry";
#[cfg(any(test, feature = "test-sources"))]
pub const OFFICIAL_NAME: &str = "Local\\F1HaloSwoftyOfficialUnitTest";
pub const OFFICIAL_SIZE: usize = 6920;
#[cfg(not(any(test, feature = "test-sources")))]
pub const BRIDGE_NAME: &str = "Local\\F1HaloSwoftyLive";
// Mapping tests must never publish synthetic data into a running application's real feed.
#[cfg(any(test, feature = "test-sources"))]
pub const BRIDGE_NAME: &str = "Local\\F1HaloSwoftyLiveUnitTest";
pub const BRIDGE_SIZE: usize = 17888;
pub const LIVE_CARS: usize = 32;
const CAR_OFFSET: usize = 480;
const CAR_STRIDE: usize = 544;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedError {
    Size,
    Version,
    Busy,
    Invalid,
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn i32_at(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
pub(super) fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}
fn f32_at(b: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn number(b: &[u8], at: usize, min: f32, max: f32) -> Option<f32> {
    let value = f32_at(b, at);
    (value.is_finite() && (min..=max).contains(&value)).then_some(value)
}
fn text(b: &[u8]) -> Option<&str> {
    let end = b.iter().position(|&v| v == 0)?;
    std::str::from_utf8(&b[..end])
        .ok()
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
}
fn envelope(b: &[u8], size: usize, version: u32) -> Result<(), FeedError> {
    if b.len() != size || u32_at(b, 4) as usize != size {
        return Err(FeedError::Size);
    }
    if u32_at(b, 0) != version {
        return Err(FeedError::Version);
    }
    if u64_at(b, 8) & 1 != 0 {
        return Err(FeedError::Busy);
    }
    Ok(())
}

pub(super) fn explain(b: &[u8], size: usize, version: u32) -> Result<(), ReadRejection> {
    if b.len() < 16 {
        return Err(ReadRejection::field(
            ReadFailure::InvalidMappingSize,
            4,
            b.len() as u64,
            size as u64,
        ));
    }
    if u32_at(b, 0) == 0 && u32_at(b, 4) == 0 {
        return Err(ReadRejection::condition(ReadFailure::HeaderNotInitialized));
    }
    if b.len() != size || u32_at(b, 4) as usize != size {
        return Err(ReadRejection::field(
            ReadFailure::InvalidMappingSize,
            4,
            u64::from(u32_at(b, 4)),
            size as u64,
        ));
    }
    if u32_at(b, 0) != version {
        return Err(ReadRejection::field(
            ReadFailure::UnsupportedEnvelopeVersion,
            0,
            u64::from(u32_at(b, 0)),
            u64::from(version),
        ));
    }
    if u64_at(b, 8) & 1 != 0 {
        return Err(ReadRejection::condition(ReadFailure::SnapshotBusy));
    }
    if version == 2 {
        for (offset, expected, invalid, reason) in [
            (
                24,
                2,
                u32_at(b, 24) != 2,
                ReadFailure::InvalidOfficialSession,
            ),
            (
                48,
                24,
                u32_at(b, 48) > 24,
                ReadFailure::InvalidSessionCounts,
            ),
            (52, 23, u32_at(b, 52) >= 24, ReadFailure::InvalidPlayer),
        ] {
            if invalid {
                return Err(ReadRejection::field(
                    reason,
                    offset,
                    u64::from(u32_at(b, offset)),
                    expected,
                ));
            }
        }
        for i in 0..u32_at(b, 48) as usize {
            for offset in [104 + i * 192, 4712 + i * 92] {
                if u32_at(b, offset) != 2 {
                    return Err(ReadRejection::field(
                        ReadFailure::UnsupportedStructVersion,
                        offset,
                        u64::from(u32_at(b, offset)),
                        2,
                    ));
                }
            }
        }
        return Ok(());
    }
    fn layout(b: &[u8], offset: usize, size: u32) -> Result<(), ReadRejection> {
        let version = u32_at(b, offset);
        if version == 0 {
            return Ok(());
        }
        if version > SUPPORTED_LIVE_VERSION_MAX {
            return Err(ReadRejection::field(
                ReadFailure::UnsupportedStructVersion,
                offset,
                u64::from(version),
                u64::from(SUPPORTED_LIVE_VERSION_MAX),
            ));
        }
        if u32_at(b, offset + 4) != size {
            return Err(ReadRejection::field(
                ReadFailure::IncompatibleStructSize,
                offset + 4,
                u64::from(u32_at(b, offset + 4)),
                u64::from(size),
            ));
        }
        Ok(())
    }
    layout(b, 40, 440)?;
    if u32_at(b, 40) != 0 {
        for offset in [60, 64] {
            if u32_at(b, offset) > LIVE_CARS as u32 {
                return Err(ReadRejection::field(
                    ReadFailure::InvalidSessionCounts,
                    offset,
                    u64::from(u32_at(b, offset)),
                    LIVE_CARS as u64,
                ));
            }
        }
        for (offset, reason) in [
            (68, ReadFailure::InvalidPlayer),
            (72, ReadFailure::InvalidWatched),
        ] {
            if !(-1..LIVE_CARS as i32).contains(&i32_at(b, offset)) {
                return Err(ReadRejection::field(
                    reason,
                    offset,
                    u64::from(u32_at(b, offset)),
                    LIVE_CARS as u64,
                ));
            }
        }
    }
    for i in 0..LIVE_CARS {
        let offset = CAR_OFFSET + i * CAR_STRIDE;
        layout(b, offset, 208)?;
        layout(b, offset + 208, 160)?;
        layout(b, offset + 368, 48)?;
        for at in [offset, offset + 208] {
            if u32_at(b, at) != 0 && u32_at(b, at + 16) != i as u32 {
                return Err(ReadRejection::field(
                    ReadFailure::InvalidVehicle,
                    at + 16,
                    u64::from(u32_at(b, at + 16)),
                    i as u64,
                ));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfficialFrame {
    pub frame: u64,
    pub player: u32,
    pub participants: u32,
    pub packets_seen: u32,
}

/// No per-field validity is exported here. Never infer it from packets_seen or zero.
pub fn parse_official(b: &[u8]) -> Result<OfficialFrame, FeedError> {
    envelope(b, OFFICIAL_SIZE, 2)?;
    let participants = u32_at(b, 48);
    let player = u32_at(b, 52);
    if u32_at(b, 24) != 2 || participants > 24 || player >= 24 {
        return Err(FeedError::Invalid);
    }
    for i in 0..participants as usize {
        if u32_at(b, 104 + i * 192) != 2 || u32_at(b, 4712 + i * 92) != 2 {
            return Err(FeedError::Version);
        }
    }
    Ok(OfficialFrame {
        frame: u64_at(b, 16),
        player,
        participants,
        packets_seen: u32_at(b, 84),
    })
}

#[derive(Clone)]
pub struct LiveFrame {
    bytes: [u8; BRIDGE_SIZE],
}

pub fn parse_live(b: &[u8]) -> Result<LiveFrame, FeedError> {
    envelope(b, BRIDGE_SIZE, 1)?;
    // A zero session is an explicit unavailable publication from the addon.
    explain(b, BRIDGE_SIZE, 1).map_err(|_| FeedError::Invalid)?;
    Ok(LiveFrame {
        bytes: b.try_into().unwrap(),
    })
}

impl LiveFrame {
    pub fn publisher_ready(&self) -> bool {
        u32_at(&self.bytes, 40) != 0
    }
    pub fn frame(&self) -> u64 {
        u64_at(&self.bytes, 16)
    }
    pub fn capabilities(&self) -> (u64, u64, u32) {
        (
            self.player()
                .and_then(|i| self.car(i))
                .map_or(0, |c| u64_at(c, 8)),
            u64_at(&self.bytes, 48),
            u32_at(&self.bytes, 64),
        )
    }
    pub fn identity(&self) -> (u64, u64, u32) {
        (
            u64_at(&self.bytes, 24),
            u64_at(&self.bytes, 32),
            u32_at(&self.bytes, 80),
        )
    }
    pub fn player(&self) -> Option<usize> {
        let s = &self.bytes[40..480];
        (u32_at(s, 0) != 0 && u64_at(s, 8) & (1 << 2) != 0)
            .then(|| usize::try_from(i32_at(s, 28)).ok())
            .flatten()
            .filter(|&i| i < LIVE_CARS && self.car(i).is_some())
    }
    fn car(&self, index: usize) -> Option<&[u8]> {
        if index >= LIVE_CARS {
            return None;
        }
        let b = &self.bytes[CAR_OFFSET + index * CAR_STRIDE..CAR_OFFSET + (index + 1) * CAR_STRIDE];
        (u32_at(b, 0) != 0).then_some(b)
    }
    pub fn name(&self, index: usize) -> Option<&str> {
        text(&self.car(index)?[416..544])
    }

    pub fn snapshot(&self, now: Instant) -> Snapshot {
        let mut out = Snapshot::default();
        let Some(player) = self.player() else {
            return out;
        };
        let s = &self.bytes[40..480];
        let car = self.car(player).unwrap();
        let have = u64_at(car, 8);
        let shave = u64_at(s, 8);
        let has = |bit: u32| (have & (1u64 << bit)) != 0u64;
        let timed = |value| Timed {
            value,
            received: now,
            overall_frame: self.frame() as u32,
        };
        macro_rules! set {
            ($field:ident, $value:expr) => {
                out.$field = Some(Timed {
                    value: $value,
                    received: now,
                    overall_frame: self.frame() as u32,
                });
            };
        }
        let epoch = u64_at(&self.bytes, 32);
        out.header = Some(Header {
            player: 0, // Compact HUD slot, not a claimed UDP participant id.
            session_uid: u64_at(&self.bytes, 24),
            overall_frame: self.frame() as u32,
            ..Header::default()
        });
        out.session_generation = epoch.wrapping_add(u32_at(s, 40) as u64);
        out.source = Connection::Listening;
        out.last_packet = Some(now);
        let mut track_name = [0; 48];
        if shave & (1 << 9) != 0 && text(&s[60..108]).is_some() {
            track_name.copy_from_slice(&s[60..108]);
        }
        set!(
            live_context,
            LiveContext {
                visibility_available: shave & ((1 << 20) | (1 << 3)) == ((1 << 20) | (1 << 3)),
                visible: shave & (1 << 20) != 0
                    && s[432] == 1
                    && s[433] == 0
                    && shave & (1 << 3) != 0
                    && i32_at(s, 32) == -1
                    && car[24] & 1 != 0
                    && car[24] & 2 == 0,
                paused: shave & (1 << 20) != 0 && s[433] & 16 != 0,
                vehicle: player as u8,
                track_name,
                turn: None,
                penalties_available: false,
                red_flag: None,
                yellow_flag: None,
            }
        );
        if shave & 1 != 0 && (1..=18).contains(&u32_at(s, 16)) {
            set!(
                session,
                SessionData {
                    session_type: u32_at(s, 16) as u8,
                    total_laps: if shave & (1 << 14) != 0 {
                        u32_at(s, 412).min(255) as u8
                    } else {
                        0
                    },
                    track_length_m: if shave & (1 << 4) != 0 {
                        number(s, 48, 1.0, u16::MAX as f32).unwrap_or(0.0).round() as u16
                    } else {
                        0
                    },
                    track_id: -1,
                    paused: s[433] & 16 != 0,
                    spectating: i32_at(s, 32) >= 0,
                    safety_car: (shave & (1 << 5) != 0 && s[52] <= 3).then_some(s[52]),
                    ..SessionData::default()
                }
            );
        }
        // The car-systems group supplies these together. A partial group stays absent.
        let basic = (have & 0x1e == 0x1e)
            .then(|| {
                Some(CarTelemetry {
                    speed_kmh: (number(car, 28, 0.0, 500.0)? * 3.6).round() as u16,
                    rpm: number(car, 32, 0.0, 40000.0)?.round() as u16,
                    gear: i8::try_from(i32_at(car, 40))
                        .ok()
                        .filter(|v| (-1..=8).contains(v))?,
                    throttle: number(car, 44, 0.0, 1.0)?,
                    brake: number(car, 48, 0.0, 1.0)?,
                    speed_mps: number(car, 28, 0.0, 200.0),
                    steering: has(5).then(|| number(car, 56, -1.0, 1.0)).flatten(),
                    ..CarTelemetry::default()
                })
            })
            .flatten();
        if let Some(mut basic) = basic {
            if let Some(limit) = number(car, 36, 1.0, 40000.0) {
                basic.rev_percent = (f32::from(basic.rpm) / limit * 100.0)
                    .clamp(0.0, 100.0)
                    .round() as u8;
                let leds = (u32::from(basic.rev_percent) * 15 / 100).min(15);
                basic.rev_bits = ((1u32 << leds) - 1) as u16;
            }
            out.telemetry = Some(timed(basic));
        }
        if has(23) {
            let position = std::array::from_fn(|i| f32_at(car, 68 + i * 4));
            if position.iter().all(|v| v.is_finite() && v.abs() <= 1e6) {
                out.live_position_m = Some(Timed {
                    value: position,
                    received: now,
                    overall_frame: self.frame() as u32,
                });
            }
            let velocity = std::array::from_fn(|i| f32_at(car, 80 + i * 4));
            if velocity.iter().all(|v| v.is_finite() && v.abs() < 1e4) {
                out.live_dynamics = Some(Timed {
                    value: crate::telemetry::protocol::MotionDynamics {
                        velocity_mps: velocity,
                        ..Default::default()
                    },
                    received: now,
                    overall_frame: self.frame() as u32,
                });
            }
        }
        let detail = &car[208..368];
        let detail_has =
            |bit: u32| u32_at(detail, 0) != 0 && u64_at(detail, 8) & (1u64 << bit) != 0 && has(bit);
        if detail_has(30) && has(11) && (has(14) || has(26)) && detail[23] & !3 == 0 {
            if let (Some(number), Some(distance_m)) = (
                i32_at(car, 132)
                    .checked_add(1)
                    .and_then(|v| u8::try_from(v).ok())
                    .filter(|v| *v > 0),
                number(car, 136, -10000.0, 100000.0),
            ) {
                out.lap_clock = Some(Timed {
                    value: crate::telemetry::state::LapClock {
                        timing: crate::telemetry::LapTiming {
                            current_ms: u32_at(detail, 44),
                            last_ms: u32_at(detail, 56),
                            distance_m,
                            invalid: detail[23] & 1 == 0,
                            ..Default::default()
                        },
                        number,
                        pit_status: if has(26) {
                            car[172]
                        } else if has(14) {
                            u8::from(car[149] >= 2)
                        } else {
                            0
                        },
                    },
                    received: now,
                    overall_frame: self.frame() as u32,
                });
            }
        }
        let mut status = CarStatus {
            visual_compounds: [u8::MAX; CAR_COUNT],
            fuel_remaining_laps: f32::NAN,
            ers_joules: f32::NAN,
            deploy_mode: u8::MAX,
            harvested_mguk_joules: f32::NAN,
            harvest_limit_joules: f32::NAN,
            deployed_joules: f32::NAN,
            ..CarStatus::default()
        };
        if has(3) {
            status.max_rpm = number(car, 36, 1.0, 40000.0).unwrap_or(0.0).round() as u16;
        }
        if has(15) {
            status.actual_compound = Some(car[151]);
        }
        if detail_has(31) {
            status.tyre_age_laps = Some(detail[21]);
        }
        if has(7) {
            status.ers_joules = number(car, 92, 0.0, 1e9).unwrap_or(f32::NAN);
            if let Some(joules) = number(car, 96, 1.0, 1e9) {
                out.ers_capacity = Some(ErsCapacity {
                    joules,
                    year: 0,
                    source: CapacitySource::Swofty,
                });
            }
        }
        if has(10) {
            status.deploy_mode = u8::try_from(i32_at(car, 128))
                .ok()
                .filter(|&v| v <= 3)
                .unwrap_or(u8::MAX);
        }
        if has(9) {
            status.harvested_mguk_joules = number(car, 116, 0.0, 1e9).unwrap_or(f32::NAN);
            status.deployed_joules = number(car, 120, 0.0, 1e9).unwrap_or(f32::NAN);
            status.harvest_limit_joules = number(car, 124, 1.0, 1e9).unwrap_or(f32::NAN);
        }
        // ERS_POWER at 112 is watts, not a lap energy limit; retain the game-file limit in fusion.
        // Keep the local car first, then its class neighbours, then remaining racers.
        let mut slots = [None; CAR_COUNT];
        slots[0] = Some(player);
        let mut count = 1;
        let position = i32_at(car, 144);
        let mut vehicles: [usize; LIVE_CARS] = std::array::from_fn(|i| i);
        vehicles.sort_unstable_by_key(|&i| {
            self.car(i).map_or((true, u32::MAX, i), |c| {
                (
                    i == player || c[24] & 8 == 0,
                    i32_at(c, 144).abs_diff(position),
                    i,
                )
            })
        });
        for i in vehicles
            .into_iter()
            .filter(|&i| i != player && self.car(i).is_some_and(|c| c[24] & 8 != 0))
            .take(CAR_COUNT - 1)
        {
            slots[count] = Some(i);
            count += 1;
        }
        let mut names = Participants {
            active_cars: count as u8,
            names: [[0; 32]; CAR_COUNT],
            team_ids: [u16::MAX; CAR_COUNT],
            livery_colours: [None; CAR_COUNT],
            telemetry_public: [None; CAR_COUNT],
        };
        let mut positions = [0; CAR_COUNT];
        let mut gaps = [None; CAR_COUNT];
        for (slot, &vehicle) in slots.iter().enumerate() {
            let Some(vehicle) = vehicle else { continue };
            let c = self.car(vehicle).unwrap();
            let bits = u64_at(c, 8);
            if let Some(name) = self.name(vehicle) {
                let mut end = name.len().min(31);
                while !name.is_char_boundary(end) {
                    end -= 1;
                }
                names.names[slot][..end].copy_from_slice(&name.as_bytes()[..end]);
            }
            if bits & (1 << 15) != 0 && matches!(c[150], 7 | 8 | 16..=20) {
                status.visual_compounds[slot] = c[150];
            }
            if bits & (1 << 12) != 0 && c[148] == 2 {
                positions[slot] = u8::try_from(i32_at(c, 144))
                    .ok()
                    .filter(|&v| v > 0 && v <= 32)
                    .unwrap_or(0);
            }
            if bits & (1 << 25) != 0 {
                gaps[slot] = u32::try_from(i32_at(c, 160)).ok();
            }
        }
        out.status = Some(Timed {
            value: status,
            received: now,
            overall_frame: self.frame() as u32,
        });
        out.driver_names = Some(Timed {
            value: names,
            received: now,
            overall_frame: self.frame() as u32,
        });
        out.participants = Some(count as u8);
        if has(11) {
            if let Some(lap) = i32_at(car, 132)
                .checked_add(1)
                .and_then(|v| u8::try_from(v).ok())
            {
                set!(current_lap, lap);
            }
            out.lap_distance_m = number(car, 136, -10000.0, 100000.0).map(|value| Timed {
                value,
                received: now,
                overall_frame: self.frame() as u32,
            });
        }
        if has(12) && car[148] <= 7 {
            set!(lap_status, car[148]);
        }
        if positions[0] > 0 {
            set!(race_position, positions[0]);
            let mut readings = [None; 2];
            for (i, target) in [positions[0].checked_sub(1), positions[0].checked_add(1)]
                .into_iter()
                .enumerate()
            {
                let slot = target.filter(|&v| v > 0).and_then(|v| {
                    let mut matches = positions.iter().enumerate().filter(|&(_, &p)| p == v);
                    let first = matches.next()?.0;
                    matches.next().is_none().then_some(first)
                });
                if let Some(slot) = slot {
                    let car_index = Timed {
                        value: slot as u8,
                        received: now,
                        overall_frame: self.frame() as u32,
                    };
                    if i == 0 {
                        out.preceding_car = Some(car_index);
                    } else {
                        out.following_car = Some(car_index);
                    }
                    readings[i] =
                        (if i == 0 { gaps[0] } else { gaps[slot] }).map(|millis| GapReading {
                            millis,
                            trend: GapTrend::Neutral,
                        });
                }
            }
            out.race_gaps = Some(Timed {
                value: readings,
                received: now,
                overall_frame: self.frame() as u32,
            });
            out.gap_behind = readings[1].map(|r| Timed {
                value: r.millis,
                received: now,
                overall_frame: self.frame() as u32,
            });
        }
        let penalty = (has(12) && has(16))
            .then(|| number(car, 152, 0.0, 255.0))
            .flatten();
        if let Some(penalty) = penalty {
            out.race_penalties = RaceControl {
                penalty_seconds: penalty.round() as u8,
                drive_through: car[164],
                stop_go: car[165],
                warnings: car[166],
            };
        }
        if let Some(context) = out.live_context.as_mut() {
            context.value.penalties_available = penalty.is_some();
            context.value.red_flag = (shave & (1 << 6) != 0).then_some(s[53] != 0);
            context.value.yellow_flag = (shave & (1 << 7) != 0).then_some(s[54] != 0);
        }
        let d = &car[208..368];
        if u32_at(d, 0) != 0 && u32_at(d, 16) == player as u32 {
            let bits = u64_at(d, 8);
            if bits & (1 << 35) != 0 && d[95] <= 4 {
                set!(driver_status, d[95]);
            }
            if bits & (1 << 17) != 0 {
                let wear = std::array::from_fn(|i| number(d, 24 + i * 4, 0.0, 100.0));
                if let [Some(a), Some(b), Some(c), Some(e)] = wear {
                    set!(damage, Damage { wear: [a, b, c, e] });
                }
            }
            if bits & (1 << 30) != 0 {
                let sectors = std::array::from_fn(|i| {
                    if i < 2 {
                        Some(u32_at(d, 48 + i * 4)).filter(|&v| v > 0)
                    } else {
                        None
                    }
                });
                set!(
                    time_trial,
                    TimeTrialReading {
                        current_ms: u32_at(d, 44),
                        invalid: d[23] & 1 == 0,
                        sectors_ms: sectors,
                        session_best_ms: Some(u32_at(d, 72)).filter(|&v| v > 0),
                        ..TimeTrialReading::default()
                    }
                );
            }
        }
        let turn = &car[368..416];
        if u32_at(turn, 0) != 0 && turn[14] == 1 && number(turn, 16, -15.0, 220.0).is_some() {
            out.live_context.as_mut().unwrap().value.turn =
                u8::try_from(i32_at(turn, 8)).ok().filter(|&v| v > 0);
        }
        if out.telemetry.is_some()
            || out.current_lap.is_some()
            || out.race_position.is_some()
            || out.time_trial.is_some()
            || out.damage.is_some()
            || out
                .status
                .is_some_and(|s| s.value.ers_joules.is_finite() || s.value.deploy_mode <= 3)
        {
            out.source = Connection::Live;
        }
        out
    }
}

//! EA F1 25 and 2026 Season Pack v1.2, packet version 1, plus Swofty tracks.
//! Explicit little-endian reads avoid
//! packed references, alignment assumptions and unsafe deserialization.

use std::fmt;

pub const HEADER_SIZE: usize = 29;
pub const CAR_COUNT: usize = 24;
pub const MOTION_SIZE: usize = 1325;
pub const TELEMETRY_SIZE: usize = 1448;
pub const STATUS_SIZE: usize = 1445;
pub const DAMAGE_SIZE: usize = 1133;
pub const AERO_SIZE: usize = 269;
pub const HISTORY_SIZE: usize = 1460;
pub const LAP_SIZE: usize = 1399;
pub const PARTICIPANTS_SIZE: usize = 1470;
pub const SWOFTY_TRACK_SIZE: usize = 98;
// Standard packet IDs 0..=16, followed by Swofty Track (200).
pub const PACKET_SLOTS: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarGap {
    pub car_index: u8,
    pub millis: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LapData {
    pub radar_active: [bool; CAR_COUNT],
    pub position: u8,
    pub race_positions: [u8; CAR_COUNT],
    pub race_laps: [u8; CAR_COUNT],
    pub result_status: u8,
    pub driver_status: u8,
    pub current_lap: u8,
    pub distance_m: Option<f32>,
    pub pit_status: u8,
    pub gap_behind_ms: Option<u32>,
    /// Active race neighbours, ahead then behind, with identity for trend tracking.
    pub race_gaps: [Option<CarGap>; 2],
    pub race_control: RaceControl,
    pub timing: Option<LapTiming>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LapTiming {
    pub last_ms: u32,
    pub current_ms: u32,
    pub distance_m: f32,
    pub sector: u8,
    pub sectors_ms: [Option<u32>; 2],
    pub invalid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Participants {
    pub active_cars: u8,
    pub names: [[u8; 32]; CAR_COUNT],
    pub team_ids: [u16; CAR_COUNT],
    pub livery_colours: [Option<[u8; 3]>; CAR_COUNT],
    pub telemetry_public: [Option<bool>; CAR_COUNT],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarMotion {
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub right: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    pub cars: [Option<CarMotion>; CAR_COUNT],
    pub player_dynamics: Option<MotionDynamics>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionDynamics {
    pub velocity_mps: [f32; 3],
    pub acceleration_g: Option<[f32; 3]>,
    pub acceleration_quantized_native: Option<[i16; 3]>,
    pub orientation_rad: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionEx {
    pub wheel_speed_native: [f32; 4],
    pub wheel_slip_ratio: [f32; 4],
    pub wheel_slip_angle_rad: [f32; 4],
    pub angular_velocity_rad_s: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarSetup {
    pub wings: [u8; 2],
    pub differential_pct: [u8; 2],
    pub camber_deg: [f32; 2],
    pub toe_deg: [f32; 2],
    pub suspension: [u8; 2],
    pub anti_roll_bars: [u8; 2],
    pub ride_height: [u8; 2],
    pub brake_pressure_pct: u8,
    pub brake_bias_pct: u8,
    pub engine_braking_pct: u8,
    pub tyre_pressure_psi: [f32; 4],
    pub ballast: u8,
    pub fuel_load_kg: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HistoryRecord {
    pub total_ms: u32,
    pub valid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryRecords {
    pub completed: u8,
    pub laps: [HistoryRecord; 100],
}

impl Participants {
    pub fn name(&self, index: u8) -> Option<&str> {
        let bytes = self.names.get(usize::from(index))?;
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        std::str::from_utf8(&bytes[..end])
            .ok()
            .filter(|s| !s.chars().any(char::is_control))
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RaceControl {
    pub penalty_seconds: u8,
    pub warnings: u8,
    pub drive_through: u8,
    pub stop_go: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionData {
    pub total_laps: u8,
    pub track_length_m: u16,
    pub track_id: i8,
    pub paused: bool,
    pub formula: u8,
    pub session_type: u8,
    pub spectating: bool,
    pub safety_car: Option<u8>,
    pub weather: Option<u8>,
    pub track_temperature_c: Option<i8>,
    pub air_temperature_c: Option<i8>,
    pub network_game: Option<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LapHistory {
    pub completed_laps: u8,
    pub last_lap_ms: Option<u32>,
    pub best_before_last_ms: Option<u32>,
}

impl LapHistory {
    pub fn delta_ms(self) -> Option<i64> {
        Some(i64::from(self.last_lap_ms?) - i64::from(self.best_before_last_ms?))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Header {
    pub format: u16,
    pub game_year: u8,
    pub major: u8,
    pub minor: u8,
    pub packet_id: u8,
    pub session_uid: u64,
    pub session_time: f32,
    pub frame: u32,
    pub overall_frame: u32,
    pub player: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Flashback {
    pub frame: u32,
    pub session_time: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarTelemetry {
    pub speed_kmh: u16,
    pub throttle: f32,
    pub brake: f32,
    pub gear: i8,
    pub rpm: u16,
    pub rev_percent: u8,
    pub rev_bits: u16,
    pub surface_c: [u8; 4],
    pub inner_c: [u8; 4],
    pub steering: Option<f32>,
    pub speed_mps: Option<f32>,
    pub pressure_psi: Option<[f32; 4]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarStatus {
    /// Visual compound IDs for every car, indexed by its slot in the status packet.
    pub visual_compounds: [u8; CAR_COUNT],
    pub fuel_remaining_laps: f32,
    pub max_rpm: u16,
    pub ers_joules: f32,
    pub deploy_mode: u8,
    pub harvested_mguk_joules: f32,
    pub harvest_limit_joules: f32,
    pub deployed_joules: f32,
    pub paused: bool,
    pub fia_flag: Option<u8>,
    pub fuel_kg: Option<f32>,
    pub fuel_capacity_kg: Option<f32>,
    pub actual_compound: Option<u8>,
    pub tyre_age_laps: Option<u8>,
    pub traction_control: Option<u8>,
    pub abs: Option<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Damage {
    pub wear: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aero {
    pub straight: bool,
    pub available: bool,
    pub activation_distance_m: u16,
    pub overtake_available: bool,
    pub overtake_active: bool,
    pub overtake_distance_m: u16,
    pub regulations_2026: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwoftyTrack {
    pub id: u32,
    pub game_id: u8,
    pub key: [u8; 64],
}

impl SwoftyTrack {
    pub fn key(&self) -> Option<&str> {
        let end = self.key.iter().position(|&b| b == 0)?;
        std::str::from_utf8(&self.key[..end])
            .ok()
            .filter(|s| !s.chars().any(char::is_control))
            .filter(|s| {
                s.split_once('/')
                    .is_some_and(|(addon, code)| !addon.is_empty() && !code.is_empty())
            })
    }
}

// Fixed-size wire data keeps parsing and snapshot publication allocation-free.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Packet {
    Motion(Header, Motion),
    Telemetry(Header, CarTelemetry),
    Status(Header, CarStatus),
    Damage(Header, Damage),
    Aero(Header, Aero),
    Session(Header, SessionData),
    Lap(Header, LapData),
    History(Header, LapHistory),
    HistoryRecords(Header, LapHistory, HistoryRecords),
    Setup(Header, CarSetup),
    MotionEx(Header, MotionEx),
    Participants(Header, Participants),
    SwoftyTrack(Header, SwoftyTrack),
    Event(Header, [u8; 4]),
    Flashback(Header, Flashback),
    Overtake(Header, u8, u8),
    Ignored(Header),
}

impl Packet {
    pub fn header(&self) -> Header {
        match *self {
            Self::Motion(h, _)
            | Self::Telemetry(h, _)
            | Self::Status(h, _)
            | Self::Damage(h, _)
            | Self::Aero(h, _)
            | Self::Session(h, _)
            | Self::Lap(h, _)
            | Self::History(h, _)
            | Self::HistoryRecords(h, _, _)
            | Self::Setup(h, _)
            | Self::MotionEx(h, _)
            | Self::Participants(h, _)
            | Self::SwoftyTrack(h, _)
            | Self::Event(h, _)
            | Self::Flashback(h, _)
            | Self::Overtake(h, _, _)
            | Self::Ignored(h) => h,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    Truncated,
    Format(u16),
    Version(u8),
    Player(u8),
    Length {
        id: u8,
        expected: usize,
        actual: usize,
    },
    InvalidValue(&'static str),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "incomplete UDP header"),
            Self::Format(v) => write!(f, "unsupported UDP format {v}; select 2025 or 2026"),
            Self::Version(v) => write!(f, "unsupported packet version {v}; expected 1"),
            Self::Player(v) => write!(f, "invalid player index {v}"),
            Self::Length {
                id,
                expected,
                actual,
            } => write!(f, "packet {id}: {actual} bytes, expected {expected}"),
            Self::InvalidValue(name) => write!(f, "invalid UDP value: {name}"),
        }
    }
}

impl std::error::Error for ParseError {}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn f32_at(b: &[u8], i: usize) -> f32 {
    f32::from_bits(u32_at(b, i))
}

fn finite_range(value: f32, min: f32, max: f32, field: &'static str) -> Result<f32, ParseError> {
    if value.is_finite() && (min..=max).contains(&value) {
        Ok(value)
    } else {
        Err(ParseError::InvalidValue(field))
    }
}

fn boolean(value: u8, field: &'static str) -> Result<bool, ParseError> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(ParseError::InvalidValue(field)),
    }
}

pub fn parse(b: &[u8]) -> Result<Packet, ParseError> {
    if b.len() < HEADER_SIZE {
        return Err(ParseError::Truncated);
    }
    let format = u16_at(b, 0);
    if !matches!(format, 2025 | 2026) {
        return Err(ParseError::Format(format));
    }
    let cars_in_packet = if format == 2025 { 22 } else { CAR_COUNT };
    let telemetry_stride = if format == 2025 { 60 } else { 59 };
    let status_stride = if format == 2025 { 55 } else { 59 };
    let participant_stride = if format == 2025 { 57 } else { 60 };
    let motion_stride = if format == 2025 { 60 } else { 54 };
    let id = b[6];
    let expected = match id {
        0 => HEADER_SIZE + motion_stride * cars_in_packet,
        1 => {
            if format == 2025 {
                753
            } else {
                926
            }
        }
        2 => HEADER_SIZE + 57 * cars_in_packet + 2,
        3 => 45,
        4 => HEADER_SIZE + 1 + participant_stride * cars_in_packet,
        5 => HEADER_SIZE + 50 * cars_in_packet + 4,
        6 => HEADER_SIZE + telemetry_stride * cars_in_packet + 3,
        7 => HEADER_SIZE + status_stride * cars_in_packet,
        10 => HEADER_SIZE + 46 * cars_in_packet,
        11 => HISTORY_SIZE,
        13 => 273,
        16 if format == 2026 => AERO_SIZE,
        200 => SWOFTY_TRACK_SIZE,
        _ => 0,
    };
    if expected != 0 {
        if b[5] != 1 {
            return Err(ParseError::Version(b[5]));
        }
        if b.len() != expected {
            return Err(ParseError::Length {
                id,
                expected,
                actual: b.len(),
            });
        }
    }
    let player = b[27];
    // 255 is used outside a local driving session. No array is indexed in that case.
    if player as usize >= cars_in_packet && player != 255 {
        return Err(ParseError::Player(player));
    }
    let h = Header {
        format,
        game_year: b[2],
        major: b[3],
        minor: b[4],
        packet_id: id,
        session_uid: u64::from_le_bytes(b[7..15].try_into().unwrap()),
        session_time: finite_range(f32_at(b, 15), 0.0, f32::MAX, "sessionTime")?,
        frame: u32_at(b, 19),
        overall_frame: u32_at(b, 23),
        player,
    };
    if player == 255 || expected == 0 {
        return Ok(Packet::Ignored(h));
    }
    let index = player as usize;
    Ok(match id {
        0 => {
            let cars = std::array::from_fn(|i| {
                if i >= cars_in_packet {
                    return None;
                }
                let c = &b[HEADER_SIZE + motion_stride * i..][..motion_stride];
                let direction = |offset| {
                    std::array::from_fn(|axis| {
                        i16::from_le_bytes(
                            c[offset + axis * 2..offset + axis * 2 + 2]
                                .try_into()
                                .unwrap(),
                        ) as f32
                            / 32767.0
                    })
                };
                let value = CarMotion {
                    position: std::array::from_fn(|axis| f32_at(c, axis * 4)),
                    forward: direction(24),
                    right: direction(30),
                };
                let valid = value
                    .position
                    .iter()
                    .all(|v| v.is_finite() && v.abs() <= 1_000_000.0)
                    && value.forward.iter().any(|v| *v != 0.0)
                    && value.right.iter().any(|v| *v != 0.0);
                valid.then_some(value)
            });
            if cars[index].is_none() {
                return Err(ParseError::InvalidValue("carMotion"));
            }
            let c = &b[HEADER_SIZE + motion_stride * index..][..motion_stride];
            let orientation_offset = if format == 2025 { 48 } else { 42 };
            let player_dynamics = MotionDynamics {
                velocity_mps: std::array::from_fn(|i| f32_at(c, 12 + i * 4)),
                acceleration_g: (format == 2025)
                    .then(|| [f32_at(c, 36), f32_at(c, 44), f32_at(c, 40)]),
                // The official 2026 structures do not give the quantisation scale.
                acceleration_quantized_native: (format == 2026).then(|| {
                    std::array::from_fn(|i| {
                        i16::from_le_bytes(c[36 + i * 2..38 + i * 2].try_into().unwrap())
                    })
                }),
                orientation_rad: std::array::from_fn(|i| f32_at(c, orientation_offset + i * 4)),
            };
            let valid = player_dynamics
                .velocity_mps
                .iter()
                .chain(player_dynamics.orientation_rad.iter())
                .chain(player_dynamics.acceleration_g.iter().flatten())
                .all(|v| v.is_finite() && v.abs() < 1e6);
            Packet::Motion(
                h,
                Motion {
                    cars,
                    player_dynamics: valid.then_some(player_dynamics),
                },
            )
        }
        6 => {
            let c = &b[HEADER_SIZE + telemetry_stride * index..][..telemetry_stride];
            let gear = c[15] as i8;
            if !(-1..=8).contains(&gear) {
                return Err(ParseError::InvalidValue("gear"));
            }
            if c[19] > 100 || u16_at(c, 20) & 0x8000 != 0 {
                return Err(ParseError::InvalidValue("revLights"));
            }
            Packet::Telemetry(
                h,
                CarTelemetry {
                    speed_kmh: u16_at(c, 0),
                    throttle: finite_range(f32_at(c, 2), 0.0, 1.0, "throttle")?,
                    brake: finite_range(f32_at(c, 10), 0.0, 1.0, "brake")?,
                    gear,
                    rpm: u16_at(c, 16),
                    rev_percent: c[19],
                    rev_bits: u16_at(c, 20),
                    surface_c: c[30..34].try_into().unwrap(),
                    inner_c: c[34..38].try_into().unwrap(),
                    steering: Some(finite_range(f32_at(c, 6), -1.0, 1.0, "steer")?),
                    speed_mps: None,
                    pressure_psi: Some(std::array::from_fn(|i| {
                        f32_at(c, if format == 2025 { 40 } else { 39 } + i * 4)
                    }))
                    .filter(|v| v.iter().all(|v| v.is_finite() && (0.0..=100.0).contains(v))),
                },
            )
        }
        7 => {
            let c = &b[HEADER_SIZE + status_stride * index..][..status_stride];
            if c[41] > 3 {
                return Err(ParseError::InvalidValue("ersDeployMode"));
            }
            Packet::Status(
                h,
                CarStatus {
                    visual_compounds: std::array::from_fn(|car| {
                        if car < cars_in_packet {
                            b[HEADER_SIZE + status_stride * car + 26]
                        } else {
                            0
                        }
                    }),
                    fuel_remaining_laps: finite_range(
                        f32_at(c, 13),
                        -f32::MAX,
                        f32::MAX,
                        "fuelRemainingLaps",
                    )?,
                    max_rpm: u16_at(c, 17),
                    ers_joules: finite_range(f32_at(c, 37), 0.0, f32::MAX, "ersStoreEnergy")?,
                    deploy_mode: c[41],
                    harvested_mguk_joules: finite_range(
                        f32_at(c, 42),
                        0.0,
                        f32::MAX,
                        "ersHarvestedThisLapMGUK",
                    )?,
                    // The 2025 wire format has no harvest limit; zero means unavailable.
                    harvest_limit_joules: finite_range(
                        if format == 2026 { f32_at(c, 50) } else { 0.0 },
                        0.0,
                        f32::MAX,
                        "ersHarvestLimitPerLap",
                    )?,
                    deployed_joules: finite_range(
                        f32_at(c, status_stride - 5),
                        0.0,
                        f32::MAX,
                        "ersDeployedThisLap",
                    )?,
                    paused: boolean(c[status_stride - 1], "networkPaused")?,
                    fia_flag: (c[28] <= 3).then_some(c[28]),
                    fuel_kg: Some(finite_range(f32_at(c, 5), 0.0, 1000.0, "fuelInTank")?),
                    fuel_capacity_kg: Some(finite_range(
                        f32_at(c, 9),
                        0.0,
                        1000.0,
                        "fuelCapacity",
                    )?),
                    actual_compound: Some(c[25]),
                    tyre_age_laps: Some(c[27]),
                    traction_control: (c[0] <= 2).then_some(c[0]),
                    abs: (c[1] <= 1).then_some(c[1] != 0),
                },
            )
        }
        10 => {
            let c = &b[HEADER_SIZE + 46 * index..][..46];
            let mut wear = [0.0; 4];
            for (i, v) in wear.iter_mut().enumerate() {
                *v = finite_range(f32_at(c, i * 4), 0.0, 100.0, "tyresWear")?;
            }
            Packet::Damage(h, Damage { wear })
        }
        5 => {
            let c = &b[HEADER_SIZE + 50 * index..][..50];
            let setup = CarSetup {
                wings: [c[0], c[1]],
                differential_pct: [c[2], c[3]],
                camber_deg: [f32_at(c, 4), f32_at(c, 8)],
                toe_deg: [f32_at(c, 12), f32_at(c, 16)],
                suspension: [c[20], c[21]],
                anti_roll_bars: [c[22], c[23]],
                ride_height: [c[24], c[25]],
                brake_pressure_pct: c[26],
                brake_bias_pct: c[27],
                engine_braking_pct: c[28],
                tyre_pressure_psi: std::array::from_fn(|i| f32_at(c, 29 + i * 4)),
                ballast: c[45],
                fuel_load_kg: f32_at(c, 46),
            };
            if setup
                .camber_deg
                .iter()
                .chain(setup.toe_deg.iter())
                .any(|v| !v.is_finite() || v.abs() > 90.0)
                || setup
                    .tyre_pressure_psi
                    .iter()
                    .any(|v| !v.is_finite() || !(0.0..=100.0).contains(v))
                || !setup.fuel_load_kg.is_finite()
                || !(0.0..=1000.0).contains(&setup.fuel_load_kg)
                || [c[2], c[3], c[26], c[27], c[28]].iter().any(|v| *v > 100)
            {
                return Err(ParseError::InvalidValue("carSetup"));
            }
            Packet::Setup(h, setup)
        }
        13 => {
            let array = |offset| std::array::from_fn(|i| f32_at(b, HEADER_SIZE + offset + i * 4));
            let value = MotionEx {
                wheel_speed_native: array(48),
                wheel_slip_ratio: array(64),
                wheel_slip_angle_rad: array(80),
                angular_velocity_rad_s: std::array::from_fn(|i| {
                    f32_at(b, HEADER_SIZE + 144 + i * 4)
                }),
            };
            if value
                .wheel_speed_native
                .iter()
                .chain(value.wheel_slip_ratio.iter())
                .chain(value.wheel_slip_angle_rad.iter())
                .chain(value.angular_velocity_rad_s.iter())
                .any(|v| !v.is_finite() || v.abs() > 1e6)
            {
                return Err(ParseError::InvalidValue("motionEx"));
            }
            Packet::MotionEx(h, value)
        }
        16 => {
            let c = &b[HEADER_SIZE + 10 * index..][..10];
            Packet::Aero(
                h,
                Aero {
                    straight: boolean(c[0], "activeAeroMode")?,
                    available: boolean(c[1], "activeAeroAvailable")?,
                    activation_distance_m: u16_at(c, 2),
                    overtake_available: boolean(c[4], "overtakeAvailable")?,
                    overtake_active: boolean(c[5], "overtakeActive")?,
                    overtake_distance_m: u16_at(c, 6),
                    regulations_2026: boolean(c[8], "2026Regulations")?,
                },
            )
        }
        1 => Packet::Session(
            h,
            SessionData {
                total_laps: b[HEADER_SIZE + 3],
                track_length_m: u16_at(b, HEADER_SIZE + 4),
                track_id: b[HEADER_SIZE + 7] as i8,
                paused: boolean(b[HEADER_SIZE + 14], "gamePaused")?,
                formula: b[HEADER_SIZE + 8],
                session_type: b[HEADER_SIZE + 6],
                spectating: boolean(b[HEADER_SIZE + 15], "isSpectating")?,
                safety_car: (b[HEADER_SIZE + 124] <= 3).then_some(b[HEADER_SIZE + 124]),
                weather: (b[29] <= 5).then_some(b[29]),
                track_temperature_c: Some(b[30] as i8),
                air_temperature_c: Some(b[31] as i8),
                network_game: match b[HEADER_SIZE + 125] {
                    0 => Some(false),
                    1 => Some(true),
                    _ => None,
                },
            },
        ),
        2 => {
            let cars = &b[HEADER_SIZE..HEADER_SIZE + 57 * cars_in_packet];
            let car = &cars[57 * index..][..57];
            let result = car[45];
            let driver_status = car[44];
            if driver_status > 4 {
                return Err(ParseError::InvalidValue("driverStatus"));
            }
            if result > 7 {
                return Err(ParseError::InvalidValue("resultStatus"));
            }
            let position = car[32];
            if position as usize > cars_in_packet {
                return Err(ParseError::InvalidValue("carPosition"));
            }
            let mut gap_behind_ms = None;
            if result == 2 && (1..cars_in_packet as u8).contains(&position) {
                // The following car's interval to its race predecessor is our rear gap.
                if let Some(behind) = cars
                    .chunks_exact(57)
                    .find(|other| other[32] == position + 1 && other[45] == 2)
                {
                    let millis = u16_at(behind, 14);
                    // Transient opponent intervals must not discard the player's lap or visibility.
                    gap_behind_ms = (millis < 60_000)
                        .then_some(u32::from(behind[16]) * 60_000 + u32::from(millis));
                }
            }
            let neighbour = |target: u8, interval: Option<u32>| {
                let mut matches = cars
                    .chunks_exact(57)
                    .enumerate()
                    .filter(|(_, other)| other[32] == target && other[45] == 2);
                let (car_index, other) = matches.next()?;
                if matches.next().is_some() || !(1..=4).contains(&other[44]) {
                    return None;
                }
                Some(CarGap {
                    car_index: car_index as u8,
                    millis: interval?,
                })
            };
            let mut race_gaps = [None; 2];
            if result == 2 && (1..=4).contains(&driver_status) {
                if position > 1 {
                    let millis = u16_at(car, 14);
                    // A bad front interval must not discard the existing rear-gap data.
                    let interval = (millis < 60_000)
                        .then_some(u32::from(car[16]) * 60_000 + u32::from(millis));
                    race_gaps[0] = neighbour(position - 1, interval);
                }
                if (1..cars_in_packet as u8).contains(&position) {
                    race_gaps[1] = neighbour(position + 1, gap_behind_ms);
                }
            }
            Packet::Lap(
                h,
                LapData {
                    radar_active: std::array::from_fn(|i| {
                        i < cars_in_packet
                            && cars[57 * i + 45] == 2
                            && (1..=4).contains(&cars[57 * i + 44])
                    }),
                    position,
                    race_positions: std::array::from_fn(|index| {
                        if index >= cars_in_packet {
                            return 0;
                        }
                        let other = &cars[57 * index..][..57];
                        if other[45] == 2
                            && (1..=4).contains(&other[44])
                            && (1..=cars_in_packet as u8).contains(&other[32])
                        {
                            other[32]
                        } else {
                            0
                        }
                    }),
                    race_laps: std::array::from_fn(|index| {
                        if index < cars_in_packet {
                            cars[57 * index + 33]
                        } else {
                            0
                        }
                    }),
                    result_status: result,
                    driver_status,
                    current_lap: car[33],
                    distance_m: f32_at(car, 20).is_finite().then(|| f32_at(car, 20)),
                    pit_status: car[34],
                    gap_behind_ms,
                    race_gaps,
                    race_control: RaceControl {
                        penalty_seconds: car[38],
                        warnings: car[39],
                        drive_through: car[41],
                        stop_go: car[42],
                    },
                    // Bad timing must not discard the existing race standings.
                    timing: lap_timing(car),
                },
            )
        }
        11 => {
            let car = b[29];
            if car as usize >= cars_in_packet {
                return Err(ParseError::InvalidValue("historyCarIndex"));
            }
            if car != player {
                return Ok(Packet::Ignored(h));
            }
            let laps = b[30] as usize;
            // Best-lap numbers are not used as local array indices; TT can report 199 here.
            if laps > 100 || b[31] > 8 {
                return Err(ParseError::InvalidValue("historyCounts"));
            }
            let mut history = LapHistory {
                // The final history record is the current, incomplete lap.
                completed_laps: laps.saturating_sub(1) as u8,
                ..LapHistory::default()
            };
            let mut records = HistoryRecords {
                completed: history.completed_laps,
                laps: [HistoryRecord::default(); 100],
            };
            for lap in 0..laps {
                let offset = 36 + lap * 14;
                let valid = b[offset + 13];
                if valid & !0x0f != 0 {
                    return Err(ParseError::InvalidValue("lapValidBitFlags"));
                }
                if lap >= history.completed_laps as usize {
                    continue;
                }
                let time = u32_at(b, offset);
                records.laps[lap] = HistoryRecord {
                    total_ms: time,
                    valid: valid & 1 != 0,
                };
                let time = (valid & 1 != 0 && time > 0).then_some(time);
                if lap + 1 == history.completed_laps as usize {
                    history.last_lap_ms = time;
                } else if let Some(time) = time {
                    history.best_before_last_ms = Some(
                        history
                            .best_before_last_ms
                            .map_or(time, |best| best.min(time)),
                    );
                }
            }
            Packet::HistoryRecords(h, history, records)
        }
        4 => {
            if b[29] as usize > cars_in_packet {
                return Err(ParseError::InvalidValue("numActiveCars"));
            }
            Packet::Participants(
                h,
                Participants {
                    active_cars: b[29],
                    telemetry_public: std::array::from_fn(|i| {
                        if i >= usize::from(b[29]) {
                            return None;
                        }
                        let at = 30 + participant_stride * i + if format == 2025 { 39 } else { 42 };
                        match b[at] {
                            0 => Some(false),
                            1 => Some(true),
                            _ => None,
                        }
                    }),
                    team_ids: std::array::from_fn(|i| {
                        if i >= cars_in_packet {
                            return u16::MAX;
                        }
                        let offset = 30 + participant_stride * i;
                        if format == 2025 {
                            u16::from(b[offset + 3])
                        } else {
                            u16_at(b, offset + 5)
                        }
                    }),
                    livery_colours: std::array::from_fn(|i| {
                        if i >= cars_in_packet {
                            return None;
                        }
                        let offset =
                            30 + participant_stride * i + if format == 2025 { 44 } else { 47 };
                        (1..=4)
                            .contains(&b[offset])
                            .then(|| b[offset + 1..offset + 4].try_into().unwrap())
                    }),
                    names: std::array::from_fn(|i| {
                        if i >= cars_in_packet {
                            return [0; 32];
                        }
                        let name =
                            30 + participant_stride * i + if format == 2025 { 7 } else { 10 };
                        b[name..name + 32].try_into().unwrap()
                    }),
                },
            )
        }
        3 if &b[29..33] == b"OVTK" => {
            let (passing, passed) = (b[33], b[34]);
            if passing as usize >= cars_in_packet
                || passed as usize >= cars_in_packet
                || passing == passed
            {
                return Err(ParseError::InvalidValue("overtakeVehicleIdx"));
            }
            Packet::Overtake(h, passing, passed)
        }
        3 if &b[29..33] == b"FLBK" => Packet::Flashback(
            h,
            Flashback {
                frame: u32_at(b, 33),
                session_time: finite_range(f32_at(b, 37), 0.0, f32::MAX, "flashbackSessionTime")?,
            },
        ),
        3 => Packet::Event(h, b[29..33].try_into().unwrap()),
        200 => {
            let key_length = b[34..98]
                .iter()
                .position(|&b| b == 0)
                .ok_or(ParseError::InvalidValue("swoftyTrack"))?;
            let mut key = [0; 64];
            key[..key_length].copy_from_slice(&b[34..34 + key_length]);
            let track = SwoftyTrack {
                id: u32_at(b, 29),
                game_id: b[33],
                key,
            };
            if track.id < 256 || track.key().is_none() {
                return Err(ParseError::InvalidValue("swoftyTrack"));
            }
            Packet::SwoftyTrack(h, track)
        }
        _ => Packet::Ignored(h),
    })
}

fn lap_timing(car: &[u8]) -> Option<LapTiming> {
    if car[36] > 2 || car[37] > 1 || u16_at(car, 8) >= 60_000 || u16_at(car, 11) >= 60_000 {
        return None;
    }
    let distance_m = f32_at(car, 20);
    if !distance_m.is_finite() {
        return None;
    }
    Some(LapTiming {
        last_ms: u32_at(car, 0),
        current_ms: u32_at(car, 4),
        distance_m,
        sector: car[36],
        sectors_ms: [8, 11].map(|offset| {
            let millis = u32::from(car[offset + 2]) * 60_000 + u32::from(u16_at(car, offset));
            (millis > 0).then_some(millis)
        }),
        invalid: car[37] == 1,
    })
}

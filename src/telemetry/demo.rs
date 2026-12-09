//! Synthetic data is opt-in and never used as a fallback for missing UDP values.
use super::protocol::*;

pub const DEMO_ERS_CAPACITY: f32 = 4_000_000.0;
pub const DEMO_DEPLOY_LIMIT: f32 = 13_000_000.0;

pub fn sample(seconds: f32, frame: u32) -> [Packet; 9] {
    let phase = (seconds * 0.33).sin();
    let zone_seconds = seconds.rem_euclid(18.0);
    let speed = (190.0 + phase * 125.0).max(0.0);
    let gear = ((speed / 43.0) as i8 + 1).clamp(1, 8);
    let rpm = (6500.0 + (speed % 43.0) * 155.0) as u16;
    let gap_behind_ms = (1_800.0 + phase * 1_200.0).round() as u32;
    let lights = ((rpm as f32 - 7500.0) / 350.0).clamp(0.0, 15.0) as u32;
    let h = Header {
        format: 2026,
        game_year: 25,
        major: 1,
        minor: 0,
        packet_id: 6,
        session_uid: 0xDE00_2026,
        session_time: seconds,
        frame,
        overall_frame: frame,
        player: 23,
    };
    let tel = CarTelemetry {
        speed_kmh: speed as u16,
        throttle: (phase + 0.6).clamp(0.0, 1.0),
        brake: (-phase - 0.25).clamp(0.0, 1.0),
        gear,
        rpm,
        rev_percent: (lights * 100 / 15) as u8,
        rev_bits: ((1u32 << lights) - 1) as u16,
        surface_c: [98, 102, 94, 97].map(|v| (v as f32 + phase * 9.0) as u8),
        inner_c: [94, 96, 90, 92],
        steering: Some(phase * 0.25),
        pressure_psi: Some([23.0, 23.0, 24.0, 24.0]),
        ..CarTelemetry::default()
    };
    let history = LapHistory {
        completed_laps: 2,
        last_lap_ms: Some(match (seconds / 6.0) as u32 % 3 {
            0 => 90_230,
            1 => 89_880,
            _ => 90_000,
        }),
        best_before_last_ms: Some(90_000),
    };
    let mut records = HistoryRecords {
        completed: 2,
        laps: [HistoryRecord::default(); 100],
    };
    records.laps[0] = HistoryRecord {
        total_ms: 90_000,
        valid: true,
    };
    records.laps[1] = HistoryRecord {
        total_ms: history.last_lap_ms.unwrap(),
        valid: true,
    };
    [
        Packet::Telemetry(h, tel),
        Packet::Status(
            Header { packet_id: 7, ..h },
            CarStatus {
                visual_compounds: std::array::from_fn(|car| match car {
                    0 => 17,
                    1 => 16,
                    23 => 18,
                    _ => 0,
                }),
                fuel_remaining_laps: 0.75 + phase * 1.55,
                max_rpm: 15000,
                ers_joules: DEMO_ERS_CAPACITY * (0.58 + phase * 0.27),
                deploy_mode: (seconds / 4.0).rem_euclid(4.0) as u8,
                harvested_mguk_joules: 8_500_000.0 * 0.4,
                harvest_limit_joules: 8_500_000.0,
                deployed_joules: DEMO_DEPLOY_LIMIT * 0.55,
                paused: false,
                fia_flag: None,
                fuel_kg: Some(5.0),
                fuel_capacity_kg: Some(110.0),
                actual_compound: Some(18),
                tyre_age_laps: Some(3),
                traction_control: Some(0),
                abs: Some(false),
            },
        ),
        Packet::Damage(
            Header { packet_id: 10, ..h },
            Damage {
                wear: [18.0, 22.0, 13.0, 15.0],
            },
        ),
        Packet::Aero(
            Header { packet_id: 16, ..h },
            Aero {
                straight: (12.0..16.0).contains(&zone_seconds),
                available: (10.0..16.0).contains(&zone_seconds),
                activation_distance_m: if zone_seconds < 10.0 {
                    ((10.0 - zone_seconds) * 70.0).ceil() as u16
                } else {
                    0
                },
                overtake_available: phase > 0.0,
                overtake_active: phase > 0.75,
                overtake_distance_m: 0,
                regulations_2026: true,
            },
        ),
        Packet::HistoryRecords(Header { packet_id: 11, ..h }, history, records),
        Packet::Lap(
            Header { packet_id: 2, ..h },
            LapData {
                radar_active: std::array::from_fn(|i| matches!(i, 0 | 1 | 23)),
                position: 2,
                race_positions: std::array::from_fn(|car| match car {
                    0 => 3,
                    1 => 1,
                    23 => 2,
                    _ => 0,
                }),
                race_laps: std::array::from_fn(|car| if matches!(car, 0 | 1 | 23) { 3 } else { 0 }),
                result_status: 2,
                driver_status: 4,
                current_lap: 3,
                distance_m: Some((seconds / 90.0).fract() * 5793.0),
                pit_status: 0,
                gap_behind_ms: Some(gap_behind_ms),
                race_gaps: [
                    Some(CarGap {
                        car_index: 1,
                        millis: (1_500.0 + phase * 700.0).round() as u32,
                    }),
                    Some(CarGap {
                        car_index: 0,
                        millis: gap_behind_ms,
                    }),
                ],
                race_control: RaceControl::default(),
                timing: None,
            },
        ),
        Packet::Session(
            Header { packet_id: 1, ..h },
            SessionData {
                total_laps: 18,
                track_id: 11,
                track_length_m: 5793,
                formula: 13,
                session_type: 18,
                weather: Some(0),
                track_temperature_c: Some(30),
                air_temperature_c: Some(25),
                network_game: Some(false),
                ..SessionData::default()
            },
        ),
        Packet::Participants(
            Header { packet_id: 4, ..h },
            Participants {
                active_cars: 3,
                telemetry_public: [None; CAR_COUNT],
                team_ids: std::array::from_fn(|i| {
                    if i == 0 {
                        4
                    } else if matches!(i, 1 | 23) {
                        8
                    } else {
                        u16::MAX
                    }
                }),
                livery_colours: [None; CAR_COUNT],
                names: std::array::from_fn(|i| {
                    let mut name = [0; 32];
                    let text: &[u8] = match i {
                        23 => b"NORRIS",
                        0 => b"STROLL",
                        1 => b"PIASTRI",
                        _ => b"",
                    };
                    name[..text.len()].copy_from_slice(text);
                    name
                }),
            },
        ),
        Packet::Motion(
            Header { packet_id: 0, ..h },
            Motion {
                cars: std::array::from_fn(|i| {
                    let position = match i {
                        23 => [100.0, 10.0, 200.0],
                        0 => [103.0, 10.0, 200.0 - 12.0 * (seconds * 0.22).sin()],
                        1 => [96.5, 10.0, 200.0 + 15.0 * (seconds * 0.18).cos()],
                        _ => return None,
                    };
                    Some(CarMotion {
                        position,
                        forward: [0.0, 0.0, 1.0],
                        right: [1.0, 0.0, 0.0],
                    })
                }),
                player_dynamics: Some(MotionDynamics {
                    acceleration_quantized_native: Some([0; 3]),
                    ..MotionDynamics::default()
                }),
            },
        ),
    ]
}

/// Encodes only the documented fields used by this application. Intended for
/// the explicit external UDP simulator and deterministic test fixtures.
pub fn encode(packet: Packet, buffer: &mut [u8]) -> usize {
    let h = packet.header();
    let size = match packet {
        Packet::Motion(..) => MOTION_SIZE,
        Packet::Telemetry(..) => TELEMETRY_SIZE,
        Packet::Status(..) => STATUS_SIZE,
        Packet::Damage(..) => DAMAGE_SIZE,
        Packet::Aero(..) => AERO_SIZE,
        Packet::History(..) | Packet::HistoryRecords(..) => HISTORY_SIZE,
        Packet::Lap(..) => LAP_SIZE,
        Packet::Session(..) => 926,
        Packet::Participants(..) => PARTICIPANTS_SIZE,
        Packet::Overtake(..) => 45,
        _ => return 0,
    };
    if buffer.len() < size {
        return 0;
    }
    let b = &mut buffer[..size];
    b.fill(0);
    b[0..2].copy_from_slice(&2026u16.to_le_bytes());
    b[2] = h.game_year;
    b[3] = h.major;
    b[4] = h.minor;
    b[5] = 1;
    b[6] = h.packet_id;
    b[7..15].copy_from_slice(&h.session_uid.to_le_bytes());
    b[15..19].copy_from_slice(&h.session_time.to_le_bytes());
    b[19..23].copy_from_slice(&h.frame.to_le_bytes());
    b[23..27].copy_from_slice(&h.overall_frame.to_le_bytes());
    b[27] = h.player;
    b[28] = 255;
    if let Packet::Motion(_, motion) = packet {
        for (i, car) in motion.cars.iter().enumerate() {
            if let Some(car) = car {
                let offset = HEADER_SIZE + 54 * i;
                for axis in 0..3 {
                    b[offset + axis * 4..offset + axis * 4 + 4]
                        .copy_from_slice(&car.position[axis].to_le_bytes());
                    for (start, direction) in [(24, car.forward), (30, car.right)] {
                        let value = (direction[axis].clamp(-1.0, 1.0) * 32767.0).round() as i16;
                        let at = offset + start + axis * 2;
                        b[at..at + 2].copy_from_slice(&value.to_le_bytes());
                    }
                }
            }
        }
        if let Some(value) = motion.player_dynamics {
            let offset = HEADER_SIZE + 54 * usize::from(h.player);
            for i in 0..3 {
                b[offset + 12 + i * 4..offset + 16 + i * 4]
                    .copy_from_slice(&value.velocity_mps[i].to_le_bytes());
                b[offset + 42 + i * 4..offset + 46 + i * 4]
                    .copy_from_slice(&value.orientation_rad[i].to_le_bytes());
                b[offset + 36 + i * 2..offset + 38 + i * 2].copy_from_slice(
                    &value.acceleration_quantized_native.unwrap_or([0; 3])[i].to_le_bytes(),
                );
            }
        }
        return size;
    }
    if let Packet::Participants(_, participants) = packet {
        b[29] = participants.active_cars;
        for (index, name) in participants.names.iter().enumerate() {
            b[30 + 60 * index + 42] = participants.telemetry_public[index].map_or(255, u8::from);
            let team = 30 + 60 * index + 5;
            b[team..team + 2].copy_from_slice(&participants.team_ids[index].to_le_bytes());
            if let Some(colour) = participants.livery_colours[index] {
                let at = 30 + 60 * index + 47;
                b[at] = 1;
                b[at + 1..at + 4].copy_from_slice(&colour);
            }
            let offset = 30 + 60 * index + 10;
            b[offset..offset + 32].copy_from_slice(name);
        }
        return size;
    }
    if let Packet::Session(_, session) = packet {
        b[29] = session.weather.unwrap_or(0);
        b[30] = session.track_temperature_c.unwrap_or(0) as u8;
        b[31] = session.air_temperature_c.unwrap_or(0) as u8;
        b[HEADER_SIZE + 3] = session.total_laps;
        b[HEADER_SIZE + 4..HEADER_SIZE + 6].copy_from_slice(&session.track_length_m.to_le_bytes());
        b[HEADER_SIZE + 6] = session.session_type;
        b[HEADER_SIZE + 7] = session.track_id as u8;
        b[HEADER_SIZE + 8] = session.formula;
        b[HEADER_SIZE + 14] = session.paused as u8;
        b[HEADER_SIZE + 15] = session.spectating as u8;
        b[HEADER_SIZE + 124] = session.safety_car.unwrap_or(255);
        b[HEADER_SIZE + 125] = session.network_game.map_or(255, u8::from);
        return size;
    }
    if let Packet::Lap(_, lap) = packet {
        for (car_index, position) in lap.race_positions.into_iter().enumerate() {
            if car_index != usize::from(h.player) && position > 0 {
                if usize::from(position) > CAR_COUNT {
                    return 0;
                }
                let car = HEADER_SIZE + 57 * car_index;
                b[car + 32] = position;
                b[car + 33] = lap.race_laps[car_index];
                b[car + 44] = 4;
                b[car + 45] = 2;
            }
        }
        let offset = HEADER_SIZE + 57 * h.player as usize;
        let position = if lap.position == 0 {
            if lap.race_gaps[0].is_some() { 2 } else { 1 }
        } else {
            lap.position
        };
        b[offset + 32] = position;
        b[offset + 33] = lap.current_lap;
        b[offset + 34] = lap.pit_status;
        b[offset + 20..offset + 24]
            .copy_from_slice(&lap.distance_m.unwrap_or(f32::NAN).to_le_bytes());
        b[offset + 44] = lap.driver_status;
        b[offset + 45] = lap.result_status;
        b[offset + 38] = lap.race_control.penalty_seconds;
        b[offset + 39] = lap.race_control.warnings;
        b[offset + 41] = lap.race_control.drive_through;
        b[offset + 42] = lap.race_control.stop_go;
        if let Some(timing) = lap.timing {
            b[offset..offset + 4].copy_from_slice(&timing.last_ms.to_le_bytes());
            b[offset + 4..offset + 8].copy_from_slice(&timing.current_ms.to_le_bytes());
            b[offset + 20..offset + 24].copy_from_slice(&timing.distance_m.to_le_bytes());
            b[offset + 36] = timing.sector;
            b[offset + 37] = u8::from(timing.invalid);
            for (offset, time) in [offset + 8, offset + 11].into_iter().zip(timing.sectors_ms) {
                let time = time.unwrap_or(0);
                if time / 60_000 > u32::from(u8::MAX) {
                    return 0;
                }
                b[offset..offset + 2].copy_from_slice(&((time % 60_000) as u16).to_le_bytes());
                b[offset + 2] = (time / 60_000) as u8;
            }
        } else {
            // Mark absent synthetic timing explicitly, rather than encode a valid zero lap.
            b[offset + 36] = 255;
        }
        if let Some(ahead) = lap.race_gaps[0] {
            if ahead.car_index as usize >= CAR_COUNT
                || ahead.car_index == h.player
                || ahead.millis / 60_000 > u8::MAX as u32
            {
                return 0;
            }
            b[offset + 14..offset + 16]
                .copy_from_slice(&((ahead.millis % 60_000) as u16).to_le_bytes());
            b[offset + 16] = (ahead.millis / 60_000) as u8;
            let other = HEADER_SIZE + 57 * ahead.car_index as usize;
            b[other + 32] = position - 1;
            b[other + 44] = 4;
            b[other + 45] = 2;
        }
        if let Some(gap) = lap.gap_behind_ms {
            if gap / 60_000 > u8::MAX as u32 {
                return 0;
            }
            let index = lap.race_gaps[1]
                .map_or(((h.player as usize + 1) % CAR_COUNT) as u8, |gap| {
                    gap.car_index
                });
            if index as usize >= CAR_COUNT
                || index == h.player
                || lap.race_gaps[0].is_some_and(|ahead| ahead.car_index == index)
            {
                return 0;
            }
            let behind = HEADER_SIZE + 57 * index as usize;
            b[behind + 32] = position + 1;
            b[behind + 44] = 4;
            b[behind + 45] = 2;
            b[behind + 14..behind + 16].copy_from_slice(&((gap % 60_000) as u16).to_le_bytes());
            b[behind + 16] = (gap / 60_000) as u8;
        }
        return size;
    }
    if let Packet::HistoryRecords(_, _, records) = packet {
        if records.completed > 99 {
            return 0;
        }
        b[29] = h.player;
        b[30] = records.completed + 1;
        for (i, record) in records.laps[..usize::from(records.completed)]
            .iter()
            .enumerate()
        {
            let offset = 36 + i * 14;
            b[offset..offset + 4].copy_from_slice(&record.total_ms.to_le_bytes());
            b[offset + 13] = if record.valid { 15 } else { 0 };
        }
        return size;
    }
    if let Packet::History(_, history) = packet {
        if history.completed_laps > 99 {
            return 0;
        }
        b[29] = h.player;
        b[30] = history.completed_laps + 1;
        if let Some(best) = history
            .best_before_last_ms
            .filter(|_| history.completed_laps > 1)
        {
            b[32] = 1;
            b[36..40].copy_from_slice(&best.to_le_bytes());
            b[49] = 0x0f;
        }
        if let Some(last) = history.last_lap_ms.filter(|_| history.completed_laps > 0) {
            let offset = 36 + (history.completed_laps as usize - 1) * 14;
            b[offset..offset + 4].copy_from_slice(&last.to_le_bytes());
            b[offset + 13] = 0x0f;
        }
        return size;
    }
    if let Packet::Overtake(_, passing, passed) = packet {
        if usize::from(passing) >= CAR_COUNT
            || usize::from(passed) >= CAR_COUNT
            || passing == passed
        {
            return 0;
        }
        b[29..33].copy_from_slice(b"OVTK");
        b[33] = passing;
        b[34] = passed;
        return size;
    }
    let stride = match packet {
        Packet::Damage(..) => 46,
        Packet::Aero(..) => 10,
        _ => 59,
    };
    let c = &mut b[HEADER_SIZE + stride * h.player as usize..];
    match packet {
        Packet::Telemetry(_, t) => {
            c[0..2].copy_from_slice(&t.speed_kmh.to_le_bytes());
            c[2..6].copy_from_slice(&t.throttle.to_le_bytes());
            c[6..10].copy_from_slice(&t.steering.unwrap_or(0.0).to_le_bytes());
            c[10..14].copy_from_slice(&t.brake.to_le_bytes());
            c[15] = t.gear as u8;
            c[16..18].copy_from_slice(&t.rpm.to_le_bytes());
            c[19] = t.rev_percent;
            c[20..22].copy_from_slice(&t.rev_bits.to_le_bytes());
            c[30..34].copy_from_slice(&t.surface_c);
            c[34..38].copy_from_slice(&t.inner_c);
            for (i, value) in t.pressure_psi.unwrap_or([0.0; 4]).iter().enumerate() {
                c[39 + i * 4..43 + i * 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        Packet::Status(_, s) => {
            c[0] = s.traction_control.unwrap_or(0);
            c[1] = u8::from(s.abs.unwrap_or(false));
            c[5..9].copy_from_slice(&s.fuel_kg.unwrap_or(0.0).to_le_bytes());
            c[9..13].copy_from_slice(&s.fuel_capacity_kg.unwrap_or(0.0).to_le_bytes());
            c[25] = s.actual_compound.unwrap_or(0);
            c[27] = s.tyre_age_laps.unwrap_or(0);
            c[13..17].copy_from_slice(&s.fuel_remaining_laps.to_le_bytes());
            c[17..19].copy_from_slice(&s.max_rpm.to_le_bytes());
            c[37..41].copy_from_slice(&s.ers_joules.to_le_bytes());
            c[41] = s.deploy_mode;
            c[42..46].copy_from_slice(&s.harvested_mguk_joules.to_le_bytes());
            c[50..54].copy_from_slice(&s.harvest_limit_joules.to_le_bytes());
            c[54..58].copy_from_slice(&s.deployed_joules.to_le_bytes());
            c[58] = s.paused as u8;
            c[28] = s.fia_flag.unwrap_or(255);
            for (index, compound) in s.visual_compounds.into_iter().enumerate() {
                b[HEADER_SIZE + 59 * index + 26] = compound;
            }
        }
        Packet::Damage(_, d) => {
            for (i, v) in d.wear.iter().enumerate() {
                c[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
        Packet::Aero(_, a) => {
            c[0] = a.straight as u8;
            c[1] = a.available as u8;
            c[2..4].copy_from_slice(&a.activation_distance_m.to_le_bytes());
            c[4] = a.overtake_available as u8;
            c[5] = a.overtake_active as u8;
            c[6..8].copy_from_slice(&a.overtake_distance_m.to_le_bytes());
            c[8] = a.regulations_2026 as u8;
        }
        _ => (),
    }
    size
}

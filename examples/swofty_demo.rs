//! Explicit synthetic publisher for testing this app without Swofty or the game.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use f1_halo_telemetry::{
        telemetry::{demo, sources::swofty::*},
        udp::Pacer,
    };
    use std::{
        net::UdpSocket,
        sync::atomic::{AtomicU64, Ordering},
        time::{Duration, Instant},
    };
    use windows::{
        Win32::{
            Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, INVALID_HANDLE_VALUE},
            System::Memory::*,
        },
        core::PCWSTR,
    };
    let seconds: f64 = std::env::args()
        .nth(1)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(10.0);
    if !seconds.is_finite() || !(0.1..=3600.0).contains(&seconds) {
        return Err("Duration: 0.1..3600 seconds".into());
    }
    let destination = std::env::args().nth(2).filter(|v| v != "-");
    let fixture = match std::env::args().nth(3).as_deref().unwrap_or("7") {
        "7" => include_bytes!("../tests/fixtures/swofty-live-v1.bin"),
        "9" => include_bytes!("../tests/fixtures/swofty-live-v1-sdk9.bin"),
        "10" => include_bytes!("../tests/fixtures/swofty-live-v1-sdk10.bin"),
        _ => return Err("Synthetic SDK fixture: 7, 9 or 10".into()),
    };
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    let wide: Vec<_> = BRIDGE_NAME.encode_utf16().chain(Some(0)).collect();
    // SAFETY: this test producer owns the entire mapping and refuses an existing game feed.
    unsafe {
        let handle = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            None,
            PAGE_READWRITE,
            0,
            BRIDGE_SIZE as u32,
            PCWSTR(wide.as_ptr()),
        )?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle)?;
            return Err("A Swofty bridge already exists; simulator refused to overwrite it".into());
        }
        let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, BRIDGE_SIZE);
        if view.Value.is_null() {
            CloseHandle(handle)?;
            return Err("Cannot map synthetic feed".into());
        }
        let base = view.Value.cast::<u8>();
        let seq = &*base.add(8).cast::<AtomicU64>();
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let start = Instant::now();
            let pacer = Pacer::new();
            let mut buffer = [0; 1470];
            println!(
                "EXPLICIT SYNTHETIC SWOFTY FEED; {seconds} s; UDP complement: {destination:?}"
            );
            let mut bytes = *fixture;
            bytes[24..32].copy_from_slice(&u64::from(std::process::id()).to_le_bytes());
            for frame in 1u32.. {
                if start.elapsed().as_secs_f64() >= seconds {
                    break;
                }
                let packets = demo::sample(start.elapsed().as_secs_f32(), frame);
                // In mixed mode match only verified local identity/progress; vehicle and UDP slots differ.
                if let Some(address) = &destination {
                    for packet in packets {
                        // The UDP demo exercises slot 23; its Mixed fixture must include that active slot.
                        let packet = match packet {
                            f1_halo_telemetry::telemetry::Packet::Participants(h, mut names) => {
                                names.active_cars = names.active_cars.max(h.player + 1);
                                f1_halo_telemetry::telemetry::Packet::Participants(h, names)
                            }
                            other => other,
                        };
                        if let f1_halo_telemetry::telemetry::Packet::Telemetry(_, t) = packet {
                            let at = 480 + 544;
                            bytes[at + 28..at + 32]
                                .copy_from_slice(&(f32::from(t.speed_kmh) / 3.6).to_le_bytes());
                        }
                        if let f1_halo_telemetry::telemetry::Packet::Lap(_, lap) = packet {
                            let at = 480 + 544;
                            bytes[at + 132..at + 136]
                                .copy_from_slice(&(i32::from(lap.current_lap) - 1).to_le_bytes());
                            bytes[at + 136..at + 140]
                                .copy_from_slice(&lap.distance_m.unwrap_or(0.0).to_le_bytes());
                        }
                        if let f1_halo_telemetry::telemetry::Packet::Session(_, session) = packet {
                            bytes[56..60]
                                .copy_from_slice(&u32::from(session.session_type).to_le_bytes());
                            bytes[88..92]
                                .copy_from_slice(&f32::from(session.track_length_m).to_le_bytes());
                        }
                        if let f1_halo_telemetry::telemetry::Packet::Participants(h, names) = packet
                        {
                            let at = 480 + 544 + 416;
                            bytes[at..at + 128].fill(0);
                            if let Some(name) = names.name(h.player) {
                                bytes[at..at + name.len()].copy_from_slice(name.as_bytes());
                            }
                        }
                        let length = demo::encode(packet, &mut buffer);
                        socket.send_to(&buffer[..length], address)?;
                    }
                }
                bytes[16..24].copy_from_slice(&u64::from(frame).to_le_bytes());
                seq.fetch_add(1, Ordering::SeqCst);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), base, 8);
                std::ptr::copy_nonoverlapping(
                    bytes.as_ptr().add(16),
                    base.add(16),
                    BRIDGE_SIZE - 16,
                );
                seq.fetch_add(1, Ordering::SeqCst);
                pacer.wait_until(start + Duration::from_secs_f64(f64::from(frame) / 60.0));
            }
            Ok(())
        })();
        UnmapViewOfFile(view)?;
        CloseHandle(handle)?;
        result
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The Swofty shared-memory simulator requires Windows.");
}

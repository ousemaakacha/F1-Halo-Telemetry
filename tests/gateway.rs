use f1_halo_telemetry::{
    gateway::{Config, Gateway},
    telemetry::{Packet, demo},
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, UdpSocket},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn consumer() -> UdpSocket {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    socket
}

fn config(destinations: &[&UdpSocket]) -> Config {
    Config {
        listen: "127.0.0.1:0".parse().unwrap(),
        destinations: destinations
            .iter()
            .map(|s| s.local_addr().unwrap())
            .collect(),
    }
}

#[test]
fn copies_complete_datagrams_to_every_consumer_without_parsing_or_rewriting() {
    let first = consumer();
    let second = consumer();
    let mut gateway = Gateway::bind(&config(&[&first, &second])).unwrap();
    let sender = consumer();
    let mut wire = [0; 1470];
    let packet = demo::sample(1.0, 60)
        .into_iter()
        .find(|p| matches!(p, Packet::Telemetry(..)))
        .unwrap();
    let size = demo::encode(packet, &mut wire);
    let mut unknown = vec![0x7b; 98];
    unknown[..2].copy_from_slice(&2025u16.to_le_bytes());
    unknown[6] = 200;
    let payloads = [
        vec![],
        b"unrecognised future protocol".to_vec(),
        unknown,
        wire[..size].to_vec(),
        vec![0xa7; 65507],
    ];
    let expected_bytes = payloads.iter().map(Vec::len).sum::<usize>() as u64;
    for payload in &payloads {
        sender
            .send_to(payload, gateway.local_addr().unwrap())
            .unwrap();
        assert!(gateway.receive_once().unwrap());
        for socket in [&first, &second] {
            let mut buffer = vec![0; 65535];
            let (size, origin) = socket.recv_from(&mut buffer).unwrap();
            assert!(origin.ip().is_loopback());
            assert_eq!(&buffer[..size], payload);
        }
    }
    assert_eq!(gateway.stats().datagrams, payloads.len() as u64);
    assert_eq!(gateway.stats().bytes, expected_bytes);
    for (_, stats) in gateway.outputs() {
        assert_eq!(stats.submitted, payloads.len() as u64);
        assert_eq!(stats.errors, 0);
    }
    assert!(!gateway.receive_once().unwrap());
    assert_eq!(gateway.stats().datagrams, payloads.len() as u64);
}

#[test]
fn a_closed_or_reopened_consumer_does_not_stop_the_other_output() {
    let healthy = consumer();
    let absent = consumer();
    let missing_address = absent.local_addr().unwrap();
    let mut gateway = Gateway::bind(&config(&[&absent, &healthy])).unwrap();
    drop(absent);
    let sender = consumer();
    let mut buffer = [0; 32];
    for frame in 0u32..4 {
        sender
            .send_to(&frame.to_le_bytes(), gateway.local_addr().unwrap())
            .unwrap();
        assert!(gateway.receive_once().unwrap());
        let size = healthy.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..size], frame.to_le_bytes());
    }
    let reopened = UdpSocket::bind(missing_address).unwrap();
    reopened
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    let mut recovered = false;
    for frame in 4u32..12 {
        sender
            .send_to(&frame.to_le_bytes(), gateway.local_addr().unwrap())
            .unwrap();
        assert!(gateway.receive_once().unwrap());
        let size = healthy.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..size], frame.to_le_bytes());
        if let Ok(size) = reopened.recv(&mut buffer) {
            assert_eq!(&buffer[..size], frame.to_le_bytes());
            recovered = true;
            break;
        }
    }
    assert!(recovered);
}

#[test]
fn refuses_an_occupied_input_and_releases_it_on_shutdown() {
    let output = consumer();
    let occupied = consumer();
    let mut settings = config(&[&output]);
    settings.listen = occupied.local_addr().unwrap();
    assert!(Gateway::bind(&settings).is_err());
    drop(occupied);
    let gateway = Gateway::bind(&settings).unwrap();
    assert!(UdpSocket::bind(settings.listen).is_err());
    drop(gateway);
    assert!(UdpSocket::bind(settings.listen).is_ok());
}

#[test]
fn packaged_cli_reads_its_config_and_forwards_without_the_halo_process() {
    let target = consumer();
    let settings = config(&[&target]);
    let file = std::env::temp_dir().join(format!(
        "f1-gateway-{}-{}.json",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut config_file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .unwrap();
    config_file
        .write_all(&serde_json::to_vec(&settings).unwrap())
        .unwrap();
    drop(config_file);
    let mut child = Command::new(env!("CARGO_BIN_EXE_f1-telemetry-gateway"))
        .arg("--config")
        .arg(&file)
        .args(["--quit-after", "0.5"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut ready = String::new();
    stdout.read_line(&mut ready).unwrap();
    let address: SocketAddr = ready
        .split_whitespace()
        .last()
        .expect("startup endpoint")
        .parse()
        .unwrap();
    let sender = consumer();
    sender.send_to(b"original telemetry", address).unwrap();
    let mut buffer = [0; 64];
    let size = target.recv(&mut buffer).unwrap();
    assert_eq!(&buffer[..size], b"original telemetry");
    assert!(child.wait().unwrap().success());
    std::fs::remove_file(file).unwrap();
    assert!(
        Command::new(env!("CARGO_BIN_EXE_f1-telemetry-gateway"))
            .arg("--help")
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_f1-telemetry-gateway"))
            .arg("--bad-flag")
            .output()
            .unwrap()
            .status
            .success()
    );
}

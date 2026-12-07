use f1_halo_telemetry::gateway::{Config, Gateway};
use std::{
    net::UdpSocket,
    time::{Duration, Instant},
};

fn main() {
    println!(
        "Synthetic local UDP only; two consumers. Includes send, relay, receive and byte verification. No game FPS or real-session validation."
    );
    println!("payload_bytes,datagrams,mean_us,p95_us,p99_us,output_errors");
    let first = UdpSocket::bind("127.0.0.1:0").unwrap();
    let second = UdpSocket::bind("127.0.0.1:0").unwrap();
    for socket in [&first, &second] {
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
    }
    let settings = Config {
        listen: "127.0.0.1:0".parse().unwrap(),
        destinations: vec![first.local_addr().unwrap(), second.local_addr().unwrap()],
    };
    let mut gateway = Gateway::bind(&settings).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut buffer = [0; 4096];
    for size in [64, 1448, 4096] {
        let payload = vec![0x6a; size];
        let mut samples = Vec::with_capacity(5000);
        for _ in 0..5000 {
            let start = Instant::now();
            sender
                .send_to(&payload, gateway.local_addr().unwrap())
                .unwrap();
            assert!(gateway.receive_once().unwrap());
            for socket in [&first, &second] {
                let received = socket.recv(&mut buffer).unwrap();
                assert_eq!(&buffer[..received], payload);
            }
            samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
        }
        samples.sort_unstable_by(f64::total_cmp);
        println!(
            "{size},{},{:.3},{:.3},{:.3},{}",
            samples.len(),
            samples.iter().sum::<f64>() / samples.len() as f64,
            samples[samples.len() * 95 / 100],
            samples[samples.len() * 99 / 100],
            gateway.outputs().map(|(_, s)| s.errors).sum::<u64>()
        );
    }
    let start = Instant::now();
    for _ in 0..10 {
        assert!(!gateway.receive_once().unwrap());
    }
    println!(
        "Idle: 10 blocking polls, {:.1} ms elapsed; input datagrams {}.",
        start.elapsed().as_secs_f64() * 1000.0,
        gateway.stats().datagrams
    );
}

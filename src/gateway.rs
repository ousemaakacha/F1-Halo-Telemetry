//! Local UDP fan-out. Datagrams are opaque: parsing, session handling and RIE
//! remain in their consumers. No telemetry values or timestamps are rewritten.
use serde::{Deserialize, Serialize};
use std::{
    io,
    net::{SocketAddr, UdpSocket},
    time::Duration,
};

const MAX_DATAGRAM: usize = 65535;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub listen: SocketAddr,
    pub destinations: Vec<SocketAddr>,
}

impl Config {
    pub fn validate(&self) -> io::Result<()> {
        if !self.listen.ip().is_loopback() {
            return Err(invalid("The gateway listens on loopback only"));
        }
        if self.destinations.is_empty() {
            return Err(invalid("At least one destination is required"));
        }
        for (index, address) in self.destinations.iter().enumerate() {
            if !address.ip().is_loopback() || address.is_ipv4() != self.listen.is_ipv4() {
                return Err(invalid(
                    "Destinations must use loopback and the listener's IP family",
                ));
            }
            if address.port() == 0 || address.port() == self.listen.port() {
                return Err(invalid(
                    "Destination ports must be nonzero and differ from the input port",
                ));
            }
            if self.destinations[..index].contains(address) {
                return Err(invalid("Duplicate destination"));
            }
        }
        Ok(())
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputStats {
    pub datagrams: u64,
    pub bytes: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputStats {
    /// Accepted by the local OS, not acknowledged by a receiving application.
    pub submitted: u64,
    pub errors: u64,
    pub last_error: Option<i32>,
}

struct Destination {
    address: SocketAddr,
    socket: UdpSocket,
    stats: OutputStats,
}

pub struct Gateway {
    input: UdpSocket,
    destinations: Vec<Destination>,
    buffer: [u8; MAX_DATAGRAM],
    stats: InputStats,
}

impl Gateway {
    pub fn bind(config: &Config) -> io::Result<Self> {
        config.validate()?;
        let input = UdpSocket::bind(config.listen)?;
        input.set_read_timeout(Some(Duration::from_millis(100)))?;
        let local = input.local_addr()?;
        let mut destinations = Vec::with_capacity(config.destinations.len());
        for &address in &config.destinations {
            if address.port() == local.port() {
                return Err(invalid("Destination resolves to the actual input port"));
            }
            // Separate sockets isolate Windows ICMP errors from the input and
            // other destinations. Nonblocking sends cannot stall the fan-out.
            let socket = UdpSocket::bind(SocketAddr::new(local.ip(), 0))?;
            socket.set_nonblocking(true)?;
            destinations.push(Destination {
                address,
                socket,
                stats: OutputStats::default(),
            });
        }
        Ok(Self {
            input,
            destinations,
            buffer: [0; MAX_DATAGRAM],
            stats: InputStats::default(),
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.input.local_addr()
    }

    pub fn stats(&self) -> InputStats {
        self.stats
    }

    pub fn outputs(&self) -> impl Iterator<Item = (SocketAddr, OutputStats)> + '_ {
        self.destinations.iter().map(|d| (d.address, d.stats))
    }

    /// Receives at most one original datagram. False means idle, not disconnected.
    /// Output failures are counted independently; they never skip healthy outputs.
    pub fn receive_once(&mut self) -> io::Result<bool> {
        let size = match self.input.recv_from(&mut self.buffer) {
            Ok((size, _)) => size,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) =>
            {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        self.stats.datagrams += 1;
        self.stats.bytes += size as u64;
        for destination in &mut self.destinations {
            match destination
                .socket
                .send_to(&self.buffer[..size], destination.address)
            {
                Ok(sent) if sent == size => {
                    destination.stats.submitted += 1;
                    destination.stats.last_error = None;
                }
                result => {
                    destination.stats.errors += 1;
                    destination.stats.last_error =
                        Some(result.err().and_then(|e| e.raw_os_error()).unwrap_or(-1));
                }
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_empty_duplicate_remote_mixed_family_and_self_routes() {
        let input = "127.0.0.1:20777".parse().unwrap();
        for addresses in [
            vec![],
            vec!["127.0.0.1:0"],
            vec!["127.0.0.1:20777"],
            vec!["127.0.0.2:20777"],
            vec!["127.0.0.1:20778", "127.0.0.1:20778"],
            vec!["192.168.1.2:20778"],
            vec!["255.255.255.255:20778"],
            vec!["[::1]:20778"],
        ] {
            let config = Config {
                listen: input,
                destinations: addresses.iter().map(|s| s.parse().unwrap()).collect(),
            };
            assert_eq!(
                config.validate().unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
        let remote = Config {
            listen: "0.0.0.0:20777".parse().unwrap(),
            destinations: vec!["127.0.0.1:20778".parse().unwrap()],
        };
        assert!(remote.validate().is_err());
        assert!(
            serde_json::from_str::<Config>(
                r#"{"listen":"127.0.0.1:20777","destinations":[],"destination":[]}"#
            )
            .is_err()
        );
    }

    #[test]
    fn an_output_error_does_not_poison_input_or_skip_a_healthy_destination() {
        let first = UdpSocket::bind("127.0.0.1:0").unwrap();
        let healthy = UdpSocket::bind("127.0.0.1:0").unwrap();
        healthy
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let config = Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            destinations: vec![first.local_addr().unwrap(), healthy.local_addr().unwrap()],
        };
        let mut gateway = Gateway::bind(&config).unwrap();
        // Fault injection: a v4 output cannot send to v6. Public config forbids this.
        gateway.destinations[0].address = "[::1]:20778".parse().unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        for payload in [b"first".as_slice(), b"next".as_slice()] {
            sender
                .send_to(payload, gateway.local_addr().unwrap())
                .unwrap();
            assert!(gateway.receive_once().unwrap());
            let mut buffer = [0; 16];
            let size = healthy.recv(&mut buffer).unwrap();
            assert_eq!(&buffer[..size], payload);
        }
        assert_eq!(gateway.stats().datagrams, 2);
        let stats: Vec<_> = gateway.outputs().collect();
        assert_eq!(stats[0].1.errors, 2);
        assert_eq!(stats[1].1.submitted, 2);
    }
}

use f1_halo_telemetry::gateway::{Config, Gateway};
use std::{
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

const HELP: &str = "F1 Telemetry Gateway\n\n--config <gateway.json> (default: gateway.json)\n--quit-after <seconds> (optional test duration)\n--help\n\nForwards original local UDP datagrams to every configured destination.\nStop with Ctrl+C. UDP must remain enabled in the game.";

#[derive(Debug)]
struct Options {
    config: PathBuf,
    quit_after: Option<Duration>,
    help: bool,
}

impl Options {
    fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut options = Self {
            config: "gateway.json".into(),
            quit_after: None,
            help: false,
        };
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--config" => {
                    options.config = arguments.next().ok_or("--config requires a path")?.into()
                }
                "--quit-after" => {
                    let seconds: f64 = arguments
                        .next()
                        .ok_or("--quit-after requires seconds")?
                        .parse()
                        .map_err(|_| "Invalid duration")?;
                    if !seconds.is_finite() || !(0.1..=86400.0).contains(&seconds) {
                        return Err("Duration: 0.1..86400 seconds".into());
                    }
                    options.quit_after = Some(Duration::from_secs_f64(seconds));
                }
                "--help" | "-h" => options.help = true,
                _ => return Err(format!("Unknown argument: {argument}")),
            }
        }
        Ok(options)
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Gateway: {error}");
        std::process::exit(1);
    }
}

fn print_stats(gateway: &Gateway) {
    let input = gateway.stats();
    println!(
        "Ricevuti: {} datagrammi, {} byte",
        input.datagrams, input.bytes
    );
    for (address, stats) in gateway.outputs() {
        println!(
            "  {address}: inviati {}, errori {}, ultimo codice {:?}",
            stats.submitted, stats.errors, stats.last_error
        );
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = Options::parse(std::env::args().skip(1)).map_err(io::Error::other)?;
    if options.help {
        println!("{HELP}");
        return Ok(());
    }
    let config: Config = serde_json::from_slice(&std::fs::read(&options.config)?)?;
    let mut gateway = Gateway::bind(&config)?;
    println!("Gateway locale in ascolto su {}", gateway.local_addr()?);
    for (address, _) in gateway.outputs() {
        println!("  Destinazione: {address}");
    }
    println!(
        "UDP del gioco deve essere attivo. Ctrl+C per terminare. Nessuna registrazione su disco."
    );
    println!(
        "I contatori di invio indicano accettazione dal sistema, non conferma del programma ricevente."
    );
    let start = Instant::now();
    let mut next_status = start + Duration::from_secs(2);
    while options
        .quit_after
        .is_none_or(|duration| start.elapsed() < duration)
    {
        gateway.receive_once()?;
        if Instant::now() >= next_status {
            print_stats(&gateway);
            next_status = Instant::now() + Duration::from_secs(2);
        }
    }
    print_stats(&gateway);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_cli_without_opening_a_port() {
        for args in [
            vec!["--unknown"],
            vec!["--config"],
            vec!["--quit-after"],
            vec!["--quit-after", "NaN"],
            vec!["--quit-after", "-1"],
            vec!["--quit-after", "inf"],
        ] {
            assert!(Options::parse(args.into_iter().map(str::to_owned)).is_err());
        }
        let options =
            Options::parse(["--config", "custom.json", "--quit-after", "0.1"].map(str::to_owned))
                .unwrap();
        assert_eq!(options.config, PathBuf::from("custom.json"));
        assert_eq!(options.quit_after, Some(Duration::from_millis(100)));
        assert!(Options::parse(["--help".to_owned()]).unwrap().help);
    }
}

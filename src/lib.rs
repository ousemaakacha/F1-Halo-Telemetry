pub const APPLICATION_NAME: &str = "F1 Halo Telemetry";

#[cfg(windows)]
mod audio;

#[cfg(windows)]
pub mod app;
#[cfg(windows)]
mod branding;
pub mod diagnostics;
pub mod game_data;
pub mod gateway;
#[cfg(windows)]
pub mod graphics;
#[cfg(windows)]
pub mod hud;
#[cfg(windows)]
pub mod input;
pub mod intelligence;
#[cfg(windows)]
pub mod overlay;
pub mod runtime;
pub mod settings;
pub mod telemetry;
pub mod udp;

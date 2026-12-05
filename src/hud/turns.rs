use crate::{
    graphics::{BACKGROUND, Font, Painter, WHITE, rect},
    settings::Settings,
    telemetry::{Connection, Snapshot},
};
use std::time::Instant;

pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 100.0;

pub fn draw(p: &Painter<'_>, snapshot: &Snapshot, settings: &Settings, edit: bool, now: Instant) {
    let corner = snapshot
        .current_corner(now)
        .or_else(|| edit.then_some((8, Some("Woodcote"))));
    if let Some((number, name)) = corner {
        p.rounded(
            rect(6.0, 6.0, WIDTH - 12.0, 65.0),
            5.0,
            BACKGROUND,
            settings.turns.opacity,
        );
        p.textf(
            format_args!("TURN {number}"),
            rect(12.0, 8.0, WIDTH - 24.0, 30.0),
            Font::CarbonGear,
            WHITE,
        );
        if let Some(name) = name {
            p.text(
                name,
                rect(12.0, 36.0, WIDTH - 24.0, 27.0),
                Font::HudNumber,
                WHITE,
            );
        }
        if snapshot.source == Connection::Demo {
            p.text(
                "DEMO · SIMULATED DATA",
                rect(12.0, 70.0, WIDTH - 24.0, 14.0),
                Font::HudLabel,
                settings.colours.accent,
            );
        } else if edit && snapshot.current_corner(now).is_none() {
            p.text(
                "EDIT PREVIEW",
                rect(12.0, 70.0, WIDTH - 24.0, 14.0),
                Font::HudLabel,
                settings.colours.accent,
            );
        }
    }
    if edit {
        super::edit_frame(p, WIDTH, HEIGHT, settings.colours.accent);
    }
}

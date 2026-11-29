use crate::{
    graphics::{BACKGROUND, DIM, Font, MUTED, Painter, WHITE, rect},
    settings::Settings,
    telemetry::{Connection, Snapshot},
};
use std::time::Instant;

pub const WIDTH: f32 = 300.0;
pub const HEIGHT: f32 = 334.0;
const CX: f32 = 150.0;
const CY: f32 = 158.0;
const RADIUS: f32 = 119.0;

pub fn draw(p: &Painter<'_>, snapshot: &Snapshot, settings: &Settings, edit: bool, now: Instant) {
    let accent = settings.colours.accent;
    let contacts = snapshot.radar_contacts(now, settings.radar_radius_m);
    p.circle(CX, CY, RADIUS + 6.0, BACKGROUND, settings.radar.opacity);
    p.ring(CX, CY, RADIUS, accent, 1.2, 0.75);
    p.ring(CX, CY, RADIUS * 0.5, DIM, 0.8, 0.75);
    p.line((CX - RADIUS, CY), (CX + RADIUS, CY), DIM, 0.8, 0.65);
    p.line((CX, CY - RADIUS), (CX, CY + RADIUS), DIM, 0.8, 0.65);
    p.text("RADAR", rect(24.0, 6.0, 115.0, 24.0), Font::Caption, WHITE);
    p.textf(
        format_args!("{:.0} m", settings.radar_radius_m),
        rect(220.0, 6.0, 66.0, 24.0),
        Font::Caption,
        accent,
    );
    p.line((CX - 4.0, 29.0), (CX, 24.0), accent, 1.5, 1.0);
    p.line((CX, 24.0), (CX + 4.0, 29.0), accent, 1.5, 1.0);
    let scale = (RADIUS - 15.0) / settings.radar_radius_m;
    let width = (1.8 * scale).clamp(5.0, 12.0);
    let length = (4.8 * scale).clamp(12.0, 28.0);
    let mut count = 0;
    if let Some(contacts) = &contacts {
        for contact in contacts.iter().flatten() {
            count += 1;
            let (x, y) = (CX + contact.right_m * scale, CY - contact.forward_m * scale);
            if contact.distance_m <= 8.0 {
                p.ring(
                    x,
                    y,
                    length * 0.65,
                    if contact.distance_m <= 4.0 {
                        [255, 99, 89]
                    } else {
                        [255, 204, 99]
                    },
                    1.3,
                    0.9,
                );
            }
            car(p, x, y, width, length, contact.heading_deg, contact.colour);
        }
    }
    car(p, CX, CY, width, length, 0.0, WHITE);
    p.circle(CX, CY - length * 0.2, 1.8, accent, 1.0);
    let status = if contacts.is_none() {
        "WAITING FOR MOTION"
    } else if count == 0 {
        "CLEAR"
    } else {
        "NEARBY"
    };
    p.text(status, rect(40.0, 286.0, 220.0, 22.0), Font::Caption, MUTED);
    if snapshot.source == Connection::Demo {
        p.text(
            "DEMO · SIMULATED DATA",
            rect(27.0, 306.0, 260.0, 18.0),
            Font::Caption,
            accent,
        );
    }
    if edit {
        super::edit_frame(p, WIDTH, HEIGHT, accent);
    }
}

fn car(p: &Painter<'_>, x: f32, y: f32, width: f32, length: f32, heading: f32, colour: [u8; 3]) {
    p.rotated((x, y), heading, |p| {
        p.rounded(
            rect(x - width * 0.28, y - length * 0.5, width * 0.56, length),
            2.0,
            colour,
            1.0,
        );
        for offset in [-0.3, 0.35] {
            p.rounded(
                rect(x - width * 0.5, y + length * offset, width, length * 0.14),
                1.0,
                colour,
                1.0,
            );
        }
    });
}

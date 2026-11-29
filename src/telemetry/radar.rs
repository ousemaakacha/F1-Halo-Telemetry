use super::{
    Snapshot,
    protocol::CAR_COUNT,
    state::{FAST_TTL, PARTICIPANTS_TTL},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub right_m: f32,
    pub forward_m: f32,
    pub distance_m: f32,
    pub heading_deg: f32,
    pub colour: [u8; 3],
}

pub type Contacts = [Option<Contact>; CAR_COUNT];

fn unit(v: [f32; 3]) -> Option<[f32; 2]> {
    let length = v[0].hypot(v[2]);
    (length.is_finite() && length > 0.1).then(|| [v[0] / length, v[2] / length])
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

impl Snapshot {
    pub fn radar_contacts(&self, now: Instant, radius_m: f32) -> Option<Contacts> {
        if !self.on_track(now) || !radius_m.is_finite() || radius_m <= 0.0 {
            return None;
        }
        let motion = self.motion.filter(|v| v.fresh(now, FAST_TTL))?.value;
        let active = self.radar_active.filter(|v| v.fresh(now, FAST_TTL))?.value;
        let player = usize::from(self.header?.player);
        let own = motion.cars.get(player).copied().flatten()?;
        let forward = unit(own.forward)?;
        let raw_right = unit(own.right)?;
        // Keep the map circular on banked track: orthogonalise the ground-plane axes.
        let projection = dot(raw_right, forward);
        let right = unit([
            raw_right[0] - projection * forward[0],
            0.0,
            raw_right[1] - projection * forward[1],
        ])?;
        let participants = self.driver_names.filter(|p| p.fresh(now, PARTICIPANTS_TTL));
        Some(std::array::from_fn(|i| {
            if i == player || !active[i] {
                return None;
            }
            let car = motion.cars[i]?;
            let delta = [
                car.position[0] - own.position[0],
                car.position[2] - own.position[2],
            ];
            let distance_m = delta[0].hypot(delta[1]);
            // Cars on a bridge or a different track level are not immediate neighbours.
            if !distance_m.is_finite()
                || distance_m > radius_m
                || (car.position[1] - own.position[1]).abs() > 5.0
            {
                return None;
            }
            let heading = unit(car.forward)?;
            Some(Contact {
                right_m: dot(delta, right),
                forward_m: dot(delta, forward),
                distance_m,
                heading_deg: dot(heading, right)
                    .atan2(dot(heading, forward))
                    .to_degrees(),
                colour: participants.map_or_else(
                    || fallback_colour(i),
                    |p| {
                        team_colour(p.value.team_ids[i])
                            .or(p.value.livery_colours[i]
                                .filter(|rgb| *rgb.iter().max().unwrap() >= 80))
                            .unwrap_or_else(|| fallback_colour(i))
                    },
                ),
            })
        }))
    }
}

fn fallback_colour(index: usize) -> [u8; 3] {
    const PALETTE: [[u8; 3]; 6] = [
        [100, 221, 245],
        [201, 153, 255],
        [245, 199, 95],
        [120, 225, 172],
        [255, 145, 174],
        [151, 183, 255],
    ];
    PALETTE[index % PALETTE.len()]
}

// Team identifiers: EA UDP appendix, including the 2024 and 2026 grids.
fn team_colour(team: u16) -> Option<[u8; 3]> {
    if team == 485 {
        return Some([245, 65, 76]);
    }
    if team == 486 {
        return Some([207, 213, 224]);
    }
    let team = match team {
        185..=194 => team - 185,
        476..=484 => team - 476,
        _ => team,
    };
    Some(match team {
        0 => [39, 244, 210],
        1 => [245, 53, 67],
        2 => [70, 118, 255],
        3 => [80, 168, 255],
        4 => [35, 190, 151],
        5 => [255, 135, 188],
        6 => [138, 157, 255],
        7 => [225, 230, 237],
        8 => [255, 145, 40],
        9 => [92, 223, 100],
        _ => return None,
    })
}

#[derive(Default)]
pub struct ProximityAlert {
    levels: [u8; CAR_COUNT],
    announced: [u8; CAR_COUNT],
    last_sound: Option<Instant>,
}

impl ProximityAlert {
    pub fn update(&mut self, contacts: Option<&Contacts>, radius_m: f32, now: Instant) -> bool {
        let Some(contacts) = contacts else {
            *self = Self::default();
            return false;
        };
        let near = radius_m.min(8.0);
        let mut entered = false;
        for (i, contact) in contacts.iter().enumerate() {
            let distance = contact.map_or(f32::INFINITY, |c| c.distance_m);
            let previous = self.levels[i];
            let level = if distance <= near * 0.5 {
                2
            } else if distance <= near {
                if previous == 2 && distance < near * 0.5 + 1.0 {
                    2
                } else {
                    1
                }
            } else if distance < near + 2.0 {
                previous.min(1)
            } else {
                0
            };
            self.announced[i] = self.announced[i].min(level);
            entered |= level > self.announced[i];
            self.levels[i] = level;
        }
        let play = entered
            && self
                .last_sound
                .is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(2));
        if play {
            self.last_sound = Some(now);
            self.announced = self.levels;
        }
        play
    }
}

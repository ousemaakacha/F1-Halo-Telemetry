//! Explicit synthetic circle, intended only for tests, demos and CPU benchmarks.
use super::model::{Channel, Context, Frame, Identity, Inputs, LapProgress, Source};

pub fn session() -> Vec<Frame> {
    let context = Context {
        identity: Identity {
            source: Source::Synthetic,
            source_epoch: 0,
            session_uid: 1,
            generation: 1,
            timeline: 0,
            car: 0,
        },
        format: Some(2026),
        game_year: Some(25),
        track_id: None,
        track_length_m: Some(1000.0),
        mod_track: Some("synthetic/circle-v1".into()),
        session_type: Some(18),
        formula: Some(0),
        team_id: Some(0),
        compound: Some(16),
    };
    let mut frames = Vec::new();
    let mut base_ms = 0u64;
    let mut previous_ms = 0;
    for (lap_index, duration_ms) in [20_000u32, 21_000, 19_500, 20_500, 20_000]
        .into_iter()
        .enumerate()
    {
        let count = if lap_index == 4 { 1 } else { 200 };
        for i in 0..count {
            let distance_m = f64::from(i * 5);
            let elapsed_ms = (distance_m / 1000.0 * f64::from(duration_ms)).round() as u32;
            let angle = distance_m / 1000.0 * std::f64::consts::TAU;
            let radius = 1000.0 / std::f64::consts::TAU;
            let sequence = frames.len() as u32;
            let stamp = |value| Channel {
                value,
                source: Source::Synthetic,
                frame: sequence,
                age_us: 0,
            };
            frames.push(Frame {
                captured_us: (base_ms + u64::from(elapsed_ms)) * 1000,
                context: context.clone(),
                game_time_s: Some((base_ms + u64::from(elapsed_ms)) as f64 / 1000.0),
                driving: true,
                caution: Some(false),
                discontinuity: false,
                missing_source_context: false,
                extra: Default::default(),
                lap: Some(stamp(LapProgress {
                    number: lap_index as u8 + 1,
                    distance_m,
                    elapsed_ms,
                    previous_ms,
                    invalid: false,
                    pit: false,
                })),
                inputs: Some(Channel {
                    value: Inputs {
                        speed_mps: 1_000_000.0 / f64::from(duration_ms),
                        throttle: 0.8,
                        brake: 0.0,
                        gear: 6,
                        rpm: 11_000,
                    },
                    source: Source::Synthetic,
                    frame: sequence,
                    age_us: 0,
                }),
                position_m: Some(Channel {
                    value: [radius * angle.cos(), 0.0, radius * angle.sin()],
                    source: Source::Synthetic,
                    frame: sequence,
                    age_us: 0,
                }),
            });
        }
        base_ms += u64::from(duration_ms);
        previous_ms = duration_ms;
    }
    frames
}

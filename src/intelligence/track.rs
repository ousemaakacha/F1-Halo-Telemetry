use super::analysis::{Config, Lap, median};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrackPoint {
    pub distance_m: f64,
    pub position_m: [f64; 3],
    pub supporting_laps: usize,
    pub median_spread_m: f64,
    pub signed_curvature_per_m: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Curve {
    pub provisional_id: usize,
    pub start_m: f64,
    pub end_m: f64,
    pub apex_m: f64,
    pub signed_curvature_per_m: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrackModel {
    pub kind: &'static str,
    pub supporting_laps: usize,
    pub coverage_fraction: f64,
    pub points: Vec<TrackPoint>,
    pub curves: Vec<Curve>,
}

/// Signed Menger curvature in the XZ plane, in inverse metres.
pub fn curvature(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<f64> {
    if [a, b, c].iter().flatten().any(|v| !v.is_finite()) {
        return None;
    }
    let ab = [b[0] - a[0], b[2] - a[2]];
    let bc = [c[0] - b[0], c[2] - b[2]];
    let ac = [c[0] - a[0], c[2] - a[2]];
    let norm = |v: [f64; 2]| v[0].hypot(v[1]);
    let denominator = norm(ab) * norm(bc) * norm(ac);
    (denominator > 1e-9).then(|| 2.0 * (ab[0] * bc[1] - ab[1] * bc[0]) / denominator)
}

pub(crate) fn learn(laps: &[Lap], length: f64, config: &Config) -> Option<TrackModel> {
    let valid: Vec<_> = laps.iter().filter(|lap| lap.eligible()).collect();
    if valid.len() < config.min_track_laps || length <= 0.0 {
        return None;
    }
    let steps = (length / config.sample_step_m).floor() as usize;
    let mut points = Vec::<TrackPoint>::with_capacity((steps + 1).min(100_001));
    let mut coordinates = Vec::with_capacity(valid.len());
    let mut scratch = Vec::with_capacity(valid.len());
    let mut supporting = vec![false; valid.len()];
    for step in 0..=steps.min(100_000) {
        let distance_m = step as f64 * config.sample_step_m;
        coordinates.clear();
        coordinates.extend(
            valid
                .iter()
                .enumerate()
                .filter_map(|(index, lap)| Some((index, lap.at(distance_m, config)?.position_m?))),
        );
        if coordinates.len() < config.min_track_laps {
            continue;
        }
        for &(index, _) in &coordinates {
            supporting[index] = true;
        }
        let position_m = std::array::from_fn(|axis| {
            scratch.clear();
            scratch.extend(coordinates.iter().map(|(_, v)| v[axis]));
            median(&mut scratch)
        });
        scratch.clear();
        scratch.extend(coordinates.iter().map(|(_, v)| {
            ((v[0] - position_m[0]).powi(2)
                + (v[1] - position_m[1]).powi(2)
                + (v[2] - position_m[2]).powi(2))
            .sqrt()
        }));
        let median_spread_m = median(&mut scratch);
        points.push(TrackPoint {
            distance_m,
            position_m,
            supporting_laps: coordinates.len(),
            median_spread_m,
            signed_curvature_per_m: None,
        });
    }
    if points.len() < 3 {
        return None;
    }
    for i in 1..points.len() - 1 {
        if points[i + 1].distance_m - points[i - 1].distance_m <= config.sample_step_m * 2.01 {
            points[i].signed_curvature_per_m = curvature(
                points[i - 1].position_m,
                points[i].position_m,
                points[i + 1].position_m,
            );
        }
    }
    let mut curves = Vec::new();
    let mut run: Option<(usize, usize)> = None;
    let finish = |start: usize, end: usize, curves: &mut Vec<Curve>| {
        if points[end].distance_m - points[start].distance_m >= config.min_curve_length_m {
            let apex = (start..=end)
                .max_by(|&a, &b| {
                    points[a]
                        .signed_curvature_per_m
                        .unwrap_or(0.0)
                        .abs()
                        .total_cmp(&points[b].signed_curvature_per_m.unwrap_or(0.0).abs())
                })
                .unwrap();
            curves.push(Curve {
                provisional_id: curves.len() + 1,
                start_m: points[start].distance_m,
                end_m: points[end].distance_m,
                apex_m: points[apex].distance_m,
                signed_curvature_per_m: points[apex].signed_curvature_per_m.unwrap(),
            });
        }
    };
    for (i, point) in points.iter().enumerate() {
        let active = point
            .signed_curvature_per_m
            .filter(|v| v.abs() >= 1.0 / config.curve_radius_m);
        if let Some((start, end)) = run {
            let contiguous =
                point.distance_m - points[end].distance_m <= config.sample_step_m * 1.01;
            if active
                .is_some_and(|v| v.signum() == points[end].signed_curvature_per_m.unwrap().signum())
                && contiguous
            {
                run = Some((start, i));
                continue;
            }
            finish(start, end, &mut curves);
            run = None;
        }
        if active.is_some() {
            run = Some((i, i));
        }
    }
    if let Some((start, end)) = run {
        finish(start, end, &mut curves);
    }
    Some(TrackModel {
        kind: "driven_line_experimental",
        supporting_laps: supporting.into_iter().filter(|&used| used).count(),
        coverage_fraction: points.len() as f64 / (steps + 1) as f64,
        points,
        curves,
    })
}

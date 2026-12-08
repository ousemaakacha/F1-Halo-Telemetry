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
    pub wraps_finish: bool,
    pub apex_kind: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrackModel {
    pub kind: &'static str,
    pub supporting_laps: usize,
    pub coverage_fraction: f64,
    pub points: Vec<TrackPoint>,
    pub curves: Vec<Curve>,
    pub periodic: bool,
    pub closure_gap_m: f64,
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
    let reference = laps
        .iter()
        .filter(|lap| lap.eligible())
        .min_by_key(|lap| lap.total_ms)?;
    let valid: Vec<_> = laps
        .iter()
        .filter(|lap| lap.eligible() && lap.conditions == reference.conditions)
        .collect();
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
    let last = points.len() - 1;
    let closure_gap_m = length - points[last].distance_m + points[0].distance_m;
    let closure_distance = (points[last].position_m[0] - points[0].position_m[0])
        .hypot(points[last].position_m[2] - points[0].position_m[2]);
    let periodic =
        closure_gap_m <= config.sample_step_m * 2.01 && closure_distance <= config.max_gap_m;
    let duplicate_endpoint = closure_gap_m == 0.0;
    for i in 0..points.len() {
        let previous = if i > 0 {
            Some(i - 1)
        } else if periodic {
            Some(if duplicate_endpoint { last - 1 } else { last })
        } else {
            None
        };
        let next = if i < last {
            Some(i + 1)
        } else if periodic {
            Some(if duplicate_endpoint { 1 } else { 0 })
        } else {
            None
        };
        if let Some((a, c)) = previous.zip(next) {
            let before = (points[i].distance_m - points[a].distance_m).rem_euclid(length);
            let after = (points[c].distance_m - points[i].distance_m).rem_euclid(length);
            if before <= config.sample_step_m * 1.01 && after <= config.sample_step_m * 1.01 {
                points[i].signed_curvature_per_m = curvature(
                    points[a].position_m,
                    points[i].position_m,
                    points[c].position_m,
                );
            }
        }
    }
    let mut curves = Vec::new();
    let mut runs = Vec::new();
    let mut run: Option<(usize, usize)> = None;
    let finish = |start: usize, end: usize, wraps_finish: bool, curves: &mut Vec<Curve>| {
        let run_length = points[end].distance_m - points[start].distance_m
            + if wraps_finish { length } else { 0.0 };
        if run_length >= config.min_curve_length_m {
            let indices = (start..if wraps_finish { points.len() } else { end + 1 })
                .chain(0..if wraps_finish { end + 1 } else { 0 });
            let apex = indices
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
                wraps_finish,
                apex_kind: "geometric_curvature_peak",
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
            runs.push((start, end));
            run = None;
        }
        if active.is_some() {
            run = Some((i, i));
        }
    }
    if let Some((start, end)) = run {
        runs.push((start, end));
    }
    if periodic
        && runs.len() >= 2
        && runs[0].0 == 0
        && runs.last().unwrap().1 == last
        && points[runs[0].0].signed_curvature_per_m.unwrap().signum()
            == points[runs.last().unwrap().1]
                .signed_curvature_per_m
                .unwrap()
                .signum()
        && closure_gap_m <= config.sample_step_m * 1.01
    {
        let first = runs.remove(0);
        let last_run = runs.pop().unwrap();
        finish(last_run.0, first.1, true, &mut curves);
    }
    for (start, end) in runs {
        finish(start, end, false, &mut curves);
    }
    Some(TrackModel {
        kind: "driven_line_experimental",
        supporting_laps: supporting.into_iter().filter(|&used| used).count(),
        coverage_fraction: points.len() as f64 / (steps + 1) as f64,
        points,
        curves,
        periodic,
        closure_gap_m,
    })
}

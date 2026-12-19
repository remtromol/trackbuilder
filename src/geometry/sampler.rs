use crate::model::project::CircuitProject;
use crate::model::spline::{TrackNode, Vec2D};

#[derive(Debug, Clone)]
pub struct TrackSample {
    pub s_m: f32,
    pub s_norm: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub tangent_xz: Vec2D,
    pub right_xz: Vec2D,
    pub width: f32,
    pub banking_pct: f32,
    pub curvature: f32,
}

#[derive(Debug, Clone)]
pub struct SampledTrack {
    pub samples: Vec<TrackSample>,
    pub total_length_m: f32,
}

impl SampledTrack {
    /// Project any 2D world point (e.g., a BarrierPoint) to its nearest centerline `s_norm`.
    pub fn nearest_s_norm(&self, p: Vec2D) -> f32 {
        let mut best_dist_sq = f32::MAX;
        let mut best_s = 0.0;
        for s in &self.samples {
            let dx = s.x - p.x;
            let dz = s.z - p.z;
            let d2 = dx * dx + dz * dz;
            if d2 < best_dist_sq {
                best_dist_sq = d2;
                best_s = s.s_norm;
            }
        }
        best_s
    }

    pub fn estimate_start_to_t1_m(&self) -> f32 {
        for s in &self.samples {
            if s.s_m > 30.0 && s.curvature.abs() > 0.008 {
                return s.s_m;
            }
        }
        self.total_length_m * 0.15
    }

    pub fn estimate_turn_count(&self) -> usize {
        let mut turns = 0;
        let mut in_turn = false;
        for s in &self.samples {
            if s.curvature.abs() > 0.008 {
                if !in_turn {
                    turns += 1;
                    in_turn = true;
                }
            } else {
                in_turn = false;
            }
        }
        turns
    }

    pub fn start_slope_pct(&self) -> f32 {
        if self.samples.len() < 2 {
            return 0.0;
        }
        let a = &self.samples[0];
        let b = &self.samples[1];
        let ds = (b.s_m - a.s_m).max(1e-3);
        ((b.y - a.y) / ds) * 100.0
    }
}

fn eval_cubic_bezier(p0: Vec2D, p1: Vec2D, p2: Vec2D, p3: Vec2D, t: f32) -> Vec2D {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;
    Vec2D::new(
        uuu * p0.x + 3.0 * uu * t * p1.x + 3.0 * u * tt * p2.x + ttt * p3.x,
        uuu * p0.z + 3.0 * uu * t * p1.z + 3.0 * u * tt * p2.z + ttt * p3.z,
    )
}

fn eval_cubic_bezier_tangent(p0: Vec2D, p1: Vec2D, p2: Vec2D, p3: Vec2D, t: f32) -> Vec2D {
    let u = 1.0 - t;
    let dx = 3.0 * u * u * (p1.x - p0.x)
        + 6.0 * u * t * (p2.x - p1.x)
        + 3.0 * t * t * (p3.x - p2.x);
    let dz = 3.0 * u * u * (p1.z - p0.z)
        + 6.0 * u * t * (p2.z - p1.z)
        + 3.0 * t * t * (p3.z - p2.z);
    Vec2D::new(dx, dz).normalized()
}

/// Non-destructive circular Gaussian elevation smoothing over sampled track heights.
fn gaussian_smooth_circular(values: &[f32], sigma: f32) -> Vec<f32> {
    let n = values.len();
    if n < 3 || sigma <= 0.1 {
        return values.to_vec();
    }
    let radius = (sigma * 2.5).ceil() as isize;
    let mut out = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        let mut w_sum = 0.0;
        for k in -radius..=radius {
            let idx = (i as isize + k).rem_euclid(n as isize) as usize;
            let w = (-(k as f32 * k as f32) / (2.0 * sigma * sigma)).exp();
            sum += values[idx] * w;
            w_sum += w;
        }
        out[i] = sum / w_sum.max(1e-6);
    }
    out
}

pub fn sample_track_loop(project: &CircuitProject, step_hint_m: f32) -> SampledTrack {
    let nodes: &[TrackNode] = &project.track_nodes;
    let n = nodes.len();
    if n < 2 {
        return SampledTrack {
            samples: Vec::new(),
            total_length_m: 0.0,
        };
    }

    let mut raw = Vec::new();
    let mut accum_s = 0.0_f32;

    for i in 0..n {
        let a = &nodes[i];
        let b = &nodes[(i + 1) % n];
        let p0 = Vec2D::new(a.x, a.z);
        let p1 = Vec2D::new(a.x + a.out_h.dx, a.z + a.out_h.dz);
        let p2 = Vec2D::new(b.x + b.in_h.dx, b.z + b.in_h.dz);
        let p3 = Vec2D::new(b.x, b.z);

        let chord = p3.sub(p0).length().max(1.0);
        let steps = ((chord / step_hint_m.max(1.0)).ceil() as usize).clamp(8, 128);

        for s_idx in 0..steps {
            let t = s_idx as f32 / steps as f32;
            let pos = eval_cubic_bezier(p0, p1, p2, p3, t);
            let tan = eval_cubic_bezier_tangent(p0, p1, p2, p3, t);
            let right = Vec2D::new(-tan.z, tan.x);

            if let Some(prev) = raw.last() {
                let prev_s: &TrackSample = prev;
                accum_s += pos.sub(Vec2D::new(prev_s.x, prev_s.z)).length();
            }

            raw.push(TrackSample {
                s_m: accum_s,
                s_norm: 0.0,
                x: pos.x,
                y: a.y + (b.y - a.y) * t,
                z: pos.z,
                tangent_xz: tan,
                right_xz: right,
                width: a.width + (b.width - a.width) * t,
                banking_pct: a.banking_pct + (b.banking_pct - a.banking_pct) * t,
                curvature: 0.0,
            });
        }
    }

    let total_length_m = accum_s.max(1.0);
    let raw_y: Vec<f32> = raw.iter().map(|s| s.y).collect();
    let smooth_y = gaussian_smooth_circular(&raw_y, project.elevation_smooth_sigma);

    let count = raw.len();
    for i in 0..count {
        raw[i].y = smooth_y[i];
        raw[i].s_norm = raw[i].s_m / total_length_m;
    }

    for i in 0..count {
        let prev = raw[(i + count - 1) % count].tangent_xz;
        let next = raw[(i + 1) % count].tangent_xz;
        let cross = prev.x * next.z - prev.z * next.x;
        let ds = ((raw[(i + 1) % count].s_m - raw[i].s_m).abs()).max(1.0);
        raw[i].curvature = cross / ds;
    }

    SampledTrack {
        samples: raw,
        total_length_m,
    }
}

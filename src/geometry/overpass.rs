use crate::geometry::sampler::SampledTrack;

pub const MIN_OVERPASS_CLEARANCE_M: f32 = 5.5;
pub const BRIDGE_DECK_MARGIN_M: f32 = 25.0;

#[derive(Debug, Clone)]
pub struct OverpassCrossing {
    pub upper_s_m: f32,
    pub lower_s_m: f32,
    pub clearance_m: f32,
    pub clearance_ok: bool,
}

fn segments_intersect_2d(a0: [f32; 2], a1: [f32; 2], b0: [f32; 2], b1: [f32; 2]) -> bool {
    let cross = |o: [f32; 2], p: [f32; 2], q: [f32; 2]| {
        (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])
    };
    let d1 = cross(a0, a1, b0);
    let d2 = cross(a0, a1, b1);
    let d3 = cross(b0, b1, a0);
    let d4 = cross(b0, b1, a1);
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

/// Detect 2D centerline crossings and evaluate vertical clearance (>= 5.5 m).
/// Upper bridge zone (`upper_s_m ± 25m`) suppresses runoffs/hills/kerbs and uses
/// 1.5m shoulders + concrete parapets; lower pass-under keeps normal runoffs/barriers.
pub fn detect_overpasses(sampled: &SampledTrack) -> Vec<OverpassCrossing> {
    let n = sampled.samples.len();
    let mut crossings = Vec::new();
    if n < 8 {
        return crossings;
    }

    for i in 0..n {
        let i_next = (i + 1) % n;
        let a0 = [sampled.samples[i].x, sampled.samples[i].z];
        let a1 = [sampled.samples[i_next].x, sampled.samples[i_next].z];

        for j in (i + 4)..n {
            let j_next = (j + 1) % n;
            if j_next == i || i_next == j {
                continue;
            }
            let b0 = [sampled.samples[j].x, sampled.samples[j].z];
            let b1 = [sampled.samples[j_next].x, sampled.samples[j_next].z];

            if segments_intersect_2d(a0, a1, b0, b1) {
                let y_a = sampled.samples[i].y;
                let y_b = sampled.samples[j].y;
                let clearance_m = (y_a - y_b).abs();
                let (upper_s_m, lower_s_m) = if y_a >= y_b {
                    (sampled.samples[i].s_m, sampled.samples[j].s_m)
                } else {
                    (sampled.samples[j].s_m, sampled.samples[i].s_m)
                };

                crossings.push(OverpassCrossing {
                    upper_s_m,
                    lower_s_m,
                    clearance_m,
                    clearance_ok: clearance_m >= MIN_OVERPASS_CLEARANCE_M,
                });
            }
        }
    }

    crossings
}

pub fn is_on_upper_bridge(s_m: f32, total_len: f32, crossings: &[OverpassCrossing]) -> bool {
    crossings.iter().any(|c| {
        if !c.clearance_ok {
            return false;
        }
        let d = (s_m - c.upper_s_m).abs();
        let wrap_d = d.min((total_len - d).abs());
        wrap_d <= BRIDGE_DECK_MARGIN_M
    })
}

use serde::{Deserialize, Serialize};

/// 2D horizontal plane coordinate (meters, right-handed X/Z).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Vec2D {
    pub x: f32,
    pub z: f32,
}

impl Vec2D {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.z * self.z).sqrt()
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            Self::new(self.x / len, self.z / len)
        } else {
            Self::new(0.0, -1.0)
        }
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z)
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z)
    }

    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.z * s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HandleMode {
    #[default]
    Smooth,
    Corner,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct BezierHandle {
    pub dx: f32,
    pub dz: f32,
}

impl BezierHandle {
    pub const fn new(dx: f32, dz: f32) -> Self {
        Self { dx, dz }
    }

    pub fn length(self) -> f32 {
        (self.dx * self.dx + self.dz * self.dz).sqrt()
    }
}

/// Core track centerline node with Illustrator-style cubic Bezier handles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackNode {
    pub x: f32,
    pub z: f32,
    /// Elevation in meters (-10.0 to 30.0).
    pub y: f32,
    /// Track width in meters (8.0 to 16.0; FIM 10.0 to 14.0).
    pub width: f32,
    /// Banking percentage (0.0 to 10.0; FIM <= 5.0).
    pub banking_pct: f32,
    pub in_h: BezierHandle,
    pub out_h: BezierHandle,
    pub h_mode: HandleMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RunoffSurface {
    GrassVerge,
    FullTarmac,
    GravelTrap,
    #[default]
    TarmacApronGravel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BarrierWallType {
    #[default]
    Armco,
    Concrete,
    ArmcoTire2Row,
    ArmcoTire4Row,
}

/// Freeform barrier point paired to the track edge via nearest centerline parameter `s`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarrierPoint {
    pub x: f32,
    pub z: f32,
    pub in_h: BezierHandle,
    pub out_h: BezierHandle,
    pub h_mode: HandleMode,
    /// False by default (cubic Bezier curved barrier); true for straight chicane runoffs.
    pub straight: bool,
    pub surface: RunoffSurface,
    /// Fixed-width tarmac apron (3.0 to 15.0 m) when `surface == RunoffSurface::TarmacApronGravel`.
    pub tarmac_apron_m: f32,
    pub wall_type: BarrierWallType,
}

/// Draggable 3rd outer hill crest spline control point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HillPoint {
    pub x: f32,
    pub z: f32,
    /// Slope angle in degrees (-35.0 to +45.0).
    /// Crest height = barrier_y + run_len * tan(slope_deg.to_radians()).
    pub slope_deg: f32,
    pub in_h: BezierHandle,
    pub out_h: BezierHandle,
    pub h_mode: HandleMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KerbProfile {
    #[default]
    Beveled5cm,
    PositiveRibbed,
    NegativeExit,
    DoubleSausage12cm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KerbSide {
    Left,
    Right,
}

/// Strictly manual kerb interval stored in normalized loop arc-length `0.0..=1.0`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KerbInterval {
    pub side: KerbSide,
    pub s_start: f32,
    pub s_end: f32,
    pub profile: KerbProfile,
}

/// Auto-initialize smooth cubic Bezier handles using Catmull-Rom tangents scaled by tension (0.28).
pub fn auto_smooth_closed_handles<T>(
    points: &mut [T],
    tension: f32,
    get_pos: impl Fn(&T) -> Vec2D,
    set_handles: impl Fn(&mut T, BezierHandle, BezierHandle),
) {
    let n = points.len();
    if n < 3 {
        return;
    }
    let positions: Vec<Vec2D> = points.iter().map(&get_pos).collect();
    for i in 0..n {
        let prev = positions[(i + n - 1) % n];
        let curr = positions[i];
        let next = positions[(i + 1) % n];

        let dir = next.sub(prev).normalized();
        let d_prev = curr.sub(prev).length();
        let d_next = next.sub(curr).length();

        let in_h = BezierHandle::new(-dir.x * d_prev * tension, -dir.z * d_prev * tension);
        let out_h = BezierHandle::new(dir.x * d_next * tension, dir.z * d_next * tension);
        set_handles(&mut points[i], in_h, out_h);
    }
}

/// Apply Illustrator-style handle drag rules:
/// - Smooth: rotate opposite handle collinearly while preserving its length.
/// - Alt+Drag: break tangency (`HandleMode::Corner`).
/// - Shift+Drag: mirror equal handle lengths.
pub fn drag_bezier_handle(
    in_h: &mut BezierHandle,
    out_h: &mut BezierHandle,
    mode: &mut HandleMode,
    dragging_out: bool,
    new_vec: BezierHandle,
    alt_held: bool,
    shift_held: bool,
) {
    if alt_held {
        *mode = HandleMode::Corner;
    }

    if dragging_out {
        *out_h = new_vec;
        if *mode == HandleMode::Smooth {
            let opp_len = if shift_held {
                new_vec.length()
            } else {
                in_h.length()
            };
            let dir = Vec2D::new(new_vec.dx, new_vec.dz).normalized();
            *in_h = BezierHandle::new(-dir.x * opp_len, -dir.z * opp_len);
        }
    } else {
        *in_h = new_vec;
        if *mode == HandleMode::Smooth {
            let opp_len = if shift_held {
                new_vec.length()
            } else {
                out_h.length()
            };
            let dir = Vec2D::new(new_vec.dx, new_vec.dz).normalized();
            *out_h = BezierHandle::new(-dir.x * opp_len, -dir.z * opp_len);
        }
    }
}

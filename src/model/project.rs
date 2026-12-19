use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::model::spline::{BarrierPoint, HillPoint, KerbInterval, KerbProfile, TrackNode};

pub const PROJECT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CircuitProject {
    pub schema_version: u32,
    pub name: String,
    pub track_nodes: Vec<TrackNode>,
    pub inner_barriers: Vec<BarrierPoint>,
    pub outer_barriers: Vec<BarrierPoint>,
    pub outer_hills: Vec<HillPoint>,
    pub kerbs: Vec<KerbInterval>,
    /// Non-destructive Gaussian elevation smoothing sigma (2.0 to 12.0, default 6.0).
    pub elevation_smooth_sigma: f32,
    /// Export 6 split Godot `-colonly` collider meshes (checked by default).
    pub include_colonly: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    TwoD,
    #[default]
    Split,
    ThreeD,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SnapMode {
    #[default]
    Off,
    FiveM,
    TenM,
}

impl SnapMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::FiveM,
            Self::FiveM => Self::TenM,
            Self::TenM => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Snap: Off",
            Self::FiveM => "Snap: 5m",
            Self::TenM => "Snap: 10m",
        }
    }

    pub fn step_meters(self) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::FiveM => Some(5.0),
            Self::TenM => Some(10.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditMode {
    #[default]
    SelectMove,
    AddTrackNode,
    FreeformBarriers,
    OuterHills,
    KerbBrush,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CameraMode {
    #[default]
    Orbit,
    Top,
    Onboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Properties,
    FimAudit,
    View,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StampDirection {
    #[default]
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerStampKind {
    Hairpin,
    Chicane,
    Esses,
    ConstantRadius,
    DecreasingRadius,
    IncreasingRadius,
    DoubleApex,
    Straight180m,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    TrackNode(usize),
    InnerBarrier(usize),
    OuterBarrier(usize),
    OuterHill(usize),
}

#[derive(Debug, Clone)]
pub struct ViewSettings {
    pub show_curvature_comb: bool,
    pub show_sectors_and_turns: bool,
    pub show_runoff_envelopes: bool,
    pub show_outer_hill_contours: bool,
    pub wireframe_3d: bool,
    pub show_colonly_preview: bool,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            show_curvature_comb: false,
            show_sectors_and_turns: true,
            show_runoff_envelopes: true,
            show_outer_hill_contours: true,
            wireframe_3d: false,
            show_colonly_preview: false,
        }
    }
}

#[derive(Resource)]
pub struct StudioState {
    pub project: CircuitProject,
    pub view_mode: ViewMode,
    pub split_ratio: f32,
    pub snap_mode: SnapMode,
    pub edit_mode: EditMode,
    pub camera_mode: CameraMode,
    pub inspector_tab: InspectorTab,
    pub right_drawer_open: bool,
    pub elevation_drawer_open: bool,
    pub stamps_popover_open: bool,
    pub shortcuts_modal_open: bool,
    pub stamp_direction: StampDirection,
    pub kerb_profile: KerbProfile,
    pub kerb_erase: bool,
    pub selection: Option<Selection>,
    pub view_settings: ViewSettings,
    pub cursor_world_xz: [f32; 2],
    pub triangle_count: usize,
    pub onboard_playing: bool,
    pub onboard_speed_mps: f32,
    pub onboard_s: f32,
}

impl StudioState {
    pub fn new(project: CircuitProject) -> Self {
        Self {
            project,
            view_mode: ViewMode::Split,
            split_ratio: 0.50,
            snap_mode: SnapMode::Off,
            edit_mode: EditMode::SelectMove,
            camera_mode: CameraMode::Orbit,
            inspector_tab: InspectorTab::Properties,
            right_drawer_open: true,
            elevation_drawer_open: false,
            stamps_popover_open: false,
            shortcuts_modal_open: false,
            stamp_direction: StampDirection::Right,
            kerb_profile: KerbProfile::Beveled5cm,
            kerb_erase: false,
            selection: Some(Selection::TrackNode(0)),
            view_settings: ViewSettings::default(),
            cursor_world_xz: [0.0, 0.0],
            triangle_count: 0,
            onboard_playing: true,
            onboard_speed_mps: 62.0,
            onboard_s: 0.0,
        }
    }
}

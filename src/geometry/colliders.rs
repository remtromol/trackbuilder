use crate::geometry::mesher::MeshData;
use crate::geometry::sampler::SampledTrack;
use crate::model::project::CircuitProject;

pub const BARRIER_CATCH_WALL_HEIGHT_M: f32 = 2.5;

/// 6 split Godot `-colonly` collider meshes exported when `-colonly` is checked.
#[derive(Debug, Clone, Default)]
pub struct GodotColliderSet {
    pub track_asphalt: MeshData,
    pub track_kerbs: MeshData,
    pub track_runoff_tarmac: MeshData,
    pub track_gravel: MeshData,
    /// Includes outer hills and infield grass.
    pub track_grass: MeshData,
    /// Smooth 2.5m-tall catch wall so bikes cannot ramp over visual barriers.
    pub track_barriers: MeshData,
}

pub fn build_godot_colliders(
    _project: &CircuitProject,
    _sampled: &SampledTrack,
) -> GodotColliderSet {
    // Milestone 2: Populate all 6 split `-colonly` collider meshes.
    GodotColliderSet::default()
}

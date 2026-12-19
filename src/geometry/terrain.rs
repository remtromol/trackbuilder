use crate::geometry::mesher::MeshData;
use crate::geometry::overpass::OverpassCrossing;
use crate::geometry::sampler::SampledTrack;
use crate::model::project::CircuitProject;

/// Build outer Terrain_Bowl blending seamlessly to outer hill crest heights
/// (`crest_y = barrier_y + run_len * tan(slope_deg)`) and auto-filled infield grass
/// stitched to inner barrier heights, with terrain skirt cut out beneath overpass footprints.
pub fn build_terrain_bowl_and_infield(
    _project: &CircuitProject,
    _sampled: &SampledTrack,
    _overpasses: &[OverpassCrossing],
) -> MeshData {
    // Milestone 2: Implement earcutr infield + outer hill skirt + bowl perimeter grid.
    MeshData::default()
}

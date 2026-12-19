use crate::geometry::sampler::SampledTrack;

#[derive(Debug, Clone)]
pub struct TreeInstance {
    pub translation: [f32; 3],
    pub yaw_rad: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, Default)]
pub struct CircuitLandmarks {
    /// ~210 instanced perimeter trees sharing 1 trunk + canopy mesh in Bevy and glTF.
    pub trees: Vec<TreeInstance>,
}

/// Generate deterministic ~210 perimeter trees plus Start/Finish gantry,
/// sealed pit/paddock building, and main grandstand transforms.
pub fn generate_landmarks(_sampled: &SampledTrack) -> CircuitLandmarks {
    // Milestone 2: Populate Start/Finish gantry, pit building, grandstand, and ~210 perimeter trees.
    CircuitLandmarks::default()
}

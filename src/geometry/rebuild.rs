use bevy::prelude::*;

use crate::geometry::mesher::build_sector_meshes;
use crate::geometry::sampler::sample_track_loop;
use crate::model::audit::FimAuditReport;
use crate::model::project::StudioState;

/// Two-tier interactive rebuild queue:
/// - `live_dirty`: track, kerbs, barriers (rebuilt every frame during 2D drags)
/// - `heavy_dirty`: Terrain_Bowl, ~210 trees, `-colonly` preview (deferred until pointer-up)
#[derive(Resource, Default)]
pub struct RebuildQueue {
    pub live_dirty: bool,
    pub heavy_dirty: bool,
}

impl RebuildQueue {
    pub fn mark_live_drag(&mut self) {
        self.live_dirty = true;
    }

    pub fn mark_full_commit(&mut self) {
        self.live_dirty = true;
        self.heavy_dirty = true;
    }
}

#[derive(Resource, Default)]
pub struct RebuildState {
    pub last_live_tris: usize,
}

pub fn process_rebuild_queue(
    mut queue: ResMut<RebuildQueue>,
    mut state: ResMut<StudioState>,
    mut audit: ResMut<FimAuditReport>,
    mut rebuild_state: ResMut<RebuildState>,
) {
    if queue.live_dirty {
        let sampled = sample_track_loop(&state.project, 4.0);
        let sectors = build_sector_meshes(&sampled);
        let tris: usize = sectors.iter().map(|m| m.triangle_count()).sum();
        state.triangle_count = tris;
        rebuild_state.last_live_tris = tris;
        *audit = FimAuditReport::evaluate(&state.project);
        queue.live_dirty = false;
    }

    if queue.heavy_dirty {
        // Milestone 2: Rebuild Terrain_Bowl, ~210 instanced trees, and `-colonly` preview meshes.
        queue.heavy_dirty = false;
    }
}

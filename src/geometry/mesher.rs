use crate::geometry::overpass::{is_on_upper_bridge, OverpassCrossing};
use crate::geometry::sampler::SampledTrack;

/// Engine-agnostic indexed mesh buffer shared by Bevy PBR viewport and glTF `.glb` exporter.
/// Enforces right-handed Y-up and CCW front-face winding (`+Y` normals).
#[derive(Debug, Clone, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Append a ribbon quad using CCW winding (`[base, base+1, base+2, base+1, base+3, base+2]`)
    /// where `base` = left edge, `base+1` = right edge advancing along `-Z` so normals point `+Y`.
    pub fn push_ribbon_quad(&mut self, base: u32) {
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    }
}

/// Build the 4 visual track sector meshes (`Sector_1`..`Sector_4`).
pub fn build_sector_meshes(sampled: &SampledTrack) -> [MeshData; 4] {
    let mut sectors: [MeshData; 4] = Default::default();
    let n = sampled.samples.len();
    if n < 3 {
        return sectors;
    }

    for i in 0..n {
        let s0 = &sampled.samples[i];
        let s1 = &sampled.samples[(i + 1) % n];
        let sector_idx = ((s0.s_norm * 4.0).floor() as usize).min(3);
        let mesh = &mut sectors[sector_idx];

        let half0 = s0.width * 0.5;
        let half1 = s1.width * 0.5;

        let base = mesh.positions.len() as u32;
        let l0 = [s0.x - s0.right_xz.x * half0, s0.y, s0.z - s0.right_xz.z * half0];
        let r0 = [s0.x + s0.right_xz.x * half0, s0.y, s0.z + s0.right_xz.z * half0];
        let l1 = [s1.x - s1.right_xz.x * half1, s1.y, s1.z - s1.right_xz.z * half1];
        let r1 = [s1.x + s1.right_xz.x * half1, s1.y, s1.z + s1.right_xz.z * half1];

        mesh.positions.extend_from_slice(&[l0, r0, l1, r1]);
        mesh.normals
            .extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        let v0 = s0.s_m / 12.0;
        let v1 = s1.s_m / 12.0;
        mesh.uvs
            .extend_from_slice(&[[0.0, v0], [1.0, v0], [0.0, v1], [1.0, v1]]);
        mesh.push_ribbon_quad(base);
    }

    sectors
}

/// Triangulate a 2D runoff polygon using `earcutr` so tight chicane runoffs never self-overlap.
pub fn triangulate_runoff_polygon(ring_xz: &[[f32; 2]], y_heights: &[f32]) -> MeshData {
    let mut flat = Vec::with_capacity(ring_xz.len() * 2);
    for p in ring_xz {
        flat.push(p[0] as f64);
        flat.push(p[1] as f64);
    }

    let indices_usize = earcutr::earcut(&flat, &[], 2).unwrap_or_default();
    let mut mesh = MeshData::default();
    for (i, p) in ring_xz.iter().enumerate() {
        let y = y_heights.get(i).copied().unwrap_or(0.0);
        mesh.positions.push([p[0], y, p[1]]);
        mesh.normals.push([0.0, 1.0, 0.0]);
        mesh.uvs.push([p[0] * 0.05, p[1] * 0.05]);
    }
    mesh.indices = indices_usize.into_iter().map(|idx| idx as u32).collect();
    mesh
}

/// Build compact overpass bridge deck (1.5 m shoulders + concrete parapets, no piers)
/// for upper crossing zones (`±25 m` spline margin).
pub fn build_bridge_deck_mesh(sampled: &SampledTrack, crossings: &[OverpassCrossing]) -> MeshData {
    let mut mesh = MeshData::default();
    let n = sampled.samples.len();
    for i in 0..n {
        let s0 = &sampled.samples[i];
        if !is_on_upper_bridge(s0.s_m, sampled.total_length_m, crossings) {
            continue;
        }
        let s1 = &sampled.samples[(i + 1) % n];
        let half0 = s0.width * 0.5 + 1.5;
        let half1 = s1.width * 0.5 + 1.5;
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&[
            [s0.x - s0.right_xz.x * half0, s0.y - 0.04, s0.z - s0.right_xz.z * half0],
            [s0.x + s0.right_xz.x * half0, s0.y - 0.04, s0.z + s0.right_xz.z * half0],
            [s1.x - s1.right_xz.x * half1, s1.y - 0.04, s1.z - s1.right_xz.z * half1],
            [s1.x + s1.right_xz.x * half1, s1.y - 0.04, s1.z + s1.right_xz.z * half1],
        ]);
        mesh.normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        mesh.uvs
            .extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
        mesh.push_ribbon_quad(base);
    }
    mesh
}

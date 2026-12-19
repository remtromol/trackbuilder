use std::path::Path;

use crate::geometry::sampler::sample_track_loop;
use crate::model::project::CircuitProject;

/// Export a clean, transparent-background game-HUD minimap `.svg`
/// (track ribbon + Start/Finish marker + optional sector colors).
pub fn export_minimap_svg(project: &CircuitProject, output_path: &Path) -> Result<(), String> {
    let sampled = sample_track_loop(project, 6.0);
    if sampled.samples.len() < 3 {
        return Err("Not enough track samples to export minimap".into());
    }

    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;
    for s in &sampled.samples {
        min_x = min_x.min(s.x);
        max_x = max_x.max(s.x);
        min_z = min_z.min(s.z);
        max_z = max_z.max(s.z);
    }

    let pad = 40.0;
    let w = (max_x - min_x + pad * 2.0).max(100.0);
    let h = (max_z - min_z + pad * 2.0).max(100.0);

    let mut points_attr = String::new();
    for s in &sampled.samples {
        let px = s.x - min_x + pad;
        let py = s.z - min_z + pad;
        points_attr.push_str(&format!("{px:.1},{py:.1} "));
    }

    let sf = &sampled.samples[0];
    let sfx = sf.x - min_x + pad;
    let sfy = sf.z - min_z + pad;

    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.1} {h:.1}">
  <polygon points="{points_attr}" fill="none" stroke="#F5F0E9" stroke-width="14" stroke-linejoin="round" stroke-linecap="round"/>
  <circle cx="{sfx:.1}" cy="{sfy:.1}" r="11" fill="#FFB77C"/>
</svg>
"##
    );

    std::fs::write(output_path, svg).map_err(|e| e.to_string())
}

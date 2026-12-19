use bevy::camera::Viewport;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::model::project::{StudioState, ViewMode};

/// Sync Bevy `Camera3d` `Camera.viewport` to the 3D pane rect every frame:
/// logical rect * `window.scale_factor()`, clamped to `window.physical_size()`.
/// Disables `Camera3d` completely in 2D fullscreen mode.
pub fn sync_3d_camera_viewport(
    state: Res<StudioState>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut cam_q: Query<&mut Camera, With<Camera3d>>,
) {
    let Ok(window) = window_q.single() else {
        return;
    };
    let Ok(mut camera) = cam_q.single_mut() else {
        return;
    };

    if state.view_mode == ViewMode::TwoD {
        camera.is_active = false;
        return;
    }

    let phys = window.physical_size();
    if phys.x == 0 || phys.y == 0 {
        camera.is_active = false;
        return;
    }

    camera.is_active = true;
    let scale = window.scale_factor();
    let logical_w = window.width();
    let logical_h = window.height();

    let (x_logical, w_logical) = match state.view_mode {
        ViewMode::ThreeD => (0.0, logical_w),
        ViewMode::Split => {
            let split_x = logical_w * state.split_ratio.clamp(0.22, 0.78);
            (split_x, (logical_w - split_x).max(1.0))
        }
        ViewMode::TwoD => (0.0, 0.0),
    };

    let mut vp = Viewport {
        physical_position: UVec2::new((x_logical * scale).round() as u32, 0),
        physical_size: UVec2::new(
            (w_logical * scale).round().max(1.0) as u32,
            (logical_h * scale).round().max(1.0) as u32,
        ),
        ..default()
    };
    vp.clamp_to_size(phys);
    camera.viewport = Some(vp);
}

use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::EguiContexts;

use crate::model::project::{CameraMode, StudioState, ViewMode};

#[derive(Resource)]
pub struct CameraRig {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            focus: Vec3::new(120.0, 0.0, -120.0),
            yaw: 0.65,
            pitch: 0.55,
            distance: 520.0,
        }
    }
}

pub fn setup_scene(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(350.0, 260.0, 320.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(200.0, 350.0, 180.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn update_camera_rig(
    mut contexts: EguiContexts,
    state: Res<StudioState>,
    mut rig: ResMut<CameraRig>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<MouseMotion>,
    mut wheel_evr: MessageReader<MouseWheel>,
    mut cam_q: Query<&mut Transform, With<Camera3d>>,
) {
    if state.view_mode == ViewMode::TwoD {
        return;
    }

    // Strict egui input absorption: ignore 3D orbit/pan/zoom when pointer is over egui UI.
    if let Ok(ctx) = contexts.ctx_mut() {
        if ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui() {
            motion_evr.clear();
            wheel_evr.clear();
            return;
        }
    }

    let mut delta = Vec2::ZERO;
    for ev in motion_evr.read() {
        delta += ev.delta;
    }

    let mut scroll = 0.0;
    for ev in wheel_evr.read() {
        scroll += ev.y;
    }

    if state.camera_mode == CameraMode::Orbit {
        if mouse_buttons.pressed(MouseButton::Right) {
            rig.yaw -= delta.x * 0.005;
            rig.pitch = (rig.pitch + delta.y * 0.005).clamp(0.1, 1.48);
        }
        if scroll.abs() > 0.0 {
            rig.distance = (rig.distance * (1.0 - scroll * 0.08)).clamp(20.0, 2200.0);
        }
    }

    if let Ok(mut transform) = cam_q.single_mut() {
        match state.camera_mode {
            CameraMode::Orbit => {
                let offset = Vec3::new(
                    rig.distance * rig.pitch.cos() * rig.yaw.sin(),
                    rig.distance * rig.pitch.sin(),
                    rig.distance * rig.pitch.cos() * rig.yaw.cos(),
                );
                transform.translation = rig.focus + offset;
                transform.look_at(rig.focus, Vec3::Y);
            }
            CameraMode::Top => {
                transform.translation = rig.focus + Vec3::new(0.0, rig.distance, 0.01);
                transform.look_at(rig.focus, Vec3::Y);
            }
            CameraMode::Onboard => {
                // Milestone 3: Follow sampled track centerline at `state.onboard_s` (+1.4m eye height).
            }
        }
    }
}

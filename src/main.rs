#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod geometry;
mod io;
mod model;
mod ui;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;

use crate::geometry::rebuild::{RebuildQueue, RebuildState};
use crate::io::dialogs::AsyncDialogChannel;
use crate::io::persistence::{AppPreferences, RecoveryPromptState};
use crate::model::audit::FimAuditReport;
use crate::model::presets::preset_fim_motorcycle_gp;
use crate::model::project::StudioState;
use crate::model::undo::UndoStack;
use crate::ui::camera3d::CameraRig;

fn main() {
    let prefs = AppPreferences::load();
    let recovery = RecoveryPromptState::detect();
    let initial_project = preset_fim_motorcycle_gp();
    let initial_audit = FimAuditReport::evaluate(&initial_project);

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "FIM Circuit Studio 3D".into(),
                resolution: (prefs.window_width as u32, prefs.window_height as u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_resource(prefs)
        .insert_resource(recovery)
        .insert_resource(StudioState::new(initial_project))
        .insert_resource(UndoStack::new(50))
        .insert_resource(initial_audit)
        .insert_resource(RebuildQueue::default())
        .insert_resource(RebuildState::default())
        .insert_resource(CameraRig::default())
        .insert_resource(AsyncDialogChannel::default())
        .add_systems(Startup, (ui::theme::configure_egui_theme, ui::camera3d::setup_scene))
        .add_systems(
            Update,
            (
                ui::shortcuts::handle_shortcuts,
                ui::chrome::render_floating_chrome,
                ui::viewport::sync_3d_camera_viewport,
                ui::camera3d::update_camera_rig,
                geometry::rebuild::process_rebuild_queue,
                io::dialogs::poll_dialog_results,
            )
                .chain(),
        )
        .run();
}

use bevy::prelude::*;
use bevy_egui::EguiContexts;

use crate::geometry::rebuild::RebuildQueue;
use crate::model::project::{EditMode, StudioState};
use crate::model::undo::UndoStack;

/// Gate all single-key hotkeys (1–5, F, Del, Space, ?) on `!ctx.wants_keyboard_input()`.
pub fn handle_shortcuts(
    mut contexts: EguiContexts,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<StudioState>,
    mut undo: ResMut<UndoStack>,
    mut rebuild: ResMut<RebuildQueue>,
) {
    if let Ok(ctx) = contexts.ctx_mut() {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
    }

    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if ctrl && keys.just_pressed(KeyCode::KeyZ) {
        if undo.undo(&mut state.project) {
            rebuild.mark_full_commit();
        }
        return;
    }
    if ctrl && keys.just_pressed(KeyCode::KeyY) {
        if undo.redo(&mut state.project) {
            rebuild.mark_full_commit();
        }
        return;
    }

    if keys.just_pressed(KeyCode::Digit1) {
        state.edit_mode = EditMode::SelectMove;
    } else if keys.just_pressed(KeyCode::Digit2) {
        state.edit_mode = EditMode::AddTrackNode;
    } else if keys.just_pressed(KeyCode::Digit3) {
        state.edit_mode = EditMode::FreeformBarriers;
    } else if keys.just_pressed(KeyCode::Digit4) {
        state.edit_mode = EditMode::OuterHills;
    } else if keys.just_pressed(KeyCode::Digit5) {
        state.edit_mode = EditMode::KerbBrush;
    } else if keys.just_pressed(KeyCode::Space) {
        state.onboard_playing = !state.onboard_playing;
    } else if keys.just_pressed(KeyCode::Slash) {
        state.shortcuts_modal_open = !state.shortcuts_modal_open;
    }
}

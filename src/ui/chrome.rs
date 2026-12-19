use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::geometry::rebuild::RebuildQueue;
use crate::io::dialogs::AsyncDialogChannel;
use crate::io::persistence::RecoveryPromptState;
use crate::model::audit::{AuditSeverity, FimAuditReport};
use crate::model::presets::{
    preset_figure8_overpass, preset_fim_motorcycle_gp, preset_technical_club,
};
use crate::model::project::{CameraMode, EditMode, InspectorTab, StudioState, ViewMode};
use crate::model::undo::UndoStack;
use crate::ui::{canvas2d, elevation, inspector, theme};

pub fn render_floating_chrome(
    mut contexts: EguiContexts,
    mut state: ResMut<StudioState>,
    mut undo: ResMut<UndoStack>,
    mut rebuild: ResMut<RebuildQueue>,
    mut recovery: ResMut<RecoveryPromptState>,
    audit: Res<FimAuditReport>,
    dialogs: Res<AsyncDialogChannel>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let screen = ctx.content_rect();

    // 1. 2D CAD Pane (Full or Left Split)
    if state.view_mode != ViewMode::ThreeD {
        let pane_w = if state.view_mode == ViewMode::TwoD {
            screen.width()
        } else {
            screen.width() * state.split_ratio.clamp(0.22, 0.78)
        };
        let canvas_rect = egui::Rect::from_min_size(screen.min, egui::vec2(pane_w, screen.height()));
        egui::Area::new(egui::Id::new("cad_2d_pane"))
            .order(egui::Order::Background)
            .fixed_pos(canvas_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(canvas_rect.size());
                canvas2d::draw_2d_canvas(ui, canvas_rect, &mut state);
            });
    }

    // 2. Top-Left Pill (Brand, Presets, Undo/Redo)
    egui::Area::new(egui::Id::new("top_left_pill"))
        .fixed_pos(egui::pos2(12.0, 12.0))
        .show(ctx, |ui| {
            theme::floating_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(theme::ACCENT_PEACH, "FIM");
                    ui.label("Circuit Studio");

                    egui::ComboBox::from_id_salt("preset_selector")
                        .selected_text(&state.project.name)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(false, "FIM Motorcycle GP").clicked() {
                                undo.push_commit(state.project.clone());
                                state.project = preset_fim_motorcycle_gp();
                                rebuild.mark_full_commit();
                            }
                            if ui.selectable_label(false, "Figure-8 Overpass").clicked() {
                                undo.push_commit(state.project.clone());
                                state.project = preset_figure8_overpass();
                                rebuild.mark_full_commit();
                            }
                            if ui.selectable_label(false, "Technical Club").clicked() {
                                undo.push_commit(state.project.clone());
                                state.project = preset_technical_club();
                                rebuild.mark_full_commit();
                            }
                        });

                    if ui
                        .add_enabled(undo.can_undo(), egui::Button::new("Undo"))
                        .clicked()
                    {
                        if undo.undo(&mut state.project) {
                            rebuild.mark_full_commit();
                        }
                    }
                    if ui
                        .add_enabled(undo.can_redo(), egui::Button::new("Redo"))
                        .clicked()
                    {
                        if undo.redo(&mut state.project) {
                            rebuild.mark_full_commit();
                        }
                    }
                });
            });
        });

    // 3. Top-Center Pill (2D | Split | 3D + Snap)
    egui::Area::new(egui::Id::new("top_center_pill"))
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 12.0))
        .show(ctx, |ui| {
            theme::floating_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut state.view_mode, ViewMode::TwoD, "2D");
                    ui.selectable_value(&mut state.view_mode, ViewMode::Split, "Split");
                    ui.selectable_value(&mut state.view_mode, ViewMode::ThreeD, "3D");
                    if ui.button(state.snap_mode.label()).clicked() {
                        state.snap_mode = state.snap_mode.cycle();
                    }
                });
            });
        });

    // 4. Top-Right Pill (FIM Status, -colonly, Export .GLB, Menu, Drawer Toggle)
    egui::Area::new(egui::Id::new("top_right_pill"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 12.0))
        .show(ctx, |ui| {
            theme::floating_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (status_label, status_color) = match audit.overall {
                        AuditSeverity::Ok => ("FIM OK", theme::STATUS_OK),
                        AuditSeverity::Warn => ("FIM Warn", theme::STATUS_WARN),
                        AuditSeverity::Error => ("Clearance Err", theme::STATUS_ERR),
                    };
                    if ui
                        .button(egui::RichText::new(status_label).color(status_color))
                        .clicked()
                    {
                        state.right_drawer_open = true;
                        state.inspector_tab = InspectorTab::FimAudit;
                    }

                    ui.checkbox(&mut state.project.include_colonly, "-colonly");

                    let export_btn = egui::Button::new(
                        egui::RichText::new("Export .GLB").color(theme::ACCENT_CTA_INK),
                    )
                    .fill(theme::ACCENT_PEACH);
                    if ui.add(export_btn).clicked() {
                        dialogs.spawn_export_glb(state.project.clone());
                    }

                    if ui.button(if state.right_drawer_open { "Hide" } else { "Panel" }).clicked() {
                        state.right_drawer_open = !state.right_drawer_open;
                    }
                });
            });
        });

    // 5. Slim Left Icon Rail (52px wide, vertically centered)
    egui::Area::new(egui::Id::new("left_icon_rail"))
        .anchor(egui::Align2::LEFT_CENTER, egui::vec2(12.0, 0.0))
        .show(ctx, |ui| {
            theme::floating_frame().show(ui, |ui| {
                ui.set_width(36.0);
                ui.vertical_centered(|ui| {
                    for (mode, label, tip) in [
                        (EditMode::SelectMove, "1", "Select & Move (1)"),
                        (EditMode::AddTrackNode, "2", "Add Track Node (2)"),
                        (EditMode::FreeformBarriers, "3", "Freeform Barriers (3)"),
                        (EditMode::OuterHills, "4", "Outer Hills (4)"),
                        (EditMode::KerbBrush, "5", "Kerb Brush (5)"),
                    ] {
                        let resp = ui.selectable_label(state.edit_mode == mode, label);
                        if resp.clicked() {
                            state.edit_mode = mode;
                        }
                        resp.on_hover_text(tip);
                    }
                    ui.add_space(6.0);
                    if ui.button("S").on_hover_text("Corner Stamps").clicked() {
                        state.stamps_popover_open = !state.stamps_popover_open;
                    }
                    if ui.button("F").on_hover_text("Fit View (F)").clicked() {
                        // Milestone 3: Fit 2D camera bounds
                    }
                    if ui.button("?").on_hover_text("Shortcuts (?)").clicked() {
                        state.shortcuts_modal_open = !state.shortcuts_modal_open;
                    }
                });
            });
        });

    // 6. Bottom-Left 2D HUD (Elevation Drawer + Cursor Coords)
    if state.view_mode != ViewMode::ThreeD {
        elevation::render_bottom_left_hud(ctx, &mut state, &mut rebuild);
    }

    // 7. Bottom-Center 3D Camera Pill
    if state.view_mode != ViewMode::TwoD {
        egui::Area::new(egui::Id::new("camera_pill_3d"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -12.0))
            .show(ctx, |ui| {
                theme::floating_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut state.camera_mode, CameraMode::Orbit, "Orbit");
                        ui.selectable_value(&mut state.camera_mode, CameraMode::Top, "Top");
                        ui.selectable_value(&mut state.camera_mode, CameraMode::Onboard, "Onboard");
                        ui.checkbox(&mut state.view_settings.wireframe_3d, "Wire");
                        ui.checkbox(&mut state.view_settings.show_colonly_preview, "Colliders");
                        ui.label(
                            egui::RichText::new(format!("{} tris", state.triangle_count))
                                .monospace()
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                });
            });
    }

    // 8. Collapsible Right Drawer (276px wide)
    if state.right_drawer_open {
        inspector::render_right_drawer(ctx, &mut state, &audit, &mut rebuild);
    }

    // 9. Startup Crash-Recovery Modal Prompt
    if let Some(autosave_path) = recovery.pending_autosave.clone() {
        egui::Window::new("Recover Unsaved Session?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("A crash-recovery autosave was found from a previous session.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Restore Session").clicked() {
                        if let Ok(text) = std::fs::read_to_string(&autosave_path) {
                            if let Ok(project) = serde_json::from_str(&text) {
                                state.project = project;
                                rebuild.mark_full_commit();
                            }
                        }
                        recovery.pending_autosave = None;
                    }
                    if ui.button("Discard").clicked() {
                        let _ = std::fs::remove_file(&autosave_path);
                        recovery.pending_autosave = None;
                    }
                });
            });
    }
}

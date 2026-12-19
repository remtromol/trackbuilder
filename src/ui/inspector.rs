use bevy_egui::egui;

use crate::geometry::rebuild::RebuildQueue;
use crate::model::audit::{AuditSeverity, FimAuditReport};
use crate::model::project::{InspectorTab, Selection, StudioState};
use crate::ui::theme;

pub fn render_right_drawer(
    ctx: &egui::Context,
    state: &mut StudioState,
    audit: &FimAuditReport,
    rebuild: &mut RebuildQueue,
) {
    egui::Area::new(egui::Id::new("right_inspector_drawer"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 64.0))
        .show(ctx, |ui| {
            theme::floating_frame().show(ui, |ui| {
                ui.set_width(276.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(&mut state.inspector_tab, InspectorTab::Properties, "Properties");
                    ui.selectable_value(&mut state.inspector_tab, InspectorTab::FimAudit, "FIM Audit");
                    ui.selectable_value(&mut state.inspector_tab, InspectorTab::View, "View");
                });
                ui.add_space(8.0);

                match state.inspector_tab {
                    InspectorTab::Properties => {
                        if let Some(Selection::TrackNode(idx)) = state.selection {
                            if let Some(node) = state.project.track_nodes.get_mut(idx) {
                                ui.label(format!("Track Node #{idx}"));
                                let mut changed = false;
                                changed |= ui
                                    .add(egui::Slider::new(&mut node.width, 8.0..=16.0).text("Width (m)"))
                                    .changed();
                                changed |= ui
                                    .add(egui::Slider::new(&mut node.y, -10.0..=30.0).text("Elevation Y (m)"))
                                    .changed();
                                changed |= ui
                                    .add(egui::Slider::new(&mut node.banking_pct, 0.0..=10.0).text("Banking (%)"))
                                    .changed();
                                if changed {
                                    rebuild.mark_live_drag();
                                }
                            }
                        } else {
                            ui.colored_label(theme::TEXT_MUTED, "Select a track, barrier, or hill point.");
                        }
                    }
                    InspectorTab::FimAudit => {
                        ui.label(
                            egui::RichText::new(format!(
                                "Lap: {:.0}m  |  Turns: {}",
                                audit.lap_length_m, audit.turn_count
                            ))
                            .monospace(),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "Start->T1: {:.0}m  |  Max Bank: {:.1}%",
                                audit.start_to_t1_m, audit.max_banking_pct
                            ))
                            .monospace(),
                        );
                        ui.add_space(6.0);
                        for rule in &audit.rules {
                            let color = match rule.severity {
                                AuditSeverity::Ok => theme::STATUS_OK,
                                AuditSeverity::Warn => theme::STATUS_WARN,
                                AuditSeverity::Error => theme::STATUS_ERR,
                            };
                            ui.horizontal(|ui| {
                                ui.colored_label(color, "●");
                                ui.label(&rule.label);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(&rule.detail).monospace().color(theme::TEXT_SECONDARY));
                                });
                            });
                        }
                    }
                    InspectorTab::View => {
                        ui.checkbox(&mut state.view_settings.show_curvature_comb, "Curvature Comb");
                        ui.checkbox(&mut state.view_settings.show_sectors_and_turns, "Sectors (S1–S4) & Turns");
                        ui.checkbox(&mut state.view_settings.show_runoff_envelopes, "Run-Off Envelopes");
                        ui.checkbox(&mut state.view_settings.show_outer_hill_contours, "Outer Hill Contours");
                        ui.add_space(6.0);
                        ui.checkbox(&mut state.view_settings.wireframe_3d, "Wireframe Mesh (3D)");
                        ui.checkbox(&mut state.view_settings.show_colonly_preview, "Show Godot -colonly");
                    }
                }
            });
        });
}

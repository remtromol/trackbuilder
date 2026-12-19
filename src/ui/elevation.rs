use bevy_egui::egui;

use crate::geometry::rebuild::RebuildQueue;
use crate::model::project::StudioState;
use crate::ui::theme;

pub fn render_bottom_left_hud(
    ctx: &egui::Context,
    state: &mut StudioState,
    rebuild: &mut RebuildQueue,
) {
    egui::Area::new(egui::Id::new("bottom_left_2d_hud"))
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(12.0, -12.0))
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                theme::floating_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let toggle_label = if state.elevation_drawer_open {
                            "Elevation ▼"
                        } else {
                            "Elevation ▲"
                        };
                        if ui.button(toggle_label).clicked() {
                            state.elevation_drawer_open = !state.elevation_drawer_open;
                        }
                        if state.elevation_drawer_open {
                            if ui
                                .add(
                                    egui::Slider::new(
                                        &mut state.project.elevation_smooth_sigma,
                                        2.0..=12.0,
                                    )
                                    .text("Gaussian Smooth"),
                                )
                                .changed()
                            {
                                rebuild.mark_live_drag();
                            }
                        }
                    });
                });

                ui.add_space(6.0);

                theme::floating_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "X: {:.0}m  Z: {:.0}m",
                                state.cursor_world_xz[0], state.cursor_world_xz[1]
                            ))
                            .monospace(),
                        );
                        ui.colored_label(theme::TEXT_MUTED, "Grass · Tarmac · Gravel · Hill");
                    });
                });
            });
        });
}

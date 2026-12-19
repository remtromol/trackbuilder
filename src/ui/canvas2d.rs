use bevy_egui::egui::{self, Pos2, Rect, Stroke, Vec2};

use crate::geometry::sampler::sample_track_loop;
use crate::model::project::StudioState;
use crate::ui::theme;

/// Render the full-bleed 2D Blueprint CAD canvas inside `rect`.
pub fn draw_2d_canvas(ui: &mut egui::Ui, rect: Rect, state: &mut StudioState) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::CANVAS_BG);

    // Metric grid (minor 50m, major 200m)
    let center = rect.center();
    let meters_to_px = 0.65_f32;
    let minor_px = 50.0 * meters_to_px;
    let major_px = 200.0 * meters_to_px;

    let mut x = center.x % minor_px;
    while x < rect.right() {
        if x >= rect.left() {
            painter.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1.0, theme::GRID_MINOR),
            );
        }
        x += minor_px;
    }

    let mut y = center.y % minor_px;
    while y < rect.bottom() {
        if y >= rect.top() {
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0, theme::GRID_MINOR),
            );
        }
        y += minor_px;
    }

    let mut mx = center.x % major_px;
    while mx < rect.right() {
        if mx >= rect.left() {
            painter.line_segment(
                [Pos2::new(mx, rect.top()), Pos2::new(mx, rect.bottom())],
                Stroke::new(1.0, theme::GRID_MAJOR),
            );
        }
        mx += major_px;
    }

    let mut my = center.y % major_px;
    while my < rect.bottom() {
        if my >= rect.top() {
            painter.line_segment(
                [Pos2::new(rect.left(), my), Pos2::new(rect.right(), my)],
                Stroke::new(1.0, theme::GRID_MAJOR),
            );
        }
        my += major_px;
    }

    // Track centerline preview
    let sampled = sample_track_loop(&state.project, 6.0);
    if sampled.samples.len() >= 2 {
        let to_screen = |wx: f32, wz: f32| -> Pos2 {
            Pos2::new(center.x + wx * meters_to_px, center.y + wz * meters_to_px)
        };

        let pts: Vec<Pos2> = sampled
            .samples
            .iter()
            .map(|s| to_screen(s.x, s.z))
            .collect();

        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            painter.line_segment([a, b], Stroke::new(8.0, theme::ASPHALT_2D));
            if state.view_settings.show_sectors_and_turns {
                let sec = ((sampled.samples[i].s_norm * 4.0).floor() as usize).min(3);
                painter.line_segment([a, b], Stroke::new(2.0, theme::SECTOR_COLORS[sec]));
            }
        }

        // Track node anchors
        for (idx, n) in state.project.track_nodes.iter().enumerate() {
            let p = to_screen(n.x, n.z);
            let fill = if idx == 0 {
                theme::ACCENT_PEACH
            } else {
                theme::TEXT_PRIMARY
            };
            painter.circle_filled(p, 5.0, fill);
        }
    }

    // Track cursor world coordinates
    if let Some(pointer) = ui.ctx().pointer_hover_pos() {
        if rect.contains(pointer) {
            let rel: Vec2 = pointer - center;
            state.cursor_world_xz = [rel.x / meters_to_px, rel.y / meters_to_px];
        }
    }
}

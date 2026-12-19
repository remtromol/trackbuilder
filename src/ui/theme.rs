use bevy_egui::egui::{self, Color32, CornerRadius, Shadow, Stroke};
use bevy_egui::EguiContexts;

// Material 3 Expressive Warm Dark Palette (Zero Outlines)
pub const CANVAS_BG: Color32 = Color32::from_rgb(0x13, 0x12, 0x10);
pub const GRID_MINOR: Color32 = Color32::from_rgb(0x1B, 0x19, 0x16);
pub const GRID_MAJOR: Color32 = Color32::from_rgb(0x27, 0x24, 0x20);

pub fn chrome_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(34, 30, 26, 224)
}
pub fn popover_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(41, 36, 31, 240)
}
pub fn card_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(48, 43, 38, 204)
}
pub const INPUT_WELL: Color32 = Color32::from_rgb(0x1B, 0x18, 0x15);
pub const ACTIVE_SEGMENT: Color32 = Color32::from_rgb(0x40, 0x39, 0x32);

pub const ACCENT_PEACH: Color32 = Color32::from_rgb(0xFF, 0xB7, 0x7C);
pub const ACCENT_CTA_INK: Color32 = Color32::from_rgb(0x29, 0x18, 0x08);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF5, 0xF0, 0xE9);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB5, 0xAC, 0xA0);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x85, 0x7C, 0x72);

pub const STATUS_OK: Color32 = Color32::from_rgb(0x7C, 0xC9, 0x94);
pub const STATUS_WARN: Color32 = Color32::from_rgb(0xE8, 0xB0, 0x5C);
pub const STATUS_ERR: Color32 = Color32::from_rgb(0xE5, 0x73, 0x73);
pub const DANGER_BG: Color32 = Color32::from_rgb(0x3B, 0x23, 0x21);
pub const DANGER_HOVER: Color32 = Color32::from_rgb(0x4A, 0x2B, 0x28);
pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xF4, 0xB4, 0xB4);

// 2D Blueprint Surface Colors
pub const ASPHALT_2D: Color32 = Color32::from_rgb(0x2D, 0x2B, 0x28);
pub const BRIDGE_2D: Color32 = Color32::from_rgb(0x53, 0x4F, 0x4A);
pub const SECTOR_COLORS: [Color32; 4] = [
    Color32::from_rgb(0x7A, 0xA7, 0xC7),
    Color32::from_rgb(0x7C, 0xC9, 0x94),
    Color32::from_rgb(0xFF, 0xB7, 0x7C),
    Color32::from_rgb(0xC3, 0x9B, 0xD3),
];

pub fn floating_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(chrome_fill())
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(16))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(96),
        })
        .inner_margin(egui::Margin::symmetric(12, 8))
}

pub fn configure_egui_theme(mut contexts: EguiContexts) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    #[cfg(feature = "bundled-fonts")]
    {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "inter".to_owned(),
            egui::FontData::from_static(include_bytes!("../../assets/fonts/Inter-Regular.ttf"))
                .into(),
        );
        fonts.font_data.insert(
            "jetbrains_mono".to_owned(),
            egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/JetBrainsMono-Regular.ttf"
            ))
            .into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "inter".to_owned());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "jetbrains_mono".to_owned());
        ctx.set_fonts(fonts);
    }

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = chrome_fill();
    visuals.panel_fill = chrome_fill();
    visuals.window_stroke = Stroke::NONE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.open.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.bg_fill = INPUT_WELL;
    visuals.widgets.hovered.bg_fill = ACTIVE_SEGMENT;
    visuals.widgets.active.bg_fill = ACTIVE_SEGMENT;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 183, 124, 46);
    visuals.selection.stroke = Stroke::NONE;

    ctx.set_visuals(visuals);
}

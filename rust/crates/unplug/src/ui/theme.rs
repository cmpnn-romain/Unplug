// Copyright (C) 2026 the Unplug contributors (AUTHORS.md). SPDX-License-Identifier: GPL-3.0-only
//! The look, taken from nordath.com's home page: warm paper and cream, near-black "forest" ink, hairlines, status colours and one leaf-orange
//! accent, in Plus Jakarta Sans. This file and `widgets.rs` no longer follow the Cairn launcher's dark look.

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

/// The window's ground: paper.
pub const GROUND: Color32 = Color32::from_rgb(0xF4, 0xF2, 0xEB);
/// Cards, dialogs and buttons: a near-white paper.
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFE, 0xFB);
/// A card or a button under the mouse.
pub const HOVER: Color32 = Color32::from_rgb(0xED, 0xEB, 0xE4);
/// The thin line round cards.
pub const HAIRLINE: Color32 = Color32::from_rgb(0xE6, 0xE3, 0xD9);
/// The dark band (the header, the chosen tab): the site's forest ink.
pub const FOREST: Color32 = Color32::from_rgb(0x1C, 0x1B, 0x18);
/// Text on the dark band.
pub const CREAM: Color32 = Color32::from_rgb(0xFA, 0xF8, 0xF1);
/// Text.
pub const TEXT: Color32 = Color32::from_rgb(0x1C, 0x1B, 0x18);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(0x4A, 0x47, 0x40);
pub const MUTED: Color32 = Color32::from_rgb(0x6A, 0x66, 0x5C);
pub const MUTED_DIM: Color32 = Color32::from_rgb(0x8A, 0x88, 0x84);
/// A device that is off.
pub const BLOOD: Color32 = Color32::from_rgb(0xA2, 0x40, 0x2F);
/// A device that is on.
pub const ONLINE: Color32 = Color32::from_rgb(0x3D, 0x8B, 0x58);
pub const TRACK: Color32 = Color32::from_rgb(0xE9, 0xE6, 0xDC);
pub const WARN: Color32 = Color32::from_rgb(0xA1, 0x62, 0x07);

/// The accent: the site's leaf orange.
pub const ACCENT: Color32 = Color32::from_rgb(0xA8, 0x4F, 0x17);

pub fn with_alpha(c: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Mixes `a` towards `b` (0 = a, 1 = b).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Installs the light visuals and the type sizes on the context.
/// Plus Jakarta Sans (SIL Open Font License 1.1) first, egui's own fonts after it for the glyphs it lacks.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "jakarta".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../fonts/PlusJakartaSans-Regular.ttf"))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "jakarta".into());
    ctx.set_fonts(fonts);
}

pub fn install(ctx: &egui::Context, accent: Color32) {
    let mut v = egui::Visuals::light();
    v.panel_fill = GROUND;
    v.window_fill = CARD;
    v.extreme_bg_color = TRACK;
    v.faint_bg_color = HOVER;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = accent;
    v.selection.bg_fill = with_alpha(accent, 0.35);
    v.selection.stroke = Stroke::new(1.0, accent);
    v.window_stroke = Stroke::new(1.0, HAIRLINE);
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(10);
    let round = CornerRadius::same(10);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = round;
    }
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    v.widgets.inactive.bg_fill = CARD;
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    v.widgets.hovered.bg_fill = HOVER;
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, with_alpha(accent, 0.6));
    v.widgets.active.bg_fill = HOVER;
    v.widgets.active.weak_bg_fill = HOVER;
    v.widgets.active.bg_stroke = Stroke::new(1.0, accent);
    ctx.set_visuals(v);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::proportional(28.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.interaction.selectable_labels = false;
        // the scrollbar takes a strip of its own beside the content instead of floating over it
        style.spacing.scroll = egui::style::ScrollStyle {
            bar_width: 6.0,
            bar_inner_margin: 8.0,
            bar_outer_margin: 0.0,
            ..egui::style::ScrollStyle::solid()
        };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_mix_and_fade() {
        assert_eq!(mix(Color32::BLACK, Color32::WHITE, 0.5), Color32::from_rgb(128, 128, 128));
        assert_eq!(with_alpha(Color32::WHITE, 0.0).a(), 0);
    }
}

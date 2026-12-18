// Copyright (C) 2026 the Unplug contributors (AUTHORS.md). SPDX-License-Identifier: GPL-3.0-only
//! The small pieces the window uses, in the paper-and-forest look of `theme.rs`: the buttons, the tab, the switch and the dialog.

use super::theme;
use eframe::egui::{self, Color32, CornerRadius, Response, Sense, Stroke, Ui, Vec2};

/// A filled button in the accent colour (the main action).
pub fn primary_button(ui: &mut Ui, text: &str, accent: Color32, enabled: bool) -> Response {
    let font = egui::FontId::proportional(13.5);
    let text = text.to_uppercase();
    let galley = ui.painter().layout_no_wrap(text.clone(), font.clone(), Color32::BLACK);
    let size = Vec2::new(galley.size().x + 32.0, 36.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled {
        theme::with_alpha(accent, 0.25)
    } else if resp.hovered() {
        theme::mix(accent, Color32::BLACK, 0.15)
    } else {
        accent
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    let color = if enabled {
        theme::CREAM
    } else {
        theme::with_alpha(theme::CREAM, 0.7)
    };
    let galley = ui.painter().layout_no_wrap(text, font, color);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// A quiet button: paper with a hairline outline.
pub fn secondary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let font = egui::FontId::proportional(13.5);
    let color = if enabled { theme::TEXT } else { theme::MUTED_DIM };
    let galley = ui.painter().layout_no_wrap(text.to_uppercase(), font.clone(), color);
    let size = Vec2::new(galley.size().x + 32.0, 36.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), if hovered { theme::HOVER } else { theme::CARD });
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, if hovered { theme::MUTED_DIM } else { theme::HAIRLINE }),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// A tab: the one that is on is a dark square-cornered block with cream text and a short line of the accent colour under its label.
pub fn tab(ui: &mut Ui, text: &str, active: bool, accent: Color32) -> Response {
    let font = egui::FontId::proportional(13.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE);
    let size = Vec2::new(galley.size().x + 14.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let color = if active {
        theme::CREAM
    } else if resp.hovered() {
        theme::TEXT
    } else {
        theme::TEXT_SOFT
    };
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(4), theme::FOREST);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(4), theme::HOVER);
    }
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    if active {
        let y = rect.bottom() - 5.0;
        ui.painter().line_segment(
            [egui::pos2(rect.center().x - 8.0, y), egui::pos2(rect.center().x + 8.0, y)],
            Stroke::new(2.0, theme::mix(accent, Color32::WHITE, 0.3)),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A switch: `on_color` when it is on, `off_color` when it is off. Not clickable when `enabled` is false; `chosen` (by the keyboard) draws a ring.
pub fn switch(ui: &mut Ui, on: bool, enabled: bool, chosen: bool, on_color: Color32, off_color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(42.0, 24.0), if enabled { Sense::click() } else { Sense::hover() });
    let fade = if enabled { 1.0 } else { 0.4 };
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(255),
        theme::with_alpha(if on { on_color } else { off_color }, fade),
    );
    let x = ui.ctx().animate_value_with_time(resp.id, if on { 1.0 } else { 0.0 }, 0.12);
    let knob = egui::pos2(rect.left() + 12.0 + x * (rect.width() - 24.0), rect.center().y);
    ui.painter().circle_filled(knob, 8.5, theme::with_alpha(theme::CARD, fade));
    if chosen {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            CornerRadius::same(255),
            Stroke::new(1.5, theme::with_alpha(theme::TEXT, 0.7)),
            egui::StrokeKind::Outside,
        );
    }
    if enabled && resp.hovered() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(255),
            Stroke::new(1.0, theme::with_alpha(theme::TEXT, 0.35)),
            egui::StrokeKind::Inside,
        );
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// A dialog: the window dimmed behind it, and a paper card with a hairline in the middle. Returns true when the dimmed part was clicked.
#[allow(deprecated)]
pub fn dialog(ctx: &egui::Context, id: &str, width: f32, add: impl FnOnce(&mut Ui)) -> bool {
    let mut outside = false;
    egui::Area::new(egui::Id::new((id, "scrim")))
        .order(egui::Order::Middle)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let screen = ctx.content_rect();
            let r = ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(screen, 0.0, theme::with_alpha(theme::FOREST, 0.55));
            outside = r.clicked();
        });
    egui::Area::new(egui::Id::new((id, "card")))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::CARD)
                .stroke(Stroke::new(1.0, theme::HAIRLINE))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(egui::Margin::same(28))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.vertical_centered(add);
                });
        });
    outside
}

/// A title and a line under it, centred.
pub fn dialog_heading(ui: &mut Ui, title: &str, text: &str) {
    ui.label(egui::RichText::new(title).size(22.0).strong());
    if !text.is_empty() {
        ui.add_space(6.0);
        ui.add(egui::Label::new(egui::RichText::new(text).color(theme::TEXT_SOFT)).wrap());
    }
}

/// Buttons in a row, centred in a dialog of `width`; `labels` are their texts, so that the row's width is known.
pub fn centered_buttons(ui: &mut Ui, width: f32, labels: &[&str], add: impl FnOnce(&mut Ui)) {
    let font = egui::FontId::proportional(13.5);
    let row: f32 = labels
        .iter()
        .map(|s| ui.painter().layout_no_wrap(s.to_uppercase(), font.clone(), theme::TEXT).size().x + 32.0)
        .sum::<f32>()
        + ui.spacing().item_spacing.x * labels.len().saturating_sub(1) as f32;
    ui.horizontal(|ui| {
        ui.add_space(((width - row) / 2.0).max(0.0));
        add(ui);
    });
}

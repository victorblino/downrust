//! The pieces from `design/ui.css`, drawn with egui.

use crate::theme::{self, *};
use eframe::egui::{
    self, Button, Color32, CornerRadius, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub fn small(text: impl Into<String>) -> RichText {
    RichText::new(text).size(TEXT_SMALL)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(TEXT_MUTED)
}

/// Bordered secondary button.
pub fn button(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    ui.add(Button::new(text.into()).min_size(Vec2::new(0.0, CONTROL_H)))
}

/// Compact bordered button for inline rows (dest row, banners).
pub fn button_small(ui: &mut Ui, text: &str) -> Response {
    ui.add(Button::new(small(text)).min_size(Vec2::new(0.0, 20.0)))
}

/// The one primary action of a screen.
pub fn primary(ui: &mut Ui, text: &str, width: f32, enabled: bool) -> Response {
    let (fill, fg) = if enabled { (PRIMARY, ON_PRIMARY) } else { (FILL_1, TEXT_DISABLED) };
    let label = RichText::new(text).family(theme::strong()).color(fg);
    let resp = ui.add_enabled(
        enabled,
        Button::new(label).fill(fill).stroke(Stroke::new(1.0, fill)).min_size(Vec2::new(width, CONTROL_H)),
    );
    if enabled {
        let over = if resp.is_pointer_button_down_on() {
            Some(PRIMARY_PRESSED)
        } else if resp.hovered() {
            Some(PRIMARY_HOVER)
        } else {
            None
        };
        if let Some(c) = over {
            let r = resp.rect;
            ui.painter().rect_filled(r, CornerRadius::same(RADIUS_MD), c);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::new(TEXT_BODY, theme::strong()), fg);
        }
    }
    resp
}

/// Borderless text button: tint on hover.
pub fn ghost(ui: &mut Ui, text: &str) -> Response {
    ghost_rich(ui, RichText::new(text).color(TEXT_MUTED))
}

pub fn ghost_rich(ui: &mut Ui, text: RichText) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.weak_bg_fill = TINT_HOVER;
        w.hovered.bg_stroke = Stroke::NONE;
        w.active.weak_bg_fill = TINT_PRESSED;
        w.active.bg_stroke = Stroke::NONE;
        ui.add(Button::new(text).min_size(Vec2::new(0.0, CONTROL_H)))
    })
    .inner
}

/// Painted instead of a glyph: no bundled font has a circular arrow.
pub const RETRY: &str = "retry";

/// 22×22 glyph button used in table rows.
pub fn icon(ui: &mut Ui, glyph: &str, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let hovered = resp.hovered();
    let color = if hovered { TEXT } else { TEXT_MUTED };
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_MD), TINT_HOVER);
    }
    if glyph == RETRY {
        paint_retry(ui, rect.center(), color);
    } else {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(TEXT_BODY), color);
    }
    resp.on_hover_text(tooltip)
}

fn paint_retry(ui: &Ui, c: egui::Pos2, color: Color32) {
    let r = 4.5;
    let (start, end) = (-1.2_f32, 3.9_f32);
    let pts: Vec<_> = (0..=16)
        .map(|i| {
            let a = start + (end - start) * i as f32 / 16.0;
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect();
    let stroke = Stroke::new(1.4, color);
    ui.painter().add(egui::Shape::line(pts, stroke));
    let tip = c + Vec2::new(start.cos(), start.sin()) * r;
    ui.painter().line_segment([tip, tip + Vec2::new(-3.2, -0.6)], stroke);
    ui.painter().line_segment([tip, tip + Vec2::new(0.4, 3.2)], stroke);
}

/// 6px rounded bar. `None` fraction = indeterminate.
pub fn bar(ui: &Ui, rect: Rect, fraction: Option<f32>, color: Color32) {
    let p = ui.painter();
    let r = CornerRadius::same(3);
    p.rect_filled(rect, r, INSET);
    match fraction {
        Some(f) if f > 0.0 => {
            let mut fill = rect;
            fill.set_width((rect.width() * f.clamp(0.0, 1.0)).max(6.0));
            p.rect_filled(fill, r, color);
        }
        Some(_) => {}
        None => {
            let t = ui.input(|i| i.time) as f32;
            let w = rect.width() * 0.3;
            let x = rect.left() + (rect.width() - w) * (0.5 + 0.5 * (t * 2.0).sin());
            p.rect_filled(Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(w, rect.height())), r, color.linear_multiply(0.7));
            ui.ctx().request_repaint();
        }
    }
}

pub fn spinner(ui: &mut Ui) {
    ui.add(egui::Spinner::new().size(12.0).color(PRIMARY));
}

/// REFramework-style collapsible strip. Returns true when clicked.
pub fn section_strip(ui: &mut Ui, title: &str, summary: &str, open: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let fill = if resp.hovered() { FILL_2 } else { FILL_1 };
    ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    let y = rect.center().y;
    let mut x = rect.left() + GUTTER;
    let p = ui.painter();
    p.text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, if open { "▾" } else { "▸" }, egui::FontId::proportional(TEXT_SMALL), TEXT_MUTED);
    x += 18.0;
    let g = p.text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(TEXT_BODY), TEXT);
    p.text(egui::pos2(g.right() + 8.0, y), egui::Align2::LEFT_CENTER, summary, egui::FontId::proportional(TEXT_SMALL), TEXT_MUTED);
    resp.clicked()
}

pub fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, DIVIDER);
}

pub fn field_error(ui: &mut Ui, text: &str) {
    ui.label(small(text).color(DANGER));
}

/// Inset text field with the border colors from the states matrix.
pub fn text_field(ui: &mut Ui, value: &mut String, hint: &str, width: f32, error: bool) -> Response {
    ui.scope(|ui| {
        if error {
            let w = &mut ui.visuals_mut().widgets;
            for s in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                s.bg_stroke = Stroke::new(1.0, DANGER);
            }
        }
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(RichText::new(hint).color(TEXT_PLACEHOLDER))
                .desired_width(width)
                .min_size(Vec2::new(0.0, CONTROL_H))
                .margin(egui::Margin::symmetric(8, 5)),
        )
    })
    .inner
}

/// Full-width warning strip at the top of the window.
pub fn banner(ui: &mut Ui, text: &str, action: &str) -> bool {
    let mut clicked = false;
    egui::Frame::new()
        .fill(WARN_BG)
        .inner_margin(egui::Margin::symmetric(GUTTER as i8, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(text).color(WARN));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    clicked = button_small(ui, action).clicked();
                });
            });
        });
    clicked
}

pub fn outline(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter().rect_stroke(rect, CornerRadius::same(RADIUS_MD), Stroke::new(1.0, color), StrokeKind::Inside);
}

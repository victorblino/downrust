//! The pieces from `design/ui.css`, drawn with egui.

use super::icons;
use crate::theme::{self, *};
use eframe::egui::{self, Button, Color32, CornerRadius, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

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
    let resp = ui.add_enabled(enabled, Button::new(label).fill(fill).stroke(Stroke::new(1.0, fill)).min_size(Vec2::new(width, CONTROL_H)));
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

/// 22×22 glyph button used in table rows.
pub fn icon(ui: &mut Ui, glyph: &str, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let hovered = resp.hovered();
    let color = if hovered { TEXT } else { TEXT_MUTED };
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_MD), TINT_HOVER);
    }
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(TEXT_BODY), color);
    resp.on_hover_text(tooltip)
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
    egui::Frame::new().fill(WARN_BG).inner_margin(egui::Margin::symmetric(GUTTER as i8, 4)).show(ui, |ui| {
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

/// Outline star, or the filled one from the fill font.
fn star_font(filled: bool) -> egui::FontId {
    egui::FontId::new(TEXT_BODY + 2.0, if filled { theme::icons_fill() } else { egui::FontFamily::Proportional })
}

/// Square ☆/★ toggle, `size` wide.
pub fn star_button(ui: &mut Ui, on: bool, size: f32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_MD), TINT_HOVER);
    }
    let color = match (on, resp.hovered()) {
        (true, _) => PRIMARY,
        (false, true) => TEXT,
        (false, false) => TEXT_MUTED,
    };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, icons::STAR, star_font(on), color);
    resp.on_hover_text(tooltip)
}

/// Ghost button with an optional icon in front of its label; `selected` keeps it tinted (tabs, open panels).
pub fn icon_button(ui: &mut Ui, icon: &str, text: &str, selected: bool) -> Response {
    let font = egui::FontId::proportional(TEXT_BODY);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font.clone(), TEXT_MUTED);
    let lead = if icon.is_empty() { BUTTON_PAD_X } else { 30.0 };
    let size = Vec2::new(lead + galley.size().x + BUTTON_PAD_X, CONTROL_H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        Some(TINT_PRESSED)
    } else if selected {
        Some(TINT_SELECTED)
    } else if resp.hovered() {
        Some(TINT_HOVER)
    } else {
        None
    };
    if let Some(f) = fill {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_MD), f);
    }
    let color = if selected || resp.hovered() { TEXT } else { TEXT_MUTED };
    let y = rect.center().y;
    if !icon.is_empty() {
        ui.painter().text(
            egui::pos2(rect.left() + 16.0, y),
            egui::Align2::CENTER_CENTER,
            icon,
            egui::FontId::proportional(TEXT_BODY + 2.0),
            color,
        );
    }
    ui.painter().text(egui::pos2(rect.left() + lead, y), egui::Align2::LEFT_CENTER, text, font, color);
    resp
}

/// Small muted heading inside a dropdown list.
pub fn menu_group(ui: &mut Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(TEXT_SMALL),
        TEXT_MUTED,
    );
}

pub struct MenuItem {
    pub clicked: bool,
    pub star_clicked: bool,
}

/// One dropdown row: check when current, label, muted note on the right, optional star.
pub fn menu_item(ui: &mut Ui, current: bool, label: &str, note: &str, star: Option<bool>) -> MenuItem {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let star_rect = Rect::from_center_size(egui::pos2(rect.right() - 14.0, rect.center().y), Vec2::splat(22.0));
    let star_resp = star.map(|_| ui.interact(star_rect, resp.id.with("star"), Sense::click()));
    if resp.hovered() || star_resp.as_ref().is_some_and(|r| r.hovered()) {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_SM), TINT_HOVER);
    }
    let y = rect.center().y;
    let body = egui::FontId::proportional(TEXT_BODY);
    if current {
        ui.painter().text(egui::pos2(rect.left() + 14.0, y), egui::Align2::CENTER_CENTER, icons::CHECK, body.clone(), PRIMARY);
    }
    let right = if star.is_some() { star_rect.left() - 4.0 } else { rect.right() - 8.0 };
    let note_w = if note.is_empty() {
        0.0
    } else {
        ui.painter()
            .text(egui::pos2(right, y), egui::Align2::RIGHT_CENTER, note, egui::FontId::proportional(TEXT_SMALL), TEXT_MUTED)
            .width()
            + 12.0
    };
    let max = (right - note_w - (rect.left() + 26.0)).max(0.0);
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), body.clone(), TEXT);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let full_w = ui.fonts_mut(|f| f.layout_no_wrap(label.to_string(), body, TEXT)).size().x;
    let truncated = galley.size().x + 1.0 < full_w;
    ui.painter().galley(egui::pos2(rect.left() + 26.0, y - galley.size().y / 2.0), galley, TEXT);
    let mut star_clicked = false;
    if let (Some(on), Some(sr)) = (star, &star_resp) {
        let color = if on {
            PRIMARY
        } else if sr.hovered() {
            TEXT
        } else {
            TEXT_DISABLED
        };
        ui.painter().text(star_rect.center(), egui::Align2::CENTER_CENTER, icons::STAR, star_font(on), color);
        star_clicked = sr.clicked();
    }
    let resp = if truncated { resp.on_hover_text(label) } else { resp };
    MenuItem { clicked: resp.clicked() && !star_clicked, star_clicked }
}

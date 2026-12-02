//! Modal dialogs: title, body, right-aligned buttons over a dimmed window.

use super::widgets;
use crate::theme::{self, *};
use eframe::egui::{self, RichText, Ui};

/// What the user did with a two-button dialog this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    None,
    Cancel,
    Confirm,
}

/// Draws a modal. `confirm` is the primary label; `danger` styles it as a destructive bordered button.
pub fn modal(
    ctx: &egui::Context,
    id: &str,
    width: f32,
    title: &str,
    cancel: &str,
    confirm: Option<(&str, bool, bool)>,
    body: impl FnOnce(&mut Ui),
) -> Choice {
    let mut choice = Choice::None;
    let frame = egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER_HOVER))
        .corner_radius(RADIUS_LG)
        .shadow(egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: egui::Color32::from_black_alpha(160) });
    let resp = egui::Modal::new(egui::Id::unique(id))
        .frame(frame)
        .backdrop_color(egui::Color32::from_black_alpha(160))
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 16, top: 12, bottom: 12 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(RichText::new(title).family(theme::strong()).size(TEXT_TITLE));
                body(ui);
            });
            widgets::divider(ui);
            egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 16, top: 8, bottom: 8 }).show(ui, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some((label, enabled, danger)) = confirm {
                        let clicked = if danger {
                            ui.add_enabled_ui(enabled, |ui| widgets::button(ui, RichText::new(label).color(DANGER))).inner.clicked()
                        } else {
                            widgets::primary(ui, label, 0.0, enabled).clicked()
                        };
                        if clicked {
                            choice = Choice::Confirm;
                        }
                    }
                    if widgets::ghost(ui, cancel).clicked() {
                        choice = Choice::Cancel;
                    }
                });
            });
        });
    if resp.should_close() && choice == Choice::None {
        choice = Choice::Cancel;
    }
    choice
}

use crate::theme;
use eframe::egui::{self, RichText};

pub struct App {
    url: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        Self { url: String::new() }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::new()
            .fill(theme::SURFACE)
            .inner_margin(egui::Margin::same(theme::GUTTER as i8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("downrust v{}", env!("CARGO_PKG_VERSION")))
                        .family(theme::strong())
                        .size(theme::TEXT_HEADING)
                        .color(theme::PRIMARY),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.url)
                        .hint_text("Cole a URL do vídeo, playlist ou post…")
                        .desired_width(f32::INFINITY),
                );
            });
    }
}

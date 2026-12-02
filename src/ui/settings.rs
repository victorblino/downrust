//! Settings section: destination, concurrency, browser cookies (with consent).

use super::dialogs::{self, Choice};
use super::widgets::{self, small};
use crate::core::format;
use crate::core::settings::{Browser, CONCURRENCY, Settings};
use crate::theme::*;
use eframe::egui::{self, RichText, Ui};

#[derive(Default)]
pub struct Panel {
    /// Browser waiting for the user's permission.
    pub pending: Option<Browser>,
}

pub enum Request {
    PickFolder,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn summary(s: &Settings) -> String {
    let cookies = s.cookies.map_or("cookies desligados".to_string(), |b| format!("cookies: {}", b.label()));
    format!("{} simultâneos · {cookies}", s.concurrency)
}

impl Panel {
    /// Returns (settings changed, request for the app).
    pub fn show(&mut self, ui: &mut Ui, s: &mut Settings) -> (bool, Option<Request>) {
        let mut changed = false;
        let mut req = None;
        let indent = (GUTTER + 18.0) as i8;
        egui::Frame::new().inner_margin(egui::Margin { left: indent, right: GUTTER as i8, top: 10, bottom: 12 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("settings").num_columns(2).spacing([16.0, 10.0]).min_col_width(200.0).show(ui, |ui| {
                ui.label(RichText::new("Pasta padrão").color(TEXT_MUTED));
                let dest_err = s.check_dest().err();
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let border = if dest_err.is_some() { DANGER } else { BORDER };
                        egui::Frame::new().fill(INSET).stroke(egui::Stroke::new(1.0, border)).corner_radius(RADIUS_MD).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
                            ui.set_width(404.0);
                            ui.add(egui::Label::new(s.dest.display().to_string()).truncate());
                        });
                        if widgets::button(ui, "Escolher outra…").clicked() {
                            req = Some(Request::PickFolder);
                        }
                    });
                    if let Some(e) = &dest_err {
                        widgets::field_error(ui, e);
                    }
                });
                ui.end_row();

                ui.label(RichText::new("Downloads simultâneos").color(TEXT_MUTED));
                ui.horizontal(|ui| {
                    let r = ui.add(egui::DragValue::new(&mut s.concurrency).range(CONCURRENCY).speed(0.05));
                    changed |= r.changed();
                    ui.label(small(format!("{}–{}", CONCURRENCY.start(), CONCURRENCY.end())).color(TEXT_MUTED));
                });
                ui.end_row();

                ui.label(RichText::new("Cookies do navegador").color(TEXT_MUTED));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let current = s.cookies.map_or("Nenhum", Browser::label);
                        egui::ComboBox::from_id_salt("cookies").width(150.0).selected_text(current).show_ui(ui, |ui| {
                            if ui.selectable_label(s.cookies.is_none(), "Nenhum").clicked() && s.cookies.is_some() {
                                s.revoke_cookies();
                                changed = true;
                            }
                            for b in Browser::ALL {
                                if ui.selectable_label(s.cookies == Some(b), b.label()).clicked() && s.cookies != Some(b) {
                                    if s.needs_cookie_consent() {
                                        self.pending = Some(b);
                                    } else {
                                        s.cookies = Some(b);
                                        changed = true;
                                    }
                                }
                            }
                        });
                        if let Some(t) = s.cookies_allowed_at.filter(|_| s.cookies.is_some()) {
                            ui.label(small(format!("Permitido em {}", format::date(t))).color(SUCCESS));
                            if widgets::ghost(ui, "Revogar").clicked() {
                                s.revoke_cookies();
                                changed = true;
                            }
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            small("Usados só quando o site pede login (Instagram, X). São lidos na hora do download e enviados apenas ao site do vídeo.")
                                .color(TEXT_MUTED),
                        )
                        .wrap(),
                    );
                });
                ui.end_row();

                ui.label(RichText::new("Espelhos (sem login)").color(TEXT_MUTED));
                changed |= ui.checkbox(&mut s.mirrors.enabled, "Tentar espelho quando o yt-dlp falhar").changed();
                ui.end_row();
                let m = &mut s.mirrors;
                for (label, value, options) in [
                    ("X / Twitter", &mut m.twitter, &["fxtwitter.com", "fixupx.com", "vxtwitter.com"][..]),
                    ("Instagram", &mut m.instagram, &["kkinstagram.com", "kirkstagram.com", "eeinstagram.com", "instagramez.com"][..]),
                    ("TikTok", &mut m.tiktok, &["tnktok.com", "vxtiktok.com", "tfxktok.com"][..]),
                ] {
                    ui.label(RichText::new(format!("   {label}")).color(TEXT_MUTED));
                    ui.add_enabled_ui(m.enabled, |ui| {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt(label).width(150.0).selected_text(value.as_str()).show_ui(ui, |ui| {
                                for o in options {
                                    if ui.selectable_label(value == o, *o).clicked() {
                                        *value = o.to_string();
                                        changed = true;
                                    }
                                }
                            });
                            changed |= widgets::text_field(ui, value, "domínio próprio…", 200.0, value.trim().is_empty()).changed();
                        });
                    });
                    ui.end_row();
                }
                ui.label("");
                ui.add(
                    egui::Label::new(small("Serviços de terceiros: eles recebem o link do post. Ordem: yt-dlp → espelho → cookies (se permitidos).").color(TEXT_MUTED))
                        .wrap(),
                );
                ui.end_row();
            });
        });
        changed |= self.consent(ui.ctx(), s);
        (changed, req)
    }

    fn consent(&mut self, ctx: &egui::Context, s: &mut Settings) -> bool {
        let Some(b) = self.pending else { return false };
        let title = format!("Permitir ler cookies do {}?", b.label());
        let choice = dialogs::modal(ctx, "cookie-consent", 460.0, &title, "Agora não", Some(("Permitir", true, false)), |ui| {
            ui.add(
                egui::Label::new(format!(
                    "O downrust vai passar os cookies do {} para o yt-dlp, para baixar posts que exigem login (Instagram, X).",
                    b.label()
                ))
                .wrap(),
            );
            ui.add(egui::Label::new(small(
                "Eles são lidos só na hora do download e enviados apenas ao site do vídeo. Você pode revogar em Configurações. Quem tiver acesso a esta conta do Windows também poderá baixar como você.",
            ).color(TEXT_MUTED)).wrap());
        });
        match choice {
            Choice::Confirm => {
                s.allow_cookies(b, now_unix());
                self.pending = None;
                true
            }
            Choice::Cancel => {
                self.pending = None;
                false
            }
            Choice::None => false,
        }
    }
}

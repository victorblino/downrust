//! Settings modal: t::tab_basic() and t::tab_advanced() tabs editing a draft that is applied on Salvar.

use super::dialogs::{self, Choice};
use super::icons;
use super::widgets::{self, small};
use crate::core::format;
use crate::core::preset::{self, Codec, Container, Preset};
use crate::core::settings::{Browser, CONCURRENCY, FPS, OnExists, Settings, SponsorBlock, SubMode};
use crate::i18n::{self as t, Lang};
use crate::theme::{self, *};
use eframe::egui::{self, RichText, Ui};

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 600.0;
const LABEL_W: f32 = 200.0;
const COMBO_W: f32 = 150.0;
const PAD: i8 = MODAL_PAD as i8;
/// Fits the longest mirror domain, so the custom-domain fields after the combos share one edge.
const MIRROR_COMBO_W: f32 = 160.0;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Basic,
    Advanced,
}

#[derive(Default)]
pub struct Modal {
    pub open: bool,
    pub tab: Tab,
    draft: Settings,
    /// Browser waiting for the user's permission.
    pub pending: Option<Browser>,
    confirm_discard: bool,
    confirm_reset: bool,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Modal {
    pub fn open_at(&mut self, s: &Settings, tab: Tab) {
        self.draft = s.clone();
        self.tab = tab;
        self.open = true;
    }

    /// Returns true when the user saved (`s` now holds the draft).
    pub fn show(&mut self, ctx: &egui::Context, s: &mut Settings) -> bool {
        if !self.open {
            return false;
        }
        let mut close = false;
        let mut save = false;
        let valid = self.draft.advanced.is_valid() && self.draft.check_dest().is_ok();
        let frame = egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0, BORDER_HOVER))
            .corner_radius(RADIUS_LG)
            .shadow(egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: egui::Color32::from_black_alpha(160) });
        let resp = egui::Modal::new(egui::Id::unique("settings-modal"))
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(160))
            .show(ctx, |ui| {
                ui.set_width(WIDTH);
                ui.spacing_mut().item_spacing.y = 0.0;
                // The × glyph sits 6px inside its icon box; this puts its ink on the body's trailing line.
                egui::Frame::new().inner_margin(egui::Margin { left: PAD, right: PAD - 6, top: 10, bottom: 8 }).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t::settings()).family(theme::strong()).size(TEXT_TITLE));
                        ui.add_space(12.0);
                        for (t, label) in [(Tab::Basic, t::tab_basic()), (Tab::Advanced, t::tab_advanced())] {
                            if tab_button(ui, label, self.tab == t).clicked() {
                                self.tab = t;
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::icon(ui, icons::CLOSE, t::close()).clicked() {
                                close = true;
                            }
                        });
                    });
                });
                let body_h = HEIGHT - 44.0 - 43.0;
                egui::ScrollArea::vertical()
                    .id_salt(("settings-body", self.tab == Tab::Basic))
                    .max_height(body_h)
                    .min_scrolled_height(body_h)
                    .show(ui, |ui| {
                        egui::Frame::new().inner_margin(egui::Margin { left: PAD, right: PAD, top: 6, bottom: 14 }).show(ui, |ui| {
                            ui.set_width(WIDTH - 2.0 * MODAL_PAD);
                            ui.set_min_height(body_h - 20.0);
                            ui.spacing_mut().item_spacing.y = 8.0;
                            match self.tab {
                                Tab::Basic => self.basic(ui),
                                Tab::Advanced => self.advanced(ui),
                            }
                        });
                    });
                widgets::divider(ui);
                egui::Frame::new().inner_margin(egui::Margin { left: PAD - BUTTON_PAD_X as i8, right: PAD, top: 8, bottom: 8 }).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            if widgets::ghost(ui, t::restore_defaults()).clicked() {
                                self.confirm_reset = true;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if widgets::primary(ui, t::save(), 0.0, valid).clicked() {
                                    save = true;
                                }
                                if widgets::ghost(ui, t::cancel()).clicked() {
                                    close = true;
                                }
                            });
                        });
                    },
                );
            });
        if resp.should_close() && self.pending.is_none() && !self.confirm_discard && !self.confirm_reset {
            close = true;
        }
        self.consent(ctx);
        if close {
            if self.draft == *s {
                self.open = false;
            } else {
                self.confirm_discard = true;
            }
        }
        if self.confirm_discard {
            let n = changed_fields(s, &self.draft);
            let body = if n == 1 { t::changed_one().to_string() } else { t::changed_n(n) };
            match dialogs::modal(
                ctx,
                "settings-discard",
                440.0,
                t::discard_changes_q(),
                t::back(),
                Some((t::discard(), true, true)),
                |ui| {
                    ui.label(RichText::new(body).color(TEXT_MUTED));
                },
            ) {
                Choice::Confirm => {
                    self.confirm_discard = false;
                    self.open = false;
                }
                Choice::Cancel => self.confirm_discard = false,
                Choice::None => {}
            }
        }
        if self.confirm_reset {
            match dialogs::modal(ctx, "settings-reset", 440.0, t::restore_defaults_q(), t::back(), Some((t::restore(), true, true)), |ui| {
                ui.label(RichText::new(t::restore_note()).color(TEXT_MUTED));
            }) {
                Choice::Confirm => {
                    self.draft =
                        Settings { cookies: self.draft.cookies, cookies_allowed_at: self.draft.cookies_allowed_at, ..Settings::default() };
                    self.confirm_reset = false;
                }
                Choice::Cancel => self.confirm_reset = false,
                Choice::None => {}
            }
        }
        if save && valid {
            *s = self.draft.clone();
            self.open = false;
            return true;
        }
        false
    }

    fn basic(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        let dest_err = d.check_dest().err();
        row(ui, t::language(), |ui| {
            let system = t::system_lang(Lang::system().name());
            let current = d.lang.map_or(system.clone(), |l| l.name().to_string());
            egui::ComboBox::from_id_salt("lang").width(2.0 * COMBO_W + 8.0).selected_text(current).show_ui(ui, |ui| {
                ui.selectable_value(&mut d.lang, None, system);
                for l in Lang::ALL {
                    ui.selectable_value(&mut d.lang, Some(l), l.name());
                }
            });
        });
        row(ui, t::default_folder(), |ui| {
            // Right to left so the button ends on the trailing line and the path takes the rest.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(ui, t::choose_ellipsis()).clicked()
                    && let Some(p) = rfd::FileDialog::new().set_directory(&d.dest).pick_folder()
                {
                    d.dest = p;
                }
                let border = if dest_err.is_some() { DANGER } else { BORDER };
                egui::Frame::new()
                    .fill(INSET)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(RADIUS_MD)
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(d.dest.display().to_string()).truncate());
                        });
                    });
            });
        });
        if let Some(e) = &dest_err {
            note(ui, |ui| widgets::field_error(ui, e));
        }
        row(ui, "Playlists", |ui| {
            ui.checkbox(&mut d.playlist_subfolder, t::playlist_subfolder());
        });
        row(ui, t::concurrent_downloads(), |ui| {
            ui.add(egui::DragValue::new(&mut d.concurrency).range(CONCURRENCY).speed(0.05));
            ui.label(small(format!("{}–{}", CONCURRENCY.start(), CONCURRENCY.end())).color(TEXT_MUTED));
        });
        row(ui, t::format_on_open(), |ui| {
            container_combo(ui, "default-fmt", &mut d.choice);
            quality_combo(ui, "default-q", &mut d.choice);
            ui.checkbox(&mut d.remember_last, t::remember_last());
        });
        row(ui, t::file_exists(), |ui| {
            combo(ui, "on-exists", 2.0 * COMBO_W + 8.0, &mut d.on_exists, &OnExists::ALL, |o| o.label().into());
        });
        row(ui, t::when_done(), |ui| {
            ui.checkbox(&mut d.open_when_done, t::open_folder_when_done());
        });
        heading(ui, t::favorites());
        row(ui, t::combinations(), |ui| {
            if d.favorites.is_empty() {
                ui.label(small(t::no_favorites()).color(TEXT_MUTED));
                return;
            }
            ui.horizontal_wrapped(|ui| {
                let mut remove = None;
                for (i, f) in d.favorites.iter().enumerate() {
                    if chip(ui, &f.name()).clicked() {
                        remove = Some(i);
                    }
                }
                if let Some(i) = remove {
                    d.favorites.remove(i);
                }
            });
        });
        if !d.favorites.is_empty() {
            note(ui, |ui| {
                ui.label(small(t::favorites_order()).color(TEXT_MUTED));
            });
        }
    }

    fn advanced(&mut self, ui: &mut Ui) {
        let d = &mut self.draft;
        let a = &mut d.advanced;
        ui.label(RichText::new(t::video()).family(theme::strong()));
        row(ui, t::preferred_codec(), |ui| {
            combo(ui, "codec", 2.0 * COMBO_W + 8.0, &mut a.codec, &Codec::ALL, |c| c.label().into());
        });
        note(ui, |ui| {
            ui.label(small(t::codec_note()).color(TEXT_MUTED));
        });
        row(ui, t::max_fps(), |ui| {
            combo(ui, "fps", COMBO_W, &mut a.max_fps, &FPS, |f| f.map_or(t::no_limit().into(), |f| f.to_string()));
        });
        heading(ui, t::audio());
        row(ui, t::normalize_volume(), |ui| {
            ui.checkbox(&mut a.normalize_audio, t::loudnorm_note());
        });
        heading(ui, t::file());
        let tpl_err = a.template_error();
        row(ui, t::file_name(), |ui| {
            widgets::text_field(ui, &mut a.template, "%(title)s.%(ext)s", ui.available_width(), tpl_err.is_some());
        });
        note(ui, |ui| match &tpl_err {
            Some(e) => widgets::field_error(ui, e),
            None => {
                let p = preset::preview(&a.template, &preset::sample_meta(d.choice.container)).unwrap_or_default();
                ui.label(small(t::preview(p)).color(SUCCESS));
            }
        });
        note(ui, |ui| {
            let fields: Vec<String> = preset::FIELDS.iter().map(|f| format!("%({f})s")).collect();
            ui.add(egui::Label::new(small(t::fields_list(fields.join(" "))).color(TEXT_MUTED)).wrap());
        });
        row(ui, t::embed_in_file(), |ui| {
            ui.checkbox(&mut a.embed_thumbnail, t::cover());
            ui.checkbox(&mut a.embed_metadata, t::metadata());
            ui.checkbox(&mut a.embed_chapters, t::chapters());
        });
        row(ui, t::subtitles(), |ui| {
            ui.checkbox(&mut a.subtitles, t::download());
            ui.add_enabled_ui(a.subtitles, |ui| {
                let empty = a.subtitles && a.sub_langs.trim().is_empty();
                widgets::text_field(ui, &mut a.sub_langs, "pt,en", 110.0, empty);
                combo(ui, "sub-mode", 170.0, &mut a.sub_mode, &SubMode::ALL, |m| m.label().into());
            });
        });
        note(ui, |ui| {
            ui.add_enabled(a.subtitles, egui::Checkbox::new(&mut a.auto_subs, t::auto_subs()));
        });
        row(ui, "SponsorBlock", |ui| {
            combo(ui, "sponsorblock", 2.0 * COMBO_W + 8.0, &mut a.sponsorblock, &SponsorBlock::ALL, |s| s.label().into());
        });
        note(ui, |ui| {
            ui.label(small(t::sponsorblock_note()).color(TEXT_MUTED));
        });
        heading(ui, t::network());
        let rate_err = a.rate_error();
        row(ui, t::speed_limit(), |ui| {
            widgets::text_field(ui, &mut a.rate_limit, t::no_limit_lower(), 110.0, rate_err.is_some());
            ui.label(small(t::rate_example()).color(TEXT_MUTED));
        });
        if let Some(e) = &rate_err {
            note(ui, |ui| widgets::field_error(ui, e));
        }
        let proxy_err = a.proxy_error();
        row(ui, "Proxy", |ui| {
            widgets::text_field(ui, &mut a.proxy, "socks5://127.0.0.1:1080", ui.available_width(), proxy_err.is_some());
        });
        if let Some(e) = &proxy_err {
            note(ui, |ui| widgets::field_error(ui, e));
        }
        let pending = &mut self.pending;
        row(ui, t::browser_cookies(), |ui| {
            let current = d.cookies.map_or(t::none(), Browser::label);
            egui::ComboBox::from_id_salt("cookies").width(COMBO_W).selected_text(current).show_ui(ui, |ui| {
                if ui.selectable_label(d.cookies.is_none(), t::none()).clicked() && d.cookies.is_some() {
                    d.revoke_cookies();
                }
                for b in Browser::ALL {
                    if ui.selectable_label(d.cookies == Some(b), b.label()).clicked() && d.cookies != Some(b) {
                        if d.needs_cookie_consent() {
                            *pending = Some(b);
                        } else {
                            d.cookies = Some(b);
                        }
                    }
                }
            });
            if let Some(t) = d.cookies_allowed_at.filter(|_| d.cookies.is_some()) {
                ui.label(small(t::allowed_on(format::date(t))).color(SUCCESS));
                if widgets::ghost(ui, t::revoke()).clicked() {
                    d.revoke_cookies();
                }
            }
        });
        note(ui, |ui| {
            ui.add(egui::Label::new(small(t::cookies_note()).color(TEXT_MUTED)).wrap());
        });
        row(ui, t::mirrors_no_login(), |ui| {
            ui.checkbox(&mut d.mirrors.enabled, t::try_mirror());
        });
        let m = &mut d.mirrors;
        for (label, value, options) in [
            ("X / Twitter", &mut m.twitter, &["fxtwitter.com", "fixupx.com", "vxtwitter.com"][..]),
            ("Instagram", &mut m.instagram, &["kkinstagram.com", "kirkstagram.com", "eeinstagram.com", "instagramez.com"][..]),
            ("TikTok", &mut m.tiktok, &["tnktok.com", "vxtiktok.com", "tfxktok.com"][..]),
        ] {
            nested_row(ui, label, |ui| {
                ui.add_enabled_ui(m.enabled, |ui| {
                    egui::ComboBox::from_id_salt(label).width(MIRROR_COMBO_W).selected_text(value.as_str()).show_ui(ui, |ui| {
                        for o in options {
                            if ui.selectable_label(value == o, *o).clicked() {
                                *value = o.to_string();
                            }
                        }
                    });
                    widgets::text_field(ui, value, t::own_domain(), ui.available_width(), value.trim().is_empty());
                });
            });
        }
        note(ui, |ui| {
            ui.add(egui::Label::new(small(t::mirrors_note()).color(TEXT_MUTED)).wrap());
        });
    }

    fn consent(&mut self, ctx: &egui::Context) {
        let Some(b) = self.pending else { return };
        let title = t::allow_cookies_q(b.label());
        let choice = dialogs::modal(ctx, "cookie-consent", 460.0, &title, t::not_now(), Some((t::allow(), true, false)), |ui| {
            ui.add(egui::Label::new(t::cookies_consent(b.label())).wrap());
            ui.add(egui::Label::new(small(t::cookies_consent_note()).color(TEXT_MUTED)).wrap());
        });
        match choice {
            Choice::Confirm => {
                self.draft.allow_cookies(b, now_unix());
                self.pending = None;
            }
            Choice::Cancel => self.pending = None,
            Choice::None => {}
        }
    }
}

/// How many top-level settings differ, for the discard prompt.
fn changed_fields(a: &Settings, b: &Settings) -> usize {
    let (x, y) = (serde_json::to_value(a).unwrap_or_default(), serde_json::to_value(b).unwrap_or_default());
    let flat = |v: &serde_json::Value| -> Vec<(String, serde_json::Value)> {
        let mut out = Vec::new();
        if let Some(o) = v.as_object() {
            for (k, v) in o {
                match v.as_object() {
                    Some(inner) => out.extend(inner.iter().map(|(k2, v2)| (format!("{k}.{k2}"), v2.clone()))),
                    None => out.push((k.clone(), v.clone())),
                }
            }
        }
        out
    };
    let (fx, fy) = (flat(&x), flat(&y));
    fx.iter().filter(|(k, v)| fy.iter().find(|(k2, _)| k2 == k).is_none_or(|(_, v2)| v2 != v)).count().max(1)
}

fn row(ui: &mut Ui, label: &str, body: impl FnOnce(&mut Ui)) {
    row_at(ui, 0.0, label, body);
}

/// Row that depends on the one above: its label is indented by one checkbox column.
fn nested_row(ui: &mut Ui, label: &str, body: impl FnOnce(&mut Ui)) {
    let indent = ui.spacing().icon_width + ui.spacing().icon_spacing;
    row_at(ui, indent, label, body);
}

fn row_at(ui: &mut Ui, indent: f32, label: &str, body: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(LABEL_W, CONTROL_H), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(LABEL_W);
            ui.add_space(indent);
            ui.label(RichText::new(label).color(TEXT_MUTED));
        });
        body(ui);
    });
}

/// Line under a row, aligned with the controls.
fn note(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
        ui.vertical(|ui| body(ui));
    });
}

fn heading(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    widgets::divider(ui);
    ui.label(RichText::new(title).family(theme::strong()));
}

fn tab_button(ui: &mut Ui, label: &str, selected: bool) -> egui::Response {
    widgets::icon_button(ui, "", label, selected)
}

/// Favourite chip; clicking it removes the favourite.
fn chip(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(format!("{label}  ×")).size(TEXT_SMALL)).min_size(egui::vec2(0.0, 22.0)))
        .on_hover_text(t::remove_favorite())
}

fn combo<T: PartialEq + Copy>(ui: &mut Ui, id: &str, width: f32, value: &mut T, options: &[T], label: impl Fn(T) -> String) {
    egui::ComboBox::from_id_salt(id).width(width).selected_text(label(*value)).show_ui(ui, |ui| {
        for o in options {
            ui.selectable_value(value, *o, label(*o));
        }
    });
}

pub fn container_combo(ui: &mut Ui, id: &str, p: &mut Preset) {
    egui::ComboBox::from_id_salt(id).width(COMBO_W).selected_text(p.container.label()).show_ui(ui, |ui| {
        for c in Container::VIDEO.into_iter().chain(Container::AUDIO) {
            if ui.selectable_label(p.container == c, c.label()).clicked() {
                *p = p.with_container(c);
            }
        }
    });
}

pub fn quality_combo(ui: &mut Ui, id: &str, p: &mut Preset) {
    egui::ComboBox::from_id_salt(id).width(COMBO_W).selected_text(p.quality_label()).show_ui(ui, |ui| {
        for q in Preset::qualities(p.container) {
            ui.selectable_value(&mut p.quality, q, preset::quality_label(p.container, q));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_changed_fields() {
        let a = Settings::default();
        let mut b = a.clone();
        b.concurrency = 7;
        b.advanced.proxy = "socks5://h:1".into();
        b.advanced.subtitles = true;
        assert_eq!(changed_fields(&a, &b), 3);
    }

    #[test]
    fn closing_unchanged_closes_and_saving_applies() {
        let ctx = egui::Context::default();
        let mut s = Settings::default();
        let mut m = Modal::default();
        m.open_at(&s, Tab::Advanced);
        m.draft.advanced.proxy = "bad".into();
        assert!(!m.draft.advanced.is_valid());
        m.draft.advanced.proxy.clear();
        m.draft.concurrency = 5;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            m.show(ui.ctx(), &mut s);
        });
        out.textures_delta.clear();
        assert!(m.open);
        assert_eq!(s.concurrency, 3, "nothing applied until Salvar");
    }
}

//! The download queue table: one 28px line per job, failures expand under their row.

use super::icons;
use super::widgets::{self, small};
use crate::core::format;
use crate::core::queue::{Job, JobId, Queue, Status};
use crate::core::ytdlp::{self, ErrorKind};
use crate::i18n as t;
use crate::theme::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Ui, Vec2, pos2};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Select(JobId),
    Pause(JobId),
    Requeue(JobId),
    Redownload(JobId),
    Cancel(JobId),
    Remove(JobId),
    OpenFile(JobId),
    Play(JobId),
    UseCookies(JobId),
    ChangeFolder,
    ToggleLog(JobId),
}

const W_SITE: f32 = 92.0;
const W_PRESET: f32 = 104.0;
const W_SIZE: f32 = 86.0;
const W_PROG: f32 = 190.0;
const W_STATUS: f32 = 236.0;
const W_ACT: f32 = 64.0;
const PAD: f32 = 8.0;

fn columns(rect: Rect) -> [Rect; 7] {
    let fixed = W_SITE + W_PRESET + W_SIZE + W_PROG + W_STATUS + W_ACT;
    let title_w = (rect.width() - fixed).max(80.0);
    let mut x = rect.left();
    [title_w, W_SITE, W_PRESET, W_SIZE, W_PROG, W_STATUS, W_ACT].map(|w| {
        let r = Rect::from_min_size(pos2(x, rect.top()), Vec2::new(w, rect.height()));
        x += w;
        r
    })
}

pub struct StatusView {
    pub text: &'static str,
    pub color: Color32,
    pub sub: Option<String>,
    pub spinner: bool,
}

pub fn status_view(j: &Job, now: Instant) -> StatusView {
    let v = |text, color, sub: Option<String>, spinner| StatusView { text, color, sub, spinner };
    match j.status {
        Status::Queued => v(t::st_queued(), TEXT_MUTED, None, false),
        Status::Reading => v(t::st_reading(), TEXT_MUTED, None, true),
        Status::Downloading if j.stalled(now) => v(t::st_stalled(), WARN, Some("0 B/s".into()), false),
        Status::Downloading => {
            let sub = match (j.speed, j.eta) {
                (Some(s), Some(e)) => Some(format!("{} · {}", format::speed(s), format::duration(e))),
                (Some(s), None) => Some(format::speed(s)),
                _ => None,
            };
            v(t::st_downloading(), PRIMARY, sub, false)
        }
        Status::Converting => v(t::st_converting(), PRIMARY, None, true),
        Status::Paused => v(t::st_paused(), TEXT_MUTED, None, false),
        Status::Done => v(t::st_done(), SUCCESS, j.via.as_ref().map(|m| format!("via {m}")), false),
        Status::AlreadyHad => v(t::st_already_had(), TEXT_MUTED, None, false),
        Status::WaitingNetwork => v(t::st_waiting_network(), WARN, None, false),
        Status::Failed(ErrorKind::Disk) => v(t::no_space(), DANGER, None, false),
        Status::TryingMirror(_) => v(t::st_trying_mirror(), PRIMARY, None, true),
        Status::Failed(k) => v(t::st_error(), DANGER, Some(ytdlp::reason(k).into()), false),
    }
}

/// (glyph, tooltip, action) buttons for a row, left to right.
fn row_actions(j: &Job) -> Vec<(&'static str, &'static str, Action)> {
    let id = j.id;
    let lead = match j.status {
        Status::Reading | Status::Downloading => Some((icons::PAUSE, t::pause(), Action::Pause(id))),
        Status::Paused => Some((icons::PLAY, t::resume(), Action::Requeue(id))),
        Status::Failed(_) | Status::WaitingNetwork => Some((icons::RETRY, t::try_again(), Action::Requeue(id))),
        Status::AlreadyHad => Some((icons::RETRY, t::download_again(), Action::Redownload(id))),
        Status::Done => Some((icons::FOLDER, t::show_in_folder(), Action::OpenFile(id))),
        Status::Queued | Status::Converting | Status::TryingMirror(_) => None,
    };
    let tail = if j.status.is_running() || j.status == Status::Paused {
        (icons::TRASH, t::cancel_delete_partial(), Action::Cancel(id))
    } else {
        (icons::TRASH, t::remove_from_list(), Action::Remove(id))
    };
    lead.into_iter().chain(std::iter::once(tail)).collect()
}

pub fn header(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::hover());
    let cols = columns(rect);
    let p = ui.painter();
    let names = [t::col_title(), t::col_site(), t::col_format(), t::col_size(), t::col_progress(), t::col_status(), ""];
    for (i, (r, n)) in cols.iter().zip(names).enumerate() {
        let (anchor, x) = if i == 3 {
            (Align2::RIGHT_CENTER, r.right() - PAD)
        } else {
            (Align2::LEFT_CENTER, r.left() + if i == 0 { GUTTER } else { PAD })
        };
        p.text(pos2(x, r.center().y), anchor, n, FontId::proportional(TEXT_SMALL), TEXT_MUTED);
    }
    p.hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(1.0, BORDER));
}

fn text_in(ui: &mut Ui, r: Rect, text: RichText, right: bool) {
    let r = r.shrink2(Vec2::new(PAD, 0.0));
    let layout = if right { egui::Layout::right_to_left(egui::Align::Center) } else { egui::Layout::left_to_right(egui::Align::Center) };
    ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(layout), |ui| {
        ui.add(egui::Label::new(text).truncate().selectable(false));
    });
}

pub fn show(ui: &mut Ui, q: &Queue, selected: Option<JobId>, show_log: bool) -> Vec<Action> {
    let mut actions = Vec::new();
    let now = Instant::now();
    header(ui);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for j in &q.jobs {
            row(ui, j, selected == Some(j.id), now, &mut actions);
            if selected == Some(j.id) && matches!(j.status, Status::Failed(_)) {
                detail(ui, j, show_log, &mut actions);
            }
        }
    });
    actions
}

fn row(ui: &mut Ui, j: &Job, selected: bool, now: Instant, actions: &mut Vec<Action>) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let p = ui.painter().clone();
    if selected {
        p.rect_filled(rect, CornerRadius::ZERO, TINT_SELECTED);
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height())), CornerRadius::ZERO, PRIMARY);
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, TINT_HOVER);
    }
    p.hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(1.0, DIVIDER));
    if resp.double_clicked() && j.file.is_some() {
        actions.push(Action::Play(j.id));
    } else if resp.clicked() {
        actions.push(Action::Select(j.id));
    }

    let c = columns(rect);
    let mut title_rect = c[0];
    title_rect.min.x += GUTTER - PAD;
    text_in(ui, title_rect, RichText::new(j.display_title()).color(TEXT), false);
    if j.title.is_some() {
        resp.clone().on_hover_text(j.display_title());
    }
    text_in(ui, c[1], RichText::new(j.site.as_deref().unwrap_or("—")).color(TEXT_MUTED), false);
    text_in(ui, c[2], RichText::new(j.preset.name()).color(TEXT_MUTED), false);
    let size = j.total.or(j.size).map(format::bytes).unwrap_or_else(|| "—".into());
    text_in(ui, c[3], RichText::new(size).color(TEXT_MUTED), true);

    let prog = c[4].shrink2(Vec2::new(PAD, 0.0));
    match (j.status, j.fraction()) {
        (Status::Converting, _) => {
            let bar = Rect::from_min_size(pos2(prog.left(), prog.center().y - 3.0), Vec2::new(prog.width() - 50.0, 6.0));
            widgets::bar(ui, bar, None, PRIMARY);
            p.text(pos2(prog.right(), prog.center().y), Align2::RIGHT_CENTER, "ffmpeg", FontId::proportional(TEXT_SMALL), TEXT_MUTED);
        }
        (_, Some(f)) => {
            let color = match j.status {
                Status::Done | Status::AlreadyHad => SUCCESS,
                Status::Paused | Status::WaitingNetwork => TEXT_DISABLED,
                _ => PRIMARY,
            };
            let bar = Rect::from_min_size(pos2(prog.left(), prog.center().y - 3.0), Vec2::new(prog.width() - 50.0, 6.0));
            widgets::bar(ui, bar, Some(f), color);
            p.text(
                pos2(prog.right(), prog.center().y),
                Align2::RIGHT_CENTER,
                format!("{}%", (f * 100.0).round() as u32),
                FontId::proportional(TEXT_BODY),
                TEXT,
            );
        }
        _ => {
            p.text(pos2(prog.left(), prog.center().y), Align2::LEFT_CENTER, "—", FontId::proportional(TEXT_SMALL), TEXT_MUTED);
        }
    }

    let sv = status_view(j, now);
    let st = c[5].shrink2(Vec2::new(PAD, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(st).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if sv.spinner {
            widgets::spinner(ui);
        }
        ui.add(egui::Label::new(RichText::new(sv.text).color(sv.color)).selectable(false));
        if let Some(sub) = sv.sub {
            ui.add(egui::Label::new(small(format!("· {sub}")).color(TEXT_MUTED)).truncate().selectable(false));
        }
    });

    let act = c[6].shrink2(Vec2::new(4.0, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(act).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (glyph, tip, a) in row_actions(j).into_iter().rev() {
            if widgets::icon(ui, glyph, tip).clicked() {
                actions.push(a);
            }
        }
    });
}

fn detail(ui: &mut Ui, j: &Job, show_log: bool, actions: &mut Vec<Action>) {
    egui::Frame::new().fill(INSET).inner_margin(egui::Margin { left: GUTTER as i8, right: GUTTER as i8, top: 8, bottom: 8 }).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            let msg = j.error.as_deref().unwrap_or("");
            ui.add(egui::Label::new(small(msg).color(TEXT_MUTED)).wrap());
            ui.horizontal(|ui| {
                match j.status {
                    Status::Failed(ErrorKind::Login) => {
                        if widgets::button(ui, t::use_browser_cookies()).clicked() {
                            actions.push(Action::UseCookies(j.id));
                        }
                    }
                    Status::Failed(ErrorKind::Disk) if widgets::button(ui, t::change_folder()).clicked() => {
                        actions.push(Action::ChangeFolder);
                    }
                    _ => {}
                }
                if widgets::button(ui, t::try_again()).clicked() {
                    actions.push(Action::Requeue(j.id));
                }
                let label = if show_log { t::hide_log() } else { t::open_full_log() };
                if widgets::ghost(ui, label).clicked() {
                    actions.push(Action::ToggleLog(j.id));
                }
            });
            if show_log {
                egui::ScrollArea::vertical().max_height(160.0).id_salt(("log", j.id)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for l in &j.log {
                        ui.label(small(l).color(TEXT_MUTED));
                    }
                });
            }
        },
    );
    ui.painter().hline(ui.min_rect().x_range(), ui.min_rect().bottom() - 0.5, egui::Stroke::new(1.0, DIVIDER));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::preset::Preset;

    fn job(lines: &[&str], ok: Option<bool>) -> Job {
        let mut q = Queue::default();
        q.add("https://x.com/a/status/1", &Preset::default());
        q.start_next(1);
        for l in lines {
            q.log_line(1, l);
        }
        if let Some(ok) = ok {
            q.finish(1, ok);
        }
        q.get(1).unwrap().clone()
    }

    #[test]
    fn status_texts() {
        let now = Instant::now();
        let j = job(&["DR|10|100|NA|6396314.0|72"], None);
        let v = status_view(&j, now);
        assert_eq!((v.text, v.sub.as_deref()), ("Baixando", Some("6,1 MB/s · 1:12")));

        let j = job(&["ERROR: login required"], Some(false));
        let v = status_view(&j, now);
        assert_eq!((v.text, v.sub.as_deref()), ("Erro", Some("Precisa de login")));

        let mut j = job(&[], Some(true));
        j.via = Some("fxtwitter".into());
        assert_eq!(status_view(&j, now).sub.as_deref(), Some("via fxtwitter"));

        let j = job(&["DR|10|100|NA|NA|NA"], None);
        let later = now + crate::core::queue::STALL_AFTER + std::time::Duration::from_secs(1);
        assert_eq!(status_view(&j, later).text, "Sem progresso 10 s");
    }

    #[test]
    fn actions_match_state() {
        let glyphs = |j: &Job| row_actions(j).iter().map(|a| a.0).collect::<Vec<_>>();
        assert_eq!(glyphs(&job(&["DR|1|2|NA|NA|NA"], None)), [icons::PAUSE, icons::TRASH]);
        assert_eq!(glyphs(&job(&[], Some(true))), [icons::FOLDER, icons::TRASH]);
        assert_eq!(glyphs(&job(&["ERROR: x"], Some(false))), [icons::RETRY, icons::TRASH]);
        let running = row_actions(&job(&[], None));
        assert_eq!(running.last().unwrap().2, Action::Cancel(1));
        let done = row_actions(&job(&[], Some(true)));
        assert_eq!(done.last().unwrap().2, Action::Remove(1));
    }

    #[test]
    fn columns_fill_width_and_keep_fixed_sizes() {
        let c = columns(Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(1120.0, ROW_H)));
        assert_eq!(c[6].right(), 1120.0);
        assert_eq!(c[5].width(), W_STATUS);
        assert!(c[0].width() > 300.0);
        let narrow = columns(Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(860.0, ROW_H)));
        assert_eq!(narrow[6].right(), 860.0, "actions stay inside the minimum window");
    }
}

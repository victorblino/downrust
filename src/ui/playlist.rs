//! "Esse link é uma playlist" dialog: read the list, then queue all, some, or just the current video.

use super::dialogs::{self, Choice};
use super::widgets::{self, small};
use crate::core::format;
use crate::core::playlist::{self, Playlist};
use crate::core::preset::Preset;
use crate::theme::*;
use eframe::egui::{self, RichText, Ui};

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Loading,
    Ready,
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    All,
    Pick,
    Current,
}

pub struct Dialog {
    pub url: String,
    pub preset: Preset,
    pub playlist: Playlist,
    pub state: State,
    mode: Mode,
    picking: bool,
    selected: Vec<bool>,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Cancel,
    Retry,
    /// URLs to queue and the subfolder for them.
    Queue(Vec<String>, Option<String>),
}

impl Dialog {
    pub fn new(url: String, preset: Preset) -> Self {
        Self { url, preset, playlist: Playlist::default(), state: State::Loading, mode: Mode::All, picking: false, selected: Vec::new() }
    }

    pub fn push(&mut self, line: playlist::ProbeLine) {
        match line {
            playlist::ProbeLine::Entry(e) => {
                self.selected.push(e.available);
                self.playlist.entries.push(e);
            }
            playlist::ProbeLine::Title(t) => self.playlist.title = t,
        }
    }

    pub fn finish(&mut self, ok: bool, last_error: Option<String>) {
        self.state = if ok && !self.playlist.entries.is_empty() {
            State::Ready
        } else {
            State::Failed(last_error.unwrap_or_else(|| "A playlist veio vazia.".into()))
        };
    }

    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|s| **s).count()
    }

    /// What confirming queues right now.
    pub fn outcome(&self) -> Outcome {
        let folder = Some(playlist::folder_name(&self.playlist.title));
        match self.mode {
            Mode::Current => Outcome::Queue(vec![self.url.clone()], None),
            Mode::All => Outcome::Queue(self.playlist.available().map(|e| e.url.clone()).collect(), folder),
            Mode::Pick => Outcome::Queue(
                self.playlist.entries.iter().zip(&self.selected).filter(|(_, s)| **s).map(|(e, _)| e.url.clone()).collect(),
                folder,
            ),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, preset_name: &str, dest: &str) -> Option<Outcome> {
        match self.state.clone() {
            State::Loading => {
                let n = self.playlist.entries.len();
                let c =
                    dialogs::modal(ctx, "playlist", 560.0, "Esse link é uma playlist", "Cancelar", Some(("Baixar", false, false)), |ui| {
                        ui.horizontal(|ui| {
                            widgets::spinner(ui);
                            ui.label(RichText::new("Lendo playlist…").color(PRIMARY));
                            if n > 0 {
                                ui.label(RichText::new(format!("{n} vídeos encontrados até agora")).color(TEXT_MUTED));
                            }
                        });
                        ui.label(small("Playlists grandes podem levar alguns segundos.").color(TEXT_MUTED));
                    });
                (c == Choice::Cancel).then_some(Outcome::Cancel)
            }
            State::Failed(err) => {
                let c = dialogs::modal(
                    ctx,
                    "playlist",
                    560.0,
                    "Não foi possível ler a playlist",
                    "Cancelar",
                    Some(("Tentar de novo", true, false)),
                    |ui| {
                        ui.label("Verifique a conexão e o link, e tente de novo.");
                        ui.add(egui::Label::new(small(err).color(TEXT_MUTED)).wrap());
                    },
                );
                match c {
                    Choice::Confirm => Some(Outcome::Retry),
                    Choice::Cancel => Some(Outcome::Cancel),
                    Choice::None => None,
                }
            }
            State::Ready if self.picking => self.show_pick(ctx),
            State::Ready => self.show_ready(ctx, preset_name, dest),
        }
    }

    fn show_ready(&mut self, ctx: &egui::Context, preset_name: &str, dest: &str) -> Option<Outcome> {
        let avail = self.playlist.available().count();
        let label = match self.mode {
            Mode::Pick => "Escolher…".to_string(),
            Mode::Current => "Baixar 1 vídeo".to_string(),
            Mode::All => format!("Baixar {avail} vídeos"),
        };
        let current = playlist::current_video(&self.url).map(|id| {
            let title = self.playlist.entries.iter().find(|e| e.url.contains(id)).map(|e| e.title.clone());
            title.unwrap_or_else(|| id.to_string())
        });
        let folder = playlist::folder_name(&self.playlist.title);
        let (pl, mode) = (&self.playlist, &mut self.mode);
        let c = dialogs::modal(ctx, "playlist", 600.0, "Esse link é uma playlist", "Cancelar", Some((&label, avail > 0, false)), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(&pl.title);
                let dur = pl.total_duration();
                let extra = if dur > 0 { format!(" · ~{}", format::duration(dur)) } else { String::new() };
                ui.label(RichText::new(format!("· {} vídeos{extra}", pl.entries.len())).color(TEXT_MUTED));
            });
            let skipped = pl.unavailable_count();
            if skipped > 0 {
                ui.label(small(format!("{skipped} vídeos privados ou removidos serão pulados.")).color(WARN));
            }
            ui.radio_value(mode, Mode::All, format!("Baixar todos os {avail} vídeos"));
            ui.radio_value(mode, Mode::Pick, "Escolher vídeos…");
            if let Some(v) = &current {
                ui.radio_value(mode, Mode::Current, format!("Só este vídeo · {v}"));
            }
            let place = if *mode == Mode::Current { dest.to_string() } else { format!("{dest}\\{folder}") };
            ui.label(small(format!("Formato: {preset_name} · Salvar em {place}")).color(TEXT_MUTED));
        });
        match c {
            Choice::Confirm if self.mode == Mode::Pick => {
                self.picking = true;
                None
            }
            Choice::Confirm => Some(self.outcome()),
            Choice::Cancel => Some(Outcome::Cancel),
            Choice::None => None,
        }
    }

    fn show_pick(&mut self, ctx: &egui::Context) -> Option<Outcome> {
        let n = self.selected_count();
        let total = self.playlist.available().count();
        let label = format!("Baixar {n} vídeos");
        let (entries, selected) = (&self.playlist.entries, &mut self.selected);
        let c = dialogs::modal(ctx, "playlist-pick", 600.0, "Escolher vídeos", "Voltar", Some((&label, n > 0, false)), |ui| {
            ui.horizontal(|ui| {
                let mut all = n == total;
                if ui.checkbox(&mut all, "Marcar todos").changed() {
                    for (s, e) in selected.iter_mut().zip(entries) {
                        *s = all && e.available;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(small(format!("{n} de {total} selecionados")).color(TEXT_MUTED));
                });
            });
            egui::Frame::new()
                .fill(INSET)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .corner_radius(RADIUS_MD)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show_rows(
                        ui,
                        ROW_H,
                        entries.len(),
                        |ui, range| {
                            for i in range {
                                row(ui, &entries[i], &mut selected[i]);
                            }
                        },
                    );
                });
        });
        match c {
            Choice::Confirm => Some(self.outcome()),
            Choice::Cancel => {
                self.picking = false;
                self.mode = Mode::All;
                None
            }
            Choice::None => {
                if self.picking {
                    self.mode = Mode::Pick;
                }
                None
            }
        }
    }
}

fn row(ui: &mut Ui, e: &playlist::Entry, selected: &mut bool) {
    ui.horizontal(|ui| {
        ui.set_height(ROW_H);
        ui.add_enabled(e.available, egui::Checkbox::without_text(selected));
        let color = if e.available { TEXT } else { TEXT_DISABLED };
        let w = ui.available_width() - 64.0;
        ui.allocate_ui(egui::vec2(w, ROW_H), |ui| {
            ui.add(egui::Label::new(RichText::new(&e.title).color(color)).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let d = e.duration.map_or("—".to_string(), format::duration);
            ui.label(small(d).color(TEXT_MUTED));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::playlist::{Entry, ProbeLine};

    fn dialog() -> Dialog {
        let mut d = Dialog::new("https://youtube.com/watch?v=cur&list=PL".into(), Preset::default());
        for (i, ok) in [true, false, true].iter().enumerate() {
            d.push(ProbeLine::Entry(Entry { title: format!("v{i}"), url: format!("u{i}"), duration: Some(10), available: *ok }));
        }
        d.push(ProbeLine::Title("Curso: Rust".into()));
        d.finish(true, None);
        d
    }

    #[test]
    fn all_skips_unavailable_into_folder() {
        let d = dialog();
        assert_eq!(d.state, State::Ready);
        assert_eq!(d.outcome(), Outcome::Queue(vec!["u0".into(), "u2".into()], Some("Curso Rust".into())));
    }

    #[test]
    fn pick_and_current() {
        let mut d = dialog();
        d.mode = Mode::Pick;
        d.selected[0] = false;
        assert_eq!(d.selected_count(), 1);
        assert_eq!(d.outcome(), Outcome::Queue(vec!["u2".into()], Some("Curso Rust".into())));
        d.mode = Mode::Current;
        assert_eq!(d.outcome(), Outcome::Queue(vec!["https://youtube.com/watch?v=cur&list=PL".into()], None));
    }

    #[test]
    fn empty_or_failed_probe_fails() {
        let mut d = Dialog::new("u".into(), Preset::default());
        d.finish(true, None);
        assert!(matches!(d.state, State::Failed(_)));
        let mut d = Dialog::new("u".into(), Preset::default());
        d.finish(false, Some("ERROR: HTTP Error 503".into()));
        assert_eq!(d.state, State::Failed("ERROR: HTTP Error 503".into()));
    }
}

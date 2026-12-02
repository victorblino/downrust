//! Presets section: list, inline editor with live filename preview.

use super::widgets::{self, small};
use crate::core::preset::{self, BITRATES, Container, HEIGHTS, Preset};
use crate::core::settings::Settings;
use crate::theme::*;
use eframe::egui::{self, RichText, Ui};

#[derive(Default)]
pub struct Editor {
    /// `Some(None)` = new preset, `Some(Some(i))` = editing preset `i`.
    editing: Option<Option<usize>>,
    draft: Option<Preset>,
    notice: Option<String>,
}

const INDENT: f32 = GUTTER + 18.0;
/// Column widths; 0 = takes the remaining width.
const COLS: [f32; 6] = [190.0, 100.0, 120.0, 110.0, 0.0, 230.0];

/// One table line with fixed-width cells; `cell(i, ui)` fills column `i`.
fn row(ui: &mut Ui, height: f32, mut cell: impl FnMut(usize, &mut Ui)) {
    let total = ui.available_width();
    let fixed: f32 = COLS.iter().sum();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, w) in COLS.iter().enumerate() {
            let w = if *w == 0.0 { (total - fixed).max(120.0) } else { *w };
            let layout = if i == COLS.len() - 1 {
                egui::Layout::right_to_left(egui::Align::Center)
            } else {
                egui::Layout::left_to_right(egui::Align::Center)
            };
            ui.allocate_ui_with_layout(egui::vec2(w, height), layout, |ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing.x = 6.0;
                cell(i, ui);
            });
        }
    });
}

fn quality_label(container: Container, q: Option<u32>) -> String {
    Preset { name: String::new(), container, quality: q, subtitles: String::new(), template: String::new() }.quality_label()
}

impl Editor {
    pub fn edit(&mut self, i: usize, s: &Settings) {
        self.editing = Some(Some(i));
        self.draft = s.presets.get(i).cloned();
        self.notice = None;
    }

    pub fn draft_mut(&mut self) -> Option<&mut Preset> {
        self.draft.as_mut()
    }

    /// Draws the section; returns true when settings changed and should be saved.
    pub fn show(&mut self, ui: &mut Ui, s: &mut Settings) -> bool {
        let mut changed = false;
        egui::Frame::new().inner_margin(egui::Margin { left: INDENT as i8, right: GUTTER as i8, top: 4, bottom: 10 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            {
                row(ui, 20.0, |i, ui| {
                    let h = ["Nome", "Formato", "Qualidade", "Legendas", "Nome do arquivo", ""][i];
                    ui.label(small(h).color(TEXT_MUTED));
                });
                for i in 0..s.presets.len() {
                    let p = s.presets[i].clone();
                    let editing_this = self.editing == Some(Some(i));
                    let is_default = i == s.default_preset;
                    // Right-to-left cell: last button first.
                    let mut cell_actions = |ui: &mut Ui| {
                        let delete = widgets::icon(ui, "×", "Excluir preset").clicked();
                        if !is_default && widgets::ghost(ui, "Tornar padrão").clicked() {
                            s.default_preset = i;
                            changed = true;
                        }
                        if widgets::ghost(ui, "Editar").clicked() {
                            self.editing = Some(Some(i));
                            self.draft = Some(p.clone());
                            self.notice = None;
                        }
                        if delete {
                            match preset::remove(&mut s.presets, s.default_preset, i) {
                                Ok(d) => {
                                    s.default_preset = d;
                                    self.editing = None;
                                    self.draft = None;
                                    changed = true;
                                }
                                Err(e) => self.notice = Some(e.into()),
                            }
                        }
                    };
                    row(ui, ROW_H, |c, ui| match c {
                        0 => {
                            ui.label(RichText::new(&p.name).color(if editing_this { PRIMARY } else { TEXT }));
                            if is_default {
                                ui.label(small("padrão").color(PRIMARY));
                            }
                        }
                        1 => {
                            ui.label(RichText::new(p.container.ext().to_uppercase()).color(TEXT_MUTED));
                        }
                        2 => {
                            ui.label(RichText::new(p.quality_label()).color(TEXT_MUTED));
                        }
                        3 => {
                            let subs = if p.subtitles.trim().is_empty() { "—" } else { p.subtitles.trim() };
                            ui.label(RichText::new(subs).color(TEXT_MUTED));
                        }
                        4 => {
                            ui.add(egui::Label::new(RichText::new(&p.template).color(TEXT_MUTED)).truncate());
                        }
                        _ => cell_actions(ui),
                    });
                    if changed {
                        break;
                    }
                }
            }

            if self.editing.is_some() {
                ui.add_space(6.0);
                changed |= self.form(ui, s);
            } else {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, "+ Novo preset").clicked() {
                        self.editing = Some(None);
                        self.draft = Some(Preset { name: String::new(), ..s.presets[s.default_preset].clone() });
                        self.notice = None;
                    }
                    let note = self.notice.as_deref().unwrap_or("O preset padrão não pode ser excluído; escolha outro padrão antes.");
                    ui.label(small(note).color(if self.notice.is_some() { DANGER } else { TEXT_MUTED }));
                });
            }
        });
        changed
    }

    fn form(&mut self, ui: &mut Ui, s: &mut Settings) -> bool {
        let Some(editing) = self.editing else { return false };
        let Some(d) = self.draft.as_mut() else { return false };
        let check = preset::validate(d, &s.presets, editing);
        let mut changed = false;
        let mut close = false;
        egui::Frame::new().fill(INSET).corner_radius(RADIUS_MD).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("preset-form").num_columns(4).spacing([12.0, 8.0]).show(ui, |ui| {
                let name_err = matches!(check, Err(preset::PresetError::EmptyName | preset::PresetError::DuplicateName));
                ui.label(RichText::new("Nome").color(TEXT_MUTED));
                let show_err = name_err && !d.name.is_empty();
                widgets::text_field(ui, &mut d.name, "ex.: MP4 720p", 240.0, show_err);
                ui.label(RichText::new("Formato").color(TEXT_MUTED));
                egui::ComboBox::from_id_salt("container").width(160.0).selected_text(d.container.label()).show_ui(ui, |ui| {
                    for c in Container::ALL {
                        if ui.selectable_label(d.container == c, c.label()).clicked() && d.container != c {
                            if c.is_audio() != d.container.is_audio() {
                                d.quality = None;
                            }
                            d.container = c;
                        }
                    }
                });
                ui.end_row();

                ui.label(RichText::new(if d.container.is_audio() { "Bitrate" } else { "Qualidade máx." }).color(TEXT_MUTED));
                let options: &[Option<u32>] = if d.container.is_audio() { &BITRATES } else { &HEIGHTS };
                egui::ComboBox::from_id_salt("quality").width(160.0).selected_text(quality_label(d.container, d.quality)).show_ui(
                    ui,
                    |ui| {
                        for q in options {
                            ui.selectable_value(&mut d.quality, *q, quality_label(d.container, *q));
                        }
                    },
                );
                ui.label(RichText::new("Legendas").color(TEXT_MUTED));
                widgets::text_field(ui, &mut d.subtitles, "ex.: pt,en (vazio = nenhuma)", 160.0, false);
                ui.end_row();

                ui.label(RichText::new("Nome do arquivo").color(TEXT_MUTED));
                widgets::text_field(
                    ui,
                    &mut d.template,
                    "%(title)s.%(ext)s",
                    420.0,
                    matches!(check, Err(preset::PresetError::Template(_))),
                );
                ui.end_row();

                ui.label(RichText::new("Prévia").color(TEXT_MUTED));
                match preset::preview(&d.template, &preset::sample_meta(d.container)) {
                    Ok(name) if check.is_ok() => ui.label(small(name).color(SUCCESS)),
                    _ => ui.label(small(check.as_ref().err().map(|e| e.to_string()).unwrap_or_default()).color(DANGER)),
                };
                ui.end_row();
            });
            ui.add(egui::Label::new(small(format!("Campos: {}", preset::FIELDS.join(", "))).color(TEXT_MUTED)).wrap());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled_ui(check.is_ok(), |ui| widgets::button(ui, "Salvar preset")).inner.clicked() {
                        let mut p = d.clone();
                        p.name = p.name.trim().to_string();
                        match editing {
                            Some(i) => s.presets[i] = p,
                            None => s.presets.push(p),
                        }
                        changed = true;
                        close = true;
                    }
                    if widgets::ghost(ui, "Cancelar").clicked() {
                        close = true;
                    }
                });
            });
        });
        if close {
            self.editing = None;
            self.draft = None;
        }
        changed
    }
}

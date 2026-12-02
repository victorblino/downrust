use crate::core::preset::{self, Container, Preset};
use crate::core::queue::{JobId, Queue, Status};
use crate::core::runner::{self, Msg};
use crate::core::settings::Settings;
use crate::core::update;
use crate::core::ytdlp::{self, DownloadArgs, ErrorKind};
use crate::core::{format, link};
use crate::core::{mirror, playlist};
use crate::demo::{self, Demo};
use crate::theme::{self, *};
use crate::ui::icons;
use crate::ui::playlist as playlist_ui;
use crate::ui::queue_table::{self, Action};
use crate::ui::settings::{self as settings_ui, Tab};
use crate::ui::widgets::{self, muted, small};
use eframe::egui::{self, RichText, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const NETWORK_RETRY: Duration = Duration::from_secs(15);

#[derive(Default, Clone)]
struct Versions {
    ytdlp: Option<String>,
    ffmpeg: Option<String>,
    checked: bool,
    outdated: bool,
    updating: bool,
    /// Result of the last `yt-dlp -U` or downrust update: (message, ok).
    update_msg: Option<(String, bool)>,
    app_update: Option<update::Release>,
    app_updating: bool,
    /// The new executable is in place and started; this one should close.
    restart: bool,
}

pub struct App {
    pub(crate) settings: Settings,
    settings_path: Option<PathBuf>,
    pub(crate) queue: Queue,
    url: String,
    url_error: Option<String>,
    choice: Preset,
    tx: Sender<(JobId, Msg)>,
    rx: Receiver<(JobId, Msg)>,
    pids: HashMap<JobId, u32>,
    ytdlp: PathBuf,
    ffmpeg: Option<PathBuf>,
    versions: Arc<Mutex<Versions>>,
    selected: Option<JobId>,
    show_log: bool,
    settings_ui: settings_ui::Modal,
    playlist: Option<playlist_ui::Dialog>,
    probe_tx: Sender<(u64, Msg)>,
    probe_rx: Receiver<(u64, Msg)>,
    /// Generation of the running probe; messages from older ones are ignored.
    probe_gen: u64,
    probe_pid: Option<u32>,
    probe_err: Option<String>,
    mirror_tx: Sender<(JobId, Result<mirror::Media, String>)>,
    mirror_rx: Receiver<(JobId, Result<mirror::Media, String>)>,
    ctx: egui::Context,
    last_network_retry: Instant,
    confirm_close: bool,
    allow_close: bool,
    was_busy: bool,
    /// Started with `--demo`: nothing is saved and yt-dlp never runs.
    demo: bool,
    /// Dropdown to open on the first frame (`--demo format|quality`).
    demo_popup: Option<Demo>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, args: demo::Args) -> Self {
        theme::apply(&cc.egui_ctx);
        let settings_path = Settings::default_path().filter(|_| args.demo.is_none());
        let settings = settings_path.as_deref().map(Settings::load).unwrap_or_default();
        let (tx, rx) = channel();
        let (probe_tx, probe_rx) = channel();
        let (mirror_tx, mirror_rx) = channel();
        let mut app = Self {
            choice: settings.choice,
            settings,
            settings_path,
            queue: Queue::default(),
            url: String::new(),
            url_error: None,
            tx,
            rx,
            pids: HashMap::new(),
            ytdlp: ytdlp::find_binary("yt-dlp"),
            ffmpeg: ytdlp::bundled("ffmpeg"),
            versions: Arc::default(),
            selected: None,
            show_log: false,
            settings_ui: settings_ui::Modal::default(),
            playlist: None,
            probe_tx,
            probe_rx,
            probe_gen: 0,
            probe_pid: None,
            probe_err: None,
            mirror_tx,
            mirror_rx,
            ctx: cc.egui_ctx.clone(),
            last_network_retry: Instant::now(),
            confirm_close: false,
            allow_close: false,
            was_busy: false,
            demo: args.demo.is_some(),
            demo_popup: None,
        };
        match args.demo {
            Some(d) => app.start_demo(d),
            None => app.load_versions(cc.egui_ctx.clone()),
        }
        for url in args.urls {
            app.url = url;
            app.submit();
        }
        app
    }

    fn start_demo(&mut self, d: Demo) {
        {
            let mut v = self.versions.lock().unwrap();
            (v.ytdlp, v.ffmpeg, v.checked) = (Some("2026.11.20".into()), Some("7.1".into()), true);
        }
        if d != Demo::Empty {
            self.demo_queue();
        }
        match d {
            Demo::Queue | Demo::Empty => {}
            Demo::Format | Demo::Quality => self.demo_popup = Some(d),
            Demo::Settings => self.settings_ui.open_at(&self.settings, Tab::Basic),
            Demo::SettingsAdvanced => self.settings_ui.open_at(&self.settings, Tab::Advanced),
            Demo::Cookies => {
                self.settings_ui.open_at(&self.settings, Tab::Advanced);
                self.settings_ui.pending = Some(crate::core::settings::Browser::Firefox);
            }
            Demo::Playlist => {
                let mut dlg = playlist_ui::Dialog::new("https://www.youtube.com/watch?v=demo1&list=PLdemo".into(), self.choice);
                for i in 1..=12 {
                    let (title, url) = (format!("Aula {i} · Ownership, borrowing e lifetimes na prática"), format!("demo{i}"));
                    dlg.push(playlist::ProbeLine::Entry(playlist::Entry { title, url, duration: Some(754), available: i != 4 }));
                }
                dlg.push(playlist::ProbeLine::Title("Curso de Rust".into()));
                dlg.finish(true, None);
                self.playlist = Some(dlg);
            }
            Demo::Offline => {
                for j in self.queue.jobs.iter_mut().filter(|j| j.status == Status::Downloading) {
                    j.status = Status::WaitingNetwork;
                }
            }
            Demo::Close => self.confirm_close = true,
        }
    }

    fn demo_queue(&mut self) {
        let long = "Soundgarden - Black Hole Sun (Official Music Video) [Remastered 4K 60fps] edição de 30 anos";
        let jobs = [
            (long, Status::Downloading, 20_000_000),
            ("Black Hole Sun", Status::Done, 48_000_000),
            ("Post do Instagram", Status::Failed(ErrorKind::Login), 0),
            ("Aula 3 · Lifetimes", Status::Paused, 14_000_000),
            ("Podcast ep. 12", Status::Converting, 48_000_000),
        ];
        for (title, status, done) in jobs {
            let id = self.queue.add("https://www.youtube.com/watch?v=demo", &self.choice);
            let j = self.queue.get_mut(id).unwrap();
            (j.title, j.site, j.status, j.done, j.total) = (Some(title.into()), Some("youtube".into()), status, done, Some(48_000_000));
            (j.speed, j.eta) = (Some(3_200_000.0), Some(42));
            j.error = Some("ERROR: [instagram] login required: use --cookies-from-browser".into());
            if matches!(status, Status::Failed(_)) {
                self.selected = Some(id);
            }
        }
    }

    fn load_versions(&self, ctx: egui::Context) {
        let (yt, ff, out) = (self.ytdlp.clone(), self.ffmpeg.clone().unwrap_or_else(|| "ffmpeg".into()), self.versions.clone());
        std::thread::spawn(move || {
            let text = |o: std::process::Output| String::from_utf8_lossy(&o.stdout).trim().to_string();
            let y = runner::output(&yt, &["--version"]).filter(|o| o.status.success()).map(text);
            let f = runner::output(&ff, &["-version"]).and_then(|o| ytdlp::parse_ffmpeg_version(&text(o)));
            {
                let mut v = out.lock().unwrap();
                v.ytdlp = y;
                v.ffmpeg = f;
                v.checked = true;
            }
            ctx.request_repaint();
            if !cfg!(debug_assertions) {
                std::thread::spawn(update::cleanup);
                out.lock().unwrap().app_update = update::check();
                ctx.request_repaint();
            }
        });
    }

    fn update_app(&self, r: update::Release) {
        if self.queue.counts().busy() {
            self.versions.lock().unwrap().update_msg = Some(("Espere os downloads terminarem para atualizar o downrust.".into(), false));
            return;
        }
        let (versions, ctx) = (self.versions.clone(), self.ctx.clone());
        versions.lock().unwrap().app_updating = true;
        std::thread::spawn(move || {
            let result = update::install(&r).and_then(|exe| std::process::Command::new(exe).spawn().map_err(|e| e.to_string()));
            let mut v = versions.lock().unwrap();
            v.app_updating = false;
            match result {
                Ok(_) => v.restart = true,
                Err(e) => v.update_msg = Some((format!("Não foi possível atualizar o downrust: {e}"), false)),
            }
            ctx.request_repaint();
        });
    }

    pub(crate) fn save_settings(&self) {
        if let Some(p) = &self.settings_path {
            let _ = self.settings.save(p);
        }
    }

    fn submit(&mut self) {
        match link::normalize(&self.url) {
            Ok(url) => {
                self.url.clear();
                self.url_error = None;
                if playlist::is_playlist_url(&url) {
                    self.playlist = Some(playlist_ui::Dialog::new(url, self.choice));
                    self.start_probe();
                } else {
                    self.queue.add(&url, &self.choice);
                }
            }
            Err(e) => self.url_error = Some(e.into()),
        }
    }

    fn start_probe(&mut self) {
        if self.demo {
            return;
        }
        let Some(d) = &mut self.playlist else { return };
        if let Some(pid) = self.probe_pid.take() {
            runner::kill_tree(pid);
        }
        let url = d.url.clone();
        *d = playlist_ui::Dialog::new(url.clone(), d.preset);
        self.probe_gen += 1;
        self.probe_err = None;
        let ctx = self.ctx.clone();
        match runner::spawn(self.probe_gen, &self.ytdlp, &playlist::probe_args(&url), self.probe_tx.clone(), move || ctx.request_repaint())
        {
            Ok(pid) => self.probe_pid = Some(pid),
            Err(e) => d.finish(false, Some(format!("Não foi possível iniciar o yt-dlp ({e})"))),
        }
    }

    fn run_mirrors(&mut self) {
        if self.settings.mirrors.enabled {
            for id in self.queue.take_mirror_candidates(|u| mirror::site(u).is_some()) {
                let Some(url) = self.queue.get(id).map(|j| j.url.clone()) else { continue };
                let (mirrors, tx, ctx) = (self.settings.mirrors.clone(), self.mirror_tx.clone(), self.ctx.clone());
                std::thread::spawn(move || {
                    let _ = tx.send((id, mirror::resolve(&url, &mirrors)));
                    ctx.request_repaint();
                });
            }
        }
        while let Ok((id, r)) = self.mirror_rx.try_recv() {
            let via = self
                .queue
                .get(id)
                .and_then(|j| mirror::site(&j.url))
                .map(|s| mirror::label(mirror::domain(&self.settings.mirrors, s)))
                .unwrap_or_default();
            self.queue.mirror_result(id, r.map(|m| (m.url, m.title, via)));
        }
    }

    fn poll_probe(&mut self) {
        while let Ok((generation, msg)) = self.probe_rx.try_recv() {
            let Some(d) = self.playlist.as_mut().filter(|_| generation == self.probe_gen) else { continue };
            match msg {
                Msg::Line(l) => {
                    if l.starts_with("ERROR:") {
                        self.probe_err = Some(l);
                    } else if let Some(p) = playlist::parse_probe_line(&l) {
                        d.push(p);
                    }
                }
                Msg::Exit(ok) => {
                    self.probe_pid = None;
                    d.finish(ok, self.probe_err.take());
                }
            }
        }
    }

    fn playlist_dialog(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.playlist else { return };
        let preset = d.preset.name();
        let dest = self.settings.dest.display().to_string();
        match d.show(ctx, &preset, &dest) {
            None => {}
            Some(playlist_ui::Outcome::Retry) => self.start_probe(),
            Some(playlist_ui::Outcome::Cancel) => {
                if let Some(pid) = self.probe_pid.take() {
                    runner::kill_tree(pid);
                }
                self.playlist = None;
            }
            Some(playlist_ui::Outcome::Queue(urls, sub)) => {
                let sub = sub.filter(|_| self.settings.playlist_subfolder);
                for u in urls {
                    self.queue.add_in(&u, &d.preset, sub.as_deref());
                }
                self.playlist = None;
            }
        }
    }

    fn start_jobs(&mut self, ctx: &egui::Context) {
        if self.demo {
            return;
        }
        for id in self.queue.start_next(self.settings.concurrency as usize) {
            let Some(j) = self.queue.get(id) else { continue };
            let args = ytdlp::download_args(&DownloadArgs {
                url: j.media.as_deref().unwrap_or(&j.url),
                name: j.media.as_ref().and(j.title.as_deref()),
                preset: &j.preset,
                settings: &self.settings,
                ffmpeg: self.ffmpeg.as_deref(),
                use_cookies: j.use_cookies,
                force: j.force,
                subdir: j.subdir.as_deref(),
            });
            let wake = {
                let ctx = ctx.clone();
                move || ctx.request_repaint()
            };
            match runner::spawn(id, &self.ytdlp, &args, self.tx.clone(), wake) {
                Ok(pid) => {
                    self.pids.insert(id, pid);
                }
                Err(e) => {
                    self.queue.log_line(id, &format!("ERROR: não foi possível iniciar o yt-dlp ({e})"));
                    self.queue.finish(id, false);
                }
            }
        }
    }

    fn poll(&mut self) {
        while let Ok((id, msg)) = self.rx.try_recv() {
            match msg {
                Msg::Line(l) => {
                    if ytdlp::parse_line(&l) == Some(ytdlp::Event::Outdated) {
                        self.versions.lock().unwrap().outdated = true;
                    }
                    self.queue.log_line(id, &l);
                }
                Msg::Exit(ok) => {
                    self.pids.remove(&id);
                    self.queue.finish(id, ok);
                    self.bounce_unsupported(id);
                }
            }
        }
        let c = self.queue.counts();
        if self.was_busy && !c.busy() && c.done > 0 && self.settings.open_when_done {
            open_path(&self.settings.dest);
        }
        self.was_busy = c.busy();
        if !self.demo && self.last_network_retry.elapsed() >= NETWORK_RETRY {
            self.last_network_retry = Instant::now();
            self.queue.requeue_network();
        }
    }

    /// A link yt-dlp can't handle at all goes back to the field with an inline error.
    fn bounce_unsupported(&mut self, id: JobId) {
        let unsupported = self.queue.get(id).is_some_and(|j| j.status == Status::Failed(ErrorKind::Unsupported) && j.title.is_none());
        if unsupported && let Some(j) = self.queue.remove(id) {
            self.url = j.url;
            self.url_error = Some("Esse link não é suportado pelo yt-dlp. Veja a lista de sites suportados.".into());
        }
    }

    fn kill(&mut self, id: JobId) {
        if let Some(pid) = self.pids.remove(&id) {
            runner::kill_tree(pid);
        }
    }

    fn act(&mut self, a: Action) {
        match a {
            Action::Select(id) => {
                self.selected = (self.selected != Some(id)).then_some(id);
                self.show_log = false;
            }
            Action::Pause(id) => {
                self.queue.pause(id);
                self.kill(id);
            }
            Action::Requeue(id) => self.queue.requeue(id),
            Action::Redownload(id) => {
                if let Some(j) = self.queue.get_mut(id) {
                    j.force = true;
                }
                self.queue.requeue(id);
            }
            Action::Cancel(id) => {
                self.kill(id);
                if let Some(j) = self.queue.remove(id) {
                    delete_partials(j.destination.as_deref());
                }
            }
            Action::Remove(id) => {
                self.queue.remove(id);
            }
            Action::OpenFile(id) => {
                if let Some(f) = self.queue.get(id).and_then(|j| j.file.clone()) {
                    reveal(&f);
                }
            }
            Action::Play(id) => {
                if let Some(f) = self.queue.get(id).and_then(|j| j.file.clone()) {
                    open_path(&f);
                }
            }
            Action::UseCookies(id) => {
                if self.settings.cookies.is_some() {
                    if let Some(j) = self.queue.get_mut(id) {
                        j.use_cookies = true;
                        j.media = None;
                    }
                    self.queue.requeue(id);
                } else {
                    self.settings_ui.open_at(&self.settings, Tab::Advanced);
                }
            }
            Action::ChangeFolder => self.pick_folder(),
            Action::ToggleLog(_) => self.show_log = !self.show_log,
        }
    }

    fn pick_folder(&mut self) {
        if let Some(d) = rfd::FileDialog::new().set_directory(&self.settings.dest).pick_folder() {
            self.settings.dest = d;
            self.save_settings();
        }
    }

    /// `yt-dlp -U` works for the standalone build we ship; package-manager installs explain how to update instead.
    fn update_ytdlp(&self) {
        if self.demo {
            return;
        }
        let (yt, versions, ctx) = (self.ytdlp.clone(), self.versions.clone(), self.ctx.clone());
        versions.lock().unwrap().updating = true;
        std::thread::spawn(move || {
            let out = runner::output(&yt, &["-U", "--encoding", "utf-8"]);
            let text = out
                .as_ref()
                .map(|o| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
                .unwrap_or_default();
            let ok = out.as_ref().is_some_and(|o| o.status.success()) && !text.contains("ERROR");
            let version = runner::output(&yt, &["--version"]).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
            let mut v = versions.lock().unwrap();
            v.updating = false;
            if ok {
                v.outdated = false;
                v.ytdlp = version.or(v.ytdlp.take());
                v.update_msg = Some(("yt-dlp atualizado.".into(), true));
            } else {
                let reason =
                    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("não foi possível rodar o yt-dlp").trim().to_string();
                v.update_msg = Some((format!("Não foi possível atualizar: {reason}"), false));
            }
            ctx.request_repaint();
        });
    }

    fn close_guard(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.queue.counts().busy() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_close = true;
            } else {
                self.allow_close = true;
            }
        }
        if self.confirm_close {
            let c = self.queue.counts();
            let title = match c.active {
                1 => "Fechar com 1 download em andamento?".to_string(),
                n => format!("Fechar com {n} downloads em andamento?"),
            };
            let choice = crate::ui::dialogs::modal(
                ctx,
                "close",
                480.0,
                &title,
                "Continuar baixando",
                Some(("Fechar e cancelar", true, true)),
                |ui| {
                    let queued = if c.queued > 0 { format!(" e os {} da fila", c.queued) } else { String::new() };
                    ui.add(egui::Label::new(muted(format!(
                    "Os downloads em andamento{queued} serão cancelados. Os arquivos parciais ficam na pasta e são retomados quando você baixar o mesmo link de novo."
                ))).wrap());
                },
            );
            match choice {
                crate::ui::dialogs::Choice::Confirm => {
                    self.confirm_close = false;
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                crate::ui::dialogs::Choice::Cancel => self.confirm_close = false,
                crate::ui::dialogs::Choice::None => {}
            }
        }
        if self.allow_close {
            for (_, pid) in self.pids.drain() {
                runner::kill_tree(pid);
            }
            if let Some(pid) = self.probe_pid.take() {
                runner::kill_tree(pid);
            }
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let v = self.versions.lock().unwrap().clone();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(
                    RichText::new(format!("downrust v{}", env!("CARGO_PKG_VERSION")))
                        .family(theme::strong())
                        .size(TEXT_HEADING)
                        .color(PRIMARY),
                );
                let yt = v.ytdlp.as_deref().map_or("yt-dlp não encontrado".to_string(), |s| format!("yt-dlp {s}"));
                let ff = v.ffmpeg.as_deref().map_or("ffmpeg não encontrado".to_string(), |s| format!("ffmpeg {s}"));
                let (line, color) = if !v.checked {
                    ("verificando yt-dlp e ffmpeg…".to_string(), INFO)
                } else if v.outdated {
                    (format!("{yt} · atualização disponível · {ff}"), WARN)
                } else if v.ytdlp.is_none() || v.ffmpeg.is_none() {
                    (format!("{yt} · {ff}"), DANGER)
                } else {
                    (format!("{yt} · {ff}"), INFO)
                };
                ui.label(small(line).color(color));
                if let Some((msg, ok)) = &v.update_msg {
                    ui.label(small(msg).color(if *ok { SUCCESS } else { DANGER }));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, icons::GEAR, "Configurações", self.settings_ui.open).clicked() {
                    self.settings_ui.open_at(&self.settings, Tab::Basic);
                }
                if widgets::ghost(ui, "Abrir pasta").clicked() {
                    open_path(&self.settings.dest);
                }
                if v.updating {
                    widgets::spinner(ui);
                    ui.label(small("Atualizando yt-dlp…").color(TEXT_MUTED));
                } else if v.outdated && widgets::button(ui, "Atualizar yt-dlp").clicked() {
                    self.update_ytdlp();
                }
                if v.app_updating {
                    widgets::spinner(ui);
                    ui.label(small("Baixando o downrust novo…").color(TEXT_MUTED));
                } else if let Some(r) = v.app_update
                    && widgets::button(ui, format!("Atualizar para v{}", r.version)).clicked()
                {
                    self.update_app(r);
                }
            });
        });
    }

    fn settings_dialog(&mut self, ctx: &egui::Context) {
        let before = self.settings.choice;
        if self.settings_ui.show(ctx, &mut self.settings) {
            if self.settings.choice != before {
                self.choice = self.settings.choice;
            }
            self.save_settings();
        }
    }

    /// Picks a new format/quality from the boxes; remembered when the user asked for it.
    fn set_choice(&mut self, p: Preset) {
        self.choice = p;
        if self.settings.remember_last && self.settings.choice != p {
            self.settings.choice = p;
            self.save_settings();
        }
    }

    fn open_demo_popup(&mut self, ui: &egui::Ui, which: Demo, salt: impl std::hash::Hash + std::fmt::Debug) {
        if self.demo_popup == Some(which) {
            self.demo_popup = None;
            egui::Popup::open_id(ui.ctx(), ui.make_persistent_id(egui::IdSalt::new(salt)).with("popup"));
        }
    }

    fn format_box(&mut self, ui: &mut egui::Ui, width: f32) {
        self.open_demo_popup(ui, Demo::Format, "fmt");
        let mut pick = None;
        let mut unfav = None;
        let current = self.choice;
        egui::ComboBox::from_id_salt("fmt")
            .width(width - 2.0 * ui.spacing().button_padding.x)
            .selected_text(current.container.label())
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .height(560.0)
            .show_ui(ui, |ui| {
                ui.set_min_width(260.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                widgets::menu_group(ui, "Favoritos");
                if self.settings.favorites.is_empty() {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(small("Use a estrela ao lado das caixas para fixar a combinação atual.").color(TEXT_MUTED));
                    });
                    ui.add_space(4.0);
                }
                for f in &self.settings.favorites {
                    let r = widgets::menu_item(ui, *f == current, &f.name(), "", Some(true));
                    if r.star_clicked {
                        unfav = Some(*f);
                    } else if r.clicked {
                        pick = Some(*f);
                        ui.close();
                    }
                }
                ui.add_space(3.0);
                widgets::divider(ui);
                ui.add_space(3.0);
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for (group, list) in [("Vídeo", &Container::VIDEO[..]), ("Só áudio", &Container::AUDIO[..])] {
                        widgets::menu_group(ui, group);
                        for &c in list {
                            if widgets::menu_item(ui, c == current.container, c.label(), c.note(), None).clicked {
                                pick = Some(current.with_container(c));
                                ui.close();
                            }
                        }
                    }
                });
            });
        if let Some(f) = unfav {
            preset::toggle_favorite(&mut self.settings.favorites, f);
            self.save_settings();
        }
        if let Some(p) = pick {
            self.set_choice(p);
        }
    }

    fn quality_box(&mut self, ui: &mut egui::Ui, width: f32) {
        let mut pick = None;
        let current = self.choice;
        self.open_demo_popup(ui, Demo::Quality, ("quality", current.container));
        egui::ComboBox::from_id_salt(("quality", current.container))
            .width(width - 2.0 * ui.spacing().button_padding.x)
            .selected_text(current.quality_label())
            .height(340.0)
            .show_ui(ui, |ui| {
                ui.set_min_width(220.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for q in Preset::qualities(current.container) {
                        let label = preset::quality_label(current.container, q);
                        if widgets::menu_item(ui, q == current.quality, &label, preset::quality_note(current.container, q), None).clicked {
                            pick = Some(Preset { quality: q, ..current });
                            ui.close();
                        }
                    }
                });
            });
        if let Some(p) = pick {
            self.set_choice(p);
        }
    }

    fn url_row(&mut self, ui: &mut egui::Ui) {
        const BOX_W: f32 = 150.0;
        const BUTTON_W: f32 = 92.0;
        let mut submit = false;
        // Right to left so the URL field takes whatever width is left.
        let size = egui::vec2(ui.available_width(), CONTROL_H);
        ui.allocate_ui_with_layout(size, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::primary(ui, "Baixar", BUTTON_W, true).clicked() {
                submit = true;
            }
            let fav = self.settings.favorites.contains(&self.choice);
            let tip = if fav { "Tirar esta combinação dos favoritos" } else { "Favoritar esta combinação" };
            if widgets::star_button(ui, fav, CONTROL_H, tip).clicked() {
                preset::toggle_favorite(&mut self.settings.favorites, self.choice);
                self.save_settings();
            }
            self.quality_box(ui, BOX_W);
            self.format_box(ui, BOX_W);
            let resp = widgets::text_field(
                ui,
                &mut self.url,
                "Cole a URL do vídeo, playlist ou post…",
                ui.available_width(),
                self.url_error.is_some(),
            );
            if resp.changed() {
                self.url_error = None;
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                submit = true;
            }
            if !resp.has_focus() {
                let pasted = ui.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        egui::Event::Paste(s) => Some(s.clone()),
                        _ => None,
                    })
                });
                if let Some(s) = pasted {
                    self.url = s.trim().to_string();
                    self.url_error = None;
                }
            }
        });
        if let Some(e) = &self.url_error {
            widgets::field_error(ui, e);
        }
        if submit {
            self.submit();
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(small("Salvar em").color(TEXT_MUTED));
            ui.label(small(self.settings.dest.display().to_string()));
            if widgets::button_small(ui, "Trocar…").clicked() {
                self.pick_folder();
            }
        });
    }

    fn footer(&self, ui: &mut egui::Ui) {
        let c = self.queue.counts();
        let (done, total) = self.queue.overall();
        // With one job, or nothing running, the total only repeats what the rows already show.
        let batch = c.busy() && self.queue.jobs.len() > 1;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if self.queue.jobs.is_empty() {
                ui.label(small("Nada na fila").color(TEXT_MUTED));
                return;
            }
            if c.active > 0 {
                widgets::spinner(ui);
            }
            let mut parts = vec![format!("{} baixando", c.active), format!("{} concluídos", c.done)];
            for (n, label) in [(c.queued, "na fila"), (c.paused, "pausado"), (c.failed, "erro"), (c.waiting_network, "aguardando rede")] {
                if n > 0 {
                    parts.push(format!("{n} {label}"));
                }
            }
            let color = if c.active > 0 { PRIMARY } else { TEXT_MUTED };
            ui.label(small(parts.join(" · ")).color(color));
            if !batch {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let left = total.saturating_sub(done);
                let s = format!("{} · {} restantes", format::speed(self.queue.speed()), format::bytes(left));
                ui.label(small(s).color(TEXT_MUTED));
            });
        });
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), egui::Sense::hover());
        if batch {
            widgets::bar(ui, rect, Some(if total > 0 { done as f32 / total as f32 } else { 0.0 }), PRIMARY);
        }
    }

    fn queue_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space(GUTTER);
            ui.label(RichText::new("Fila").family(theme::strong()));
            ui.label(small(self.queue.jobs.len().to_string()).color(TEXT_MUTED));
            if self.queue.counts().done > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(GUTTER - BUTTON_PAD_X);
                    if widgets::ghost(ui, "Limpar concluídos").clicked() {
                        self.queue.clear_finished();
                    }
                });
            }
        });
        if self.queue.jobs.is_empty() {
            queue_table::header(ui);
            ui.add_space(72.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Nenhum download ainda").family(theme::strong()));
                ui.label(muted("Cole um link do YouTube, X, Instagram, TikTok ou de outro site suportado pelo yt-dlp."));
                ui.label(small("Ctrl+V em qualquer lugar da janela cola a URL no campo.").color(TEXT_MUTED));
            });
            return;
        }
        for a in queue_table::show(ui, &self.queue, self.selected, self.show_log) {
            self.act(a);
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(SURFACE).to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll();
        self.poll_probe();
        self.run_mirrors();
        self.start_jobs(&ctx);
        self.playlist_dialog(&ctx);
        self.settings_dialog(&ctx);
        if self.versions.lock().unwrap().restart {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.close_guard(&ctx);
        if self.queue.counts().active > 0 || self.queue.counts().waiting_network > 0 {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        let pad = egui::Margin::symmetric(GUTTER as i8, 0);
        if self.queue.counts().waiting_network > 0 {
            egui::Panel::top("offline").frame(egui::Frame::new()).show_separator_line(false).show(ui, |ui| {
                if widgets::banner(ui, "Sem conexão. Os downloads continuam quando a rede voltar.", "Tentar agora") {
                    self.queue.requeue_network();
                }
            });
        }
        egui::Panel::top("top")
            .frame(egui::Frame::new().fill(SURFACE).inner_margin(egui::Margin {
                top: 12,
                bottom: 8,
                right: (GUTTER - BUTTON_PAD_X) as i8,
                ..pad
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.header(ui));
        egui::Panel::top("url")
            .frame(egui::Frame::new().fill(SURFACE).inner_margin(egui::Margin { top: 8, bottom: 6, ..pad }).stroke(egui::Stroke::NONE))
            .show_separator_line(false)
            .show(ui, |ui| {
                widgets::divider(ui);
                ui.add_space(8.0);
                self.url_row(ui);
            });
        egui::Panel::bottom("footer")
            .frame(egui::Frame::new().fill(SURFACE).inner_margin(egui::Margin { top: 8, bottom: 12, ..pad }))
            .show_separator_line(true)
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| {
            ui.painter().rect_filled(ui.max_rect(), 0.0, SURFACE);
            ui.add_space(4.0);
            self.queue_view(ui);
        });
    }
}

/// Removes what a cancelled download left behind.
fn delete_partials(destination: Option<&Path>) {
    let Some(d) = destination else { return };
    for suffix in [".part", ".ytdl", ""] {
        let mut p = d.as_os_str().to_owned();
        p.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(p));
    }
}

fn open_path(p: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

fn reveal(file: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // explorer ignores /select when the whole argument is quoted, which Rust does for paths with spaces.
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", file.display())).spawn();
    }
    #[cfg(not(windows))]
    if let Some(dir) = file.parent() {
        open_path(dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_partials_removes_leftovers_only() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("a.f137.mp4");
        for name in ["a.f137.mp4.part", "a.f137.mp4.ytdl", "other.mp4"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        delete_partials(Some(&dest));
        assert!(!dir.path().join("a.f137.mp4.part").exists());
        assert!(!dir.path().join("a.f137.mp4.ytdl").exists());
        assert!(dir.path().join("other.mp4").exists());
    }
}

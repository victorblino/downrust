use super::preset::{self, Codec, Container, Preset};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Browser {
    Chrome,
    Firefox,
    Edge,
    Brave,
}

impl Browser {
    pub const ALL: [Browser; 4] = [Self::Chrome, Self::Firefox, Self::Edge, Self::Brave];

    /// Name yt-dlp's `--cookies-from-browser` expects.
    pub fn ytdlp_name(self) -> &'static str {
        match self {
            Self::Chrome => "chrome",
            Self::Firefox => "firefox",
            Self::Edge => "edge",
            Self::Brave => "brave",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chrome => "Chrome",
            Self::Firefox => "Firefox",
            Self::Edge => "Edge",
            Self::Brave => "Brave",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mirrors {
    pub enabled: bool,
    pub twitter: String,
    pub instagram: String,
    pub tiktok: String,
}

impl Default for Mirrors {
    fn default() -> Self {
        Self { enabled: true, twitter: "fxtwitter.com".into(), instagram: "kkinstagram.com".into(), tiktok: "tnktok.com".into() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubMode {
    #[default]
    Embed,
    File,
}

impl SubMode {
    pub const ALL: [SubMode; 2] = [Self::Embed, Self::File];
    pub fn label(self) -> &'static str {
        match self {
            Self::Embed => "Embutir no vídeo",
            Self::File => "Arquivo separado",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SponsorBlock {
    #[default]
    Off,
    Mark,
    Remove,
}

impl SponsorBlock {
    pub const ALL: [SponsorBlock; 3] = [Self::Off, Self::Mark, Self::Remove];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Desligado",
            Self::Mark => "Marcar patrocínios como capítulos",
            Self::Remove => "Cortar patrocínios do vídeo",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnExists {
    #[default]
    Skip,
    Redownload,
}

impl OnExists {
    pub const ALL: [OnExists; 2] = [Self::Skip, Self::Redownload];
    pub fn label(self) -> &'static str {
        match self {
            Self::Skip => "Pular e marcar \"Já baixado\"",
            Self::Redownload => "Baixar de novo e substituir",
        }
    }
}

pub const FPS: [Option<u32>; 4] = [None, Some(60), Some(30), Some(24)];

/// Everything under "Avançado".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Advanced {
    pub codec: Codec,
    pub max_fps: Option<u32>,
    pub normalize_audio: bool,
    pub template: String,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub embed_chapters: bool,
    pub subtitles: bool,
    pub sub_langs: String,
    pub sub_mode: SubMode,
    pub auto_subs: bool,
    pub sponsorblock: SponsorBlock,
    pub rate_limit: String,
    pub proxy: String,
}

impl Default for Advanced {
    fn default() -> Self {
        Self {
            codec: Codec::default(),
            max_fps: None,
            normalize_audio: false,
            template: "%(title)s.%(ext)s".into(),
            embed_thumbnail: true,
            embed_metadata: true,
            embed_chapters: true,
            subtitles: false,
            sub_langs: "pt,en".into(),
            sub_mode: SubMode::default(),
            auto_subs: false,
            sponsorblock: SponsorBlock::default(),
            rate_limit: String::new(),
            proxy: String::new(),
        }
    }
}

impl Advanced {
    pub fn template_error(&self) -> Option<String> {
        preset::preview(&self.template, &preset::sample_meta(Container::Mp4)).err().map(|e| e.to_string())
    }

    /// yt-dlp's `-r`: a number with an optional K/M/G suffix.
    pub fn rate_error(&self) -> Option<String> {
        let r = self.rate_limit.trim();
        let num = r.strip_suffix(['K', 'M', 'G', 'k', 'm', 'g']).unwrap_or(r);
        let ok = r.is_empty() || num.parse::<f64>().is_ok_and(|n| n > 0.0);
        (!ok).then(|| "Use um número com K, M ou G, como 5M ou 800K.".into())
    }

    pub fn proxy_error(&self) -> Option<String> {
        let p = self.proxy.trim();
        let ok = p.is_empty() || p.split_once("://").is_some_and(|(s, h)| !s.is_empty() && !h.is_empty());
        (!ok).then(|| "Use o formato esquema://host:porta, como socks5://127.0.0.1:1080.".into())
    }

    pub fn is_valid(&self) -> bool {
        self.template_error().is_none() && self.rate_error().is_none() && self.proxy_error().is_none()
    }

    /// Post-processing, subtitles, network and output-name arguments; `-o <template>` comes last.
    pub fn args(&self, c: Container) -> Vec<String> {
        let mut a: Vec<String> = Vec::new();
        let mut push = |s: &str| a.push(s.to_string());
        if c.is_audio() && self.normalize_audio {
            push("--postprocessor-args");
            push("ExtractAudio:-af loudnorm");
        }
        if self.embed_thumbnail && !matches!(c, Container::Webm | Container::Wav) {
            push("--embed-thumbnail");
        }
        if self.embed_metadata {
            push("--embed-metadata");
        }
        if self.embed_chapters && !c.is_audio() {
            push("--embed-chapters");
        }
        let langs = self.sub_langs.replace(' ', "");
        if self.subtitles && !c.is_audio() && !langs.is_empty() {
            push("--write-subs");
            if self.auto_subs {
                push("--write-auto-subs");
            }
            push("--sub-langs");
            push(&langs);
            if self.sub_mode == SubMode::Embed {
                push("--embed-subs");
            }
        }
        match self.sponsorblock {
            SponsorBlock::Off => {}
            SponsorBlock::Mark => {
                push("--sponsorblock-mark");
                push("all");
            }
            SponsorBlock::Remove => {
                push("--sponsorblock-remove");
                push("sponsor");
            }
        }
        if !self.rate_limit.trim().is_empty() {
            push("-r");
            push(self.rate_limit.trim());
        }
        if !self.proxy.trim().is_empty() {
            push("--proxy");
            push(self.proxy.trim());
        }
        push("-o");
        push(&self.template);
        a
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dest: PathBuf,
    pub concurrency: u8,
    /// Browser whose cookies yt-dlp may read; only set after the user allowed it.
    pub cookies: Option<Browser>,
    /// Unix time the user allowed reading cookies.
    pub cookies_allowed_at: Option<u64>,
    pub mirrors: Mirrors,
    /// What the format and quality boxes start with.
    pub choice: Preset,
    /// Keep `choice` in sync with the boxes instead of a fixed default.
    pub remember_last: bool,
    pub favorites: Vec<Preset>,
    pub playlist_subfolder: bool,
    pub on_exists: OnExists,
    pub open_when_done: bool,
    pub advanced: Advanced,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dest: default_dest(),
            concurrency: 3,
            cookies: None,
            cookies_allowed_at: None,
            mirrors: Mirrors::default(),
            choice: Preset::default(),
            remember_last: false,
            favorites: Preset::favorites(),
            playlist_subfolder: true,
            on_exists: OnExists::default(),
            open_when_done: false,
            advanced: Advanced::default(),
        }
    }
}

pub fn default_dest() -> PathBuf {
    dirs::video_dir().or_else(dirs::home_dir).map_or_else(|| PathBuf::from("downrust"), |d| d.join("downrust"))
}

pub const CONCURRENCY: std::ops::RangeInclusive<u8> = 1..=10;

impl Settings {
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("downrust").join("settings.json"))
    }

    /// Missing or unreadable files fall back to defaults; values are clamped to valid ranges.
    pub fn load(path: &Path) -> Settings {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let mut s: Settings = serde_json::from_str(&text).unwrap_or_default();
        // v0.1 saved presets and defaulted to Downloads; move those users to the new default folder.
        if text.contains("\"presets\"") && dirs::download_dir().is_some_and(|d| d == s.dest) {
            s.dest = default_dest();
        }
        s.sanitize();
        s
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }

    fn sanitize(&mut self) {
        self.concurrency = self.concurrency.clamp(*CONCURRENCY.start(), *CONCURRENCY.end());
        self.choice = self.choice.with_container(self.choice.container);
        self.favorites.dedup();
        if self.cookies_allowed_at.is_none() {
            self.cookies = None;
        }
    }

    pub fn allow_cookies(&mut self, b: Browser, now_unix: u64) {
        self.cookies = Some(b);
        self.cookies_allowed_at = Some(now_unix);
    }

    pub fn revoke_cookies(&mut self) {
        self.cookies = None;
        self.cookies_allowed_at = None;
    }

    /// Switching to another browser after consent keeps the consent; the first one needs it.
    pub fn needs_cookie_consent(&self) -> bool {
        self.cookies_allowed_at.is_none()
    }

    /// Returns why `dest` can't be written to, if it can't. Creates the folder when missing.
    pub fn check_dest(&self) -> Result<(), String> {
        let d = &self.dest;
        if !d.is_dir() && std::fs::create_dir_all(d).is_err() {
            return Err(format!("Não é possível gravar em {} (a pasta não existe ou o disco não está conectado).", d.display()));
        }
        let probe = d.join(".downrust-write-test");
        std::fs::write(&probe, b"")
            .and_then(|_| std::fs::remove_file(&probe))
            .map_err(|e| format!("Não é possível gravar em {}: {e}", d.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_clamp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("settings.json");
        let mut s = Settings { dest: dir.path().into(), ..Default::default() };
        s.concurrency = 5;
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);

        std::fs::write(&path, r#"{"concurrency": 99, "choice": {"container": "Flac", "quality": 320}}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.concurrency, 10);
        assert_eq!(s.choice, Preset::new(Container::Flac, None));
        assert_eq!(s.favorites, Preset::favorites());
    }

    #[test]
    fn cookies_require_consent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"cookies": "Firefox"}"#).unwrap();
        assert_eq!(Settings::load(&path).cookies, None);
    }

    #[test]
    fn consent_lifecycle() {
        let mut s = Settings::default();
        assert!(s.needs_cookie_consent());
        s.allow_cookies(Browser::Firefox, 1_796_083_200);
        assert_eq!(s.cookies, Some(Browser::Firefox));
        assert!(!s.needs_cookie_consent());
        s.revoke_cookies();
        assert_eq!((s.cookies, s.cookies_allowed_at), (None, None));
    }

    #[test]
    fn corrupt_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(Settings::load(&path).concurrency, 3);
    }

    #[test]
    fn dest_check_creates_missing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings { dest: dir.path().join("a").join("b"), ..Default::default() };
        assert!(s.check_dest().is_ok());
        assert!(s.dest.is_dir());
        s.dest = dir.path().join("file.txt");
        std::fs::write(&s.dest, b"").unwrap();
        assert!(s.check_dest().is_err());
    }

    #[test]
    fn old_downloads_default_moves_to_videos() {
        let Some(dl) = dirs::download_dir() else { return };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let old = serde_json::json!({ "dest": dl, "presets": [], "default_preset": 0 });
        std::fs::write(&path, old.to_string()).unwrap();
        assert_eq!(Settings::load(&path).dest, default_dest());
        std::fs::write(&path, serde_json::json!({ "dest": dl }).to_string()).unwrap();
        assert_eq!(Settings::load(&path).dest, dl, "a folder picked in v0.2 stays");
    }

    #[test]
    fn advanced_validation() {
        let mut a = Advanced::default();
        assert!(a.is_valid());
        for ok in ["5M", "800K", "1.5m", ""] {
            a.rate_limit = ok.into();
            assert_eq!(a.rate_error(), None, "{ok}");
        }
        for bad in ["rápido", "5MB", "-1M", "M"] {
            a.rate_limit = bad.into();
            assert!(a.rate_error().is_some(), "{bad}");
        }
        a.rate_limit.clear();
        a.proxy = "127.0.0.1:1080".into();
        assert!(a.proxy_error().is_some());
        a.proxy = "socks5://127.0.0.1:1080".into();
        assert_eq!(a.proxy_error(), None);
        a.template = "%(titel)s".into();
        assert!(!a.is_valid());
    }

    #[test]
    fn advanced_args() {
        let mut a =
            Advanced { subtitles: true, sub_langs: "pt, en".into(), auto_subs: true, rate_limit: "5M".into(), ..Default::default() };
        a.sponsorblock = SponsorBlock::Remove;
        let v = a.args(Container::Mp4);
        let has = |k: &str| v.iter().any(|x| x == k);
        assert!(has("--embed-thumbnail") && has("--embed-subs") && has("--write-auto-subs") && has("--embed-chapters"));
        assert!(v.windows(2).any(|w| w == ["--sub-langs", "pt,en"]));
        assert!(v.windows(2).any(|w| w == ["--sponsorblock-remove", "sponsor"]));
        assert!(v.windows(2).any(|w| w == ["-r", "5M"]));
        assert_eq!(&v[v.len() - 2..], ["-o", "%(title)s.%(ext)s"]);

        a.normalize_audio = true;
        let v = a.args(Container::Wav);
        assert!(!v.iter().any(|x| x == "--embed-thumbnail" || x == "--write-subs" || x == "--embed-chapters"));
        assert!(v.windows(2).any(|w| w == ["--postprocessor-args", "ExtractAudio:-af loudnorm"]));
    }
}

use super::preset::Preset;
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
        Self {
            enabled: true,
            twitter: "fxtwitter.com".into(),
            instagram: "kkinstagram.com".into(),
            tiktok: "tnktok.com".into(),
        }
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
    pub presets: Vec<Preset>,
    pub default_preset: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dest: dirs::download_dir().unwrap_or_else(|| PathBuf::from(".")),
            concurrency: 3,
            cookies: None,
            cookies_allowed_at: None,
            mirrors: Mirrors::default(),
            presets: Preset::defaults(),
            default_preset: 0,
        }
    }
}

pub const CONCURRENCY: std::ops::RangeInclusive<u8> = 1..=10;

impl Settings {
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("downrust").join("settings.json"))
    }

    /// Missing or unreadable files fall back to defaults; values are clamped to valid ranges.
    pub fn load(path: &Path) -> Settings {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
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
        if self.presets.is_empty() {
            self.presets = Preset::defaults();
        }
        if self.default_preset >= self.presets.len() {
            self.default_preset = 0;
        }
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

    /// Returns why `dest` can't be written to, if it can't.
    pub fn check_dest(&self) -> Result<(), String> {
        let d = &self.dest;
        if !d.is_dir() {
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

        std::fs::write(&path, r#"{"concurrency": 99, "default_preset": 42}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.concurrency, 10);
        assert_eq!(s.default_preset, 0);
        assert_eq!(s.presets, Preset::defaults());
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
    fn dest_check() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Settings { dest: dir.path().into(), ..Default::default() };
        assert!(s.check_dest().is_ok());
        s.dest = dir.path().join("missing");
        assert!(s.check_dest().is_err());
    }
}

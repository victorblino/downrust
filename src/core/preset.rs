//! What to download: a container plus a quality, e.g. "MP4 · 1080p" or "MP3 · 320 kbps".

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Container {
    Mp4,
    Mkv,
    Webm,
    Mov,
    Mp3,
    M4a,
    Opus,
    Flac,
    Wav,
    Ogg,
}

impl Container {
    pub const VIDEO: [Container; 4] = [Self::Mp4, Self::Mkv, Self::Webm, Self::Mov];
    pub const AUDIO: [Container; 6] = [Self::Mp3, Self::M4a, Self::Opus, Self::Flac, Self::Wav, Self::Ogg];

    pub fn is_audio(self) -> bool {
        Self::AUDIO.contains(&self)
    }

    pub fn is_lossless(self) -> bool {
        matches!(self, Self::Flac | Self::Wav)
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Mov => "mov",
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Opus => "opus",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Ogg => "ogg",
        }
    }

    /// Name yt-dlp's `--audio-format` expects.
    fn audio_format(self) -> &'static str {
        match self {
            Self::Ogg => "vorbis",
            c => c.ext(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::Webm => "WEBM",
            Self::Mov => "MOV",
            Self::Mp3 => "MP3",
            Self::M4a => "M4A",
            Self::Opus => "OPUS",
            Self::Flac => "FLAC",
            Self::Wav => "WAV",
            Self::Ogg => "OGG",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Self::Mp4 => "H.264 + AAC",
            Self::Mkv => "qualquer codec",
            Self::Webm => "VP9/AV1 + Opus",
            Self::Mov => "H.264",
            Self::Mp3 => "compatível",
            Self::M4a => "AAC",
            Self::Opus => "menor arquivo",
            Self::Flac => "sem perda",
            Self::Wav => "sem compressão",
            Self::Ogg => "Vorbis",
        }
    }
}

pub const HEIGHTS: [u32; 9] = [4320, 2160, 1440, 1080, 720, 480, 360, 240, 144];
pub const BITRATES: [u32; 6] = [320, 256, 192, 128, 96, 64];

/// Preferred video codec, applied as a sort preference (never a hard filter).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Codec {
    Any,
    #[default]
    H264,
    Vp9,
    Av1,
}

impl Codec {
    pub const ALL: [Codec; 4] = [Self::H264, Self::Vp9, Self::Av1, Self::Any];

    pub fn label(self) -> &'static str {
        match self {
            Self::Any => "Qualquer (melhor qualidade)",
            Self::H264 => "H.264 (abre em qualquer lugar)",
            Self::Vp9 => "VP9",
            Self::Av1 => "AV1 (menor arquivo)",
        }
    }

    fn sort(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::H264 => Some("vcodec:h264"),
            Self::Vp9 => Some("vcodec:vp9"),
            Self::Av1 => Some("vcodec:av01"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Preset {
    pub container: Container,
    /// Video: max height in pixels. Audio: bitrate in kbps. `None` = best.
    pub quality: Option<u32>,
}

impl Preset {
    pub const fn new(container: Container, quality: Option<u32>) -> Self {
        Self { container, quality }
    }

    pub fn favorites() -> Vec<Preset> {
        vec![Self::default(), Self::new(Container::Mp3, Some(320)), Self::new(Container::M4a, None)]
    }

    /// Qualities the container offers, best first (`None` = "Melhor").
    pub fn qualities(container: Container) -> Vec<Option<u32>> {
        let list: &[u32] = match (container.is_audio(), container.is_lossless()) {
            (false, _) => &HEIGHTS,
            (true, false) => &BITRATES,
            (true, true) => &[],
        };
        std::iter::once(None).chain(list.iter().copied().map(Some)).collect()
    }

    /// Switches container, keeping the quality when the new one offers it.
    pub fn with_container(self, container: Container) -> Preset {
        let quality = self.quality.filter(|q| Self::qualities(container).contains(&Some(*q)));
        Preset { container, quality }
    }

    pub fn quality_label(self) -> String {
        quality_label(self.container, self.quality)
    }

    /// "MP4 · 1080p", "MP3 · 320 kbps", "M4A · melhor".
    pub fn name(self) -> String {
        let q = if self.quality.is_none() { "melhor".to_string() } else { self.quality_label() };
        format!("{} · {q}", self.container.label())
    }

    /// yt-dlp arguments for format selection.
    pub fn args(self, codec: Codec, max_fps: Option<u32>) -> Vec<String> {
        let mut a: Vec<String> = Vec::new();
        if self.container.is_audio() {
            a.extend(["-f", "ba/b", "-x", "--audio-format", self.container.audio_format()].map(String::from));
            a.push("--audio-quality".into());
            a.push(self.quality.map_or("0".into(), |k| format!("{k}K")));
            return a;
        }
        // `<=?` keeps formats with unknown height/fps (direct links from mirrors).
        let mut cap = self.quality.map_or(String::new(), |h| format!("[height<=?{h}]"));
        if let Some(f) = max_fps {
            cap.push_str(&format!("[fps<=?{f}]"));
        }
        a.extend(["-f".into(), format!("bv*{cap}+ba/b{cap}"), "--merge-output-format".into(), self.container.ext().into()]);
        let mut sort: Vec<&str> = Vec::new();
        match self.container {
            Container::Webm => sort.extend(codec.sort().filter(|_| codec != Codec::H264).into_iter().chain(["ext:webm"])),
            Container::Mp4 | Container::Mov => sort.extend(codec.sort().into_iter().chain(["ext:mp4:m4a"])),
            _ => sort.extend(codec.sort()),
        }
        if !sort.is_empty() {
            a.push("-S".into());
            a.push(sort.join(","));
        }
        a
    }
}

impl Default for Preset {
    fn default() -> Self {
        Self::new(Container::Mp4, Some(1080))
    }
}

pub fn quality_label(container: Container, quality: Option<u32>) -> String {
    match (container.is_audio(), quality) {
        (_, None) => "Melhor".into(),
        (false, Some(h)) => format!("{h}p"),
        (true, Some(k)) => format!("{k} kbps"),
    }
}

/// Short hint shown next to a quality in the list.
pub fn quality_note(container: Container, quality: Option<u32>) -> &'static str {
    match (container.is_audio(), quality) {
        (false, None) => "até 4320p",
        (true, None) if container.is_lossless() => "sem perda",
        (true, None) => "sem reconverter",
        (false, Some(4320)) => "8K",
        (false, Some(2160)) => "4K",
        (false, Some(1440)) => "2K",
        (false, Some(1080)) => "Full HD",
        (false, Some(720)) => "HD",
        _ => "",
    }
}

/// Toggles `p` in the favourites, keeping the others' order.
pub fn toggle_favorite(favorites: &mut Vec<Preset>, p: Preset) {
    if let Some(i) = favorites.iter().position(|f| *f == p) {
        favorites.remove(i);
    } else {
        favorites.push(p);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TemplateError {
    Empty,
    Unclosed,
    Unknown(String),
}

impl std::fmt::Display for TemplateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("O nome do arquivo não pode ficar vazio."),
            Self::Unclosed => f.write_str("Falta fechar um %(campo)s."),
            Self::Unknown(k) => match FIELDS.iter().find(|f| close_to(f, k)) {
                Some(s) => write!(f, "Campo desconhecido: %({k})s. Você quis dizer %({s})s?"),
                None => write!(f, "Campo desconhecido: %({k})s."),
            },
        }
    }
}

/// Same letters give or take one (typos like "titel" for "title").
fn close_to(a: &str, b: &str) -> bool {
    let (mut x, mut y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    x.sort_unstable();
    y.sort_unstable();
    x == y || (a.len().abs_diff(b.len()) == 1 && (a.starts_with(b) || b.starts_with(a)))
}

/// Fields the preview knows. yt-dlp supports many more; unknown ones are rejected
/// so typos surface before a download instead of producing "NA" in file names.
pub const FIELDS: [&str; 9] = ["title", "uploader", "id", "ext", "height", "upload_date", "playlist_title", "playlist_index", "extractor"];

pub fn sample_meta(container: Container) -> HashMap<&'static str, String> {
    HashMap::from([
        ("title", "Black Hole Sun".to_string()),
        ("uploader", "Soundgarden".to_string()),
        ("id", "3mbBbFH9fAg".to_string()),
        ("ext", container.ext().to_string()),
        ("height", "1080".to_string()),
        ("upload_date", "20091006".to_string()),
        ("playlist_title", "Superunknown".to_string()),
        ("playlist_index", "07".to_string()),
        ("extractor", "youtube".to_string()),
    ])
}

/// Renders a `%(field)s` template with `meta`. Only the `s` and `d` conversions are supported.
pub fn preview(template: &str, meta: &HashMap<&str, String>) -> Result<String, TemplateError> {
    if template.trim().is_empty() {
        return Err(TemplateError::Empty);
    }
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("%(") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let close = after.find(')').ok_or(TemplateError::Unclosed)?;
        let key = &after[..close];
        let tail = &after[close + 1..];
        let conv = tail.chars().next().ok_or(TemplateError::Unclosed)?;
        if !matches!(conv, 's' | 'd') {
            return Err(TemplateError::Unclosed);
        }
        let v = meta.get(key).ok_or_else(|| TemplateError::Unknown(key.to_string()))?;
        out.push_str(v);
        rest = &tail[1..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair<'a>(a: &'a [String], k: &str) -> Option<&'a str> {
        a.windows(2).find(|w| w[0] == k).map(|w| w[1].as_str())
    }

    #[test]
    fn video_args_cap_height_fps_and_prefer_codec() {
        let a = Preset::default().args(Codec::H264, Some(60));
        assert_eq!(pair(&a, "-f"), Some("bv*[height<=?1080][fps<=?60]+ba/b[height<=?1080][fps<=?60]"));
        assert_eq!(pair(&a, "--merge-output-format"), Some("mp4"));
        assert_eq!(pair(&a, "-S"), Some("vcodec:h264,ext:mp4:m4a"));
        let best = Preset::new(Container::Mkv, None).args(Codec::Any, None);
        assert_eq!(pair(&best, "-f"), Some("bv*+ba/b"));
        assert_eq!(pair(&best, "-S"), None);
    }

    #[test]
    fn webm_never_prefers_h264() {
        let a = Preset::new(Container::Webm, None).args(Codec::H264, None);
        assert_eq!(pair(&a, "-S"), Some("ext:webm"));
        let a = Preset::new(Container::Webm, None).args(Codec::Av1, None);
        assert_eq!(pair(&a, "-S"), Some("vcodec:av01,ext:webm"));
    }

    #[test]
    fn audio_args_extract() {
        let a = Preset::new(Container::Mp3, Some(320)).args(Codec::H264, Some(60));
        assert!(a.contains(&"-x".to_string()));
        assert_eq!(pair(&a, "--audio-quality"), Some("320K"));
        assert_eq!(pair(&Preset::new(Container::Ogg, None).args(Codec::Any, None), "--audio-format"), Some("vorbis"));
    }

    #[test]
    fn qualities_follow_container() {
        assert_eq!(Preset::qualities(Container::Mp4).len(), 1 + HEIGHTS.len());
        assert_eq!(Preset::qualities(Container::Mp3)[1], Some(320));
        assert_eq!(Preset::qualities(Container::Flac), vec![None]);
        assert_eq!(Preset::default().with_container(Container::Mkv).quality, Some(1080));
        assert_eq!(Preset::default().with_container(Container::Mp3).quality, None);
        assert_eq!(Preset::new(Container::Mp3, Some(320)).with_container(Container::Opus).quality, Some(320));
    }

    #[test]
    fn names() {
        assert_eq!(Preset::default().name(), "MP4 · 1080p");
        assert_eq!(Preset::new(Container::Mp3, Some(320)).name(), "MP3 · 320 kbps");
        assert_eq!(Preset::new(Container::M4a, None).name(), "M4A · melhor");
    }

    #[test]
    fn favorites_toggle() {
        let mut f = Preset::favorites();
        toggle_favorite(&mut f, Preset::new(Container::Mp3, Some(320)));
        assert_eq!(f, vec![Preset::default(), Preset::new(Container::M4a, None)]);
        toggle_favorite(&mut f, Preset::new(Container::Flac, None));
        assert_eq!(f.last(), Some(&Preset::new(Container::Flac, None)));
    }

    #[test]
    fn preview_renders_and_rejects() {
        let m = sample_meta(Container::Mp4);
        assert_eq!(preview("%(uploader)s - %(title)s.%(ext)s", &m).unwrap(), "Soundgarden - Black Hole Sun.mp4");
        assert_eq!(preview("%(title", &m), Err(TemplateError::Unclosed));
        assert_eq!(preview("%(titel)s", &m), Err(TemplateError::Unknown("titel".into())));
        assert_eq!(preview("  ", &m), Err(TemplateError::Empty));
        assert_eq!(TemplateError::Unknown("titel".into()).to_string(), "Campo desconhecido: %(titel)s. Você quis dizer %(title)s?");
        assert_eq!(TemplateError::Unknown("artist".into()).to_string(), "Campo desconhecido: %(artist)s.");
    }
}

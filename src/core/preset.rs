use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Container {
    Mp4,
    Mkv,
    Webm,
    Mp3,
    M4a,
    Opus,
    Flac,
}

impl Container {
    pub const ALL: [Container; 7] = [
        Self::Mp4,
        Self::Mkv,
        Self::Webm,
        Self::Mp3,
        Self::M4a,
        Self::Opus,
        Self::Flac,
    ];

    pub fn is_audio(self) -> bool {
        matches!(self, Self::Mp3 | Self::M4a | Self::Opus | Self::Flac)
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Opus => "opus",
            Self::Flac => "flac",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4 (vídeo)",
            Self::Mkv => "MKV (vídeo)",
            Self::Webm => "WebM (vídeo)",
            Self::Mp3 => "MP3 (áudio)",
            Self::M4a => "M4A (áudio)",
            Self::Opus => "Opus (áudio)",
            Self::Flac => "FLAC (áudio)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub container: Container,
    /// Video: max height in pixels (`None` = best). Audio: bitrate in kbps (`None` = best).
    pub quality: Option<u32>,
    /// Comma-separated subtitle languages, empty = none.
    pub subtitles: String,
    /// yt-dlp output template.
    pub template: String,
}

impl Preset {
    pub fn defaults() -> Vec<Preset> {
        let p = |name: &str, container, quality, subtitles: &str, template: &str| Preset {
            name: name.into(),
            container,
            quality,
            subtitles: subtitles.into(),
            template: template.into(),
        };
        vec![
            p("MP4 1080p", Container::Mp4, Some(1080), "", "%(title)s [%(height)sp].%(ext)s"),
            p("MP4 melhor", Container::Mp4, None, "", "%(title)s [%(height)sp].%(ext)s"),
            p("MP3 320", Container::Mp3, Some(320), "", "%(title)s.%(ext)s"),
            p("M4A", Container::M4a, None, "", "%(title)s.%(ext)s"),
        ]
    }

    pub fn quality_label(&self) -> String {
        match (self.container.is_audio(), self.quality) {
            (_, None) => "melhor".into(),
            (false, Some(h)) => format!("até {h}p"),
            (true, Some(k)) => format!("{k} kbps"),
        }
    }

    /// yt-dlp arguments for format selection, subtitles and output name.
    pub fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = Vec::new();
        let mut push = |s: &str| a.push(s.to_string());
        if self.container.is_audio() {
            push("-f");
            push("ba/b");
            push("-x");
            push("--audio-format");
            push(self.container.ext());
            push("--audio-quality");
            push(&self.quality.map_or("0".into(), |k| format!("{k}K")));
        } else {
            // `<=?` keeps formats with unknown height (direct links from mirrors).
            let cap = self.quality.map_or(String::new(), |h| format!("[height<=?{h}]"));
            push("-f");
            push(&format!("bv*{cap}+ba/b{cap}"));
            push("--merge-output-format");
            push(self.container.ext());
            if self.container == Container::Mp4 {
                push("-S");
                push("ext:mp4:m4a");
            }
        }
        let subs = self.subtitles.trim();
        if !subs.is_empty() {
            push("--write-subs");
            push("--sub-langs");
            push(subs);
            if !self.container.is_audio() {
                push("--embed-subs");
            }
        }
        push("-o");
        push(&self.template);
        a
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PresetError {
    EmptyName,
    DuplicateName,
    Template(TemplateError),
}

impl std::fmt::Display for PresetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyName => f.write_str("Dê um nome ao preset."),
            Self::DuplicateName => f.write_str("Já existe um preset com esse nome."),
            Self::Template(e) => e.fmt(f),
        }
    }
}

/// Checks `candidate` against the other presets; `editing` is its index when editing in place.
pub fn validate(candidate: &Preset, all: &[Preset], editing: Option<usize>) -> Result<(), PresetError> {
    let name = candidate.name.trim();
    if name.is_empty() {
        return Err(PresetError::EmptyName);
    }
    let dup = all
        .iter()
        .enumerate()
        .any(|(i, p)| Some(i) != editing && p.name.trim().eq_ignore_ascii_case(name));
    if dup {
        return Err(PresetError::DuplicateName);
    }
    preview(&candidate.template, &sample_meta(candidate.container)).map_err(PresetError::Template)?;
    Ok(())
}

pub const HEIGHTS: [Option<u32>; 7] = [None, Some(2160), Some(1440), Some(1080), Some(720), Some(480), Some(360)];
pub const BITRATES: [Option<u32>; 5] = [None, Some(320), Some(256), Some(192), Some(128)];

/// Removes preset `idx`, keeping `default` pointing at the same preset. Returns the new default index.
pub fn remove(presets: &mut Vec<Preset>, default: usize, idx: usize) -> Result<usize, &'static str> {
    if presets.len() <= 1 {
        return Err("Precisa sobrar pelo menos um preset.");
    }
    if idx == default {
        return Err("O preset padrão não pode ser excluído; escolha outro padrão antes.");
    }
    if idx >= presets.len() {
        return Err("Preset não encontrado.");
    }
    presets.remove(idx);
    Ok(if idx < default { default - 1 } else { default })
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
            Self::Unknown(k) => write!(f, "Campo desconhecido: {k}"),
        }
    }
}

/// Fields the preview knows. yt-dlp supports many more; unknown ones are rejected
/// so typos surface before a download instead of producing "NA" in file names.
pub const FIELDS: [&str; 9] = [
    "title", "uploader", "id", "ext", "height", "upload_date", "playlist_title", "playlist_index", "extractor",
];

pub fn sample_meta(container: Container) -> HashMap<&'static str, String> {
    HashMap::from([
        ("title", "Kurzgesagt – What If You Fell Into a Black Hole?".to_string()),
        ("uploader", "Kurzgesagt".to_string()),
        ("id", "QqsLTNkzvaY".to_string()),
        ("ext", container.ext().to_string()),
        ("height", "1080".to_string()),
        ("upload_date", "20261120".to_string()),
        ("playlist_title", "Ciência".to_string()),
        ("playlist_index", "03".to_string()),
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

    #[test]
    fn video_args_cap_height_and_merge() {
        let p = &Preset::defaults()[0];
        let a = p.args();
        assert!(a.windows(2).any(|w| w == ["-f", "bv*[height<=?1080]+ba/b[height<=?1080]"]));
        assert!(a.windows(2).any(|w| w == ["--merge-output-format", "mp4"]));
        assert_eq!(a.last().unwrap(), "%(title)s [%(height)sp].%(ext)s");
    }

    #[test]
    fn audio_args_extract() {
        let p = &Preset::defaults()[2];
        let a = p.args();
        assert!(a.contains(&"-x".to_string()));
        assert!(a.windows(2).any(|w| w == ["--audio-quality", "320K"]));
        assert!(!a.contains(&"--embed-subs".to_string()));
    }

    #[test]
    fn subtitles_embed_only_for_video() {
        let mut p = Preset::defaults()[1].clone();
        p.subtitles = " pt,en ".into();
        let a = p.args();
        assert!(a.windows(2).any(|w| w == ["--sub-langs", "pt,en"]));
        assert!(a.contains(&"--embed-subs".to_string()));
    }

    #[test]
    fn preview_renders_and_rejects() {
        let m = sample_meta(Container::Mp4);
        assert_eq!(
            preview("%(uploader)s - %(id)s.%(ext)s", &m).unwrap(),
            "Kurzgesagt - QqsLTNkzvaY.mp4"
        );
        assert_eq!(preview("%(title", &m), Err(TemplateError::Unclosed));
        assert_eq!(preview("%(titel)s", &m), Err(TemplateError::Unknown("titel".into())));
        assert_eq!(preview("  ", &m), Err(TemplateError::Empty));
    }

    #[test]
    fn remove_keeps_default_and_one_preset() {
        let mut all = Preset::defaults();
        assert!(remove(&mut all, 2, 2).is_err());
        assert_eq!(remove(&mut all, 2, 0), Ok(1));
        assert_eq!(all[1].name, "MP3 320");
        assert_eq!(remove(&mut all, 1, 2), Ok(1));
        assert_eq!(remove(&mut all, 1, 0), Ok(0));
        assert!(remove(&mut all, 0, 0).is_err(), "last preset stays");
    }

    #[test]
    fn validation_catches_duplicates_but_not_self() {
        let all = Preset::defaults();
        let mut p = all[0].clone();
        assert_eq!(validate(&p, &all, Some(0)), Ok(()));
        p.name = "mp3 320".into();
        assert_eq!(validate(&p, &all, Some(0)), Err(PresetError::DuplicateName));
        p.name = " ".into();
        assert_eq!(validate(&p, &all, None), Err(PresetError::EmptyName));
    }
}

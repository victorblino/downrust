//! Playlist links: detect, list entries with yt-dlp, pick what to queue.

use super::link;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub title: String,
    pub url: String,
    pub duration: Option<u64>,
    pub available: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playlist {
    pub title: String,
    pub entries: Vec<Entry>,
}

impl Playlist {
    pub fn available(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| e.available)
    }

    pub fn unavailable_count(&self) -> usize {
        self.entries.len() - self.available().count()
    }

    pub fn total_duration(&self) -> u64 {
        self.available().filter_map(|e| e.duration).sum()
    }
}

/// Links that point at a list rather than (only) one video.
pub fn is_playlist_url(url: &str) -> bool {
    let host = link::host(url).unwrap_or_default();
    let path = url.split_once("://").map_or(url, |x| x.1);
    let path = &path[path.find('/').unwrap_or(path.len())..];
    let query_has_list = path.split(['?', '&']).skip(1).any(|kv| kv.starts_with("list="));
    match host.as_str() {
        "youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtu.be" => query_has_list || path.starts_with("/playlist"),
        "soundcloud.com" => path.contains("/sets/"),
        "vimeo.com" => path.starts_with("/showcase/") || path.contains("/album/"),
        _ => false,
    }
}

/// The video a mixed link (`watch?v=X&list=Y`) points at, if any.
pub fn current_video(url: &str) -> Option<&str> {
    url.split(['?', '&']).find_map(|kv| kv.strip_prefix("v=")).filter(|v| !v.is_empty())
}

pub fn probe_args(url: &str) -> Vec<String> {
    [
        "--flat-playlist",
        "--no-warnings",
        "--encoding",
        "utf-8",
        "--yes-playlist",
        "--print",
        "ENTRY|%(duration)s|%(url)s|%(title)s",
        "--print",
        "playlist:PL|%(title)s",
        "--",
        url,
    ]
    .map(String::from)
    .into()
}

#[derive(Debug, PartialEq)]
pub enum ProbeLine {
    Entry(Entry),
    Title(String),
}

const UNAVAILABLE: [&str; 3] = ["[Private video]", "[Deleted video]", "[Unavailable video]"];

pub fn parse_probe_line(line: &str) -> Option<ProbeLine> {
    if let Some(rest) = line.strip_prefix("ENTRY|") {
        let mut f = rest.splitn(3, '|');
        let duration = f.next()?.parse::<f64>().ok().map(|d| d as u64);
        let url = f.next()?.to_string();
        let title = f.next()?.to_string();
        let available = !UNAVAILABLE.contains(&title.as_str()) && url != "NA";
        return Some(ProbeLine::Entry(Entry { title, url, duration, available }));
    }
    line.strip_prefix("PL|").map(|t| ProbeLine::Title(t.to_string()))
}

/// Folder name for a playlist: no characters Windows rejects, no trailing dots, at most 80 chars.
pub fn folder_name(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let short: String = cleaned.chars().take(80).collect();
    let trimmed = short.trim_end_matches(['.', ' ']).to_string();
    if trimmed.is_empty() { "Playlist".into() } else { trimmed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_playlists() {
        assert!(is_playlist_url("https://www.youtube.com/playlist?list=PL1"));
        assert!(is_playlist_url("https://youtube.com/watch?v=a&list=PL1"));
        assert!(is_playlist_url("https://soundcloud.com/artist/sets/album"));
        assert!(!is_playlist_url("https://www.youtube.com/watch?v=a"));
        assert!(!is_playlist_url("https://x.com/a/status/1?list=1"));
        assert!(!is_playlist_url("https://www.youtube.com/watch?v=a&playlist=1"));
    }

    #[test]
    fn current_video_from_mixed_link() {
        assert_eq!(current_video("https://youtube.com/watch?v=aB12&list=PL"), Some("aB12"));
        assert_eq!(current_video("https://youtube.com/playlist?list=PL"), None);
    }

    #[test]
    fn parses_probe_output() {
        assert_eq!(
            parse_probe_line("ENTRY|235.0|https://www.youtube.com/watch?v=x|A | B"),
            Some(ProbeLine::Entry(Entry {
                title: "A | B".into(),
                url: "https://www.youtube.com/watch?v=x".into(),
                duration: Some(235),
                available: true
            }))
        );
        let Some(ProbeLine::Entry(e)) = parse_probe_line("ENTRY|NA|https://www.youtube.com/watch?v=y|[Private video]") else { panic!() };
        assert!(!e.available);
        assert_eq!(e.duration, None);
        assert_eq!(parse_probe_line("PL|Popular Music Videos"), Some(ProbeLine::Title("Popular Music Videos".into())));
        assert_eq!(parse_probe_line("[youtube:tab] Downloading page 1"), None);
    }

    #[test]
    fn folder_names_are_safe() {
        assert_eq!(folder_name("Rust: o curso <completo>?"), "Rust o curso completo");
        assert_eq!(folder_name("..."), "Playlist");
        assert_eq!(folder_name(&"a".repeat(200)).chars().count(), 80);
    }

    #[test]
    fn counts() {
        let e = |a, d| Entry { title: String::new(), url: String::new(), duration: d, available: a };
        let p = Playlist { title: "x".into(), entries: vec![e(true, Some(60)), e(false, None), e(true, Some(30))] };
        assert_eq!(p.available().count(), 2);
        assert_eq!(p.unavailable_count(), 1);
        assert_eq!(p.total_duration(), 90);
    }
}

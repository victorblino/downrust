//! Talking to yt-dlp: where the binaries are, which arguments to pass, how to read its output.

use super::preset::Preset;
use super::settings::{OnExists, Settings};
use crate::i18n as t;
use std::path::{Path, PathBuf};

pub const PROGRESS_TEMPLATE: &str = "download:DR|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s";
const META_PRINT: &str = "video:META|%(extractor_key)s|%(filesize,filesize_approx)s|%(title)s";
const FILE_PRINT: &str = "after_move:FILE|%(filepath)s";

/// The bundled copy in `bin/` next to the executable, if there is one.
pub fn bundled(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("bin").join(file))).filter(|p| p.is_file())
}

/// Bundled copy first, then the bare name so the OS searches PATH.
pub fn find_binary(name: &str) -> PathBuf {
    bundled(name).unwrap_or_else(|| PathBuf::from(name))
}

pub struct DownloadArgs<'a> {
    pub url: &'a str,
    pub preset: &'a Preset,
    pub settings: &'a Settings,
    /// Only the bundled ffmpeg is passed; yt-dlp finds one on PATH by itself.
    pub ffmpeg: Option<&'a Path>,
    pub use_cookies: bool,
    pub force: bool,
    pub subdir: Option<&'a str>,
    /// File name (without extension) replacing the preset template, for direct mirror links.
    pub name: Option<&'a str>,
}

pub fn download_args(a: &DownloadArgs) -> Vec<String> {
    let mut v: Vec<String> = [
        "--newline",
        "--no-colors",
        // Piped output on Windows uses the ANSI code page unless told otherwise.
        "--encoding",
        "utf-8",
        // --print implies --quiet, which would hide progress and the lines parse_line reads.
        "--no-quiet",
        "--progress",
        "--no-playlist",
        if a.force || a.settings.on_exists == OnExists::Redownload { "--force-overwrites" } else { "--no-overwrites" },
        "--no-simulate",
        "--progress-template",
        PROGRESS_TEMPLATE,
        "--print",
        META_PRINT,
        "--print",
        FILE_PRINT,
    ]
    .map(String::from)
    .into();
    if let Some(f) = a.ffmpeg {
        v.push("--ffmpeg-location".into());
        v.push(f.display().to_string());
    }
    v.push("-P".into());
    let dest = a.subdir.map_or(a.settings.dest.clone(), |d| a.settings.dest.join(d));
    v.push(dest.display().to_string());
    if a.use_cookies
        && let Some(b) = a.settings.cookies
    {
        v.push("--cookies-from-browser".into());
        v.push(b.ytdlp_name().into());
    }
    let adv = &a.settings.advanced;
    v.extend(a.preset.args(adv.codec, adv.max_fps));
    v.extend(adv.args(a.preset.container));
    if let Some(n) = a.name {
        let last = v.len() - 1;
        v[last] = format!("{}.%(ext)s", super::playlist::folder_name(n));
    }
    v.push("--".into());
    v.push(a.url.into());
    v
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Meta {
        site: String,
        size: Option<u64>,
        title: String,
    },
    Progress {
        done: u64,
        total: Option<u64>,
        speed: Option<f64>,
        eta: Option<u64>,
    },
    Converting,
    AlreadyDownloaded,
    Outdated,
    /// File being written (its `.part` is what to delete on cancel).
    Destination(PathBuf),
    File(PathBuf),
    Error(String),
}

fn num(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok().filter(|f| f.is_finite())
}

fn int(s: &str) -> Option<u64> {
    let s = s.trim();
    s.parse::<u64>().ok().or_else(|| s.parse::<f64>().ok().filter(|f| *f >= 0.0).map(|f| f as u64))
}

/// One line of yt-dlp stdout/stderr → an event, if the line means anything to the UI.
pub fn parse_line(line: &str) -> Option<Event> {
    let line = line.trim_end();
    if let Some(rest) = line.strip_prefix("DR|") {
        let f: Vec<&str> = rest.split('|').collect();
        if f.len() != 5 {
            return None;
        }
        return Some(Event::Progress {
            done: int(f[0]).unwrap_or(0),
            total: int(f[1]).or_else(|| int(f[2])),
            speed: num(f[3]),
            eta: int(f[4]),
        });
    }
    if let Some(rest) = line.strip_prefix("META|") {
        let mut f = rest.splitn(3, '|');
        let site = f.next()?.to_string();
        let size = int(f.next()?);
        let title = f.next()?.to_string();
        return Some(Event::Meta { site, size, title });
    }
    if let Some(p) = line.strip_prefix("FILE|") {
        return Some(Event::File(PathBuf::from(p)));
    }
    if line.starts_with("ERROR:") {
        return Some(Event::Error(line.to_string()));
    }
    if let Some(p) = line.strip_prefix("[download] Destination: ") {
        return Some(Event::Destination(PathBuf::from(p)));
    }
    if line.starts_with("WARNING: Your yt-dlp version") && line.contains("older than") {
        return Some(Event::Outdated);
    }
    if line.starts_with("[download]") && line.ends_with("has already been downloaded") {
        return Some(Event::AlreadyDownloaded);
    }
    const POST: [&str; 6] = ["[Merger]", "[ExtractAudio]", "[VideoConvertor]", "[VideoRemuxer]", "[EmbedSubtitle]", "[FixupM3u8]"];
    if POST.iter().any(|p| line.starts_with(p)) {
        return Some(Event::Converting);
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Login,
    Network,
    Disk,
    Unsupported,
    NoMedia,
    Other,
}

pub fn classify(msg: &str) -> ErrorKind {
    let m = msg.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| m.contains(w));
    if has(&["no space left", "not enough space", "disk full", "errno 28"]) {
        ErrorKind::Disk
    } else if has(&["unsupported url", "no suitable extractor"]) {
        ErrorKind::Unsupported
    } else if has(&["http error 404", "http error 410", "no video could be found", "no media found", "there's no video"]) {
        ErrorKind::NoMedia
    } else if has(&["logged-out", "login", "log in", "sign in", "cookies", "private", "authentication", "age-restricted"]) {
        ErrorKind::Login
    } else if has(&["getaddrinfo", "timed out", "connection", "network is unreachable", "unable to download webpage", "http error 5"]) {
        ErrorKind::Network
    } else {
        ErrorKind::Other
    }
}

/// Short pt-BR reason shown next to the status.
pub fn reason(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Login => t::needs_login(),
        ErrorKind::Network => t::network_failed(),
        ErrorKind::Disk => t::no_space(),
        ErrorKind::Unsupported => t::unsupported_site(),
        ErrorKind::NoMedia => t::nothing_to_download(),
        ErrorKind::Other => t::failed(),
    }
}

/// First line of `ffmpeg -version`, e.g. "ffmpeg version 7.1-full_build..." → "7.1".
pub fn parse_ffmpeg_version(out: &str) -> Option<String> {
    let v = out.lines().next()?.strip_prefix("ffmpeg version ")?.split_whitespace().next()?;
    let v = v.trim_start_matches('n');
    if let Some(rest) = v.strip_prefix("N-") {
        // Nightly builds: "N-129419-gf45a79f629-20261201" -> "N-129419".
        return Some(format!("N-{}", rest.split('-').next().unwrap_or(rest)));
    }
    let short: String = v.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    Some(if short.is_empty() { v.chars().take(12).collect() } else { short })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::settings::Browser;

    #[test]
    fn progress_lines() {
        assert_eq!(
            parse_line("DR|1048576|NA|10485760|524288.5|18"),
            Some(Event::Progress { done: 1_048_576, total: Some(10_485_760), speed: Some(524_288.5), eta: Some(18) })
        );
        assert_eq!(parse_line("DR|0|NA|NA|NA|NA"), Some(Event::Progress { done: 0, total: None, speed: None, eta: None }));
        assert_eq!(parse_line("DR|1|2"), None);
    }

    #[test]
    fn meta_keeps_pipes_in_title() {
        assert_eq!(
            parse_line("META|Youtube|642150000|Live | Lo-fi 24/7"),
            Some(Event::Meta { site: "Youtube".into(), size: Some(642_150_000), title: "Live | Lo-fi 24/7".into() })
        );
        assert_eq!(
            parse_line("META|Twitter|NA|@nasa post"),
            Some(Event::Meta { site: "Twitter".into(), size: None, title: "@nasa post".into() })
        );
    }

    #[test]
    fn other_lines() {
        assert_eq!(parse_line("FILE|C:\\D\\a.mp4"), Some(Event::File("C:\\D\\a.mp4".into())));
        assert_eq!(parse_line("[Merger] Merging formats into \"a.mp4\""), Some(Event::Converting));
        assert_eq!(parse_line("[download] Destination: D:\\a.f137.mp4"), Some(Event::Destination("D:\\a.f137.mp4".into())));
        assert_eq!(parse_line("[download] C:\\D\\a.mp4 has already been downloaded"), Some(Event::AlreadyDownloaded));
        assert!(matches!(parse_line("ERROR: [Instagram] x: login required"), Some(Event::Error(_))));
        assert_eq!(parse_line("[youtube] Extracting URL"), None);
        assert_eq!(parse_line("WARNING: Your yt-dlp version (2026.08.30.232658) is older than 90 days!"), Some(Event::Outdated));
    }

    #[test]
    fn error_classes() {
        assert_eq!(classify("ERROR: [Instagram] 1823: This content isn't available to logged-out users"), ErrorKind::Login);
        assert_eq!(classify("ERROR: Unsupported URL: https://netflix.com/watch/1"), ErrorKind::Unsupported);
        assert_eq!(classify("ERROR: [Errno 28] No space left on device"), ErrorKind::Disk);
        assert_eq!(classify("ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>"), ErrorKind::Network);
        assert_eq!(classify("ERROR: something odd"), ErrorKind::Other);
        assert_eq!(classify("ERROR: [generic] 81234567: Unable to download webpage: HTTP Error 404: Not Found"), ErrorKind::NoMedia);
        assert_eq!(classify("ERROR: [twitter] 1: No video could be found in this tweet"), ErrorKind::NoMedia);
    }

    #[test]
    fn args_put_url_last_after_separator_and_cookies_only_when_allowed() {
        let mut s = Settings { dest: "D:\\Downloads".into(), ..Default::default() };
        let p = &s.choice.clone();
        let mk = |s: &Settings, cookies| {
            download_args(&DownloadArgs {
                url: "-not-a-flag",
                preset: p,
                settings: s,
                ffmpeg: None,
                use_cookies: cookies,
                force: cookies,
                subdir: None,
                name: None,
            })
        };
        let a = mk(&s, true);
        assert!(!a.contains(&"--ffmpeg-location".to_string()));
        assert!(a.contains(&"--force-overwrites".to_string()));
        assert!(mk(&s, false).contains(&"--no-overwrites".to_string()));
        let sub = download_args(&DownloadArgs {
            url: "u",
            preset: p,
            settings: &s,
            ffmpeg: None,
            use_cookies: false,
            force: false,
            subdir: Some("Curso"),
            name: Some("@a · 1/2"),
        });
        assert_eq!(sub[sub.len() - 3], "@a · 1 2.%(ext)s");
        let i = sub.iter().position(|x| x == "-P").unwrap();
        assert_eq!(PathBuf::from(&sub[i + 1]), PathBuf::from("D:\\Downloads").join("Curso"));
        assert_eq!(&a[a.len() - 2..], ["--", "-not-a-flag"]);
        assert!(!a.contains(&"--cookies-from-browser".to_string()));
        s.cookies = Some(Browser::Firefox);
        assert!(mk(&s, true).windows(2).any(|w| w == ["--cookies-from-browser", "firefox"]));
        assert!(!mk(&s, false).contains(&"--cookies-from-browser".to_string()));
        s.on_exists = OnExists::Redownload;
        assert!(mk(&s, false).contains(&"--force-overwrites".to_string()));
    }

    #[test]
    fn ffmpeg_version() {
        assert_eq!(parse_ffmpeg_version("ffmpeg version 7.1-full_build-www.gyan.dev Copyright"), Some("7.1".into()));
        assert_eq!(parse_ffmpeg_version("ffmpeg version N-129419-gf45a79f629-20261201 Copyright").as_deref(), Some("N-129419"));
        assert_eq!(parse_ffmpeg_version("garbage"), None);
    }
}

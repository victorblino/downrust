//! `downrust --demo <state>`: opens the app in a ready-made state for screenshots.
//! Demo runs never read or write settings and never start yt-dlp.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    Queue,
    Empty,
    Format,
    Quality,
    Settings,
    SettingsAdvanced,
    Cookies,
    Playlist,
    Offline,
    Close,
}

impl Demo {
    pub const ALL: [Demo; 10] = [
        Demo::Queue,
        Demo::Empty,
        Demo::Format,
        Demo::Quality,
        Demo::Settings,
        Demo::SettingsAdvanced,
        Demo::Cookies,
        Demo::Playlist,
        Demo::Offline,
        Demo::Close,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Demo::Queue => "queue",
            Demo::Empty => "empty",
            Demo::Format => "format",
            Demo::Quality => "quality",
            Demo::Settings => "settings",
            Demo::SettingsAdvanced => "settings-advanced",
            Demo::Cookies => "cookies",
            Demo::Playlist => "playlist",
            Demo::Offline => "offline",
            Demo::Close => "close",
        }
    }

    pub fn parse(s: &str) -> Option<Demo> {
        Demo::ALL.into_iter().find(|d| d.name() == s)
    }

    pub fn names() -> String {
        Demo::ALL.map(Demo::name).join(", ")
    }
}

/// What the command line asked for: an optional demo state and links to queue.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub demo: Option<Demo>,
    pub urls: Vec<String>,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let state = match a.strip_prefix("--demo") {
            Some("") => it.next().unwrap_or_else(|| "queue".into()),
            Some(rest) if rest.starts_with('=') => rest[1..].to_string(),
            _ => {
                out.urls.push(a);
                continue;
            }
        };
        out.demo = Some(Demo::parse(&state).ok_or_else(|| format!("unknown demo state '{state}', use one of: {}", Demo::names()))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Result<Args, String> {
        parse_args(a.iter().map(|s| s.to_string()))
    }

    #[test]
    fn urls_pass_through() {
        assert_eq!(args(&["https://a", "https://b"]).unwrap(), Args { demo: None, urls: vec!["https://a".into(), "https://b".into()] });
    }

    #[test]
    fn demo_takes_a_state_in_both_forms() {
        assert_eq!(args(&["--demo", "close"]).unwrap().demo, Some(Demo::Close));
        assert_eq!(args(&["--demo=settings-advanced"]).unwrap().demo, Some(Demo::SettingsAdvanced));
        assert_eq!(args(&["--demo"]).unwrap().demo, Some(Demo::Queue));
    }

    #[test]
    fn unknown_state_lists_the_valid_ones() {
        let e = args(&["--demo", "nope"]).unwrap_err();
        assert!(e.contains("nope") && e.contains("settings-advanced"), "{e}");
    }

    #[test]
    fn every_state_round_trips() {
        for d in Demo::ALL {
            assert_eq!(Demo::parse(d.name()), Some(d));
        }
    }
}

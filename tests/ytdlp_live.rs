//! Runs the real yt-dlp against a short public video. Needs network and yt-dlp + ffmpeg:
//! `cargo test -- --ignored`

use downrust::core::preset::Preset;
use downrust::core::settings::Settings;
use downrust::core::ytdlp::{self, DownloadArgs, Event};
use std::process::Command;

#[test]
#[ignore = "network"]
fn downloads_audio_and_reports_meta_and_file() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings { dest: dir.path().into(), ..Default::default() };
    let preset = Preset::defaults().into_iter().find(|p| p.name == "MP3 320").unwrap();
    let ffmpeg = ytdlp::bundled("ffmpeg");
    let args = ytdlp::download_args(&DownloadArgs {
        url: "https://www.youtube.com/watch?v=jNQXAC9IVRw",
        preset: &preset,
        settings: &settings,
        ffmpeg: ffmpeg.as_deref(),
        use_cookies: false,
        force: false,
        subdir: None,
        name: None,
    });
    let out = Command::new(ytdlp::find_binary("yt-dlp")).args(&args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let events: Vec<Event> = text.lines().filter_map(ytdlp::parse_line).collect();

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(events.iter().any(|e| matches!(e, Event::Meta { title, .. } if title == "Me at the zoo")));
    assert!(events.iter().any(|e| matches!(e, Event::Progress { total: Some(_), .. })), "progress lines must not be silenced");
    let file = events
        .iter()
        .find_map(|e| match e {
            Event::File(p) => Some(p.clone()),
            _ => None,
        })
        .unwrap();
    assert!(file.is_file());
    assert_eq!(file.extension().unwrap(), "mp3");
}

//! Hits the real mirrors with public posts from yt-dlp's own test suite: `cargo test -- --ignored`

use downrust::core::mirror;
use downrust::core::settings::Mirrors;

fn check(url: &str) {
    let m = mirror::resolve(url, &Mirrors::default()).unwrap_or_else(|e| panic!("{url}: {e}"));
    assert!(m.url.starts_with("https://"), "{m:?}");
}

#[test]
#[ignore = "network"]
fn fxtwitter_api() {
    check("https://x.com/elonmusk/status/1585341984679469056");
}

#[test]
#[ignore = "network"]
fn tnktok_og_video() {
    check("https://www.tiktok.com/@scout2015/video/6718335390845095173");
}

#[test]
#[ignore = "network"]
fn kkinstagram_redirect() {
    check("https://www.instagram.com/p/aye83DjauH/");
}

#[test]
#[ignore = "network"]
fn ytdlp_downloads_the_direct_mirror_link_under_our_name() {
    use downrust::core::preset::Preset;
    use downrust::core::settings::Settings;
    use downrust::core::ytdlp::{self, DownloadArgs};

    let media = mirror::resolve("https://www.tiktok.com/@scout2015/video/6718335390845095173", &Mirrors::default()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings { dest: dir.path().into(), ..Default::default() };
    let preset = Preset::defaults().remove(0);
    let args = ytdlp::download_args(&DownloadArgs {
        url: &media.url,
        preset: &preset,
        settings: &settings,
        ffmpeg: ytdlp::bundled("ffmpeg").as_deref(),
        use_cookies: false,
        force: false,
        subdir: None,
        name: Some("@scout2015 · 6718335390845095173"),
    });
    let out = std::process::Command::new(ytdlp::find_binary("yt-dlp")).args(&args).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let file = dir.path().join("@scout2015 · 6718335390845095173.mp4");
    assert!(file.is_file(), "{:?}", std::fs::read_dir(dir.path()).unwrap().collect::<Vec<_>>());
}

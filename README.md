# downrust

[![CI](https://github.com/victorblino/downrust/actions/workflows/ci.yml/badge.svg)](https://github.com/victorblino/downrust/actions/workflows/ci.yml)

A fast, native desktop video downloader written in Rust. Website: **[downrust.vicli.dev](https://downrust.vicli.dev)**

Paste a link from YouTube, X/Twitter, Instagram, TikTok, Reddit, Twitch, SoundCloud or any of the 1000+ sites supported by [yt-dlp](https://github.com/yt-dlp/yt-dlp), pick a preset, and it lands in your Downloads folder. Under the hood it drives yt-dlp and ffmpeg; on top it's a dense, single-window [egui](https://github.com/emilk/egui) UI inspired by immediate-mode tool UIs.

## Features

- Paste → pick format and quality → download, with a live queue (progress, speed, ETA, status per item)
- 10 formats (MP4, MKV, WEBM, MOV, MP3, M4A, OPUS, FLAC, WAV, OGG), 144p–4320p or 64–320 kbps, favourite combinations pinned on top
- Settings in one modal: basic (folder, concurrency, defaults, favourites) and advanced (codec, max FPS, loudness normalisation, filename template with live preview, embedded cover/metadata/chapters, subtitles, SponsorBlock, rate limit, proxy)
- Playlists ask before queueing: download all, pick items, or just the current video
- Concurrent downloads with a configurable limit
- Optional browser cookies for login-walled posts (off by default, asks permission first)
- Mirror fallback for X/Twitter, Instagram and TikTok (fxtwitter, kkinstagram, tnktok or your own domain) when yt-dlp can't fetch a post
- Skips files you already have; clear inline errors with the action that fixes them
- yt-dlp and ffmpeg ship with the app; yt-dlp can update itself from the header
- downrust checks GitHub for a new release on start and can swap itself for it in place, then restart
- Interface in English, Spanish or Brazilian Portuguese; it follows the system language until you pick one in Settings

## Download

Grab the archive for your platform from [Releases](https://github.com/victorblino/downrust/releases/latest) and run `downrust` from the extracted folder:

| Platform | Archive | Bundled |
|---|---|---|
| Windows x64 / ARM64 | `downrust-vX.Y.Z-windows-*.zip` | yt-dlp, ffmpeg |
| Linux x64 / ARM64 | `downrust-vX.Y.Z-linux-*.tar.xz` | yt-dlp, ffmpeg |
| macOS Apple Silicon / Intel | `downrust-vX.Y.Z-macos-*.tar.xz` | yt-dlp (install ffmpeg with `brew install ffmpeg`) |

macOS builds are unsigned: run `xattr -dr com.apple.quarantine downrust-*` on the extracted folder before opening. `SHA256SUMS.txt` lists the checksums.

## Building

```sh
cargo run --release
```

downrust looks for `yt-dlp` and `ffmpeg` in a `bin/` folder next to the executable first, then on `PATH`. To fetch the standalone builds into `bin/` on Windows:

```powershell
./scripts/fetch-bins.ps1                        # target/release/bin
./scripts/fetch-bins.ps1 -Dest target/debug/bin # for cargo run
```

You can also pass links on the command line: `downrust <url> [<url>...]`. `downrust --demo <state>` opens a ready-made screen for screenshots; see [CONTRIBUTING.md](CONTRIBUTING.md#screenshots-with-demo-mode).

On Linux, eframe needs a few system libraries (see `scripts/linux-deps.sh`).

## Tests

```sh
cargo test                      # unit tests (offline)
cargo test -- --include-ignored # also hits yt-dlp and the mirrors over the network
```

## Releasing

CI runs fmt, clippy and the tests on Windows, Linux and macOS for every push and pull request, and `main` only takes pull requests that pass them. Releases are manual: bump `version` in `Cargo.toml` (then `cargo update --workspace` for `Cargo.lock`) in a pull request titled `chore(release): vX.Y.Z`, merge it, and run the **Release** workflow from the Actions tab. It builds and packages every platform, then tags the commit and publishes a GitHub release whose notes list each commit since the previous tag by type, credited to its author (`scripts/release-notes.sh`). Tick `dry_run` to only build the packages.

## Layout

```
src/
  main.rs        window setup and command line
  demo.rs        --demo states
  app.rs         app state and wiring
  theme.rs       design tokens mapped to egui
  i18n.rs        interface language; i18n/table.rs holds every text in en, es and pt-BR
  core/          no UI: presets, settings, queue, yt-dlp args/parsing, playlists, mirrors, process runner, self-update
  ui/            egui pieces: queue table, settings modal, playlist and other dialogs
tests/           live integration tests (ignored by default)
scripts/         bundled binaries, Linux build deps, release notes
.github/         CI, release, PR title check, issue and PR templates, Dependabot
design/          tokens and HTML mockups of every screen
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Design

The UI brief lives in [DESIGN.md](DESIGN.md); tokens and screen mockups are in [`design/`](design/) (open `design/screens.html` in a browser).

## License

MIT

The icon is temporary: its gear is the Rust logo by the Rust Foundation ([rust-artwork](https://github.com/rust-lang/rust-artwork), CC-BY 4.0, modified) and its arrow is the `download` icon from [Octicons](https://github.com/primer/octicons) (MIT).

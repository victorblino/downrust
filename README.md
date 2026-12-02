# downrust

[![CI](https://github.com/victorblino/downrust/actions/workflows/ci.yml/badge.svg)](https://github.com/victorblino/downrust/actions/workflows/ci.yml)

A fast, native desktop video downloader written in Rust.

Paste a link from YouTube, X/Twitter, Instagram, TikTok, Reddit, Twitch, SoundCloud or any of the 1000+ sites supported by [yt-dlp](https://github.com/yt-dlp/yt-dlp), pick a preset, and it lands in your Downloads folder. Under the hood it drives yt-dlp and ffmpeg; on top it's a dense, single-window [egui](https://github.com/emilk/egui) UI inspired by immediate-mode tool UIs.

## Features

- Paste → preset → download, with a live queue (progress, speed, ETA, status per item)
- Editable presets: container, max quality, audio-only, subtitles, filename template with live preview
- Playlists ask before queueing: download all, pick items, or just the current video
- Concurrent downloads with a configurable limit
- Optional browser cookies for login-walled posts (off by default, asks permission first)
- Mirror fallback for X/Twitter, Instagram and TikTok (fxtwitter, kkinstagram, tnktok or your own domain) when yt-dlp can't fetch a post
- Skips files you already have; clear inline errors with the action that fixes them
- yt-dlp and ffmpeg ship with the app; yt-dlp can update itself from the header

## Download

Grab the archive for your platform from [Releases](https://github.com/victorblino/downrust/releases/latest) and run `downrust` from the extracted folder:

| Platform | Archive | Bundled |
|---|---|---|
| Windows x64 / ARM64 | `downrust-vX.Y.Z-windows-*.zip` | yt-dlp, ffmpeg |
| Linux x64 / ARM64 | `downrust-vX.Y.Z-linux-*.tar.gz` | yt-dlp, ffmpeg |
| macOS Apple Silicon / Intel | `downrust-vX.Y.Z-macos-*.tar.gz` | yt-dlp (install ffmpeg with `brew install ffmpeg`) |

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

You can also pass links on the command line: `downrust <url> [<url>...]`.

On Linux, eframe needs a few system libraries (see `scripts/linux-deps.sh`).

## Tests

```sh
cargo test                      # unit tests (offline)
cargo test -- --include-ignored # also hits yt-dlp and the mirrors over the network
```

## Releasing

CI runs fmt, clippy and the tests on Windows, Linux and macOS for every push and pull request. Releases are manual: run the **Release** workflow from the Actions tab and pick `patch`, `minor` or `major`. It bumps the version in `Cargo.toml`, builds and packages every platform, then commits, tags and publishes a GitHub release whose notes list each commit since the previous tag by type, credited to its author (`scripts/release-notes.sh`). Tick `dry_run` to only build the packages.

## Layout

```
src/
  main.rs        window setup
  app.rs         app state and wiring
  theme.rs       design tokens mapped to egui
  core/          no UI: presets, settings, queue, yt-dlp args/parsing, playlists, mirrors, process runner
  ui/            egui pieces: queue table, presets, settings, playlist and other dialogs
tests/           live integration tests (ignored by default)
scripts/         bundled binaries, Linux build deps, release notes
.github/         CI, release and Dependabot config
design/          tokens and HTML mockups of every screen
```

## Design

The UI brief lives in [DESIGN.md](DESIGN.md); tokens and screen mockups are in [`design/`](design/) (open `design/screens.html` in a browser).

## License

MIT

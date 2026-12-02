# downrust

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

## Tests

```sh
cargo test                      # unit tests (offline)
cargo test -- --include-ignored # also hits yt-dlp and the mirrors over the network
```

## Layout

```
src/
  main.rs        window setup
  app.rs         app state and wiring
  theme.rs       design tokens mapped to egui
  core/          no UI: presets, settings, queue, yt-dlp args/parsing, playlists, mirrors, process runner
  ui/            egui pieces: queue table, presets, settings, playlist and other dialogs
tests/           live integration tests (ignored by default)
design/          tokens and HTML mockups of every screen
```

## Design

The UI brief lives in [DESIGN.md](DESIGN.md); tokens and screen mockups are in [`design/`](design/) (open `design/screens.html` in a browser).

## License

MIT

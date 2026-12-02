# Contributing

Thanks for helping. Bug reports and ideas go in [issues](https://github.com/victorblino/downrust/issues/new/choose); questions go in [Discussions](https://github.com/victorblino/downrust/discussions).

## Setup

You need a recent stable Rust. On Linux, install the libraries eframe needs first:

```sh
./scripts/linux-deps.sh
```

Then:

```sh
cargo run
```

The app looks for `yt-dlp` and `ffmpeg` in a `bin/` folder next to the executable, then on `PATH`. On Windows, `./scripts/fetch-bins.ps1 -Dest target/debug/bin` downloads both.

## Before you open a pull request

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test -- --include-ignored` also runs the live tests, which download real media over the network. Run them when you touch how yt-dlp or ffmpeg are called or parsed.

Every change comes with tests. Logic belongs in `src/core/` (no UI), where it is easy to test; `src/ui/` and `src/app.rs` only draw and wire things up.

## Screenshots with demo mode

Visual changes need before and after screenshots in the pull request. Demo mode opens the app in a ready-made state, with fake downloads and fixed yt-dlp/ffmpeg versions, so you don't have to download anything to reach it:

```sh
cargo run -- --demo queue
```

| State | What it shows |
|---|---|
| `queue` | downloads in every status, a long title, an expanded error |
| `empty` | the empty queue |
| `format` | the format menu open, with favourites |
| `quality` | the quality menu open |
| `settings` | the settings modal, Basic tab |
| `settings-advanced` | the settings modal, Advanced tab |
| `cookies` | the browser cookies consent dialog |
| `playlist` | the playlist picker with 12 videos |
| `offline` | the no-connection banner |
| `close` | the confirmation when closing with downloads running |

Demo mode never reads or writes your settings and never starts yt-dlp, so clicking around is safe. The window always opens at 1120×720. Take the screenshot with whatever tool you normally use. The "Salvar em" line shows your real Videos folder, which may include your user name, so crop or blur it if you mind.

To capture the old version for "before", check out `main` and run the same state.

## Commits and pull requests

- Commit messages and pull request titles follow [Conventional Commits](https://www.conventionalcommits.org): `feat(ui): add dark mode`, `fix: handle empty playlists`. A check enforces this on the title.
- Pull requests are squash-merged, so the title becomes the commit on `main` and a line in the release notes. Write it for someone reading the changelog.
- Keep one change per pull request.
- UI text lives in `src/i18n/table.rs`, one row per text with its English, Spanish and Brazilian Portuguese versions; a new text needs all three. Code, comments and docs are in English.
- Design decisions are recorded in [DESIGN.md](DESIGN.md); update it when you change one.

Using an AI assistant is fine. Mention it in the pull request if you like, and make sure you understand and have tested every line you submit.

## Releases

Maintainers cut releases from the Actions tab; see [Releasing](README.md#releasing).

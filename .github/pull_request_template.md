## Why

<!-- The problem or the reason for this change. Link the issue if there is one: Closes #123 -->

## What changed

<!-- Short bullets, from the point of view of someone using the app. -->

-

## Screenshots

<!--
Required when anything visual changed. Show before and after.
Run the app in demo mode to get a ready-made state without downloading anything:

    cargo run -- --demo queue

States: queue, empty, format, quality, settings, settings-advanced, cookies, playlist, offline, close.
Then take the screenshot with your usual tool and drag it here.
-->

| Before | After |
|---|---|
|  |  |

## How I tested

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] Live tests (`cargo test -- --include-ignored`), when touching yt-dlp or ffmpeg handling
- [ ] Added or updated tests for this change
- [ ] Ran the app and tried it by hand: <!-- what you did -->

Tested on:

- [ ] Windows
- [ ] Linux
- [ ] macOS

## AI assistance (optional)

<!-- If an AI tool helped, say which one and with what part. You are responsible for every line either way. -->

## Checklist

- [ ] PR title follows Conventional Commits (`feat(ui): ...`, `fix: ...`); it becomes the squash commit
- [ ] New UI text added to `src/i18n/table.rs` in English, Spanish and Brazilian Portuguese
- [ ] `DESIGN.md` updated if a design decision changed
- [ ] `README.md` updated if usage or install changed

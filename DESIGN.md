# DESIGN.md · downrust

> If this file and the code disagree, the code wins until the person decides. Note the conflict under Open questions.

## Product
Desktop app in Rust that downloads video/audio from YouTube, Twitter/X, Instagram and other sites, using yt-dlp + ffmpeg underneath.
Single window. Main job: paste a URL, pick a preset (e.g. "MP4 1080p", "MP3"), click download; the job goes into a queue table with live status and progress.
Presets are editable. Default output folder is the user's Downloads, changeable.

## Audience and voice
People comfortable with tools (already know what yt-dlp/ffmpeg are). Short, direct labels, no marketing copy.
UI in English, Spanish and Brazilian Portuguese, following the system language by default. Sizes in MB/GB, durations 1:23:45.

## Mood
Words: utilitarian, crisp, polished-ImGui. Dense one-window tool with every edge aligned and colours chosen on purpose.
Never like: an Electron app (rounded cards, shadows, big airy padding), a "free video downloader" website (giant buttons, banners), or the raw default egui/ImGui theme.

## Brand
No logo or colours yet.
Theme: dark tones only (confirmed). Accent: ice blue #7aa5f2. Tokens: design/tokens.css, pieces: design/ui.css, guide: design/guide-foundations.html.
Font: JetBrains Mono for everything (UI, URLs, paths, logs) (assumed: recommended, accepted with "tudo certo").

## References
- rustitles (github.com/fosterbarnes/rustitles, egui) — take: single dense window, job table with coloured status, progress bar + counters at the bottom, mono for paths/logs, dependency versions shown in the header; avoid: raw egui theme (flat grey buttons, uneven spacing, loose black inputs).
- REFramework mod menu — take: collapsible sections, header strips with a tint, compact rows; avoid: transparency over content, sloppy "debug" look.
- Zed / Ghostty — take: sober dark tones, precise alignment, a single accent colour; avoid: editor/terminal look, too many panels.

## Constraints
- Windows first (assumed: dev machine is Windows); Linux/macOS later if egui allows it for free.
- GUI stack: egui/eframe (assumed: same as the reference, gives the ImGui feel).
- Dark only. No light theme.
- Motion: only progress bars and a spinner for running jobs.
- Icons: minimal; prefer text labels and simple glyphs (assumed).

## Decisions log
- 2026-12-01 — Main flow is paste URL → preset → download, no metadata-inspection step — user picked the fast flow; presets are editable instead.
- 2026-12-01 — Dark theme only — user asked for dark tones.
- 2026-12-01 — JetBrains Mono as the font — user's favourite; one family keeps the tool look.
- 2026-12-01 — yt-dlp and ffmpeg ship bundled with the app — no setup screen needed; versions shown in the header.
- 2026-12-01 — Playlist URLs ask before downloading — avoids queueing hundreds of items by accident.
- 2026-12-01 — DESIGN.md approved.
- 2026-12-01 — Accent ice blue #7aa5f2 — user's pick; stays distinct from success/warn/danger (rust orange clashed with error red).
- 2026-12-01 — Foundations: graphite neutrals, inset inputs with thin border, radius 4, controls 26px, rows 28px, shadows only on popups/modal — polished ImGui, not Electron.
- 2026-12-01 — Screens: main window, playlist dialog, presets, settings (collapsible sections in the main window).
- 2026-12-01 — Existing file → skip and mark "Já baixado" with re-download — user confirmed.
- 2026-12-01 — Browser cookies off by default; explicit permission dialog on first use, revocable — user wants consent for it.
- 2026-12-01 — Closing with active downloads asks to confirm — avoids losing downloads by accident.
- 2026-12-01 — Row errors expand inline under the row with the fixing action; app-wide problems (offline) use a top banner — one item's error shouldn't shout at the whole window.
- 2026-12-01 — Status column carries speed/ETA or the error reason as muted text after the status — rows stay one line (28px).
- 2026-12-01 — Boards drawn in design/screens.html (14 boards, ?b=N shows one).
- 2026-12-01 — Mirror fallback for X/Instagram/TikTok (fxtwitter, kkinstagram, tnktok + custom domain), same domains as the user's Discord fix-embeds plugin — gets login-walled posts without cookies. Order: yt-dlp → mirror → cookies. Row shows "via <mirror>". Settings warn that mirrors are third parties that see the link.
- 2026-12-01 — Screens approved by the user.
- 2026-12-01 — Implemented in egui 0.38 (src/theme.rs mirrors design/tokens.css). Retry arrow is painted: no bundled font has a circular-arrow glyph.
- 2026-12-01 — vxinstagram dropped from mirror options: it returned 404 for public posts in testing; fxtwitter (JSON API), kkinstagram (redirect) and tnktok (og:video) verified live.
- 2026-12-01 — Links without https:// are accepted and completed; the error only says the text isn't a link — user asked not to force the scheme.

- 2026-12-02 — v2 drawn (boards 15–25): Formato and Qualidade as two separate dropdowns; favourites (★) pinned at the top of each list — user wants "quanto mais opções melhor" with favourites. Two variants for the user to pick: A (favourite combinations in the Formato list + ☆ next to the boxes) and B (favourites per box).
- 2026-12-02 — Presets and Settings leave the main window and become one modal opened from "⚙ Configurações" in the header, with Básico/Avançado tabs — user asked for a modal and a basic/advanced split. Modal has a fixed height so switching tabs doesn't jump.
- 2026-12-02 — Default folder becomes Vídeos\downrust — user's pick.
- 2026-12-02 — Filename preview sample is "Soundgarden - Black Hole Sun" — user's pick.
- 2026-12-02 — New system pieces: dropdown menu (.menu: groups, ✓ current, ☆/★ per row) and tabs as ghost buttons — design/ui.css.

- 2026-12-02 — Variant A picked by the user: favourite combinations (format + quality) at the top of the Formato list, star next to the boxes toggles the current one. The quality list has no stars.
- 2026-12-02 — Icons come from Phosphor (MIT), embedded as a subset font (scripts/icons.py, ~4 KB) instead of painted shapes or Unicode glyphs — user asked for an icon library. egui-phosphor only supports egui ≤0.36, so the font is vendored.
- 2026-12-02 — Edge lines (set by gridlines pass). Main window: text line and box line are both GUTTER (12px) from each window edge — header, URL row, "Salvar em", "Fila", table, footer; the table's row actions centre 15px in from the right. Modals and dialogs: text = box line MODAL_PAD (16px) in; settings controls start at 16 + LABEL_W + 8; nested setting rows indent their label by one checkbox column (20px). Borderless buttons (ghost, icon_button, ×) at an edge put their ink on the text line, so their hover box overhangs by BUTTON_PAD_X (8px). Dropdown menus: group headings and the ✓ column start 8px in, labels 26px in, notes and stars end 8px in. The queue's title column shrinks to 80px so the actions stay inside the 860px minimum window.
- 2026-12-02 — Avançado ships without "Preferir HDR", "Áudio do vídeo/idioma" and "Notificação do Windows" from the boards: no reliable yt-dlp switch for the first two, and the third needs a notification dependency. "Ao terminar" opens the folder instead.

- 2026-12-09 — Website in site/ (static, Cloudflare via Wrangler, files in site/public), inspired by chatterino.com — user's request. Picked A (one-column document) with C's hero: text and download button on the left, a smaller app window on the right; features in a 4-column grid; download table styled like the queue table.
- 2026-12-09 — Site in en/es/pt-BR, following the browser language, with EN/ES/PT tab buttons in the header; English is the no-JS default — same languages as the app.
- 2026-12-09 — Headline "Download videos, natively." / "Descarga videos de forma nativa." / "Baixe vídeos nativamente." — user's line.
- 2026-12-09 — The site reads releases/latest from the GitHub API for direct links and sizes; if the API fails it links to the Releases page instead of showing an error. The primary button follows the detected OS (and ARM when the browser says so); phones get no button, just the table.
- 2026-12-09 — Site reuses the app tokens: site/public/tokens.css is a copy of design/tokens.css, kept equal by tests/site.rs. Headline stays at --text-heading (18px), no new display size.
- 2026-12-09 — Demo mode shows "Videos\downrust" as the save folder so published screenshots don't leak the user's folder.
- 2026-12-09 — Site SEO: one plain HTML page per language (/, /es/, /pt/) with hreflang, JSON-LD SoftwareApplication + visible FAQ, sitemap and robots; EN/ES/PT are links; domain downrust.vicli.dev — user asked for strong SEO on "baixar video youtube"-type searches. tests/site.rs fails CI when a text is missing or still in English.

## Open questions
- UI language: en, es and pt-BR, chosen in Settings (decided 2026-12-02).

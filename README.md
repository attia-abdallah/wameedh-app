# Wameedh

The app of the Wameedh Scientific Club (وميض) at IGEE, University of Boumerdès: workshops, learning space, certificates, media, club pages, operations, people and logistics, for Android, Windows, Linux and the web, in English, Arabic and French.

**Status, 11 Dec 2026:** planning and design are signed off (9 Dec), the build decisions are made (10 and 11 Dec, `docs/decisions/2026-12-10-build-decisions.md`), and building has started.

## Where things are

| Folder | What |
|---|---|
| `docs/your-vision.md` | What the app does: every feature and decision, with dates |
| `docs/screen-map.md` | Every screen (P0.01 to P9.xx) and its states |
| `docs/decisions/` | The decision log (R1 onward), the stack decision, the choices settled before building |
| `docs/design-rules.md` | How screens look and behave, and the checklist every screen passes |
| `docs/states-audit.md`, `docs/error-codes.md` | States per screen, and the app's own error codes |
| `docs/not-yet-tackled.txt` | What is still open, and the steps only abdallah does |
| `docs/design-history/` | What was tried and why it changed |
| `docs/logistics/` | Notes on the old logistics app and its inventory export |
| `identity/` | The visual identity: guide, sheet, tokens, logo, wordmark, copper texture |
| `design/` | The signed-off Figma design: link, exported screens, how the file is organised |
| `local/` | Not in the repo (git-ignored): kept on abdallah's PC only, see `CLAUDE.md` |
| `tools/` | `export-figma.ps1`, which exports the design into `design/screens/` |

Rules for anyone working here (people or AI): `CLAUDE.md`. Antigravity reads `AGENTS.md`, which points to the same rules.

## Stack (decided)

Rust with Tauri 2 and Leptos for Android, Windows, Linux and the web (app.wameedh.tech); Supabase free plan; Google Drive with its API for uploads; Gmail SMTP; Firebase Cloud Messaging; Telegram and Discord. Public site wameedh.tech in Astro on Vercel. Free services only.

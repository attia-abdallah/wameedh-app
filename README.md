# Wameedh

The app of the Wameedh Scientific Club (وميض) at IGEE, University of Boumerdès: workshops, learning space, certificates, media, club pages, operations, people and logistics, for Android, Windows, Linux and the web, in English, Arabic and French.

**Status:** being built, phase by phase, and used by the club at app.wameedh.tech while it grows. `docs/status.md` says what is live and what comes next.

## Where things are

| Folder | What |
|---|---|
| `docs/status.md` | **Start here:** what is live, what is being built, the next step |
| `docs/handbook.md` | How a feature is built, from start to live, and the traps already met |
| `docs/for-abdallah.md` | What waits for abdallah: to try, to check, to decide, ideas |
| `docs/build-ledger.md` | Every Figma frame, and whether it is built and compared |
| `crates/`, `src-tauri/`, `server/`, `supabase/` | The code: the app, its desktop and phone shell, the server functions, the database |
| `docs/your-vision.md` | What the app does: every feature and decision, with dates |
| `docs/screen-map.md` | Every screen (P0.01 to P9.xx) and its states |
| `docs/decisions/` | The decision log (R1 onward), the stack decision, the choices settled before building |
| `docs/design-rules.md` | How screens look and behave, and the checklist every screen passes |
| `docs/states-audit.md`, `docs/error-codes.md` | States per screen, and the app's own error codes |
| `docs/not-yet-tackled.txt` | What is still open, and the steps only abdallah does |
| `docs/design-history/` | What was tried and why it changed |
| `docs/logistics/` | Notes on the old logistics app and its inventory export |
| `identity/` | The visual identity: guide, sheet, tokens, logo, wordmark, copper texture |
| `design/` | The Figma design: its link and how the file is organised (the design itself is only in Figma) |
| `local/` | Not in the repo (git-ignored): kept on abdallah's PC only, see `CLAUDE.md` |
| `tools/` | Checks, photos, the click test, publishing. Each file says at its top how to run it |

Rules for anyone working here (people or AI): `CLAUDE.md`. Antigravity reads `AGENTS.md`, which points to the same rules.

## Stack (decided)

Rust with Tauri 2 and Leptos for Android, Windows, Linux and the web (app.wameedh.tech); Supabase free plan; Google Drive with its API for uploads; Gmail SMTP; Firebase Cloud Messaging; Telegram and Discord. Public site wameedh.tech in Astro on Vercel. Free services only.

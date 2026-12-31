# Build decisions and the build plan (10 and 11 Dec 2026)

The design was signed off on 9 Dec. abdallah made the build decisions on 10 and 11 Dec and approved this plan on 11 Dec: **building starts**. The app is published only when the whole app is done.

abdallah's words, 10 Dec: "the website and the app will be in different repo"; "we use supabase, yes we use postgrest-rs"; "the testing we do locally so just one project in the database is enough"; "for offline do the best"; "we will only publish the app once done so do the plan as u please we will do the whole app"; "the repo will be public". 11 Dec: "i deleted wameedh-workshops it was usless anyways we now work in wameedh directly"; "we will move it to the org later"; "we follow the design we made on figma accurately screen by screen state by state everything everything, and the features you actually try to understand them to build them with the understanding in mind".

## Decisions (10 Dec 2026, abdallah)
| Topic | Decision |
|---|---|
| Repos | The app, database and server live in `wameedh-app` and stay under `attia-abdallah` for now. It moves into the GitHub org **`wameeedh`** later, when abdallah says so. The website isn't designed yet; it gets its own repo later, on the same Supabase backend. |
| Visibility | `wameedh-app` is **public**, so GitHub Actions runs every test and build for free. Before the switch I scan the whole git history for secrets (6 commits). |
| Database | The Supabase project **`wameedh`** (free plan) is the only one. `wameedh-workshops` was deleted (11 Dec, abdallah: useless), so nothing is migrated from v1.3. |
| Google account | **wameedhapp@gmail.com** (created by abdallah 11 Dec) owns the Drive storage and the Google Cloud project for the app's Google APIs. It replaces "a new club Gmail" (R99). |
| Supabase from Rust | `postgrest-rs` for data; Supabase Auth and Realtime through their REST and websocket APIs, wrapped in our own small crate. |
| Testing | No Docker on the PC. Database and permission tests run on GitHub Actions (`supabase start` there). Before launch we develop against the one cloud project. |
| Server | Rust functions on **Vercel** (Hobby, free; Vercel runs Rust functions), in the same Vercel project that serves the web app at app.wameedh.tech, under `/api/*` (same origin, no CORS). |
| Offline | Best effort: everything below under "Offline". |
| Distribution | Android APK, Windows installer, Linux AppImage and .deb on GitHub Releases. The Windows installer is unsigned and accepts the SmartScreen warning. Web on Vercel. The desktop apps update themselves; Android shows a "new version" notice. |
| Builds | All on GitHub Actions (free and unlimited for public repos), nothing heavy on abdallah's PC. |

## Architecture
- **One Leptos interface in client-side mode (CSR)**, compiled to WASM with Trunk. The same bundle is the web app and runs inside Tauri 2 on Android, Windows and Linux. Phone and PC layouts are chosen at runtime from the window size and platform; they are two layouts, never one stretched layout.
- **Styling:** plain CSS. Tokens come from `identity/tokens/tokens.json` through the existing `identity/tokens/gen_tokens.py`, which already writes `wameedh-tokens.css`; its Dart output is dropped. Night and Frostlight are switched with a `data-theme` attribute. Layouts use logical properties so `dir="rtl"` flips them for Arabic. The IBM Plex fonts ship bundled; admin-chosen fonts load by URL (P0.44).
- **Languages:** Fluent `.ftl` files for en, fr and ar, because Fluent handles Arabic's six plural forms. Western digits are forced everywhere.
- **Database (`supabase/`):** SQL migrations, row-level security on every table, and power checks in SQL functions (club-wide and per event; view and edit separate). The audit log is append-only and written by triggers. pgTAP tests try every blocked action as the wrong role (vision 17.5). Scheduled jobs (seat offers, feedback requests, inactivity) run in `pg_cron`; anything that sends something calls Vercel through `pg_net`.
- **Server (`server/`, Vercel Rust functions):** each function checks the Supabase JWT and uses the service key only on the server.
  - `drive/upload-session`: creates a Google Drive resumable upload as the club Gmail. The client uploads straight to Drive, which gets around Vercel's 4.5 MB body limit and handles big videos. Then `drive/complete` records the file id and thumbnail.
  - `push/send`: sends through FCM HTTP v1 (Android) and Web Push with VAPID (web, and iPhone from the home screen).
  - `email/send`: Gmail SMTP with `lettre`, for fallback messages. Auth emails go through Supabase Auth set to use Gmail SMTP.
  - `telegram/webhook` and `discord/interactions`: the bots.
  - `pdf/render`: PDFs for exports and certificates, made with Typst so Arabic is shaped correctly and IBM Plex is embedded. CSV is made on the device.
- **Sign-in:** the Supabase Auth password grant. Logging in with a username or phone goes through a rate-limited SQL function that finds the email first. Sign-up email codes and Forgot password use Supabase Auth codes over Gmail SMTP.
- **Offline:**
  - Reads are cached in IndexedDB. It works the same in the Tauri webview and in the browser, so there is one code path, and screens show cached data first, then refresh.
  - Writes go into an outbox queue. Each write carries a client-made UUID, so replaying it twice does no harm, and the queue replays through RLS when the connection returns.
  - Conflicts are shown to the person, never merged silently.
  - Tickets are Ed25519-signed (`ed25519-dalek`), so the scanner checks them with no connection (vision 17.3).
  - On the web, a service worker caches the app shell.
- **Native bits (Tauri 2 plugins):**
  - barcode-scanner (QR on phone; on the web, `BarcodeDetector` with `rqrr` as fallback)
  - deep-link (notifications and QR links)
  - updater (desktop)
  - notification
  - opener
  - FCM on Android: there is no official plugin, so a small Kotlin plugin in `src-tauri/` gets the token and receives messages. This is the riskiest piece, so it is tested early.
- **Package id** `tech.wameedh.app`.

## How every screen is built (abdallah, 11 Dec: the rule above all others)
The Figma design is built **exactly**: screen by screen, state by state, everything. Nothing is improvised, simplified or "close enough".

**Before building a screen**
1. **Understand the feature, not only the picture.** Read its part of `docs/your-vision.md` and every decision that touches it in `docs/decisions/` (R-numbers, the chosen direction in `before-building.md`). Know who uses it, why, which powers see or edit it, and what happens before and after it. Build with that understanding. Where Figma and the docs seem to disagree, ask abdallah; don't guess.
2. **Read the Figma frames.** List every frame for that screen with `get_metadata`: phone and PC, Night and Frostlight, English, Arabic and French, and every state (full, loading, empty, error, long text, offline, blocked, partial), plus every step and error of every entry point. Take screenshots and `get_design_context` for each, and pull the exact values from the Figma variables (`get_variable_defs`).
3. **Apply the written rules too:**
   - `identity/wameedh-identity-guide.md`
   - `docs/design-rules.md`
   - `docs/screen-map.md`, `docs/states-audit.md`, `docs/error-codes.md`
   - CLAUDE.md's locked decisions (copper only on the trace, no ease-in, view and edit separate, empty fields render nothing, Western digits, flexible editors R78, no obvious copy)
   - the memory notes
   - Motion, keyboard, RTL and accessibility come from the rules even where a frame can't show them.

**After building it**
4. **Compare it to Figma.** Screenshot the built screen in every state, theme, language and layout, and put each next to its Figma frame. Fix every difference in spacing, type, colour, copy, order or alignment before moving on. **Changed 15 Dec (abdallah):** not every variant per screen. English: every state on PC; on phone the main state and every state with its own phone layout (a sheet, a bottom bar, a banner that moves). Arabic: the main state on PC and phone, and every sheet or bottom bar on phone. French once per phase for text that is too long; Frostlight once per phase. Screenshots with `tools/shot.mjs` at the exact size.
5. **Run the checklist:** design-rules.md section 25 and the identity checklist.
6. **Keep a ledger:** `docs/build-ledger.md` lists every Figma frame with its built status, so no screen or state is ever forgotten. A phase is done only when every row of that phase is built and matched.
7. **Changes go to Figma first.** If building shows that a design must change, the change goes into Figma first with abdallah's yes, then the code follows. (No exported copy is kept since 29 Dec: Figma online is the only design.)

## Where things run (all free)
| Piece | Runs on |
|---|---|
| App interface (Rust → WASM) | The person's device: inside Tauri on Android, Windows and Linux; in the browser at app.wameedh.tech |
| Rust server functions | **Vercel Functions**, Hobby plan. Its free allowance (about a million calls and a few hours of CPU a month; I check the exact numbers at setup) is far more than a club needs. Big files go straight to Drive and never pass through Vercel. Vercel runs Rust natively; each function wakes on a request, so there's no server to keep alive. Vercel also serves the web app from the same project. |
| Database, sign-in, realtime, scheduled jobs | Supabase project `wameedh` |
| Files | Google Drive of wameedhapp@gmail.com |
| Builds, tests, releases, keep-awake ping | GitHub Actions on the public repo |

## Data and formats
- **Main database: PostgreSQL** (Supabase). All records live there: people, powers, workshops, tickets and the rest. Row-level security decides who sees what.
- **On the device: IndexedDB.** A cache of what you last saw, plus the outbox of changes waiting to be sent.
- **Files: Google Drive.** The database keeps only the Drive file id, name, size and thumbnail.
- **Ids:** UUID v7, sortable by time and safe to create offline.
- **Dates:** stored in UTC (`timestamptz`) and shown in Algeria time.
- **Between app and server:** JSON over HTTPS.
- **Interface text:** Fluent `.ftl` files.
- **Exports:** PDF (Typst) and CSV with UTF-8 and a BOM, so Excel opens Arabic correctly.
- **Pictures:** kept on Drive as uploaded; thumbnails come from Drive.
- **Tickets:** a QR holding a signed Ed25519 token.

## Google APIs, kept safe
- **Drive API with the `drive.file` scope only:** the app can touch only files it created itself, never the rest of the account.
- **Gmail through SMTP** with an app password, for sending only.
- **Firebase Cloud Messaging** for push.
- One Google Cloud project, owned by wameedhapp@gmail.com.
- Every key, refresh token and password lives only in Vercel and Supabase settings. abdallah pastes them in; they never reach the repo or the app. The app calls our Vercel functions, and the functions call Google after checking the person's sign-in and powers.
- Uploads go straight to Drive through a one-time upload link the function makes, which expires and allows that one file only.

## Files on Google Drive (as decided 6 Dec, R99, R129, R130)
- **Every upload goes to the Drive of wameedhapp@gmail.com** (created 11 Dec): media, application files, scans, certificates and project files. Nothing is stored in Supabase Storage.
- **Sorted into named folders.** The server makes the folders on first use and names the files, for example:
  - `/Workshops/{name}/Applications/{person} - {question}.{ext}`
  - `/Media/{event}/Session-{n}/`
  - `/Certificates/{year}/`
  - `/Logistics/`
  - `/Teams/{team}/`
  The exact tree goes into `docs/decisions/2026-12-11-drive-layout.md` before phase 1.
- **What the database keeps:** the Drive file id, name, size, type, thumbnail and length (for videos) only.
- **Upload limits:** the admin's limits from P5.14 (R130) are checked before upload (F-413), and checked again on the server. A full Drive fails with F-502. P5.14 shows the storage used from the Drive API.
- **Viewing files:** people open files through the app, which checks their powers. They never get raw Drive sharing links, so visibility stays in the app's hands.

## Repo layout (`wameedh-app`)
```
Cargo.toml            workspace
crates/core/          shared types, powers, validation, error codes (docs/error-codes.md)
crates/supa/          postgrest-rs + auth + realtime + offline cache/outbox
crates/ui/            Leptos app: app shell, router, features/<feature>/ (feature-first, features never import each other), i18n/*.ftl, styles/
src-tauri/            Tauri 2 shell, capabilities, Android FCM plugin
server/               Vercel Rust functions (api/*), vercel.json
supabase/             config.toml, migrations/, seed.sql, tests/ (pgTAP)
tools/                export-figma.ps1, gen_tokens.py output wiring, migration script for Ayoub's stock (R149)
.github/workflows/    ci.yml, release.yml, keep-awake.yml
docs/, identity/, design/   unchanged
```

## CI (GitHub Actions)
- **`ci.yml`, on every push and PR:**
  - `cargo fmt --check`, `clippy -D warnings`, `cargo test`
  - the WASM build
  - `supabase start` + migrations + pgTAP tests
  - a guard script for the design rules: no copper outside the trace, no ease-in, no hard-coded colours, no uppercase labels
  - golden screenshots of key screens (Playwright on the web build), added from phase 0
- **`release.yml`, on a `v*` tag:**
  - `tauri-action` builds the Windows NSIS installer, the Linux AppImage and .deb, and the signed Android APK, and attaches them to a GitHub Release with the updater manifest
  - the web build deploys to Vercel with `vercel deploy --prebuilt` and a Vercel token, so it doesn't depend on Vercel's Git integration for org repos
- **`keep-awake.yml`:** a scheduled ping so the free Supabase project doesn't pause.

## Steps only abdallah does (I give exact clicks, they paste secrets)
1. Make `wameedh-app` public after my history scan passes. Moving it into the org `wameeedh` comes later; the CI and Vercel setup don't depend on where the repo lives.
2. From the Supabase project `wameedh`, paste the URL, anon key and service key into Vercel env and GitHub secrets.
3. Log in to Vercel, create a Vercel token for GitHub secrets, and add the DNS record for app.wameedh.tech.
4. Android signing keystore: run one command I give, keep a backup, and paste it as a base64 GitHub secret. Same for the Tauri updater key.
5. ~~Create wameedhapp@gmail.com~~ (done 11 Dec). On that account, create a Google Cloud project and OAuth client with the `drive.file` scope. The refresh token goes into Vercel env. A Gmail app password for SMTP goes into Supabase Auth and Vercel.
6. Firebase: add the Android app `tech.wameedh.app` to the existing project and put the service account JSON into Vercel env. VAPID keys go into Vercel env.
7. Telegram bot (BotFather) and Discord app, when phase 2 needs them.

## Order of work
1. **Write down the decisions:**
   - new `docs/decisions/2026-12-10-build-decisions.md`
   - update `before-building.md` (building starts), `CLAUDE.md` (repo public in the org, code layout, "no code yet" removed), `AGENTS.md` (code rules for Antigravity), `README.md`, and `docs/your-vision.md` sections 1, 17 and 19
   - update memory
2. **Secrets scan** of the git history (`gitleaks` in CI, plus a manual check of `docs/` and `design/`). Then abdallah does steps 1 to 3.
3. **Scaffold:**
   - workspace, an empty Leptos shell with tokens, themes, RTL and the three languages
   - Tauri shell on Windows, Linux and Android
   - a server hello function
   - `supabase/` with the first migration
   - CI and release workflows
   - A first `v0.0.1` pre-release proves the APK installs on the S24+, the desktop builds start, and app.wameedh.tech loads.
4. **Spike the risky pieces early:**
   - FCM on Android through the Kotlin plugin
   - a Drive resumable upload of a large video
   - Arabic PDF through Typst
   - offline scan and replay
5. **Phases 0 → 9** in the vision order (section 19), screen by screen, **except phase 6 (Club and projects), built last, after phase 9** (abdallah, 16 Dec: "let the phase 6 for the most later"; nothing in phases 7 to 9 needs it). So: 0, 1, 2, 3, 4, 5, 7, 8, 9, 6. **Changed 21 Dec (abdallah: do the phases that can come before phase 2 first, phase 2 still before phase 6): 0, 1, 5, 7, 9, 2, 3, 4, 8, 6.** Phases 5, 7 and 9 only need phase 0; 3, 4 and 8 need phase 2. P2.14 Inbox is built with phase 7, whose tickets and meetings arrive there. Each screen follows "How every screen is built" above, and its rows in `docs/build-ledger.md` are filled from the Figma file before the phase starts. Each phase ends with abdallah's sign-off on a pre-release build. **Started on 31 Dec** (abdallah: "Build phase 6"), with its order in `docs/status.md`.
6. **Launch:**
   - migrate Ayoub's stock (R149), then delete his SSH key
   - publish `v1.0.0`

## Verification
- CI green on every push: Rust tests, WASM build, pgTAP RLS tests, design-rule guard, golden screenshots.
- Each pre-release:
  - abdallah installs the APK on the S24+, runs the Windows installer, opens app.wameedh.tech on a phone browser
  - I check the screens against Figma (`mcp__figma__get_screenshot` side by side) and the design-rules.md section 25 checklist
  - offline: airplane mode, scan tickets, make changes, reconnect, and confirm the changes replay once
  - permissions: pgTAP plus a manual check as a member without the power (the section is hidden or shows the blocked state)

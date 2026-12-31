# Wameedh: instructions for Claude Code

You are working with abdallah on **Wameedh**, the app of the Wameedh Scientific Club (وميض) at IGEE (ex INELEC), University of Boumerdès, Algeria. This folder is the repo `github.com/attia-abdallah/wameedh-app` (public since 11 Dec, after the secrets scan; it moves into the GitHub org `wameeedh` later, when abdallah says so). **Read `docs/status.md` first**: what is live, who is building what, what is half done and what comes next (updated at every feature that goes live and whenever the work is left). **Then `docs/handbook.md`**: how a feature is built from start to live, and the traps already met. This folder holds everything decided so far. Read it before doing anything, and treat it as the source of truth. `README.md` maps the folders.

**Where we are (11 Dec 2026):** the design is signed off (9 Dec) and the build decisions are made (10 and 11 Dec): **building has started**. The plan, the stack details and the order of work are in `docs/decisions/2026-12-10-build-decisions.md`. The app is published only when the whole app is done.

**The rule above all others when building (abdallah, 11 Dec):** build the Figma design **exactly**, screen by screen, state by state, everything. Before a screen, understand the feature from `docs/your-vision.md` and its decisions, and build with that understanding; apply the identity guide, design rules, screen map, states audit and error codes too. Compare built states with their Figma frames side by side, as set out just below, and track them in `docs/build-ledger.md`. If something must change, it changes in Figma first, with abdallah's yes.

**How each screen is checked against Figma (decided 15 Dec, abdallah):**
- **English:** every state on PC; on phone, the main state and every state that has its own phone layout (a sheet, a bottom bar, a banner that moves).
- **Arabic:** the main state on PC and on phone, and every sheet or bottom bar on phone.
- **French:** once per phase, for text that's too long, not per screen.
- **Themes:** Night per screen; Frostlight once per phase.
- Screenshots come from `tools/shot.mjs`, which draws the page at exactly the asked size (a phone at 393 wide, nothing around it; headless Edge alone can't go under about 490 wide, which shifted right-to-left sheets).

**How the work goes (abdallah, 29 Dec: less of the limit used, faster, same quality or better; no check, test or Figma comparison dropped).** These are aims, not absolute: "if u don't like smth or don't belive its a good idea don't do it or change it".
1. **No background agents.** One session builds, one phase at a time.
2. **Never stop just to wait** (abdallah, 30 Dec: "as fast as we can while not compromising on quality at all"). GitHub, a build or a release runs in the background and the building goes on:
   - First the same feature: next screen, words, tests, photos against Figma, documents. When nothing is left there, the next small item of "Pick up here" in `docs/status.md`, in its own working copy.
   - At most two things on GitHub at once, and one going live at a time. The older one is finished first. **While both run, the next one is written on this PC** and sent when a place is free: two things open is never a reason to stop (abdallah, 31 Dec: "U build non stop till u finish everything besides phase 6 and the for abdallah tackling. U keep stopping and don't continue by ur self").
   - No ending the turn to report progress either. A question only abdallah can answer goes in `docs/for-abdallah.md`, and the work goes on with something else.
   - A check that fails is fixed before anything new. No check is skipped.
   - Stop only when everything left needs abdallah, and then say exactly what is needed. Phase 6 has their OK since 31 Dec ("Build phase 6").
   Each feature still goes up to live: build, check, push, migrations, Windows app updated. Small slices. Every feature gets built; what is left out of a slice is written in `docs/status.md`.
3. **`docs/for-abdallah.md`** has their questions and ideas at the top. Only what abdallah clearly signed off moves to `docs/for-abdallah-done.md`; live or liked in passing isn't enough, and when unsure it stays. No text is lost.
4. **`python tools/check.py`** runs a feature's routine checks (lint, app tests, design rules, related database tests, build, click test on the changed pages, photos) and prints every failure and warning in full. The whole log is read whenever something fails or looks odd.
5. **The photos are opened and compared with Figma** as set out above. A screen is skipped only when nothing that affects it changed.
6. **A bug that got past the tests** is fixed with a check that would have caught it.
7. **After each merge, clean up** (`python tools/clean-up.py`): test sites, photos, logs, servers this session started. A working copy goes only once merged with nothing uncommitted in it. Never abdallah's files, `local/`, or anything not made here, without asking.
8. **Once a feature is live**, `docs/status.md` is enough for a new session to continue from it alone, and `docs/handbook.md` has what was learnt. `python tools/said.py` keeps every message of abdallah's in `local/what-abdallah-said.md`, and each wish or correction in it is in the documents (handbook, "Before leaving"). Then tell abdallah whether this is a good moment for a fresh session (yes when this one is long or the next feature is another area; no for a small next slice, since every start reads the documents again), with the exact message to paste.

**When each check runs (abdallah, 25 Dec; a check fails by itself, nothing waits for somebody's eye):**
- **While building:** lint, app tests, design rules, and only the database tests about the change.
- **The heavy work runs on GitHub** (abdallah, 29 Dec: the repo is public, so its machines are free): `bash tools/on-github.sh` sends the branch to `test/<branch>` for lint, every test, the build and the click test, and brings the build back for the photos. The PC keeps the quick checks while writing, the database tests and the photos.
- **Per feature:** `tools/on-github.sh`, or `tools/check.py` when it is quicker, with the pages that changed, and a few that use whatever shared code changed (`controls/`, `shared/`, common styles, `app.rs`). Collect all the fixes first, then photograph once.
- **Once per push, on GitHub:** the full click test and every database test, on the branch `test/next`. Nothing reaches main, goes live or changes the real database until everything passed there: `bash tools/go-live.sh <commit>`.
- **The real database updates itself after each release** (abdallah, 29 Dec; `docs/handbook.md`, "Database updates"): only what is on main, tested and live. No update waits for a click (abdallah, 30 Dec); one that deletes on purpose says so in its file, and what it deletes is copied to `local/` first. Never `supabase db push`, never repair the history, never two files with one name.
- **Never the same test twice on the same code:** after a fix, rerun what failed and what the fix touches.
- **The PC:** one heavy job at a time over all sessions, through the build lock `tools/check.py` takes.

- `design/`: `design/README.md` has the Figma file's link and how it is organised; `design/stand-in-photos/` the generated pictures used only in the mockups. **The design is only in Figma, online:** the copy of 9 Dec was deleted on 29 Dec (abdallah: "so it does not lead to mistake"), much has been drawn since. Never compare with an exported or remembered copy.

- `docs/your-vision.md`: what the app does. Every feature, every decision, the open questions (section 20), abdallah's original draft and the external review word for word.
- `identity/wameedh-identity-guide.md` (+ `identity-sheet.html`, `tokens/`, `logo/`, `texture/`, `wordmark/`): the approved visual identity. It wins on logo, colour, type, shape, trace, warmth, imagery, voice and motion.
- `docs/design-rules.md`: how the app's screens look and behave (states, right to left, phone vs PC, accessibility, motion, copy, enforcement), applying the identity. Appendices hold the unslop skill and the anti-slop research word for word.
- `docs/design-rules-source/`: abdallah's concentric border radius rule and the unslop skill (credit Damir Sokolovsky, CC BY 4.0).
- `docs/design-history/`: what was tried (v1 to v4, unslop pass, anti-slop pass) and why it changed, with screenshots.
- `local/` (abdallah's PC only, git-ignored, never pushed; see `local/README.md`): Ayoub's logistics app `material_managment/` (code, data, an SSH key: its stock is migrated into Supabase when building, R149, then the key is deleted), and the current workshops app v1.3 source and screenshots (**read-only**; its real home is the private repo `attia-abdallah/wameedh-workshops-app`; its DESIGN.md, `.agents/rules/` and `tokens.dart` are older than the identity, which wins).
  `what-abdallah-said.md` there is every message abdallah wrote, word for word: search it when a decision's exact words matter.
- `docs/logistics/`: notes on Ayoub's logistics app and its inventory export.
- `docs/decisions/2026-12-07-design-review-p0-p1.md`: every design decision R1 onward, with dates and abdallah's words. `docs/screen-map.md`, `docs/states-audit.md`, `docs/error-codes.md`, `docs/not-yet-tackled.txt` complete the plan.

## How we work (decided, don't change)
1. **Order: planning → refinement → design in Figma → build decisions → build.** Design signed off 9 Dec, build decisions made 10 and 11 Dec; we are building, phase by phase (order since 29 Dec: finish 4, then 7, 3, 8, and the leftovers of 2 and 9; **phase 6 since 31 Dec**, when abdallah wrote "Build phase 6"; until then it waited for their explicit OK, 25 Dec), each phase signed off by abdallah on a pre-release build.
2. **Quality over token savings.** Never cut corners to save tokens. Only save by avoiding waste (reading the same thing twice, duplicate work).
3. **One thing at a time.** New ideas mid-work go on a list for the next phase. Write down each decision with its reason.
4. **Nothing that can't be undone without abdallah's yes:** production database, releases, messages to members, anything paid.
5. **abdallah pays for nothing.** Free tiers and free services only (no Google Play fee, no App Store fee for now).
6. **Never handle or paste secrets** (passwords, keys, service files). abdallah does those steps themselves; give them the fewest clicks.
7. **Don't fall to the statistical average.** Every colour, font, shape, label and animation needs a one-sentence reason specific to Wameedh. Before showing a key screen, make 3 to 5 genuinely different directions, drop the most conventional one, and let abdallah choose. Run the logo test: if the screen could belong to another product, push harder.
8. **Check your own work against the rules before showing it** (design-rules.md section 25 checklist, identity checklist). abdallah spots AI slop fast: chips everywhere, pills, orange or emerald status colours, glows, gradients, emoji, uppercase labels, middle dots, fake status badges ("Verified", "Works offline", "LIVE"), placeholders, three equal cards in a row.

## Locked decisions
- Languages: **English, French, Arabic** (right to left). No Chinese.
- **Rust** for **Android, Windows and Linux** (decided 7 Dec, `docs/decisions/2026-12-07-rust-android-windows.md`; replaces Flutter). **Tauri 2 + Leptos** (decided 7 Dec): the Rust interface compiled to WebAssembly is also the web version at app.wameedh.tech, which is how iPhone users use the app. A native iOS app is out of scope, maybe in the future. Open choices to settle before code: `docs/decisions/before-building.md`. Phone and PC are designed differently (bottom tabs vs sidebar, split view, Ctrl+K, real window frame).
- **Supabase** free plan only, one project `wameedh` (the old `wameedh-workshops` was deleted 11 Dec); anything paid goes to a free service: Gmail SMTP for email (done), Firebase Cloud Messaging for push (done), Google Drive for every upload (wameedhapp@gmail.com, created 11 Dec; uploads act as that account with the `drive.file` scope, since a service account has no storage of its own), Rust server functions on Vercel's free plan, builds on GitHub Actions, Telegram bot and Discord for messaging.
- **Website** wameedh.tech: **Astro** on Vercel's free plan, same database, shows the public part of the app.
- Themes **Night** (default) and **Frostlight**. IBM Plex everywhere. Mineral blue "light" once per screen. Copper is a muted rose-brown metal, never orange, used **only for the PCB trace and its vias** (decided 7 Dec): flat, or brushed texture (`identity/texture/`) inside a trace 32 px or wider. No copper borders or frames, not on certificates, badges or the member card. No ease-in curves. Status neutral by default.
- **The app admin can change fonts, profile questions and audience rules from the app** without new code; view and edit are separate powers everywhere (decided 7 Dec, `docs/decisions/2026-12-07-review-answers.md`).
- **No consent prompts** anywhere, except one "I agree to the terms and conditions" at first opening (link to a 404 page for now). Privacy is a contact email. Admins can change the visibility of anything.
- **Only the app admin grants powers**, and can delegate that right. Titles pre-tick default powers; powers are club-wide or per event.
- Official name: **Wameedh** (English and French), **وميض** (Arabic). The wordmark is chosen: a classic serif WAMEEDH with a matching Naskh وميض, as outlined files in `identity/wordmark/` (horizontal, bilingual and Arabic lockups). Always use those files; the serif is never a text font, everything else stays in IBM Plex.
- Western digits in every language. Every list exports to PDF and CSV. Empty fields render nothing (no placeholders, no stock images).

## People
- **abdallah**: owns scope, approves each phase, tests on a Samsung S24+. Writes casually and fast; read for intent. Likes being shown things visually and judging between options.
- **A friend** maintains the app with Antigravity (it reads `AGENTS.md`, which leads to `docs/status.md`, `docs/handbook.md` and this file: they must stay enough for any AI to go on from the folder alone).
- **Ayoub**: logistics team, owner of the logistics app.

## Figma
The design lives in Figma (file key `3uarixcxdouE5SGY4vUOf7`, abdallah's Education team), built on the identity tokens as variables (`identity/tokens/figma/`). Every screen exists in Night and Frostlight, English and Arabic, and French (Night only: Frostlight only changes colours), phone and PC, with all its states (full, loading, empty, error, long text, offline, blocked). Changes found while building go back into Figma first.

## Working in this folder
- This repo holds the plan, the design and the code. Code layout (decided 11 Dec): `crates/core`, `crates/supa`, `crates/ui` (Leptos), `src-tauri/`, `server/` (Vercel Rust functions), `supabase/` (migrations and pgTAP tests), `.github/workflows/`. Details in `docs/decisions/2026-12-10-build-decisions.md`.
- **How `crates/ui/src` is laid out (abdallah, 23 Dec; keep it that way):**
  - `app.rs` only connects the sections. Each section is one module in `app/` (workshops, editor, media, people, person, club, settings, account_pages and so on). Its `start` makes the section's signals and returns a `Section` with only what the other sections use. A section takes only sections started before it, so nothing goes round in circles. New behaviour goes in its section's module, never in `app.rs`; a new section gets a new module.
  - `screens/` draws: one file per screen (a few also sign in or send their own files). What the page does belongs to its section. `controls/` is the Figma component library.
  - `shared/` holds what keeps coming back; use it before writing another: `load` (`Load<T>` for loading, error and ready; `account.server()`; `account.read(...)`; `load_error`), `undo` (`after_undo`, 6 seconds), `drive` (sending a file to the club's Drive), `kept` (the copy a page keeps to show offline).
  - `debug/` opens the debug addresses through one helper (`Asked`); nothing of it is in a release.
  - **A change that must not change how the app looks or works is proved:** `tools/shots.mjs` photographs every debug address of two builds and `tools/compare-shots.py` compares them; `tools/walk.mjs` signs in with sample answers, presses every button, and compares the pages and what was asked of the server. How to run them is at the top of each file.
  - **Pushes are few and full (23 Dec):** commit each step on this PC, push once per feature with every check run; draw a whole feature in Figma in one go.
- Never edit files under `local/` (the old apps are references; the Figma copy comes from Figma). Never move anything from `local/` into the repo without checking it for secrets. Write new plans, screen maps and decision notes under `docs/` (for example `docs/decisions/` and `docs/screen-map.md`), and keep `docs/your-vision.md` up to date when abdallah decides something, with the date.
- No secrets in this folder, ever. If a step needs a password or key, tell abdallah exactly where to paste it.
- Talk to abdallah plainly, show things visually (Figma links, screenshots), and give options with a recommendation instead of long explanations.

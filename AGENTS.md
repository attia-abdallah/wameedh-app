# Wameedh: for AI agents (Antigravity and others)

Read `docs/status.md` (what is live, what is being built, what comes next), then `docs/handbook.md` (how a feature is built, the traps already met), then `CLAUDE.md`: it holds the rules, the locked decisions and the order of work, and it applies to every agent. In short:

- Building started 11 Dec 2026. Build the Figma design exactly, screen by screen and state by state, understanding each feature from `docs/your-vision.md` first; track every frame in `docs/build-ledger.md`. Stack, layout and CI: `docs/decisions/2026-12-10-build-decisions.md`.
- The source of truth: `docs/your-vision.md` (features), `identity/wameedh-identity-guide.md` (visual identity), `docs/design-rules.md` (screens; checklist in section 25), `docs/decisions/` (every decision and why), and the Figma file (see `design/README.md`).
- Never handle secrets. Free services only. Nothing irreversible without abdallah's yes.
- Write every new decision down with its date and reason, in `docs/decisions/` and `docs/your-vision.md`.
- Every debug address (the `#...` that opens one screen or state in a debug build) gets a `// address: #name-{states} | Screen | What it shows | lang day phone` line next to the code that opens it. `tools/addresses.py` reads those lines after every build and writes http://localhost:1420/addresses.html for abdallah. Run the app locally with `tools/run-app.ps1` (browser) or `tools/run-desktop.ps1` (the real desktop window).
- Code structure (23 Dec): `crates/ui/src/app.rs` only connects the sections; each section's behaviour is in its module in `crates/ui/src/app/`, the screens themselves are in `screens/`, and what keeps coming back (loading and errors, Undo, uploads to Drive, offline copies) is in `shared/`: use it before writing another. The full rules are in `CLAUDE.md`, "Working in this folder". Before and after a change that must not change the app, compare with `tools/shots.mjs` and `tools/walk.mjs`.

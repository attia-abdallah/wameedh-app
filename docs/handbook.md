# Handbook: how Wameedh is built, for any AI session

What was learnt while building and isn't visible in the code. CLAUDE.md has the rules, `docs/status.md` where the work stands; this says how to do it the same way every time. **When something surprises you, or a bug costs you time, add a line here in the same commit** (and take out what stopped being true).

## Starting a session
0. Be on the newest code: `git fetch`, then compare `origin/main` with the branch `docs/status.md` names under "Pick up here". The main folder follows main after each push; unfinished work is in `.claude/worktrees/`.
1. `docs/status.md`: what is live, what is being built, the very next step.
2. This file.
3. Only what the feature needs: its rows in `docs/screen-map.md`, `docs/states-audit.md` and `docs/build-ledger.md` (its frames), its part of `docs/your-vision.md` with the decisions it names, and the table "To decide" of `docs/for-abdallah.md`. `docs/design-rules.md`: sections 9, 18 and 25 always, the others when the feature touches them.
4. Two finished screens near yours: their code and their photos. New screens must look as if the same hand made them.

Search the long files (`grep -n`), don't read them whole: for-abdallah, the ledger and the vision are over a thousand lines each.

## One feature, from start to live
1. Understand it (vision, decisions), list its frames and states, get its frames as pictures into `target/fig/<phase>/`.
2. What Figma lacks is drawn there first, the whole feature in one go, with a reason for each change.
3. Database (migration and pgTAP test), then `crates/supa`, then the screen, then its section, words in three languages, css, debug addresses, a sample answer and a page in `tools/walk.mjs`, the ledger rows.
4. While writing: `python tools/check.py --only fmt,rules,spaces,db,lint --db <words>`. Then commit and `bash tools/on-github.sh` in the background: GitHub's free machines do the build, every test and the full click test, and the build comes back for the photos (`tools/check.py --no-build --only photos --photos "<regex>"`). All of it on this PC instead: `python tools/check.py --db <words> --pages <places> --photos "<regex>" [--server]`. Read every line it prints; read the whole log when a step fails or looks odd. After a fix: `--only <steps>` for what failed and what the fix touches.
5. Open the contact sheets, and compare with Figma as CLAUDE.md says (which states, which languages). At full size where something looks off. A screen is skipped only when nothing that affects it changed.
6. Commit; `bash tools/go-live.sh <commit>` in the background (test/next, then main, then the release).
7. Its migrations on the real database, in order, one at a time, exactly as committed (`git show origin/main:<path> | tr -d '\r'`). Then `python tools/db-tests.py --live` prints a short query: run on the real one, no row means every function is the tested one (comments and spacing don't count, since some older ones went in without their comments). A row names a group: `--live <group>` names its functions. Count what matters (loans, items, members) before and after.
8. `python tools/update-desktop.py`, so the icon on the desktop opens the new version.
9. `docs/status.md`, `docs/for-abdallah.md` (To try, To check, decisions, ideas), the ledger; `python tools/clean-up.py`.

## The code
- `crates/core` what needs no screen; `crates/supa` talks to the server; `crates/ui` the app; `server/` Rust functions on Vercel (its own workspace; `server/words` is shared with the app, `server/draw` draws certificates).
- A section (`app/<name>.rs`) has `start(nav, ...) -> Section`; `Screen::new(move |phone| ...into_any())`. A page needs: a `Route` or a place in its parent, a `Place` in `addresses.rs` (at, path, needs an account, tests), `app/places.rs` (here, open), and for a page of Manage its row there.
- Reading: `account.server()` then the call, `Load<T>`, `load_error`, `shared/kept` for offline (key `wameedh.<what>.{me}...`). Before showing an answer, check that the account and the page are still the same ones.
- Reuse before writing: `ListRow`, `ListCard`, `SectionHeader`, `Sheet`, `ChoiceMenu`, `ChoiceGroup`, `StateBlock`, `Inspector`, `PanelClose`, `PersonSearch` with `app/finder.rs`, `ExportForm` with `export_list`, `own_field`, `undo`, `drive`, `RichText` and its reader for long text.
- Views of one page are words 24 apart, the shown one in Ink over a 2 px line (`.views`, `.view`). Secondary actions behind one ⋯. Every page, step and menu has a way back.
- Words: all three languages in the same commit. French says "tu" and avoids gendered forms; Arabic needs every plural form. Never explain the obvious.
- `// address:` line beside each debug address; a state's name has no hyphen.

## Traps, each one met
- **Leptos:** what runs later (a timer, a frame, an answer) uses `try_get_untracked().flatten()`, `try_set`, `try_run`: the page may be gone. A `Callback` made inside a list dies when the list is drawn again; pass a `Box<dyn FnOnce>` for what follows a save. Never `.track()` a `Memo` that may not have been read: `let _ = memo.get();` (that was the certificate page loading for ever). Two effects that follow each other set only when the value differs, or the page freezes.
- **Vercel builds with Rust 1.92:** in `server/`, nothing newer. CI checks it.
- **Clippy** without `--all-targets` doesn't compile tests; a new field in a struct breaks samples in tests.
- **SQL:** `set search_path = ''` and `security definer`; revoke then grant; `#variable_conflict use_column` when an argument has a column's name; errors 42501 (A403), P0002 (W404), 23505 (D409), 22023. `service_role` has no right on a table unless a migration gives it: online tests give it everything by default, so revoke first, then grant. To change a big function, replace a piece of its text and raise an exception when the piece isn't found. Nothing of the club's is deleted with an account.
- **Line endings:** some files are CRLF. `python tools/line-endings.py <files>` before a commit, or the whole file shows as changed.
- **`trunk build`** needs `--config` with a Windows path in a working copy; `tools/check.py` does it.
- **Don't edit `crates/` or styles while that working copy compiles.** Docs and SQL are fine.
- **The PC** has 16 GB, shared with abdallah's programs: one heavy job at a time (the lock in `tools/check.py`), 4 compile jobs, 2 to 4 browsers.
- **Bash on Windows:** no `/tmp` paths inside programs; `git grep` options before the pattern; never a command that waits for typing.
- **Real borrowers' names, emails and phones never enter the repo**, which is public. Samples use Figma's people.
- gitleaks reads the whole history: a checked false alarm goes in `.gitleaksignore`.

## Figma
- File `3uarixcxdouE5SGY4vUOf7`. Pages: 7:80 components, 7:81 patterns, 7:84 P0, 7:85 P1, 7:86 P2, 7:87 P3, 7:88 P4, 7:89 P5, 7:90 P6, 7:91 P7, 7:92 P8, 76:202 P9.
- Fonts load unreliably: load all of them first, trying up to 20 times 1.5 s apart. Switch page once per call. Texts of a fresh copy are only found in the next call. Latin text inside Arabic frames needs IBM Plex Sans set on its range.
- `get_screenshot` gives an address that lives shortly: download it at once.
- Shared components and variables change only with abdallah's yes.

- **Which size:** phones 384 to 393 wide (abdallah's S24+), PC 1280. New frames need Night and Frostlight, English and Arabic, and French in Night only.
- **Scripts kept inside the file**, as text on the page "3 Flow map" in the hidden holder "Flow map data" (read `.characters`, run it): phone to PC `453:197`, PC to phone `455:197`, English to Arabic words `36:202`, to French `462:197`, spacing `465:197`, a check of a page `467:97461`, French copies `470:197` then `471:143690`, `471:782608`, `472:197`. Ids of everything else: `docs/decisions/figma-state.json`. Search one page or section at a time; a whole page runs out of time.
- **Without Figma's connection:** `design/figma/Wameedh app.fig` and `design/screens/` are the design of 9 Dec. Frames drawn since are only in the file online; the ledger names each. Then say what can't be compared instead of guessing.

## What abdallah expects, beyond the rules
- **Show, don't explain.** Short plain words, a picture or what to press. Options come with a recommendation. A page made only to show finished work is waste: Figma is where the design is looked at; pictures side by side only when there is a choice to make.
- **Decide and go on.** A question is written in `docs/for-abdallah.md`, "To decide", with the choice made meanwhile and why; the work doesn't wait. An idea said mid-work goes into "Your ideas" there, in abdallah's own words, and is built after the plan.
- **Database changes** have a standing yes until the plan is finished (14 Dec), once every test passed on that commit. Secrets, sign-ins, anything paid, and phase 6 don't.
- **Arabic is a true mirror:** the order of elements, switches, drawings and arrows start from the right. The logo files are never turned.
- **Nobody is treated as stupid:** no line that says what is obvious, required fields marked with `*`, few boxes and headings. A section somebody has no power for isn't there at all; one they may use but that is empty says so.
- **Every editor is flexible:** only the name is required, every other row can go, "Add" ends the list, an empty one shows nothing.
- **Every way in has all its states:** the same form opened from two places has its steps, loading, errors and success in both. Each error has a code of its own (`docs/error-codes.md`).
- **Powers come from the database's catalogue** (`public.powers`), never from a list in the code. wameedhapp@gmail.com is the app admin and sees everything.
- **The week** runs Saturday to Thursday; only Friday is the weekend.
- An idea shown as a screenshot is taken for its idea, never for its style.

## What a session needs besides this folder
- **On this PC:** Rust, trunk, Node, Python, `gh` signed in, Edge for the photos, and `C:/Users/<name>/wameedh-database` for the database tests (made as `tools/db-tests.py` says). Without them, GitHub runs everything (`tools/on-github.sh`).
- **Connections:** Figma (drawing), Supabase (applying migrations), both signed in by abdallah. Without Supabase's, stop before the migrations and say which wait: a page that needs one shows errors until it is applied.

## When a bug gets through
Fix it, then add the check that would have caught it, in the same commit: a line in `tools/walk.mjs` (what a page must never do), a database test, a unit test, a design rule. Note it in for-abdallah with its cause.

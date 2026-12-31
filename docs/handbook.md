# Handbook: how Wameedh is built, for any AI session

What was learnt while building and isn't visible in the code. CLAUDE.md has the rules, `docs/status.md` where the work stands; this says how to do it the same way every time. **When something surprises you, or a bug costs you time, add a line here in the same commit** (and take out what stopped being true).

## Starting a session
0. Be on the newest code: `git fetch`, then compare `origin/main` with the branch `docs/status.md` names under "Pick up here", if it names one. The main folder follows main after each push; unfinished work is in `.claude/worktrees/`.
1. `docs/status.md`: what is live, what is being built, the very next step.
2. This file.
3. Only what the feature needs: its rows in `docs/screen-map.md`, `docs/states-audit.md` and `docs/build-ledger.md` (its frames), its part of `docs/your-vision.md` with the decisions it names, and the table "To decide" of `docs/for-abdallah.md`. `docs/design-rules.md`: sections 9, 18 and 25 always, the others when the feature touches them.
4. Two finished screens near yours: their code and their photos. New screens must look as if the same hand made them.

Search the long files (`grep -n`), don't read them whole: for-abdallah, the ledger and the vision are over a thousand lines each.

## One feature, from start to live
1. Understand it (vision, decisions), list its frames and states, get its frames as pictures into `target/fig/<phase>/`.
2. What Figma lacks is drawn there first, the whole feature in one go, with a reason for each change.
3. Database (migration and pgTAP test), then `crates/supa`, then the screen, then its section, words in three languages, css, debug addresses, a sample answer (for every new `public.*` function the app calls, `null` for one that gives nothing back) and a page in `tools/walk.mjs`, the ledger rows.
4. While writing: `python tools/check.py --only fmt,rules,spaces,db,lint --db <words>`. Then commit and `bash tools/on-github.sh` in the background: GitHub's free machines do the build, every test and the full click test, and the build comes back for the photos (`tools/check.py --no-build --only photos --photos "<regex>"`). All of it on this PC instead: `python tools/check.py --db <words> --pages <places> --photos "<regex>" [--server]`. Read every line it prints; read the whole log when a step fails or looks odd. After a fix: `--only <steps>` for what failed and what the fix touches.
   Once per phase, French and Frostlight: `WAMEEDH_AS=fr,day node tools/shots.mjs <site> <folder> '<addresses>'`; it names the texts that are cut at the end, and the pictures are looked at as well.
   Every run of `shots.mjs` also names, on PC, what a panel's cross lies on and the buttons, fields and cards crushed in a low window, and on every size a button that leaves the page at its sides anything drawn over a bar that stays in place, a row of tabs squeezed, a word broken in two, and on Arabic pages an English sentence with its full stop at the wrong end ("covered, crushed or outside"), and ends as a failure then. A page named "frozen" in a long run is asked again alone: with other work on the PC it can only have been late (30 Dec, five paper pages).
5. Open the contact sheets, and compare with Figma as CLAUDE.md says (which states, which languages). At full size where something looks off. A screen is skipped only when nothing that affects it changed.
6. Commit; `bash tools/go-live.sh <commit>` in the background (test/next, then main, then the release).
7. The real database follows by itself ("Database updates" below); go-live prints its one line. Read what it says when it stops.
8. `python tools/update-desktop.py`, so the icon on the desktop opens the new version.
9. `docs/status.md`, `docs/for-abdallah.md` (To try, To check, decisions, ideas), the ledger; `python tools/clean-up.py`; then "Before leaving" below.

## While something runs (abdallah, 30 Dec)
Never end the turn only to wait: the rule is in `CLAUDE.md`, "How the work goes", 2. How to do it well:
- `tools/on-github.sh` and `tools/go-live.sh` run in the background and say when they are done. Look at a run only when its result decides the next step. Never pipe them through `tail` or `cut`: nothing shows until the end and a failure ends as a success (30 Dec). Clippy has lints a plain `cargo check` doesn't show, such as a big enum variant: read GitHub's "Format and lints" before going live.
- **A new commit on a branch that is being tested cancels its test.** Commit what comes next on this PC and send it once, when the first result is in and its failures are fixed.
- **The second item** gets its own working copy from the newest `origin/main` (`git worktree add .claude/worktrees/<name> -b <name> origin/main`), and is chosen so that it touches other files. When the first one is live, the second takes in the new main before its own test.
- **A third is written here, not sent** (abdallah, 31 Dec): on a branch from the second one, its Figma, code and words, until a place is free on GitHub. Never stop because two are open.
- **Two on GitHub is the limit, on purpose:** each thing that goes live makes the others take in main and be tested again, and GitHub's machines are shared by all runs. A third makes all of them later.
- **On this PC, one heavy job at a time**, as before: writing, words, documents, Figma and the database tests go well beside a build.
- **How long things take** (30 Dec, measured): the checks on GitHub 11 to 14 minutes when nothing else runs there, longer when two branches share the machines; the release under 1 minute, since it takes the web build and the server functions that were tested (it was 27 minutes).
- **When a result comes in:** what failed first, then what waits to go live, then the new work.
- **Before stopping,** go through "Pick up here": is there really nothing that can go on without abdallah? If so, say what is needed from them, with the exact clicks.

## The code
- `crates/core` what needs no screen; `crates/supa` talks to the server; `crates/ui` the app; `server/` Rust functions on Vercel (its own workspace; `server/words` is shared with the app, `server/draw` draws certificates).
- A section (`app/<name>.rs`) has `start(nav, ...) -> Section`; `Screen::new(move |phone| ...into_any())`. A page needs: a `Route` or a place in its parent, a `Place` in `addresses.rs` (at, path, needs an account, tests), `app/places.rs` (here, open), and for a page of Manage its row there.
- Reading: `account.server()` then the call, `Load<T>`, `load_error`, `shared/kept` for offline (key `wameedh.<what>.{me}...`). Before showing an answer, check that the account and the page are still the same ones.
- Reuse before writing: `ListRow`, `ListCard`, `SectionHeader`, `Sheet`, `ChoiceMenu`, `ChoiceGroup`, `StateBlock`, `Inspector`, `PanelClose`, `PersonSearch` with `app/finder.rs`, `ExportForm` with `export_list`, `own_field`, `undo`, `drive`, `RichText` and its reader for long text.
- Views of one page are words 24 apart, the shown one in Ink over a 2 px line (`.views`, `.view`). Secondary actions behind one ⋯. Every page, step and menu has a way back.
- Words: all three languages in the same commit. French says "tu" and avoids gendered forms; Arabic needs every plural form. Never explain the obvious.
- `// address:` line beside each debug address; a state's name has no hyphen.

## Traps, each one met
- **Long output** goes to a file, and only what matters is read from it (abdallah, 29 Dec, a friend's suggestion); the whole log when something fails or looks odd.
- **Leptos:** what runs later (a timer, a frame, an answer) uses `try_get_untracked().flatten()`, `try_set`, `try_run`: the page may be gone. A `Callback` made inside a list dies when the list is drawn again; pass a `Box<dyn FnOnce>` for what follows a save. Never `.track()` a `Memo` that may not have been read: `let _ = memo.get();` (that was the certificate page loading for ever). Two effects that follow each other set only when the value differs, or the page freezes.
- **A signal made in a press belongs to what was pressed** and goes with it: opening a badge drew the form over its row, and the app stopped (30 Dec). A form that makes its lines later keeps the page's `Owner::current()` and makes them with it (`contact_form.rs`, `badge_form.rs`). The photos don't show this; the click test does.
- **The server functions are built on GitHub with Vercel's Rust, 1.92:** in `server/`, nothing newer. CI checks it. The job `functions` of `ci.yml` makes them with the tools Vercel uses outside its own machines, and starts each one on Vercel's Linux (`tools/functions-start.sh`); the release hands them over (`vercel deploy --prebuilt`), and lets Vercel build them only when there are none. Vercel's CLI has one version written in both files: change both together.
- **Clippy** without `--all-targets` doesn't compile tests; a new field in a struct breaks samples in tests.
- **SQL:** `set search_path = ''` and `security definer`; revoke then grant; `#variable_conflict use_column` when an argument has a column's name; errors 42501 (A403), P0002 (W404), 23505 (D409), 22023. `service_role` has no right on a table unless a migration gives it: online tests give it everything by default, so revoke first, then grant. To change a big function, replace a piece of its text and raise an exception when the piece isn't found. Nothing of the club's is deleted with an account.
- **Line endings:** some files are CRLF. `python tools/line-endings.py <files>` before a commit, or the whole file shows as changed.
- **Two working copies share one build folder:** after building in one, the other may use its old `words`, `supa` or `core` ("cannot find function" for one that exists). `touch server/words/src/*.rs crates/supa/src/lib.rs crates/core/src/lib.rs`, then again.
- **`trunk build`** needs `--config` with a Windows path in a working copy; `tools/check.py` does it.
- **Don't edit `crates/` or styles while that working copy compiles.** Docs and SQL are fine.
- **The PC** has 16 GB, shared with abdallah's programs: one heavy job at a time (the lock in `tools/check.py`), 4 compile jobs, 2 to 4 browsers.
- **Bash on Windows:** no `/tmp` paths inside programs; `git grep` options before the pattern; never a command that waits for typing.
- **What someone is called by** is `shared/names.rs::first_name` in the app and `app.first_name` in the database (30 Dec), never the first word: "عبد" of "عبد الله" is nobody's name. A new case goes in both, and in both tests.
- **A person's name on a page is `<PersonName id name />`** (`shared/names.rs`, 31 Dec), never plain text, when their id is known: it opens their profile over the page (`app/over.rs`). Not inside a row or button that does something itself, nor in a window (`Sheet`). Never `dir="auto"` on the box around it (in Arabic the name went to the far side; the design rules refuse it).
- **An audience elsewhere than on a workshop** (31 Dec): `AudienceEditor` with `only_see` (`OnlySee::List`, or `One` that can follow the list), the rule checked by `app.audience_can`. The condition `workshop` counts only those who were **told** they are accepted, so a list never gives a result away.
- **A title's name is read only through `screens::people::title_name`** (31 Dec): a title made by the club has its French and Arabic in `titles.name_fr` and `name_ar`, read at sign-in; the lists of the database keep sending the English one. On the server, `note.rs::title_name`.
- **Real borrowers' names, emails and phones never enter the repo**, which is public. Samples use Figma's people.
- **The release builds nothing of the interface** (30 Dec): it puts live the artifact `web` that CI made of the same commit on test/next, and builds only when there is none (kept 7 days). So what the web build needs (an environment value, a step) goes in the job `web` of `ci.yml`, and in `release.yml` for that case. The jobs `lints` and `tests` have an empty page in `crates/ui/dist`, which Tauri asks for.
- gitleaks reads the whole history: a checked false alarm goes in `.gitleaksignore`.
- **Two working copies, one build folder:** cargo can take the other copy's compiled crates for this one's, and the errors then name types this branch doesn't have. `tools/check.py` guards against it (`built_from_here`); a cargo command run by hand doesn't.
- **A page of two columns on PC is `100dvh` high** (`.md`, `.lg`, `.ls-split`), never `100%`: the window has no fixed height, so a long column pushed the whole page down, the sidebar with it. The click test tries each with something long in it.
- **A text never written shows its own name** ("hi-tab-check"). In a debug build that is an error in the console, and the click test fails.
- **The Android app is made on GitHub only** (no Android tools on this PC). `cargo tauri android init` generates the project each time, then the `tools/android-*.py` change it: icons, camera, notifications (the Kotlin of `src-tauri/android`). Nothing is edited in `src-tauri/gen`. The job "Android app" of `ci.yml` builds it when `src-tauri`, those tools or a workflow changed; the page speaks to it through `native()` in `crates/ui/src/shared/push.rs`. A command of a plugin of ours is refused until it is named in `src-tauri/build.rs` and allowed in `src-tauri/capabilities`.
- **Lint before pushing, never under a short time limit:** clippy stopped halfway says "could not compile", which looks like an error in the code (31 Dec).
- **Words and code stay still while the app's tests build:** a file changed meanwhile gives errors nobody can explain.
- **A test that runs on the PC can't ask the browser anything** (text widths, the canvas): what needs measuring comes in as a parameter.
- **A debug address's state has no dash in its name:** `tools/addresses.py` cuts there.
- **An arrow at the end of a row opens something; the row of what is already open is marked** (`selected`). The click test fails on an arrow that does nothing.
- **A drawn page nothing opens** (31 Dec): "A few answers before you apply" was built and compared, and only its debug address showed it; the audit log's filters looked for entries nobody wrote. When a screen has a purpose, state or filter, look for who makes it outside `debug/`. `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false cargo check -p wameedh-ui --target wasm32-unknown-unknown` lists what only the debug pages use.
- **A setting kept and never read** (31 Dec): "Who sees the answer: Everyone". A new setting comes with a test of what it changes.
- **Lints differ by target:** `cargo clippy --workspace --all-targets` (64-bit, about 6 minutes from cold) finds what the web target doesn't, such as a large enum. GitHub runs both.
- **In a pgTAP file, a bare `select fn();` whose answer prints "ok" is counted as a test:** use `do $$ begin perform fn(); end $$;`. `tools/db-tests.py` refuses it as GitHub does.
- **An update that changes a live function finds its place by code, never by a comment** (31 Dec): the real database's older functions have no comments, so `suspended_withdraws` passed every test and stopped there. `tools/db-tests.py` now takes the comments out before each newer update. When one stops, nothing of it stays and the files after it wait: fix the file (it never went in), test, go live again.
- **A `ViewFn` run once shows one thing for ever** (31 Dec): `{end.run()}` in a view doesn't follow what the function reads. Write `{move || end.run()}`. The date sheet opened on a time had no arrows on its calendar for days.
- **A page that scrolls inside `100dvh`:** its children shrink before it scrolls. Give them `flex: none` (the photos' check says "crushed").

## Figma
- File `3uarixcxdouE5SGY4vUOf7`. Pages: 7:80 components, 7:81 patterns, 7:84 P0, 7:85 P1, 7:86 P2, 7:87 P3, 7:88 P4, 7:89 P5, 7:90 P6, 7:91 P7, 7:92 P8, 76:202 P9.
- Fonts load unreliably: load all of them first, trying up to 20 times 1.5 s apart. Switch page once per call. Texts of a fresh copy are only found in the next call. Latin text inside Arabic frames needs IBM Plex Sans set on its range.
- `get_screenshot` gives an address that lives shortly: download it at once.
- **A change of styles only is tried without compiling:** copy a debug site of `target/sites/`, take the `integrity` attributes out of its `index.html`, copy `crates/ui/styles/*.css` over its files of the same name, and photograph that.
- **A test's exit code through `| tail` is `tail`'s own:** write the output to a file and print `$?`, or three failed tests look passed (30 Dec).
- **In Figma, look at `parent` after drawing:** six frames of 17 and 21 Dec had landed on the Cover page, at the place meant for them in their section (moved 30 Dec).
- **A debug address can show a page nobody can open:** `#person-points-phone` draws a tab the phone doesn't have. Before fixing a page, check how somebody gets to it, and look for the note in the code that says why it is hidden (30 Dec).
- **Sentences are joined with `.sentences()` (`crates/ui/src/i18n.rs`), never `format!("{a}. {b}")`:** a French day ("4 déc.") and somebody's own words can end with a full stop, and two stood side by side on ten pages. `tools/shots.mjs` names them (30 Dec).
- **A long check on this PC runs part by part, one browser, each part saved:** Claude Code stops background work when memory is short, and one long run then loses everything it found (30 Dec, twice).
- **Figma's fonts sometimes don't load for many minutes** ("could not be loaded", though the weight is listed): load only the weights of the texts being changed, retry a few times, then do something else and come back. A failed script changes nothing. A font read from a text carries `variationSettings`, and with them `loadFontAsync` always fails in the same words: pass only `{family, style}` (31 Dec).
- Arabic text that is laid out again in Figma (width, wrapping) loses its Latin letters and some digits in the picture when only its Arabic font was loaded: load IBM Plex Sans too, and add then remove a space at its end (30 Dec).
- Changing several texts inside one Figma instance: look each text up again after every change, the ones found before are stale. An Arabic label in a field needs its row and its text at FILL, aligned right (30 Dec).
- A copied frame keeps its place: check nothing lies under it, and that its section still doesn't touch the next one. A frame named Frostlight must have the colour mode set on it: 106 frames of phases 1 to 3 only had the name (corrected 30 Dec).
- Shared components and variables change only with abdallah's yes.

- **Which size:** phones 384 to 393 wide (abdallah's S24+), PC 1280. New frames need Night and Frostlight, English and Arabic, and French in Night only.
- **Scripts kept inside the file**, as text on the page "3 Flow map" in the hidden holder "Flow map data" (read `.characters`, run it): phone to PC `453:197`, PC to phone `455:197`, English to Arabic words `36:202`, to French `462:197`, spacing `465:197`, a check of a page `467:97461`, French copies `470:197` then `471:143690`, `471:782608`, `472:197`. Ids of everything else: `docs/decisions/figma-state.json`. Search one page or section at a time; a whole page runs out of time.
- **States built and never drawn go to Figma by machine (31 Dec):** `node tools/to-figma.mjs <site> out.html <address> ...` (20 at most) rebuilds each page as plain boxes and words, as the browser drew it; `html_to_figma` with `cssSelector` ".frame" gives the address to POST the file to. IBM Plex loads there even when `use_figma` can't load it. The frames land loose on the page, in the order sent, named "Container": name and place them over the section "P2 Built states, from the app" (moving one into a section needs the font). For states only; a new design is still drawn by hand first, with the components.
- **Figma's words against the app's (31 Dec):** `use_figma` lists every English text of a page's Night frames, and a script names those whose word pairs are nowhere in the words, the code or the migrations. Read the whole list before calling a word missing: the notes' words live in `crates/words`, not in `en.ftl`.
- **Without Figma's connection there is no design to compare with** (the copy of 9 Dec was deleted, it had become wrong). Go on with what needs no frame, write which screens wait to be compared, and say so. Never guess a frame, never rebuild one from memory.
- **Read the words inside a captured frame before removing the one it replaces:** a wrong address captures the opening screen and still says it worked.

## What abdallah expects, beyond the rules
- **Show, don't explain.** Short plain words, a picture or what to press. Options come with a recommendation. A page made only to show finished work is waste: Figma is where the design is looked at; pictures side by side only when there is a choice to make.
- **Decide and go on.** A question is written in `docs/for-abdallah.md`, "To decide", with the choice made meanwhile and why; the work doesn't wait. An idea said mid-work goes into "Your ideas" there, in abdallah's own words, and is built after the plan.
- **Database changes** have a standing yes until the plan is finished (14 Dec), once every test passed on that commit. Secrets, sign-ins and anything paid don't. Phase 6 has its OK since 31 Dec.
- **Arabic is a true mirror:** the order of elements, switches, drawings and arrows start from the right. The logo files are never turned.
- **Nobody is treated as stupid:** no line that says what is obvious, required fields marked with `*`, few boxes and headings. A section somebody has no power for isn't there at all; one they may use but that is empty says so.
- **Every editor is flexible:** only the name is required, every other row can go, "Add" ends the list, an empty one shows nothing.
- **Every way in has all its states:** the same form opened from two places has its steps, loading, errors and success in both. Each error has a code of its own (`docs/error-codes.md`).
- **Powers come from the database's catalogue** (`public.powers`), never from a list in the code. wameedhapp@gmail.com is the app admin and sees everything.
- **The week** runs Saturday to Thursday; only Friday is the weekend.
- An idea shown as a screenshot is taken for its idea, never for its style.

## Corrections abdallah already made: never again
Each was said at least once while looking at a built or drawn screen. They hold for every screen.

**Finding things**
- Every feature has a way in on screen, at its logical place. Ctrl K is only a shortcut (15 Dec).
- A setting sits in the section it is about: upload limits in Media, profile questions in People, not in Settings.
- What is done rarely (categories, limits, settings of a list) goes behind ⋯, never beside the title as if it mattered daily.
- Every page has a way back. A side panel closes with its X, Esc and a click on empty space. A form in one closes with its own Cancel, and an empty click leaves it: nothing typed is lost. The click test checks it on every page, and that every empty box says what it is.
- What can be done from one place about a thing can be done from the others that show it, and both say the same (Open and Give a title once disagreed about a person's titles).
- Archive and Delete are offered both in the list and inside the thing. Whatever can be made or uploaded can be deleted.

**Controls**
- Our own menus, never the browser's list. A menu inside a dialog scrolls and is never cut.
- A dialog or menu fits a small window: its buttons can always be reached.
- Changing view is plain words, not boxes or pills.
- A choice question lets its choices be written there and then. "Add a field" offers its kinds, and text that grows gets room.
- Fixed lists that people could want to extend take a new entry of their own (groups, titles, kinds).
- A number up to 10 is picked, above 10 it is typed; typing more than there is becomes what there is, and says so.
- Dragging works from the whole row, a plain click still opens it, the row stays visible while moving and shows where it lands. Up and down buttons stay too.
- A lock on something still to fill looks open; it closes once saved.
- A filter takes several values, and lists can be filtered by what people answered.

**Behaviour**
- Limits of people (a workshop's seats, a group, a team) are recommendations: say it is over, never block. Shuffle respects them.
- A reason is for the log, unless it is a badge's. The person sees only what was written for them. A reason is never forced when declining.
- An application's step never reads as done before it is ("Reviewed by an admin" did). Decisions reach nobody until sent.
- Deleting something also removes its file from the club's Drive. Deleting an account keeps everything it did.
- A language left empty shows the English text, never an error or a hole.
- A window with unfinished changes asks before closing; one without closes at once.

**Look**
- The loading state has the shape of what replaces it, in every view of the page.
- One thing that changes shape stays one object, moving: folding must not look like one thing swapped for another.
- PDFs and emails carry the club's logo, colours and layout, like the app. Never a bare table. Emails are white.
- Nothing cut, overlapping or breaking in the middle of a condition; Arabic is checked for it too.
- Mono type only for codes and IDs, never for dates or headings.

**Reading abdallah's messages:** fast, in English with some French and Darja ("3adi": it's fine, normal; "bsa7": but; "ya3ni", "za3ma": like, meaning; "du coup": so). "land" and "load" often mean lend and loan, "disagn" design. "What do you think?" asks for a clear opinion, then to act on it. "Continue according to plan" after an idea means: note the idea, go on with the plan.

## Before leaving (a feature live, or the end of a session)
1. `python tools/said.py --since <the day of the last run>` prints what abdallah wrote and keeps every message word for word in `local/what-abdallah-said.md` (this PC only: the repo is public). Search there for the exact words behind any decision.
2. Each wish, decision or correction in it must be somewhere in the documents: a wish in for-abdallah, a decision in `docs/decisions/` or the vision, a correction in the list above, the state of the work in `docs/status.md`. Last checked in full: 29 Dec, 502 messages.

## Database updates
Since 29 Dec 2026 (abdallah asked for it). `.github/workflows/database.yml` runs after each Release from main and applies the files of `supabase/migrations` that the real database doesn't have, with `tools/db-update.py`. It applies because the repo's variable `DATABASE_UPDATES` is `on` (abdallah's yes, 30 Dec, after a clean trial run); without it, it only reads.
- **Names, not numbers.** The real history numbers an update by the moment it went in, not as its file. An update is known by its name (the file's without its number), so two files never have the same name (CI checks). Never `supabase db push`, never edit or repair that history, never rename a file that went in.
- **What it does:** proves that the commit passed CI and Clicks on test/next and is live; makes the tested database from the same files; lists what is missing; applies it in file order. Each update and its line in the history go in together or not at all; the first error stops the rest.
- **It applies nothing** when more than 15 are missing, or the database has a name with no file. No file may hold `begin` or `commit` (CI checks).
- **No click** (abdallah, 30 Dec: "i don't want that rule", there are no real users yet). Every update goes in by itself. An update meant to leave fewer loans, items, members or files says so in its file, on a line of its own: `-- Deletes on purpose: why`. **To ask abdallah again once real members use the app.**
- **Counts:** loans, loan items, items, profiles and files are counted inside each update. If one goes down in an update that doesn't say it is meant, that update is undone and the job fails; GitHub emails it. Nobody has to click: mend the file and push.
- **There is no backup:** Supabase's free plan keeps none. Before an update that deletes on purpose, copy what it deletes to `local/` (never to the repo: it is public).
- **Then it compares** the real database with the tested one (functions, tables, columns, rules, policies, triggers, permissions, scheduled jobs: `tools/db/shape.sql`) and says one line, `RESULT:`.
- **The logs are public:** no row of a table may ever be printed.
- **The password** of the database is the secret `WAMEEDH_DATABASE_PASSWORD` of the GitHub environment `database`, which only main can use. abdallah pastes it, and nothing else uses it. A new one: Supabase, Database, Settings, Reset database password, then the same place on GitHub. The rest of the address isn't secret and is in the script (the session pooler: GitHub's machines have no IPv6, and the free plan's direct address is only that).
- **Not Supabase's own GitHub connection** (abdallah asked, 29 Dec): it knows updates by number, and ours have other numbers in the real history, so it could try old ones again; it also doesn't wait for our tests or the counts. It was disconnected on 11 Dec for that.
- **When it stops:** `RESULT: STOPPED.` says why. Mend the file if it never went in, else write a new one; push again. A run by hand: Actions, Database, Run workflow, on main.
- **Tried by** `python tools/db-update-tests.py` (here, and in CI on Supabase's own image). A change to the script goes with a case there.
- **The old way, as a backup** (GitHub down, or the job can't go): with Supabase's connection, each waiting file in order, one at a time, exactly as committed (`git show origin/main:<path> | tr -d '\r'`), its name without the number. Then `python tools/db-tests.py --live` prints a short query: run on the real one, no row means equal; a row names a group, `--live "<group>"` names what differs in it. Count loans, items and members before and after. Both ways write the same names, so they can be mixed.
- **"The real database is not the tested one":** nothing was applied. First `python tools/db-tests.py --live`, whose query is run on the real one: no line back means the real one is right and GitHub's throwaway one differs. It happened on the first run (29 Dec, 55 things): the CLI's image gives visitors more rights by default; `supabase/roles.sql` takes them away and `00_default_rights.test.sql` watches it.

## Coming moves
- With another Supabase project: `REAL` in `tools/db-update.py`, and the password in the environment `database`. In another GitHub organisation: check that the environment, its rule (only main) and the variable came along.
- Around March 2027 the app moves to a new Supabase project and a new Vercel account (the repo stays): nothing may depend on this project's id or address in the code, and `docs/decisions/2026-12-12-drive-layout.md` says what the Drive needs.
- The repo moves into the GitHub organisation `wameeedh` when abdallah says so. The website is a separate repo with the same backend.

## What a session needs besides this folder
- **On this PC:** Rust, trunk, Node, Python, `gh` signed in, Edge for the photos, and `C:/Users/<name>/wameedh-database` for the database tests (made as `tools/db-tests.py` says). Without them, GitHub runs everything (`tools/on-github.sh`).
- **Connections:** Figma (drawing), Supabase (looking at the real database, and the backup way of updating it), both signed in by abdallah.

## When a bug gets through
Fix it, then add the check that would have caught it, in the same commit: a line in `tools/walk.mjs` (what a page must never do), a database test, a unit test, a design rule. Note it in for-abdallah with its cause. In `walk.mjs`, the script given to the page is one long string: a `'\n'` typed in it becomes a real line break and every page loses its helpers, so each step waits for its limit (31 Dec, 40 minutes lost). Write `\\n`; it is checked when it starts.

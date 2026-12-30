# Phase 3 handover

**30 Dec 2026: finished and live.** Everything below up to "Figma: to draw or settle" is how it was left on 29 Dec, kept for its decisions. The migrations are `20270124090000`, `20270124100000` and `20270124110000`; the tests 122 and 123.

| Commit | What | State |
| --- | --- | --- |
| 744cd6e | P1.15's formatted text editor and reader, a session's files, the Sessions crash fix | Finished, already merged on `phase-4` (abf597f) |
| d618aee | Database: tasks, hand-ins, a team's job, the sign-off, the learning space | Finished, then changed slightly in 0de70b1 |
| 0de70b1 | Server functions, `crates/supa`, Inbox words | Written and tested, except what "Untested" says |
| 23fb17f | The screens of P3.01 to P3.07 and their sections | **Never compiled** |

`main` with 744cd6e works without the rest: 23fb17f doesn't compile, so don't merge the branch as it is.

## Finished, and what passed

- **744cd6e:** app lint; app tests (core 3, supa 72, ui 266); server lint and 48 tests; design rules; `fr-spaces`; editor test 23 of 23; click test 143 steps, 0 errors.
- **d618aee:** the 50 related database test files, 1066 tests; `tools/db-old-rows.py`.
- **0de70b1:** lint and tests of `crates/supa` (75) and of `server` (50). They ran before a last `cargo fmt` of the same code.

Migrations: `20270110110000_tasks`, `20270110120000_learning_space`, `20270120100000_mentors_manage`. The last one replaces `my_powers` so mentors get "asked", as instructors do; it is outside the number range phase 3 was given. **Check that no newer `my_powers` landed on main or phase-4 first, or this one undoes it.** Tests: `122_tasks` (116) and `123_task_files` (36). Phase 3 may use 124 to 139.

"Certificates to confirm" can read `app.learning_record(workshop, person default null, counting default true)`: person, tasks, handed_in, done, signed_at, signed_by.

## Untested

- `app.team_words` in `20270110110000` now counts a team's number among its group's teams, 1 for the first (it was the raw position). Tests 122 and 123 haven't run since, and none checks the number.
- `server/words`: its own tests and lint weren't run alone. `inbox-task-*` and `inbox-team-job` have English, French and Arabic texts.
- Everything in 23fb17f: no compile, lint, test, picture or click test. `cargo fmt` parsed it, no more.
- Never checkable here: the real Google Drive, Rust 1.92 (not installed), a real phone's keyboard and camera.

## Half done, screen by screen

"Written" below means the code exists and has never been compiled.

| Screen | Written | Missing |
| --- | --- | --- |
| P3.01 Learning space | `screens/learning.rs`, `app/learning.rs` | `Route::Learning` in `app.rs`, its addresses in `places.rs`, the row on the workshop page |
| P3.02 Task and handing in | `screens/task_page.rs`, `app/learning.rs` | nothing else known |
| P3.03 The team | `TeamView` in `screens/learning.rs` | nothing else known |
| P3.04 Tasks and editor | `screens/tasks.rs`, `screens/task_editor.rs`, `app/tasks.rs`, `app/task_editor.rs`; P2.01's rows in `workshop_manage.rs`, `managed.rs` | its place in `workshop_management()` of `app.rs`, its addresses |
| P3.05 Hand-ins | `screens/hand_ins.rs`, `app/checks.rs` | `checks.sheet` drawn once in `app.rs`, like `reminders.sheet` |
| P3.06 My team, one person, the job | `screens/my_team.rs`, `app/learning.rs` | the effect that opens `managed.learn` in the learning space |
| P3.07 Session | `SessionView` in `screens/learning.rs` | nothing else known |

For all seven: the texts, the styles, the debug addresses of every state, the sample answers of the click test, Figma comparison, French and Frostlight.

Shared files changed in 23fb17f: `shared/leaving.rs` (`Leaving::page`, a question with what would be lost), `shared/kept.rs` (`Account::read_kept`), `shared/drive.rs` (`open_file` with the file's kind, `open_link`), `screens/video.rs` (`in_browser`), `screens/reorder.rs` (`joined`), `app/session_files.rs` (`reader`, `pages_of`), `screens/session_files.rs` (`AttachFiles`, `is_github`), `icons.rs` (GitHub), `shared/push.rs`, `screens/inbox.rs`, `addresses.rs` (`Learn`, `Place::Learning`, `Tasks`, `HandIns`).

## What to do next, in order

1. Merge main into the branch. Run `python tools/db-tests.py tasks learning task_files`, and add a check of a team's number (two groups, the first team of the second is 1).
2. `app.rs`: `mod checks; mod learning; mod task_editor; mod task_files; mod tasks;`, the `Sections` fields, and `Route::Learning`, drawn like `Route::MyLoans`. Start order: `checks::start(nav)`, `task_editor::start(nav, checks)`, `tasks::start(nav, emails, checks, editor)` before `managed` (its last argument is now a tuple of six, with `tasks`), `learning::start(nav, workshops, emails, checks, editor)`. `editor` is already the workshop editor's name there. In `workshop_management()` add 13 for `tasks.open`, right after `emails` (its hand-ins and its editor are inside its screen). Draw `checks.sheet` once.
3. An effect in `app.rs`' sections or `learning.rs`: when `managed.learn` is set, clear it and run `learning.open_for((workshop, name, at))`.
4. `places.rs`: in `here`, `Route::Learning` gives `Place::Learning(open, last of path or Space)`, and workshop management gives `HandIns` or `Tasks` before `Managed`. In `open_place`: section "workshops" for `Learning`; close `tasks` for other places; keep `managed` open for `Tasks` and `HandIns`; `learning.at`, `tasks.open_for`, `tasks.hand_ins`. In the match on `Opens`: `Task` goes to `Learn::Task`, `Team` to `Learn::Team`.
5. The workshop page (P1.03): a row "Learning space / Task 3 is due Sat 12 Dec, 23:59" after the facts, before the sessions, when `WorkshopPage.learning` is there. It needs `on_learning` through `WorkshopPageScreen` and `app/workshops.rs`, which starts before `learning`: use a signal the learning section reads, as `managed.edit` does.
6. Texts in `crates/ui/i18n/{en,fr,ar}.ftl` (below), then styles (below). Compile through the lock, fix, lint, app tests.
7. Debug pages in `debug/learning.rs` for every drawn state, sample answers in `tools/walk.mjs` for: learning_space, learning_session, task_page, change_work, hand_in, team_page, my_people, person_work, sign_off, save_team_job, workshop_tasks, save_task, order_tasks, close_task, reopen_task, task_hand_ins, hand_in_page, check_work, and the Drive purposes `task_file`, `task_files_tidy`, `task_delete`.
8. Click test `--only` the new places, plus a few that use what was shared: the session files editor, Inbox, Manage a workshop, the workshop page, a page with `LeaveQuestion`, one with `ReorderList`, a video. Photograph once, compare with Figma.
9. Update `docs/screen-map.md` (lines 200 to 209), `docs/states-audit.md` (125 to 131) and `docs/build-ledger.md`. None was touched for P3.01 to P3.07.

## Known bugs and traps

- Likely compile errors: `RwSignal<(String, Vec<Block>, Vec<Attached>)>` in `JobForm`; `Learn::MyTeam(id) | Learn::MyGroup(id)` reads `top` again to tell them apart; `reload`, `load_top` and `change` must stay `Copy`; `HandIns`, `HandInPage`, `Space` and the others need `Serialize` for `read_kept`; `#[prop(into)] tasks` is given `Vec::new()`.
- `Load::Error(code)` holds text, `ErrorCode` is an enum: `Err(code).into()` turns one into the other.
- `acts.open` of the learning space writes its error in `work.failed`; the GitHub mark and a team's files use it too.
- The note is saved 1.5 seconds after the last word, when the page is left, and before handing in. A failed save marks the saved note as "\0" so the next change tries again. On a team's task the last one to write wins.
- `change_work` answers the whole page. It must not replace `pages.task` while something can still be handed in, or the note box is drawn again and loses its cursor.
- An editor deleted or closed takes its own step out of the history a moment later; that is why the task is closed 100 ms after a deletion.
- `Leaving::page` must be made where the page is drawn, not in `start`.
- After an await use `try_run` or plain closures, never `.run` on a Callback made in a handler. Inside `request_animation_frame` use `try_get_untracked`. No `if let` guards in the server (Rust 1.92).
- `service_role` has no rights on a table unless a migration grants them; the test database is more generous than the real one.
- On PC the panes have no arrow, as drawn: from one person or one hand-in, a mentor goes back through the team's card over the trace, or the browser's Back. I added only a cross while people are being selected in a mentor's list.
- Working files are CRLF and new ones LF. Match each file to its HEAD blob before a commit.
- Copper may only be used in `styles/trace.css`.

## Decisions taken

The ten decisions on section C, and "Hand in asks once", are the coordinator's, already in `docs/for-abdallah.md`. These are mine:

- **Instructions and a team's job are formatted text without pictures or videos.** R69 asks for formatted text; pictures go in the files. Figma's editor shows a plain box, so the toolbar differs.
- **Anyone taking part sees a session's content at any time.** Nothing in the plan hides it before the day.
- **Reopening for everyone sets a new end and keeps what was handed in.** An unused reopening leaves the first hand-in standing. Closing by hand ends the reopenings too. While reopened, a task that was done doesn't count as done. "Until 23:59" holds to the end of that minute. The date offered is two days later, 23:59.
- **A team's hand-in keeps the members it had.** Anyone of the team adds and hands in; organisers don't see it before.
- **An instructor without a group teaches everyone** and may make tasks for everyone. Mentors and instructors can't check their own work, and email only the people they check.
- **"My group" is the My team page for a group**, without the job. No frame shows it.
- **The GitHub mark opens the first github.com link attached to a session.**
- **Changing a task tells only the people newly added.** Its notes answer to the "applied" switch.
- **The editors have no address of their own**, since closing them asks first and has its own step in the history.
- **One window reopens a task**, from the hand-ins and from the editor.
- **"Hand-ins close" is a choice between "No end date" and a date**, so a date can be taken off again.
- **"Choose people" opens a window with a search and ticks**, also opened by "Add people".
- **On PC the space opens on the last session begun**, without changing the address, so Back doesn't get stuck.
- **A sign-off is sent after the 6 seconds of its Undo.** A second one sends the first at once.

## Figma: to draw or settle (drawn on 30 Dec: 5, 7, the Add people window of 6, the My group page of 8)

1. P1.15: the caption box and Remove for a chosen picture or video.
2. P1.15: the Attach window (From your phone or From this PC, From a link).
3. P1.15: the empty line under a table while writing.
4. P3.06: the ⋯ over a mentor's hand-ins list, for a task they may edit; on PC, the cross while selecting.
5. P3.04: a GitHub link in the task editor has a share icon; the code keeps the cross, as P1.15 does.
6. P3.04: the "Add people" window, and the end date's two choices.
7. P3.04: the formatted text toolbar over Instructions, and over "What the team does" in P3.06.
8. P3.06: the My group page, and a mentor's task editor on PC.

No built screen of P3.01 to P3.07 was compared with Figma, so differences are still to be found.

## The texts to write

English, exact where Figma shows it. A required label ends with " *". Variables are in braces. Keys without a text here are quoted in the code beside where they are used.

- **P3.01:** Learning space; "Mentor: {name}"; "You're the mentor"; "{n} hand-ins to check"; "{name} reopened this for you"; Open; Done; Handed in; Due {when}; Was due {when}; Not handed in; Reopened for you; Closed; "The learning space didn't load"; "No sessions yet / They show here with their files and tasks, once the organisers add them."; "You're offline"; on PC "You're offline. Sessions and files you opened still show. Hand in when you're back".
- **P3.02:** Files for this task; Your work; Your team's work; Add a file, photo or link; Add to your work; Take a photo; Choose a photo; Choose a file; Add a link; Note; Hand in; "You can hand in once"; "You can hand in once. It will say handed in late"; "One hand-in for the whole team"; "Handed in {when}"; "Handed in late, {when}"; Reopened; "By {name}"; "Paste the whole address. It starts with https://"; "Hand in now? / You can hand in once. After that, only an organiser can open it again for you."; Not yet; "Your work wasn't handed in. It's still here. Try again. Error {code}"; "{name} stopped uploading. Check your connection and try again. Error {code}"; "Uploading {name}, {far}"; "{at} of {size} MB"; "{name} is over {limit} MB. Share a Drive link instead. Error F-413"; "You're offline. Your files stay here; hand in when you're back".
- **P3.03:** Files for your team; "With {names}"; "No team job yet / {name}, your mentor, writes it. You get a note when it's there."; "Your team didn't load".
- **P3.04:** Tasks; New task; Everyone; Groups; Teams; Choose people; Specific people; Add people; Every team; "{n} of {of} done"; "Closed, {n} handed in"; "by {name}"; Title *; For *; Which groups *; Which teams *; One for the team; One each; Session; Instructions; Hand-ins close; No end date; Counts for the certificate; Accept late hand-ins; Close hand-ins now; Reopen hand-ins; Delete the task; Change the order; "Closed by {name}, {when}"; "Give the task a title"; "Your changes didn't save. They're still here. Try again. Error {code}"; "Leave without saving? / Your changes to {task} will be lost."; Keep editing; "Delete task {n}? / 9 people already handed it in. Their files go to the Drive's trash, and the task and its marks go too."; Keep it; "No tasks yet / Tasks are optional. Add one to ask for a hand-in after a session."; "Tasks didn't load".
- **P3.05:** Hand-ins; "{n} of {of} handed in"; "{n} of {of} teams handed in"; "Closes {when}"; To check; Done; Missing; "Email the {n}"; Edit the task; Open hand-ins again; Reopen for some people; Select people; "Close hand-ins now? / 27 people haven't handed in yet. They see that it's closed. You can open it again."; Close now; "{n} selected"; Email; "Reopen for {who}"; Reopen; "Comment for {who}"; "Reopened until {when}"; "Done, {when}"; "Reopen hand-ins for"; Reopen for everyone; Until *; "Nothing handed in yet / {task} is due {day} at {time}."; "Nothing left to check / New hand-ins show here."; "Done didn't save. Your comment is still here. Try again. Error {code}"; "{name} didn't open. It may be gone from the Drive. Try again. Error {code}"; "You're offline. What you opened still shows. Check work when you're back".
- **P3.06:** My team; My group; "{n} people"; Tasks for your team; Add; People; "{n} of {of} tasks"; "missed session {n}"; Sign off the team; For the certificates; Signed off; "By {name}, {when}"; "{name} signed off"; Email the team; "Sign off {name}"; Take back the sign-off; "Signed off by {name}, {when}"; "{team}'s job"; What the team does; Give the job a title; "The team's job didn't save. What you wrote is still here. Try again. Error {code}"; "You don't mentor a team yet / The workshop lead assigns mentors in Groups and teams."; "The sign-off didn't save. Try again. Error {code}"; "You're offline. Sign off when you're back".
- **P3.07:** "This session didn't load"; "You're offline. The text shows; files open once they're saved on this phone".
- **P1.03 and P2.01:** "{task} is due {when}"; "{n} tasks".

To list the keys still missing: every `"ls-…"`, `"hi-…"`, `"te-…"`, `"mt-…"`, `"mw-…"`, `"inbox-open-…"` quoted in those files and absent from `en.ftl` (class names share the prefixes).

## The styles to write

Classes: `ls`, `ls-nav-end`, `ls-side`, `ls-side-head`, `ls-split`, `ls-pane`, `ls-line`, `ls-ink`, `ls-now`, `ls-now-open`, `ls-trace`, `ls-stop`, `ls-stop-task`, `ls-over`, `ls-stop-open`, `ls-hub`, `ls-file`, `ls-words`, `ls-quiet`, `ls-files`, `ls-work`, `ls-work-head`, `ls-work-acts`, `ls-work-line`, `ls-items`, `ls-item`, `ls-item-open`, `ls-comment`, `ls-going`, `hi-tick`, `hi-foot`, `hi-task`, `hi-title`, `hi-side`, `hi-how`, `hi-people`, `te`, `te-closed`, `te-again`, `te-switch`, `te-person`, `pq-joined`.

Measured in Figma, in px:

- **Phone page:** back bar 48; body padding 4/16/16, gap 16; footer 69 high, padding 12/20/8, gap 12, the second of two buttons fills.
- **Next task's card** (raised): padding 20, gap 4, 12 over its button.
- **Trace:** rail 14 wide, gap 16, text gap 2, 16 under each row. Session via 14 at y+3, task via 10 at x+2 y+5, line 2 wide at x+6.
- **PC space:** left column 440, padding 28/32/24/32, gap 16; right pane padding 28/40/24/40, gap 16, content 560 for a session, 656 for a task or a team.
- **Your work** (raised): padding 16/0; head 0/16/8; file rows 48, padding 12/16, a hairline between; actions 12/16/0, gap 12.
- **Hand-ins on PC:** list 520, padding 28/32/24, gap 12; detail padding 28/40/24, content 576.
- **Tasks on PC:** the `.wm` column of 880, padding 40/48; settings rows 44 high.
- **Menus:** 280 wide, rows 48. Confirm window on PC: 520.

## Where the working files are

In the session's scratchpad (`C:\Users\Abdallah\AppData\Local\Temp\claude\77f5b769afc81188\6211fcff-053d-4c21-befe-f9316214f6ed\scratchpad`), none part of the project:

- `p3c\fig\` (43 MB): pictures of every P3 frame, `s1` to `s7` for P3.01 to P3.07. `p3c\sheet.py` puts chosen frames side by side: from that folder, `python ../sheet.py s6 0.8 out.png p 80,80 553,80`.
- `p3c\be.sh`: lint and tests of `supa` and the server. `p3c\q.py <worktree> <file.sql>`: SQL on a throwaway database with this branch's migrations.
- `p3b\turn3.sh`: a full turn (lint, build, editor test, pictures, walks, tests), a model for the one script asked for. `p3b\pics.py`, `p3b\cont.py`, `p3b\one-walk.mjs`: photos, contact sheets, one click test.
- `p9l\eol.py <files>`: gives files their line endings from HEAD. `p9l\serve.mjs <site>`: serves port 1430.

Figma: file `3uarixcxdouE5SGY4vUOf7`; P3.01 94:2063, P3.02 94:2643, P3.03 99:2356, P3.04 96:2025, P3.05 92:968, P3.06 99:2178.

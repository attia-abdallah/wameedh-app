# Handover of phase 7, 29 December 2026

**30 Dec 2026: tickets are finished and live** (P7.01, P7.02, P7.03, P7.12, P7.13). Meetings (P7.14) is built since 30 Dec; the branches named below are gone.

Written when agent B stopped. Branch `worktree-agent-ae72058b56e9f32f0`, worktree `C:\Users\Abdallah\Desktop\wameedh\.claude\worktrees\agent-ae72058b56e9f32f0`, never pushed. `origin/main` was at `2ed9cb5` and is merged in (`fda20cf`).

Already in main: Contacts, Secretary, Timetables (by level too), Inbox, My schedule, Who's free.

## In one look

| Part | State |
|---|---|
| Club tickets and tasks (P7.01, P7.02, P7.03, P7.12, P7.13) | Built. The last commit of fixes, `dda3fa7`, was **never compiled clean**: it needs lint, app tests, a build, the click test and new photos |
| Formatted text in a ticket's body | Not started: waits for the shared text editor |
| Meetings (P7.14) | Database only, a WIP commit. No client, no screen, no words |
| "A question for everyone" (P7.14) | Not started, meant to be last |

**Tickets and tasks can't be merged apart.** They are one thing in Figma ("tickets and tasks are one thing", P7.01 to P7.03), one table, one form and one page: a task is a ticket to oneself or to someone. Nothing of them is left out except the formatted text, and they can be merged without it.

**Tickets can be merged without meetings.** Merge the commit "Handover of phase 7", not the tip: the commit after it, "WIP: meetings, the database only", adds a migration that would show a Meetings power with nothing behind it.

## Commits, oldest first

- `5e6848a` tickets, in progress; `e398e92` compiles, app tests pass; `0ef0d33` French spaces
- `fda20cf` main merged in: the notes use the shared words (`server/words`), so a phone's notification says them too
- `1d23354` Me's rows open from one place (`Mine` in `account_pages.rs`)
- `dda3fa7` what differed from Figma, and how many pictures an album has
- "Handover of phase 7": this file, and the ledger corrected
- "WIP: meetings, the database only"

## Tickets and tasks

### Checks, and on which commit

| Check | Commit | Result |
|---|---|---|
| Lint of the app and of the server | `1d23354` | no finding |
| App tests | `1d23354` | 347 passed (3 + 66 + 278); server 63 passed (6 + 45 + 2 + 10) |
| Build, and my own click test (`live15.mjs`) | `1d23354`, with one more fix (Follow it starts off) | all good, no page error |
| Photos and comparison with Figma | `1d23354` | English on PC and phone, Arabic, French, Frostlight. The English states were put side by side with Figma; the differences are what `dda3fa7` changes. Arabic, French and Frostlight were looked at, not put side by side with every frame |
| Database tests | the tip | tickets, powers and meetings: 200 passed, 0 problems. All the migrations apply |
| Design rules, French spaces, line endings, format | `dda3fa7` | clean |
| Lint, app tests, build, click test, photos | `dda3fa7` | **not run.** Lint found one unused closure (`row` in `ticket.rs`); it was removed and lint wasn't run again. The run waited behind another session's build and was stopped |
| `tools/walk.mjs` on the ticket pages | none | **never run.** Its answers, addresses and moves are written |
| Who's free after merging main | none | **not clicked through again** |

### Per screen

Every state in the ledger's P7.01, P7.02, P7.03, P7.12 and P7.13 rows is built. All count as **untested on the last commit**. These changed in `dda3fa7`, so look at them first:

- **P7.01 list** (`#tasks-full`, `-empty`, `-due`, `-loading`): the row stays inside its column; New is secondary on an empty list; Club tickets stays above it; only late and "n new" are in Ink.
- **P7.02 form** (`#tasks-formnew`, `-formparts`, `-formdue`, `-formnotsent`): the error comes above the heading; the parts' headings; Due and Time one under the other on a phone; Follow it starts off.
- **P7.03 ticket** (`#tasks-none`, `-took`, `-conversation`, `-done`, `-more`, `-status`, `-addpeople`, `-people`, `-delete`, `-oneloading`, `-letter`): the page is as tall as the window and the reply box stays in sight; files and albums share a card; Open it again is at the top on PC; the phone's ⋯ sheet; Add people counts who is chosen.
- **P7.12 Club tickets** (`#tasks-club`, `-noton`, `-offered`, `-joined`).
- **P7.13 rules** (`#ticketrules-full` and its states): the table is as wide as the page.

Also touched: a contact's Tickets row (`#contact-full`), "Open a ticket for it" in Who's free (`#free-find`), Me's rows, Inbox, People's ⋯.

### Not built, or half done

- **Formatted text** in the body of a ticket and in its text part: plain text for now. `screens/ticket_form.rs` (`body`, and the part of kind `text`), `screens/ticket.rs` (`tkt-said`), and `save_task` in the migration.
- **An album attached to a reply** ("12 added" in P7.03): a reply takes files only. It needs `task_reply`, `Foot` in `ticket.rs`, and the picker of the form.
- **People found show their username**, not their title: `find_people` doesn't give titles.

### Files

Migration `20270121090000_tickets.sql`; tests `141_tickets.test.sql` (73) and `07_powers.test.sql`. Client `crates/supa/src/tasks.rs`. App `app/tasks.rs`, `app/ticket_rules.rs`. Screens `ticket.rs`, `ticket_files.rs`, `ticket_form.rs`, `ticket_rules.rs`, `ticket_words.rs`, `tickets_list.rs`. Debug `debug/tickets.rs`. Server `server/src/tasks.rs`, `server/api/drive/complete.rs`, `upload-session.rs`, `server/api/photo.rs`, `server/words/src/note.rs`. Shared code touched: `ShareSheet` in `contact_form.rs` has a new optional `adds`; without it, it is as before.

## Figma

The page "P7 Operations" only. Done for tickets:

- Back arrow on 115 PC frames of P7.01, P7.02, P7.03 and P7.13, because every page has one, PC too.
- The colour of the view words refreshed on 2804 layers: the stored one was old and nearly invisible in Frostlight. Boxed views became plain words on 165 rows (rule 9.3), and 373 French texts were still in English.
- P7.02 PC "choose who" (5 frames): an empty gap above the search hidden.
- P7.11 phone "find a time" (20 rows): a chevron on each time, to open a ticket from it as on PC.
- P7.14: 20 boxed views became words, 44 French texts translated.

**In the app and not in Figma, to draw or to refuse:**

1. P7.02: the name of a part, "Add an item" with each line's remove button, and "Add a file": drawn on 30 Dec, every language.
2. P7.13: "Add who tickets go to", without which a column can't be added: drawn on 30 Dec, every language.
3. P7.03: the line "The app opened it.": drawn on 30 Dec (1344:153951).
4. P7.01: a list as the sign over "Nothing for you", where Figma draws the workshops' sign.
5. P7.12: "to the Media team" with "the", as P7.01 and P7.03 have it; Figma leaves it out here.
6. P7.03 phone ⋯: Follow or Unfollow in the same card.
7. P7.02: people to choose show only once something is typed.

**P7.14's Arabic, corrected in Figma on 30 Dec (18 texts):** History is "المسار" (a path; should be "السجل"), a meeting's Title is "اللقب" (a person's title; should be "العنوان"), Place is "المرتبة" (a rank; should be "المكان"). P7.14's PC frames have their way back in one row with the title since 30 Dec.

## Decisions taken, with the reason

- Who can open tickets to whom is a table of its own (P7.13) with its power, not one power per title: the pairs are what the admin changes.
- A letter from the sponsor page is a ticket too, so it is answered and followed in one place.
- "I'll take it" shows only while nobody has it; after that it is in ⋯, so two people don't take one by accident.
- Done, a ticket is read only on a phone and can still be answered on PC, as each is drawn.
- Files go to the club's Drive with the existing upload path. One that was sent and not used goes to the trash after 7 days, or at once when it is taken off.
- An album says how many of its pictures the reader may see, not how many it has: the total would tell them about hidden ones.
- Deleting an account deletes no ticket or reply: who wrote it becomes empty.

## Meetings (P7.14): what the WIP commit holds

`supabase/migrations/20270122090000_meetings.sql` and `supabase/tests/142_meetings.test.sql` (48, all pass); the power count in `07_powers.test.sql` is 30. Nothing in the app calls it yet.

- Power `meetings`, on by default for Chairman and Vice President (the President has every power). I had meant the Secretary and the heads to have it too and didn't add them: Figma's note only names the Chairman.
- Who is invited is fixed when it is called: joining a title later doesn't invite. Only changing the people works it out again.
- Seen by the people invited, the board, all members or nobody. Closed, only whoever called it and the app admin find it, with its day, place and names.
- A meeting to come can be cancelled and its people are told; one that was stays in the history.
- Its files use the tickets' table (`task_files.meeting_added`), so `task_file`, `task_file_opens` and `task_files_unused` are redefined there. If one of them changes in a later tickets migration, change it here too.
- **Left out on purpose:** the programme and the report. They need columns in the text editor's format; I didn't guess it.
- **Not known to Inbox yet:** the notes are of kind `meeting` (`invited`, `moved`, `added`, `cancelled`). `note.rs` has no words for them, so today they would show only the meeting's title and open nothing.

## Traps

- `server/` must compile on Rust 1.92: no `if let` guards in match arms.
- `sed -i` in Git Bash strips the Windows line endings of a file; run `python tools/line-endings.py` after.
- Inside `request_animation_frame` use `try_get_untracked` and `try_set`: the page may be gone.
- When two effects follow each other's signal, each sets only when the value differs.
- `07_powers.test.sql` counts the powers: 29 with tickets, 30 with meetings. Another branch that adds a power changes the same line.
- `app.rs` and `screens/mod.rs` have mixed line endings; compare with HEAD before committing.

## Outside the repo

All under `C:\Users\Abdallah\AppData\Local\Temp\claude\77f5b769afc81188\6211fcff-053d-4c21-befe-f9316214f6ed\scratchpad\p7t\`, a temporary folder that a clean-up can empty:

- `live15.mjs`: the click test of the tickets, `node live15.mjs site2` from that folder; it prints "all good" when nothing is wrong. Already set to what `dda3fa7` should do. The one script worth keeping.
- `a5.sh` (lint, tests, build, click test), `a6.sh` (the same, then all photos and the walk), `p1.sh` (photos).
- `fig\` (60 pictures from Figma), `app\` (photos of `1d23354`), `pair.py` (puts both side by side). `c1` to `c7.png` and `d1` to `d9.png` show the state **before** `dda3fa7`.

The worktree's `target` is 17 GB and can go once nothing builds there. No server of mine runs; port 1440 is free; my place in the build queue is removed.

## Next, step by step

1. Lint, app tests and build on the commit "Handover of phase 7"; fix what they find.
2. `live15.mjs`, then `tools/walk.mjs` with `--only tasks,tasks/club,tasks/k1,people/tickets,people,me,inbox,timetables/free,contacts/c1`.
3. Photograph the ticket pages once, compare with Figma, starting with the states listed above; set the ledger rows from "to check" to "yes".
4. Draw the seven additions in Figma, or take them out.
5. Merge, full tests, the tickets migration, live.
6. With the text editor in main: formatted text in tickets, then the programme and report columns in the meetings migration (it isn't applied anywhere, so it can still be edited).
7. Meetings: `crates/supa/src/meetings.rs`; the words and `Opens::Meeting` in `note.rs`; `app/meetings.rs` and its screens; the addresses, debug states and `walk.mjs`. Frames: phone 407:50272 to 408:84989, PC 408:85024, Arabic 408:244624 to 408:245516, French 471:651810 to 471:652565.
8. Decide where Meetings opens from. Figma puts it at the top of Club, whose home is phase 6 and closed. My proposal: a row in Me that shows only when there is a meeting or the person may call one, as My loans does, until Club's home exists.
9. In Figma: the three Arabic words, the PC back arrow, and a ⋯ with Edit and Cancel, which isn't drawn.
10. "A question for everyone", last.

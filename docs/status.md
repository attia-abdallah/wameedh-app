# Where the work stands

Read this first. Short on purpose; the main session updates it at every commit, merge, agent start and agent stop (agents report, they don't edit it). Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 26 Dec 2026, 08:45.

## Merged and live
- Phase 0, and phase 1 except the leftovers below.
- Phase 5: albums, All, Hidden, a picture, review, upload, tagging, search, export, upload limits, don't want to appear in posts, delete.
- The speed cleanup (one module per section, shared pieces); Past keeps finished workshops with their pictures; one ⋯ for a workshop's options; Archive for any posted workshop.
- Database tests on this PC: `python tools/db-tests.py` (every migration and test, about 20 seconds; the online ones stay).
- Folders in Media (P5.15): make, edit, delete, one inside another, their people, All's filter, Upload. Replaced, deleted and refused files go to the Drive's trash. A deleted account keeps everything it did.
- Any member as photographer, and "Specific people" for who can see a picture (P5.02, P5.03, P5.04).
- A tagged person opens from the picture and from Review (P5.11); Media's ⋯ pages beside the album list; menus inside dialogs show whole.
- Contacts (P7.04 to P7.06): the list, a contact's page, adding and editing, groups (the app admin writes a new one in the form), sharing with people and with titles, files.
- Your pictures and videos, from Me (P8.10).
- Logistics' inventory (P9.01, P9.02, P9.03, P9.08): the list and grid, an item, adding and editing, its photo, writing off, categories.
- The picture or GIF between a form's questions (P1.20, P1.21): live, migration applied (24 Dec).
- A close button (X, Esc) on the side panels, Select all for each section of powers, the code emails in white (abdallah pastes them into Supabase: step 0b).
- Secretary, the official papers (P7.07, P7.08): the lists, a paper, its scans and camera, what they answered.
- Ayoub's stock (24 Dec): 136 items, 134 photos (on the Drive) and 25 loans copied from his live database, counts compared, all equal. The loans stay; new ones are entered in the app. Private copy, mapping and photos in `local/ayoub-export-2026-12-24/` (`adapt.py`).
- Timetables and the year's calendar (P7.09), Loans (P9.04 to P9.07, P9.09), Add from a file (P9.10), the public list of components (P9.11), the new PDF and export window (Logistics): live since 25 Dec. The 25 real loans, 122 lines and every count are the same after as before.
- Applications (P2.01 to P2.04), Results to send (P2.19), Groups and teams (P2.05): live since 25 Dec.
- Inbox (P2.14), My schedule (P7.10), Who’s free (P7.11), the export window for every list, the one "Add a field", workshop teams found in Lend: live since 25 Dec (0bc59bb), migrations applied and compared.
- Phase 2: check-in (P2.06, P2.07), attendance (P2.08), Message (P2.09), Reminders (P2.10, P2.11), Who’s coming (P2.12), the workshop team (P2.13), Activity (P2.17), Email people (P2.18). Phase 4: the certificate designs (P4.01, P4.10). The crash fix for reads after a page is gone. Live since 25 Dec, 23:00 (ceba439).
- Last migrations applied (25 Dec): every one on main; every function compared with its file, all equal. Not tried yet: a real file leaving the real Drive, a real account deletion, an upload for specific people, a contact's file, a question's picture, a paper's scan, a result's email.

## Being built now
| Who | Phase, screen | Branch | Folder |
|---|---|---|---|
| Main session | Notifications (P2.15): the browser and the Windows app are merged on `next`; Android after, with a Firebase step of abdallah's. Instructors on the workshop page and under each group: merged on `next`. The release of 4345009 stopped at Vercel (its Rust is older); fixed in ef5bc83 and 2ed9cb5, on `test/next`, then `main`. Opening the files sent with an application, people seeing their own group and team (vision 7.3), "Free on" in an application, and Message for the people ticked: written, in their checks on `phase-2`, for the push after. The team opens from a draft (Instructors in the editor): written, in the same checks. Then phase 4 (confirming, the certificates themselves) | `phase-2` (local), merges on `next` | the main folder; merges in `.claude/worktrees/next` |
| Agent A | Loans after trying them: finished, reviewed and merged on `next`. Now phase 3: drawn (258 frames on 7:87, reviewed 26 Dec); building a session's text and files with the shared text editor, then the rest | `phase-3-learning` | `.claude/worktrees/agent-a70395a2a8cbb73a7` |
| Agent B | Phase 7: Timetables by level is finished, reviewed and merged on `next` with the notifications, in its checks for the next push. Now club tickets; tasks and meetings after agent A's text editor | `worktree-agent-ae72058b56e9f32f0` | `.claude/worktrees/agent-ae72058b56e9f32f0` |

Migration dates: main 2 to 9 Jan 2027 (`20270102…` to `20270109…`), agent A from 10 Jan, agent B from 20 Jan. Database test numbers: main 100 to 119 and 160 and up, agent A 120 to 139, agent B 90 to 99 and 140 to 159. Dev server ports: main 1420, agent A 1430, agent B 1440.

## Half done
- **How code reaches the app since 25 Dec:** `test/next` first (every check and the full click test, on GitHub), then the same commit to `main`, then its migrations, then `python tools/update-desktop.py` (the Windows icon abdallah opens keeps a build of its own; this gives it the live one). Rules in `CLAUDE.md`, "When each check runs".
- **Migrations waiting, for the next push:** `20270109090000_push`, `20270109100000_instructors_shown`, `20270110090000_loans_after_trying`, `20270120090000_timetables_by_level`. Count the loans, lines and items before and after.
- **Certificates:** tried and chosen: Typst on the server lays the names over the uploaded design (a PDF stays a PDF, Arabic is shaped) and gives both the PDF and the picture.
- **Figma:** its fonts load again since 26 Dec; the Arabic scanner frames are drawn. Left: Applications' top row, Groups on a phone, and the smaller ones in the ledger.
- **Phase 5, still to do:** Figma leftovers.
- **Ayoub's data:** once Loans is live, turn the team loans into groups with their members; then one last read of his database for what changed, and it is retired.
- **Phase 1 leftovers:** session files, editors for session content and instructors (with P2.13), a few Figma frames.

## Waits for abdallah
- The steps in "Steps only you can do" of `docs/for-abdallah.md`.

## Next, in order
1. Phases: 5, 7, 9, 2, 3, 4, 8. **Phase 6 starts only once abdallah gives an explicit OK for it** (25 Dec); nobody prepares, draws or builds any of it before. The others go to the main session or the agents, and are pushed once done and checked.
2. **Phase 2, Running workshops: the main session builds it** (abdallah, 24 Dec). Not made now, listed in `docs/for-abdallah.md`: Telegram (P2.16, P2.21, its part of P2.09), Discord (P2.22), GitHub (P2.20). The Inbox (P2.14) stays with phase 7 and is connected once merged.
3. **Certificates (phase 4): the main session builds them too, beside phase 2** (abdallah, 24 Dec, evening: "the main can work on both phase 2 and certificates in the meanwhile"). The design editor (P4.01) first, which needs nothing from phase 2; confirming (P4.02) once attendance is built; the tasks on the check page (P4.08) once phase 3 is.
4. **An agent that finishes its phase** (merged, pushed, green) gets phase 3, the next one phase 8, each once what it needs is merged, in a fresh worktree from the latest main. Until then it waits: phase 6 waits for abdallah’s explicit OK (25 Dec).

## Rules for several sessions
- What an agent reads first: `docs/agents-brief.md`.
- Two agents at most; never two sessions on one phase; nobody builds on, or guesses, unmerged work. The main session too: if its next phase needs phase 2, it takes another first.
- Agents: own worktree and branch, own phase's Figma page only, no push, no migration on the real database. Their first finished screen is checked before they go on; not good enough, they're stopped and abdallah is told.
- Merging: review, quick checks and the changed pages; two features together when they don't touch each other; then `test/next`, `main`, the migrations, and the agents update from main.

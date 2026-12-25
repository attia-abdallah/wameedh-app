# Where the work stands

Read this first. Short on purpose; the main session updates it at every commit, merge, agent start and agent stop (agents report, they don't edit it). Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 25 Dec 2026, 12:00.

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
- Last migrations applied (24 Dec): up to `logistics_categories` (20261231110000), and `question_pictures` (20270101090000). Not tried yet: a real file leaving the real Drive, a real account deletion, an upload for specific people, a contact's file, a question's picture, a paper's scan.

## Being built now
| Who | Phase, screen | Branch | Folder |
|---|---|---|---|
| Main session | Phases 2 and 4 together. Committed, not pushed: Applications (P2.01 to P2.04), Results to send (P2.19), Groups and teams (P2.05). Written, not committed, being compared with Figma: check-in (P2.06, P2.07), attendance (P2.08), Message (P2.09), Reminders and their answers (P2.10, P2.11), Who’s coming (P2.12), the workshop team (P2.13), Activity (P2.17), Email people (P2.18), the certificate designs (P4.01, P4.10) | `main` | the main folder |
| Agent A | Phase 9, Logistics, to the very end: Loans wait to be merged (`e7c3b8f`); one export window, Add from a file (P9.10) and Public components (P9.11) are committed and being checked | `worktree-agent-a70395a2a8cbb73a7` | `.claude/worktrees/agent-a70395a2a8cbb73a7` |
| Agent B | Phase 7: Timetables (P7.09, `9bcb4b9`) finished, its full click test is running, then it is merged; My schedule and Who’s free (P7.10, P7.11) committed; Inbox (P2.14) written, being checked; then tasks, meetings, club tickets | `worktree-agent-ae72058b56e9f32f0` | `.claude/worktrees/agent-ae72058b56e9f32f0` |

Migration dates: main 2 Jan 2027 and on (`20270102…`), agent B 30 Dec, agent A 31 Dec 2026. Database test numbers: main 100 and up, agent A 80 to 89, agent B 90 to 99. Dev server ports: main 1420, agent A 1430, agent B 1440.

## Half done
- **Not pushed yet (24 Dec, evening):** Applications, Results to send, Groups and teams, Secretary's new name. Every check passed (lint, design rules, app and database tests, walks of the three workshop pages and Secretary); the full photo comparison passed too (25 Dec); left: the full click test, stopped at 1200 of 1500 steps on 25 Dec when the PC ran out of memory. It starts again after agent B’s and now goes on from where it stopped. Then push, CI green, and in order: papers, papers_write, review_applications, application_reviewed, applicant_added, workshop_manage, send_results, groups_and_teams.
- **Certificates:** tried and chosen: Typst on the server lays the names over the uploaded design (a PDF stays a PDF, Arabic is shaped) and gives both the PDF and the picture.
- **Figma, when its fonts load again:** Applications' top row, Groups on a phone.
- **Agent A:** Loans can be merged alone at `e7c3b8f`; never `3d9fdfc`, which doesn't compile. **Agent B:** the first Timetables screen (`9937d12`) was looked at beside Figma: good.
- **Phase 5, still to do:** Figma leftovers.
- **Ayoub's data:** once Loans is live, turn the team loans into groups with their members; then one last read of his database for what changed, and it is retired.
- **Phase 1 leftovers:** session files, editors for session content and instructors (with P2.13), a few Figma frames.

## Waits for abdallah
- The steps in "Steps only you can do" of `docs/for-abdallah.md`.

## Next, in order
1. Phases: 5, 7, 9, 2, 3, 4, 8, 6. Then "First to tackle after the plan".
2. **Phase 2, Running workshops: the main session builds it** (abdallah, 24 Dec). Not made now, listed in `docs/for-abdallah.md`: Telegram (P2.16, P2.21, its part of P2.09), Discord (P2.22), GitHub (P2.20). The Inbox (P2.14) stays with phase 7 and is connected once merged.
3. **Certificates (phase 4): the main session builds them too, beside phase 2** (abdallah, 24 Dec, evening: "the main can work on both phase 2 and certificates in the meanwhile"). The design editor (P4.01) first, which needs nothing from phase 2; confirming (P4.02) once attendance is built; the tasks on the check page (P4.08) once phase 3 is.
4. **An agent that finishes its phase** (merged, pushed, green) gets phase 3, the next one phase 8, each once what it needs is merged, in a fresh worktree from the latest main. Until then it waits: phase 6 is last, nobody starts it early (abdallah, 24 Dec).

## Rules for several sessions
- What an agent reads first: `docs/agents-brief.md`.
- Two agents at most; never two sessions on one phase; nobody builds on, or guesses, unmerged work. The main session too: if its next phase needs phase 2, it takes another first.
- Agents: own worktree and branch, own phase's Figma page only, no push, no migration on the real database. Their first finished screen is checked before they go on; not good enough, they're stopped and abdallah is told.
- One finished feature is merged at a time: review, all checks and Figma comparisons again on the merged code, push, migrations once CI is green, then the agents update from main.

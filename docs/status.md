# Where the work stands

Read this first, then `docs/handbook.md`. Short on purpose; brought up to date each time a feature goes live or the work is left. Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 29 Dec 2026, 17:25. (Stopped from 26 to 29 Dec: weekly limit.)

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
- Notifications in the browser and the Windows app (P2.15), who teaches, Loans after trying them, Timetables by level: live since 26 Dec (2ed9cb5), migrations applied and compared.

## Being built now
**The push that waits, on `phase-4`** (folder `.claude/worktrees/phase-4`; merges on `next`, folder `.claude/worktrees/next`): certificates: confirming (P4.02, P4.04), My certificates (P4.06), the check page (P4.07); the loading fix of the design page; an application's files, own group and team, "Free on", Message for the people ticked, a draft's team; the text editor with a session's text and files (P1.07, P1.15) and a crash fix in Sessions.

**Left by the two agents** (stopped 29 Dec, everything committed, nothing pushed; taken over one at a time, in "Next"):

| What | State | Branch and commit | Hand-over |
|---|---|---|---|
| Club tickets and tasks (P7.01, P7.02, P7.03, P7.12, P7.13) | written; the last commit was never compiled, clicked or photographed; formatted text and albums in a reply missing | `worktree-agent-ae72058b56e9f32f0`, 9186dd1 | `docs/handover-phase-7.md` there |
| Meetings (P7.14) | only the database and its tests (leave it out when merging tickets) | same branch, 8276492 | same |
| Tasks and hand-ins of a workshop, learning space (P3.01 to P3.07) | database and server built and tested; the seven screens written but never compiled, without texts, styles, addresses | `phase-3-learning`, a73c2f9 | `docs/handover-phase-3.md` there |

New migrations: a date after the last one on any branch (`git log --all --name-only -- supabase/migrations`). `20270120100000_mentors_manage` replaces `my_powers`: check no newer one exists before merging it. Database tests used: up to 167.

## Half done
- **How code reaches the app since 25 Dec:** `test/next` first (every check and the full click test, on GitHub), then the same commit to `main`, then its migrations, then `python tools/update-desktop.py` (the Windows icon abdallah opens keeps a build of its own; this gives it the live one). Rules in `CLAUDE.md`, "When each check runs".
- **Migrations waiting, for the next push:** `20270109110000` to `20270109160000` (six), then `20270110100000_session_content`: dated before some already applied, on purpose; it doesn't depend on them.
- **Certificates:** tried and chosen: Typst on the server lays the names over the uploaded design (a PDF stays a PDF, Arabic is shaped) and gives both the PDF and the picture.
- **Figma:** its fonts load again since 26 Dec; the Arabic scanner frames are drawn. Left: Applications' top row, Groups on a phone, and the smaller ones in the ledger.
- **Phase 5, still to do:** Figma leftovers.
- **Ayoub's data:** once Loans is live, turn the team loans into groups with their members; then one last read of his database for what changed, and it is retired.
- **Phase 1 leftovers:** a few Figma frames.

## Waits for abdallah
- The steps in "Steps only you can do" of `docs/for-abdallah.md`.

## Next, in order (one session, one feature at a time, each up to live)
1. The push that waits: certificates, the loading fix, the application features, the text editor.
2. The rest of phase 4: fitting a name (P4.03), editing one certificate (P4.09), the list of all and Create (P4.10), the reveal (P4.05), feedback (P4.11, P4.12). P4.08 needs phase 3's tasks.
3. What the two agents finished: club tickets, then tasks (phase 7), then session content and hand-ins (phase 3). Their hand-overs: `docs/handover-phase-7.md` and `docs/handover-phase-3.md`, on their branches until merged.
4. The rest of phase 7 (meetings), then phase 3, then phase 8, then the leftovers of phases 2 and 9 (Android notifications wait for a file from Firebase).
5. **Phase 6 starts only once abdallah gives an explicit OK for it** (25 Dec); nothing of it is prepared, drawn or built before. Before it, once phases 4, 7, 3 and 8 are done, ask abdallah whether their ideas in for-abdallah and Alumni come first ("maybe", 29 Dec). Then "First to tackle after the plan" in for-abdallah.
Not made now (abdallah, 24 Dec): Telegram (P2.16, P2.21), Discord (P2.22), GitHub (P2.20).

# Where the work stands

Read this first, then `docs/handbook.md`. Short on purpose; brought up to date each time a feature goes live or the work is left. Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 1 Jan 2027.

## Pick up here (30 Dec)
**Keep going without abdallah** (abdallah, 30 Dec: "keep building and testing and pushing and updating continusely"): one item after the other, each up to live, until only two things are left, which need them: the ideas and questions in `docs/for-abdallah.md`, and phase 6. Every rule and check stays. Said again the same evening: "work indefenetively till done don't stop or stay idle for no thing (unless u have to)". When this list looks empty, compare the vision, the screen map and the ledger with the app line by line, and build what is missing.
**Phase 6 first (abdallah, 31 Dec: "Build phase 6").** It goes before the rest of their ideas. In this order, each up to live:
   1. Projects: the tab, the editor, a project, asking to join, applications (P6.06, P6.07, P6.08). Built, compared with Figma and sent live on 31 Dec (`app/projects.rs`, `screens/projects.rs`, `project.rs`, `project_form.rs`, `project_requests.rs`; migration `20270206090000`). How to try it: block 23 of `docs/for-abdallah.md`. Left out: a project's repository, which needs a GitHub App only abdallah can create (step 9 there).
   2. The project space (P6.19): built, compared with Figma and live since 1 Jan (a68c99e) (`app/project_space.rs`, `screens/project_space.rs`, `debug/project_space.rs`; migration `20270207090000`; its task files go through `server/src/workshop_tasks.rs`, `Kind::Project`). Block 24 of `docs/for-abdallah.md`. Left out: the repository (GitHub App).
   3. Club, About and the first-year guide (P6.01, P6.02, P6.17): built, compared with Figma on 1 Jan (`app/club_home.rs`, `app/club_text.rs`, `screens/club.rs`, `about.rs`, `guide.rs`, `club_text.rs`; migration `20270208090000`; a video from YouTube or Drive in any text, `Block::Clip`). Block 25 of `docs/for-abdallah.md`. Each next slice adds its row to the tab's list.
   4. Achievements (P6.03 to P6.05): built, compared with Figma on 1 Jan (`app/achievements.rs`, `screens/achievements.rs`, `achievement.rs`, `achievement_form.rs`; migration `20270209090000`; their uploads are `ACHIEVEMENT_PURPOSE` in `server/src/workshop_tasks.rs`). Block 26 of `docs/for-abdallah.md`. Members' projects (P6.20, P6.21): built, compared with Figma on 1 Jan (`screens/member_works.rs`, `member_work_form.rs`; migration `20270210090000`), the same table and the same editor underneath. Block 27.
   5. Members and News (P6.22, P6.23).
   6. The club calendar and the team page (P6.24, P6.25).
   7. Opportunities (P6.09 to P6.11), then competitions' teams (P6.14, P6.15). Discord (P6.16) needs a bot only abdallah can create.
   8. Sponsors, the partnership form and the page's editor (P6.12, P6.13, P6.18).
   With them: what waited for phase 6 in the ledger and `docs/for-abdallah.md` (badges "On a team" and "Builder", lending to a project, "people making a project" in who sees the components, the list of places).
   **Put aside for it:** a design's own fields in Create. The plan: `{Rank}` written in a text is a field of the design's own; `certificates.fields jsonb` keeps each one's values; Create and Edit ask for them, under Design; To confirm shows "2 fields to fill", never ticked, and Confirm waits until they are filled; no line zone, no line asked for a workshop's. Draw first (nothing is drawn yet).

**How to go on:** never stop just to wait for GitHub or a release (`CLAUDE.md`, "How the work goes", 2; handbook, "While something runs").

**Everything left before that point, in order** (30 Dec, the screen map against the ledger; `CLAUDE.md`'s order: finish 4, then 7, 3, 8, then what is left of 2 and 9):
1. Feedback (P4.11, P4.12) and its form before the reveal: live since 30 Dec (146f6df).
2. Meetings (P7.14): live since 30 Dec (e862706), with what tickets left out. "A question for everyone" and pictures in a text (From Media) came on 31 Dec.
3. What tickets left out: live since 30 Dec.
4. Phase 8: inactive and active again (P8.02, P8.03) and attendance of one person (P8.04) live since 30 Dec (6fbb000). Badges and stars (P8.01) live since 30 Dec (fb1cf2a). The year recap (P8.05, P8.06, P8.09, P8.11) and Alumni's page (P8.08) live since 30 Dec (041c825).
5. The notifications' Android side (P2.15): written on 30 Dec (`src-tauri/android`, `tools/android-notes.py`); compiled on GitHub only, never seen on a phone: it waits for Firebase and the signing key, steps 7 and 8 of `docs/for-abdallah.md`. Telegram (P2.16, P2.21) needs a bot only abdallah can create, and was put off by them (24 Dec).
6. The additions in Figma, and French and Frostlight once per phase: done for every phase on 30 Dec. The states that were built and never drawn (314 frames) are in Figma since 31 Dec, each phase in its section "P… Built states, from the app" (handbook, Figma, for how). P2.12 is drawn (31 Dec, English). Figma's fonts come and go from one minute to the next: IBM Plex Sans (English, French) and Noto Sans Arabic often don't load together, so draw one language per script and try again later. Every page was also photographed on 30 Dec in English, Arabic and French with `tools/shots.mjs`' checks, the two full stops one included.

7. **Drawn and decided, but never built** (all done on 31 Dec; found on 30 Dec by reading the ledger's notes that waited for a phase, since live). Each checked in the code first, then built in this order, a few per release:
   - Done on 30 Dec: "you're in" in the week, how many attended, seats for applications when declined, past tickets, the notes when a session or a group is deleted; a title for one workshop only; club sessions in My schedule.
   - Done on 31 Dec: "A question for everyone" in a meeting; which answer keeps somebody from applying; files in the fields admins fill in; the member card's resistor bands. `docs/for-abdallah.md`, 1, block 16 has how to try each.
   - Done on 31 Dec: Figma's words against the app's, every page of every phase but 6; every ledger row "to compare" compared; From Media in any text, the phone's certificates, what a missing answer says, GitHub linking as drawn.
   - Done on 31 Dec: the vision, the screen map and the flow map (every journey, every exit) against the app. Built from it: the note to whoever is tagged, "Open a ticket" on a late loan. Questions from it: how long the audit log is kept, copying a past workshop.

   - Done on 31 Dec: what was kept and read by nothing, and what the app could show and nothing opened. Built from it: seats left on a workshop's page, search by instructor, suspending withdraws applications, several choices and a file on the profile, every locked answer opens its unlock, answers "Everyone" sees on the public profile, Apply asks for the required answers first, attendance, certificates and write-offs in the audit log, certificates in a workshop's Activity. Steps 32 to 40 of block 16 in `docs/for-abdallah.md`.
   - **Nothing unbuilt is known** outside `docs/for-abdallah.md`, phase 6, and the website (not designed; its own repo).

8. **abdallah's ideas** (`docs/for-abdallah.md`, part 4), since nothing else is left and phase 6 waits for their OK: those with no open question first, a few per release.
   - Done on 31 Dec: the calendar by month and year (one control, `controls/calendar.rs`, for every date), Save always in view in Titles, Results to send from Applications, the person picked in "Don't want to appear in posts", people without a timetable in Who's free. How to try them: block 17.
   - Also 31 Dec: what the app deletes goes to "Deleted media" on the Drive (`Drive::trash`, `docs/decisions/2026-12-12-drive-layout.md`). Block 18. Left out: how much it holds, beside the upload limits.
   - Also 31 Dec, first part: names that open the person's profile over the page (`shared/names.rs::PersonName`, `app/over.rs`), where the list already knows the person's id. Block 19. Left: Activity, the audit log, Who's coming, learning, meetings, the workshop's team and groups, notes and papers (their lists only carry a name: a migration), and items' names outside Loans.
   - Also 31 Dec: a title's name in English, French and Arabic (`titles.name_fr`, `name_ar`; `screens::people::title_name`). Block 20. Left: the server's notes and emails say the English one.
   - Also 31 Dec: who sees the public components (`app.components_who`, `components.audience`; the workshops' audience editor with `OnlySee`), the condition `workshop` in every audience, and Components in Me. Block 21. Left for phase 6: people making a project, and the Club page instead of Me.
   - Also 31 Dec: certificates' colour picker (`controls/colour.rs`, for any colour) and removing any zone, the name, QR and code too, with Add to bring them back. Block 22.
   - Next: Create follows the design (a design's own fields to fill; none for what was removed).
   - Not without abdallah: emails with their own text, the profile links in forms, selecting many items, components' pictures, "Something happened" from Loans, a design that isn't A4.

**0. The real database updates itself** after each release since 30 Dec (abdallah's yes; handbook, "Database updates"). Nothing to do by hand any more; go-live prints its one line.

**1. abdallah tests** what went live on 29 and 30 Dec: tickets, a workshop's tasks and the learning space. Their remarks first. Only `main` is left, on GitHub and on this PC.

**2. Certificates:** nothing decided is left to build. One list of places for every kind waits for phase 6, and linking a certificate to an account later, and a design's own fields in Create, are ideas in `docs/for-abdallah.md`.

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
- Certificates: confirming, My certificates, the check page (P4.02, P4.04, P4.06, P4.07); an application's files, own group and team, "Free on", Message for the people ticked, a draft's team; the text editor with a session's text and files (P1.07, P1.15). Live since 29 Dec (a83c83b), migrations applied and compared. Not tried: a certificate drawn on a design from the real Drive, a session file sent to it.

- Club tickets and tasks (P7.01, P7.02, P7.03, P7.12, P7.13): the list, a ticket and its conversation, the form with its parts, Club tickets, who can open tickets to whom. Live since 29 Dec. Left out: formatted text in a ticket (the editor exists now), an album in a reply, titles beside people found; seven additions to draw in Figma (`docs/handover-phase-7.md`).
- A workshop's tasks, hand-ins and the learning space (P3.01 to P3.07): the space with its trace, a task and handing in, a team's job, the organisers' tasks and their editor, checking and reopening, a mentor's team and sign-off. Live since 30 Dec. Never tried: a real file handed in on the real Drive, a real phone's camera. Eight additions to draw in Figma (`docs/handover-phase-3.md`).
- Certificates, second part (P4.03, P4.09, P4.10): Fit the name, Edit this certificate, every certificate in one list with the designs beside it, Create. A close button on every side panel, and an empty click closes it: the click test checks both on every page. Live since 30 Dec.
- The certificate reveal (P4.05): the light once, then the certificate, the first time its person opens it. Live since 30 Dec. The feedback form before it comes with Feedback.
- What the check page shows (P4.08), one certificate for a whole team (P4.04, P4.10) and the four certificate powers (R46). Live since 30 Dec.
- The faster release: it takes the web build and the server functions that were tested (27 minutes before, under 1 now). Live since 30 Dec.

## Being built now
Points 1 and 2 above.

New migrations: a date after the last one (`20270205300000`). Database tests used: up to 196.

## Half done
- **How code reaches the app since 25 Dec:** `test/next` first (every check and the full click test, on GitHub), then the same commit to `main`, then its migrations (by themselves), then `python tools/update-desktop.py` (the Windows icon abdallah opens keeps a build of its own; this gives it the live one). Rules in `CLAUDE.md`, "When each check runs".
- **Certificates:** tried and chosen: Typst on the server lays the names over the uploaded design (a PDF stays a PDF, Arabic is shaped) and gives both the PDF and the picture.
- **Figma:** only what point 6 above names.
- **Ayoub's data:** once Loans is live, turn the team loans into groups with their members; then one last read of his database for what changed, and it is retired.

## Waits for abdallah
- The steps in "Steps only you can do" of `docs/for-abdallah.md`.

## Next, in order (one session, one feature at a time, each up to live)
1. The rest of phase 4: fitting a name (P4.03), editing one certificate (P4.09), the list of all and Create (P4.10), the reveal (P4.05), feedback (P4.11, P4.12). P4.08 needs phase 3's tasks.
2. The rest of phase 7, then what is left of phase 3, then phase 8, then the leftovers of phases 2 and 9 (Android notifications wait for a file from Firebase).
4. **Then abdallah's ideas** in for-abdallah, "First to tackle after the plan" first (29 Dec: "so we finish the phases and tackle the for abdallah too"), and Alumni.
5. **Phase 6:** abdallah gave the OK on 31 Dec ("Build phase 6"). Its order is under "Pick up here".
Not made now (abdallah, 24 Dec): Telegram (P2.16, P2.21), Discord (P2.22), GitHub (P2.20).

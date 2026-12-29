# States audit, P0 to P4

**Started:** 7 Dec 2026, after abdallah's question about completeness.

**What it checks:** every screen against design-rules §16:
- full;
- loading (skeletons);
- empty;
- error (what failed, what to do, Retry, a code);
- long text;
- offline (only when true);
- partial;
- phone and PC;
- the in-between moments: saving or sending, done, confirmation sheets.

R15 replaces §16.7: a section with no power is hidden. The "no power" state is drawn only for a link that leads into a section.

**Status, 8 Dec 2026:** the pass is done for P0 to P4. Every state is drawn in English Night and copied to Frostlight English, Night Arabic and Frostlight Arabic. P0.16 dropped 8 Dec (R88).

**How to read it:**
- **Has** lists what was in Figma before the pass.
- **Adds** lists what the pass draws.
- A tick ✓ means drawn, in all four versions (Night and Frostlight, English and Arabic).
- "n/a" means the state can't happen on that screen. For example, a static settings page is never empty.

## P0 Foundations

| Screen | Has | Adds |
|---|---|---|
| P0.01 Launch | full, 0 / 360 ms, reduce motion | n/a (no data) |
| P0.02 First opening | full, not ticked | n/a |
| P0.03 Error page | full | n/a (one fixed message; PC already drawn) |
| P0.04 Phone shell | full, tabs 3/4, scrolled, loading, offline | n/a |
| P0.05 PC shell | full, empty inspector, collapsed, GNOME | ✓ loading, offline |
| P0.06 Ctrl+K | full, recent, no results | ✓ searching, offline |
| P0.07 Web shell | full, iPhone Safari | ✓ offline |
| P0.10 Log in | full, error, loading, offline | ✓ unknown account, too many tries (A-429); PC: error, loading, offline, unknown account, too many tries |
| P0.11 Create an account | full, empty, errors, long text | ✓ sending, offline; PC: email taken, short password, sending, offline |
| P0.12 Verify your email | full, sent, wrong code, expired | ✓ verifying, resent, offline, too many tries; PC: all of these, plus wrong code and expired |
| P0.13 Complete your profile | full, partly, error, needed to apply, scrolled | ✓ saving, not saved, offline; PC: username taken, saving, not saved, offline. Empty lock notice fixed. 8 Dec: photo (R70) on every frame; photo added, uploading, too big (F-413), wrong type (F-415) |
| P0.14 Forgot password | 4 steps, no account (phone, EN Night) | ✓ sending, wrong code, expired, too many tries, short password, saving, offline; PC: every step and error |
| P0.15 Sign-in-needed sheet | full | n/a |
| P0.16 Two-factor | dropped (R88, no two-factor) | |
| P0.17 Me | full, visitor, account, partial, loading | ✓ offline, error, long name (phone and PC); PC shows the real member card with its QR (R51) |
| P0.18 Member card | full, QR full screen | ✓ loading, offline, long name (the trace moves down) |
| P0.19 Edit profile | full | ✓ saving, saved, error, offline, long text; From the club: locked, can change. 8 Dec: photo and Contact with a Public switch per method, off by default (R70); contact, add Instagram, not a LinkedIn link, GitHub linked, GitHub refused (G-502) |
| P0.20 Settings | full | ✓ PC, signing out, offline |
| P0.21 Delete account | full | ✓ confirm, deleting, error, deleted, PC with confirm |
| P0.22 Suspended | suspended, session ended (EN Night) | ✓ PC, all versions |
| P0.30 People | full, empty, blocked, loading | ✓ PC loading, error, offline, long text; phone error, offline, long text |
| P0.31 Person | full, 5 tabs | ✓ 8 Dec: photo, Give a star, Send a notification, Contact with Public switches; Points and stars tab (points admin-only, R72), give a star (P0.49), star given, take a star back, send a notification, notification sent; loading, error, long text, phone; "Doesn't want to appear in posts" as a Filled by admins field: reason, on, not saved, log entry (PC and phone) |
| P0.32 Give a title | full (EN Night) | ✓ steps 1 to 5 (plus one event), giving, error, done. 8 Dec (R73): several titles ticked at once, New title from step 2, the title's powers come with it and go with it |
| P0.33 Powers list | full | ✓ loading, error; Pardon a loan row (R141) |
| P0.34 Titles | full | ✓ new title, no name, saving, saved, not saved, delete. 8 Dec: "powers that come with this title" (R73)  8 Dec: Shown on the board switch (R76) |
| P0.35 Right to grant | full | ✓ add someone, take back, error |
| P0.36 Suspend or ban | full | ✓ ban, suspending, done, error |
| P0.37 End of mandate | review step (EN Night) | ✓ 1 snapshot, 3 new board, ending, done, error |
| P0.38 Past boards | full | ✓ empty, loading, error, phone. 8 Dec: every person opens their public profile (R70) |
| P0.39 Audit log | full | ✓ loading, empty filter, error, phone list and entry |
| P0.40 Profile questions | full | ✓ empty, moving, delete, error, Filled by admins tab |
| P0.41 Question editor | full | ✓ no question, saving, saved, not saved; admin field (hidden from the person), admin field shown and locked |
| P0.42 Unlock an answer | full | ✓ unlocking, done, error |
| P0.43 Audience rules | full | ✓ nobody matches, unfinished rule, error |
| P0.44 Fonts | full | ✓ uploading, wrong format, uploaded, applying, applied, reset; pick a font (Use for all texts), all texts set (R139) |
| P0.45 Public profile | full | ✓ board member (contacts public), little filled, with admin powers, loading, not found (W-404), error, long text; PC |
| P0.46 Send a notification | to a selection | ✓ no title, sending, sent, not sent (N-500), received as a warning; PC. From one person: P0.31 |
| P0.49 Give a star | in P0.31 | ✓ give a star, star given, take a star back (drawn in P0.31's Points and stars tab) |
| P0.31b Same student ID, close an account | ✓ People PC and phone with a pair (filter Same student ID), person with the other account linked, close the account (reason), closing, closed (open it again), not closed (D-503); phone sheet; P0.22 account closed (phone, PC) |
| P0.48 Handover | 4 of 5 chosen | ✓ choose who, 5 of 5, confirm, set for 1 Jul (cancel), done, a chosen person left the club, not set (D-503); PC |

## P1 Creating workshops

| Screen | Has | Adds |
|---|---|---|
| P1.01 Workshops | full, visitor, day empty, loading, offline | ✓ error, long title (2 lines, then …); PC loading, error, offline |
| P1.02 Search | full, recent, no results | ✓ searching, error, offline |
| P1.03 Workshop page | 15 states | ✓ error, not found (W-404); PC loading, error |
| P1.04 Apply | full, one tap, error, uploading, sending | ✓ sent, offline, closed while filling; PC full, sending, error |
| P1.05 Application status | 4 outcomes | ✓ withdraw, withdrawn, loading, offline |
| P1.06 My tickets | full, empty | ✓ loading, offline, error |
| P1.07 Ticket | full, offline, checked in | ✓ loading |
| P1.10 Manage | full | ✓ loading, nothing for you, error, offline |
| P1.11 New workshop | full | ✓ creating, no name, name taken, not created |
| P1.12 Workshop editor | full | ✓ loading, not saved, all parts filled; phone loading, error |
| P1.13 Basics | full | ✓ saving, saved, not saved, offline (cover upload states: P1.24) |
| P1.14 Audience | full | ✓ nobody matches, saving, not saved |
| P1.15 Sessions and rooms | full | ✓ empty, delete, saving, not saved; session editor: room taken, end before start, saving; drawn 26 Dec: no text and no files, text and files, bold, a link in the text, a file being sent, not sent (F-500), too big (F-413) |
| P1.16 Date and time | A, B (EN Night) | ✓ A end before start; A and B in all versions |
| P1.17 Groups | full | ✓ delete, saving, not saved (empty n/a: always one group) |
| P1.18 Seats and closing | full | ✓ no seats, fewer than accepted, saving, not saved |
| P1.19 Form builder | full | ✓ no questions, delete, not saved |
| P1.20 Question editor | full, paragraph | ✓ no question, no file types, saved, not saved; a picture or GIF (R136) |
| P1.21 Form preview | full | ✓ long text; with a picture (R136) |
| P1.22 In preparation | full, empty | ✓ loading, error |
| P1.23 Publish | missing info, published (EN Night) | ✓ publishing, not published, all versions |
| P1.24 Upload states | all states (EN Night) | ✓ all versions |

## P2 Running workshops

| Screen | Has | Adds |
|---|---|---|
| P2.01 Workshop manage | full, mentor only | ✓ loading, error, offline, PC |
| P2.02 Applications | full, empty, loading, table, filter | ✓ error, offline, long name; PC loading, empty, error |
| P2.03 Applicant | full, flagged | ✓ loading, error, long answers (PC: inside P2.02) |
| P2.04 Decide | bulk, decline, message (EN Night) | ✓ accepting, done, error, all versions |
| P2.05 Groups and teams | full, teams | ✓ nobody accepted yet, not saved, no teams |
| P2.06 Scanner | 6 results | ✓ starting camera, camera blocked; PC (R51): every result, no camera (Q-503), camera blocked |
| P2.07 Check in by hand | full, reason | ✓ no match, checked in, offline, PC, PC ⋯ menu (opens the PC scanner) |
| P2.08 Attendance | full, waiting to sync | ✓ loading, before the session, error, PC |
| P2.09 Message | full | ✓ sending, sent, not sent, nobody to send to, empty message, PC |
| P2.10 Reminders | full | ✓ sending, sent, not sent, PC |
| P2.11 Reminder sheet | full | ✓ answered, offline (phone only: it opens from a push) |
| P2.12 Answers | full | ✓ loading, nobody answered yet, seat freed, PC |
| P2.13 Workshop team | full | ✓ person not found, remove, not saved |
| P2.14 Inbox | full, empty | ✓ loading, error, offline; PC loading, error |
| P2.15 Notifications | push designs | n/a |
| P2.16 Link Telegram | full, linked | ✓ unlink, error, PC |
| P2.17 Activity | full | ✓ loading, empty, error, PC |
| P2.18 Email people | full, sent, limit | ✓ sending, not sent, nobody selected, empty subject |

## P3 Learning space

| Screen | Has | Adds |
|---|---|---|
| P3.01 Learning space | 6 states | ✓ error; PC loading, error, offline |
| P3.02 Task | 7 states | ✓ uploading, upload failed (F-500), handing in, offline |
| P3.03 Team page | full | ✓ no job yet, loading, error |
| P3.04 Tasks (organiser) | 5 states | ✓ empty, loading, error; editor: saving, no title, not saved, delete |
| P3.05 Hand-ins | full, selecting | ✓ nothing handed in, loading, error; PC loading, error, saving |
| P3.06 My team | full | ✓ no team, loading, error |
| P3.07 Session | full, before | ✓ loading, offline, error |

## P4 Certificates

| Screen | Has | Adds |
|---|---|---|
| P4.01 Design | 12 states | ✓ complete, all versions |
| P4.02 To confirm | 10 states | ✓ error, confirming, confirmed, not confirmed; phone loading, error, offline |
| P4.03 Fit a name | full | ✓ saving, saved, not saved |
| P4.04 Organisers and teams | full, whole team | ✓ nobody yet, confirming, confirmed |
| P4.05 Reveal | flash, full | n/a (a moment, no data to wait for) |
| P4.06 My certificates | 4 states | ✓ loading, downloading, error, none yet (the section stays, R50); PC none yet; PC loading, error |
| P4.07 Verify page | 6 states | ✓ loading, error |
| P4.08 Check page settings | full, one person | ✓ saving, saved, not saved |
| P4.09 Edit one certificate | full | ✓ saving, not saved |
| P4.10 Certificates | 16 states | ✓ loading, empty, no match, error; create: creating, created, not created |

## P5 Media library (drawn 8 Dec 2026, all four versions)

| Screen | Drawn |
|---|---|
| P5.01 Media and album | ✓ home (media team), album, album for a member, PC; loading, empty, error, offline, long title; album: loading, empty session, error, offline; PC loading, empty, error |
| P5.02 Upload pictures | ✓ phone 1 where, 2 check, 3 upload, done; no album, wrong type (F-415), too big (F-413), some failed (F-500), Drive refused (F-502), offline, done for members. PC: the same plus dragging over. Photographer list and Other with a name (phone and PC) |
| P5.03 Review mode | ✓ PC one by one and Grid; rated, hidden with undo, commenting, all rated, nothing hidden, loading, not saved (D-500), offline. Phone: full, rated, hidden, all rated, loading, not saved, offline, grid, grid with 3 selected |
| P5.04 Picture | ✓ media team, member, PC; loading, not found (W-404), visibility saved, not saved, offline, hidden, photographer not known; note on people who don't want to appear |
| P5.05 Hidden | ✓ full, empty, selected |
| P5.06 Tag people | ✓ 1 type, 2 too short, 3 typing a name, username, student ID, email, phone; 4 added; no match; guest, guest added; with the view power (note on Amina) |
| P5.13 Search pictures (replaces P5.07) | ✓ phone typing a workshop, a person, a date; two terms, all of them; any of them; no match; ⋯ menu; PC typing, two terms |
| P5.09 Tags to confirm | ✓ PC full, empty, confirmed, error; phone |
| P5.11 Don't want to appear | ✓ phone full, 1 find, 2 reason, 3 added, change one, error, empty, from a tagged person; PC full, add |
| P5.12 Filter pictures | ✓ phone sheet, filtered, no match, order by rating; PC panel, filtered, review grid filtered |
| P5.10 Export an album | ✓ PC list only, with the pictures, preparing the ZIP, ready, ZIP stopped (F-500); phone |

## P6 Club and projects (drawn 8 Dec 2026, all four versions)

Navigation changed 8 Dec (R64): tabs are Workshops, Projects, Club, [Manage], Me; Inbox is a bell with a count on tab roots; the PC sidebar gets Projects. Opportunities (P6.09 to P6.11) and Projects live under the Projects tab; Club keeps About, Achievements, Our members' projects, Sponsors, First-year guide.

| Screen | Drawn |
|---|---|
| P6.01 Club | ✓ phone full, visitor, loading, error, offline; PC full, loading, error |
| P6.02 About | ✓ full, bulb pressed, flash, loading, error, long text; PC |
| P6.03 Achievements | ✓ full, loading, empty, error, offline, long text, with the post power |
| P6.04 Achievement | ✓ full, scrolled, about this competition, custom artwork, loading, not found (W-404), no files or project, with Edit; PC; present mode and next; PC loading  8 Dec (R75, R77): page with cover (picture or video, up to 3), the story, Moments, team to profiles; the story and moments, team and files, cover is a video, only a cover, a moment open, pictures asked (editors only), loading; PC Full screen button, full screen, full screen scrolled |
| P6.05 Achievement editor | ✓ PC full, new, no name, custom artwork; poster wrong type (F-415), too big (F-413), uploading, stopped (F-500); publishing, published, not published (D-500), delete; phone full, scrolled, new, custom artwork  8 Dec (R77, R78): media (covers, Moments), choose from Media, ask Media, asked Media, add a part (menu), a fact added with Remove; phone media, asked Media |
| P6.06 Projects (tab) | ✓ rebuilt 8 Dec (R64 to R66): full (Your project, Open to join, Opportunities), not on a project yet, visitor, loading, error, offline, none open, head of projects, project menu, hidden; editor, new project, no name, saving with the repository, repository not made (G-502), not saved, choose a mentor, delete; PC full, head of projects |
| P6.07 Project | ✓ rebuilt 8 Dec: full (mentor row), team not shown, 1 ask to join (part, why this project; no GitHub link), 2 sending, not sent, 3 asked, not accepted, full, already on a project, not found (W-404), accepted (repository, Open the project space), accepted with GitHub not linked, visitor; PC full, ask to join |
| P6.08 Project applications | ✓ rebuilt 8 Dec: full, mentor with one project, not this time with a word, decided (added to the repository), empty, error; PC |
| P6.09 Opportunities | ✓ full, empty, loading, error, offline; post, registration closed, not found (W-404); club competition: register, registered, organiser; PC |
| P6.10 Post an opportunity | ✓ full, empty, no link, not a link, sending, sent, not sent, declined (from Inbox); PC |
| P6.11 Opportunities to approve | ✓ full, decline with a reason, decided, empty, error; PC with preview |
| P6.12 Sponsors | ✓ web PC full (datasheet with icons, letter, pictures), loading, numbers didn't load; web phone, scrolled with the letter; in the app with Edit the page  Redone 8 Dec (R81): web PC full (pictures, president's letter, Email us, Call us, the deck, ending), loading, call us on PC; web phone full, pictures, letter, end; in the app with Edit the page. Round 2 directions E to H on page 4, not chosen |
| P6.18 Sponsors page editor | ✓ PC numbers, add a number from Instagram, typed by hand, Instagram didn't answer (G-502); letter; pictures, pictures off, moving a band; top and deck, deck wrong type (F-415), too big (F-413); add a band, built like C, publishing, published, not published (D-500), remove a band, loading. Phone: bands, numbers, add a band, published  8 Dec: default bands Top, Pictures, the letter, Ending, Numbers (off); Top has Email us, Call us and deck switches with email and phone |
| P6.13 Partnership form | ✓ web phone full, empty, missing and wrong email, sending, sent, not sent; web PC  Redone 8 Dec (R81) as a letter: full, empty, missing message and wrong email, sending, sent, not sent (D-500); web PC |
| P6.14 Team registration | ✓ 1 team, 2 members, 2 another university, 3 check, registering, registered; name taken, too few, full, already in a team, not registered (D-500), closed; PC |
| P6.15 My team | ✓ full, joined Discord, joining, Discord refused (G-502), locked, waiting to confirm; PC |
| P6.16 Teams and Discord | ✓ full, archive confirm, archiving, archived, Discord error (G-502), empty, one team; PC |
| P6.17 First-year guide | ✓ redone 8 Dec (R68): full, what a club is, why join one, when to join, Wameedh in videos, scrolled, video playing, video didn't load (G-502), loading, error; edit a part (formatted text), add a link, add a video, not a video link, not saved (D-500); PC |
| P6.19 Project space | ✓ tasks, team, about, mentor tasks (Applications, Hand-ins to check, New task), mentor team (Add someone), no tasks yet, loading, error (D-503), offline, GitHub not linked, leave, not on a project; PC mentor |
| P6.20 Our members' projects | ✓ full, with the power, one project (report, code, pictures), empty, loading, error, not found (W-404); PC |
| P6.21 Members' projects editor | ✓ list (drag, show or hide), edit one (formatted text), no title, not saved, delete |
| P6.22 Members | ✓ teams, A to Z, a skill, a name, a team, no match, loading, offline; PC teams with a person, a skill |
| P6.23 News | ✓ full, an item open, with the news power, nothing yet, loading, offline, write a post, posted, not posted (D-503); PC |
| P6.24 Club calendar | ✓ everything, mine, nothing for you, exam weeks, loading, offline, error (D-503); PC with an item beside |
| P6.25 Team page | ✓ member, head, read only, more, tasks, files, people, write the report (drafted from done tasks), report shared, new team, loading, offline, error (D-503); PC |

New error code: G-502, an outside service (Discord, Instagram, Telegram, GitHub, YouTube) refused or didn't answer.

Editors are flexible (R78): Add a part on P1.12, P1.15 session editor, P6.05, P6.06 editor, P6.10, P6.21; the menu and a removable fact drawn in P6.05. P4.09 already adds zones.

Formatted text (R69): one field with bold, italic, underline, link and, where allowed, video; drawn in P6.17, P6.21 and P0.46 (Formatted text helper `rtf` in the P6 kit). **9 Dec (R136):** adds bulleted and numbered lists, pictures (JPG, PNG, WebP, GIF), tables; drawn on page 2 Patterns, section "Formatted text: lists, tables, pictures": lists, table and picture, add a picture, a GIF, add a table, editing a table, a link, picture not read (F-415). **26 Dec:** code (R34, always left to right, Copy for readers) joins the tools. Built once, `controls/rich_text.rs` (the editor), `rich_read.rs` (the reader) and `rich_dom.rs` (blocks to nodes and back); saved as blocks, `wameedh_supa::text`, which the database checks (`app.valid_blocks`). Not drawn, built the way a table's actions are: a chosen picture's Caption box and Remove the picture; a video in the text; the address box after From a link.

## P7 Operations (drawn 8 Dec 2026, all four versions)

Direction E, Conversations (R83). Every frame in Night and Frostlight, English and Arabic.

| Screen | Drawn |
|---|---|
| P7.01 Tasks and tickets | ✓ phone full (For me), opened by me, due (Late, This week, Next week), without Club tickets, empty, loading, error (D-503), offline, long text; PC full with the ticket open, nothing open, empty, loading, error |
| P7.02 New task or ticket | ✓ phone full, to yourself, choose who, add a part (text, checklist, choices, date, file, link, person, pictures from Media), parts added, due date, no title, file too big (F-413), sending, not sent (D-500), offline, sent; PC full, parts added, choose who, not sent |
| P7.03 Ticket | ✓ phone full (I'll take it), you took it, the conversation, writing a reply with a file, sending, not sent (D-500), offline (waits to send), change status, more (edit, add people, Shown in Club tickets, unfollow, delete), add people, done (open it again), delete, loading, not found (W-404), error, long text, private, note to yourself, a letter from the sponsor page (Answer by email); PC full, more, add people, done, delete, not sent, loading, not found |
| P7.12 Club tickets | ✓ phone full, one team, empty, loading, error, a ticket you're not on (Join the conversation, Offer to help), offered to help, joined; PC full, empty |
| P7.13 Who can open tickets to whom | ✓ PC table full, changed, saving, saved, not saved, loading; phone list, one title, changed, saving, saved, not saved |
| P7.14 Meetings | ✓ upcoming, new meeting, choose people, invited (Inbox), the meeting, add to it, write the report, who came, report saved, who can see it, closed to everyone, history (PDF, CSV), nothing upcoming, not sent (D-503), place missing; PC with its report |
| P7.04 Contacts (was External relations, R118) | ✓ phone and PC: people, organisations, as a writer (own and shared only), empty, loading, error; PC no match, a group (Sponsoring), a club (External relations), Groups (admin: who reads and writes each group) |
| P7.05 Contact | ✓ full, long text, read only, company (what they gave each year), shared with, delete, not found (W-404), loading |
| P7.06 Add an entry | ✓ new (only the name needed), filled, add a part, a company, no name, wrong email, share with, saving, not saved, saved; PC filled, a company, no name, not saved |
| P7.07 Secretary (was Official papers) | ✓ phone followed, kept, empty, loading, error; PC full with the paper, kept, loading |
| P7.08 Paper | ✓ waiting, accepted, refused, kept only, update the status, add a paper, scanning with the camera, uploading, too big (F-413), no title, not saved, not found |
| P7.09 Timetables and year calendar | ✓ PC week grid, add a session, copy from another group, not added yet, year calendar, add a period, not saved, loading; phone list, one group by day, year calendar, loading, error |
| P7.10 My schedule | ✓ phone full (with a time of yours), from the timetable, change a time, no group, loading, offline, not saved, exams week; PC week grid, a time of yours |
| P7.11 Who's free | ✓ phone a time (Free, In class, Not available), a person, nobody free, during exams, loading, error; PC a time, a person |

## P8 People (drawn 8 Dec 2026, all four versions)

| Screen | Drawn |
|---|---|
| P8.01 Badges and stars | ✓ redone 8 Dec (R94). Phone: full, a badge (with its text), a badge without a text, one to get, none yet, loading, a new badge in Inbox, on the public profile. PC admin: badges, new badge (shows without approval), needs approval, uploaded mark by hand, image too big (F-413), no name, saving, not saved (D-500), give a badge, to confirm, 3 selected, confirmed (Undo), nothing to confirm, star rules, stars to give, star given, nothing to give, public profile with hover text |
| P8.02 Inactive members | ✓ PC full, 2 selected, remove their titles, removing, removed (Undo), not removed (D-500), empty, loading, error; phone full, selecting, empty, loading |
| P8.03 Active again | ✓ PC full, give titles back, given back, empty; phone full, give titles back |
| P8.04 Reliability record | ✓ new Attendance tab in P0.31 (added to every P0.31 frame): PC full, mark an absence justified, nothing yet, loading, error; phone full, loading |
| P8.05 Year recap | ✓ (R86) phone sequence: cover, the year on the trace, pictures you're in, one picture, the ones you took, thank you; loading, not ready yet, didn't load (D-503), saved as a picture, picture not saved (F-500), long name, not on the Media team, doesn't want to appear in pictures; PC full |
| P8.06 Generate the recap | ✓ PC full, without pictures they took, someone with nothing, preparing, ready, sent, not sent (N-500); phone received in Inbox, in Me |
| P8.07 Interview mode | skipped (R132) |
| P8.08 Alumni | ✓ coming soon, phone and PC |

## 8 Dec additions from the open-items list
- P4.05: feedback before the certificate (R89): phone form, nothing answered, sending, not sent (D-500); PC. All four versions.
- P0.46: Also by email switch (R93), all versions.
- P7.02: Follow it switch off by default with a hint (R97), all versions.
- P7.09 to P7.11: the week starts on Saturday (R98): grids get a Saturday column, phone day switchers get Sat, week labels say Week of Sat.

## 9 Dec additions (R101 to R107), all four versions
- P0.47 Past years: PC full, add someone (account or name only), titles for the year, saved (Undo), a year with nothing, not saved (D-500); phone full.
- P8.09 Edit one recap: PC full (a picture screen), the pictures screen, a picture removed (Undo), add a screen, screen added, empty text, saving, saved, not saved (D-500).
- P8.06: Visible forever or between two dates; Edit Amina's recap.
- P8.01: Show before it's earned in the badge editor.
- P7.11: views Find a time (and no common time), The week (and an hour selected); Now preset; what people are in.
- P7.10: Day view with now and next; Week view.
- P7.09: Sheet and Sheet, typing; Week or Sheet switch and year strip on the main frames.
- P7.07: waiting days and Write a reminder.

## Phase 9 Logistics (drawn 9 Dec), all four versions
| Screen | States |
|---|---|
| P9.01 Inventory | ✓ PC full with item panel, nothing lent, no photo, photo options, search, running low, nothing found, loading, not loaded (D-503), offline, no items yet, and since 23 Dec the photo being changed, stopped, removed with Undo and not removed, no items for the filters, and an item removed with Undo, and since 24 Dec the export window (not made, leave without exporting?), on phone too; phone full, search, loading, no items yet, more (Add an item first) |; 9 Dec: codes in the table and panel (R114), lent out (R115), ⋯ menu (Export, Add from a file, template); grid view on PC (with the item panel) and phone (R121)
| P9.02 Item | ✓ PC full, nothing lent, no photo and no description, write off, write off without reason, written off (Undo), not saved (D-500), and since 23 Dec own fields, and since 24 Dec add more, added more (Undo), more written off than there are; phone full, no photo, photo options, loading, and since 23 Dec more, write off, written off (Undo), own fields, and since 24 Dec add more, added more; both since 25 Dec Shown on the public list (switch), not saved |
| P9.03 New or edit item | ✓ new, filled, photo uploading, photo too big (F-413), not a photo (F-415), no name, already there, own field, saving, not saved, remove blocked while lent, and since 23 Dec a new field without a name, a code used by another item, fewer than are lent, and since 24 Dec the category menu, a new category and one already there, a field's name offered, the order of the fields; phone new, filled, and since 23 Dec edit, and since 24 Dec the same as on PC but the category already there |; 9 Dec: Code field, code taken
| P9.04 Lend | ✓ to a team, to a person, choose who, without an account, more than in the cabinet, saving, lent (Undo), not saved, and since 24 Dec new group (adding a member, a lead without an account); phone to a team, choose who, new group. 25 Dec: Lent on (an earlier day), Back by before it, Add items (a step with ticks), a letter wrong, nothing found (PC and phone) |
| P9.05 Take back | ✓ everything, part of it, saving, taken back (Undo), not saved, and since 24 Dec more than were lent; phone part of it; R141, R143: with Pardon, pardon (any number of each), nothing picked, pardoned (PC and phone). 25 Dec: in two steps, which came back (Select all), then how many; Something happened (came back broken, won’t come back); one item on its own (PC and phone) |
| P9.06 Loans | ✓ out now (late first), search, history, nothing out, loading, not loaded; phone out now, nothing out. 25 Dec: a take back corrected, Correct, Correct when the pieces aren’t in the cabinet, not saved; items open (PC and phone) |
| P9.07 Borrower | ✓ a team, a person (late, Write a reminder), without an account, receipt preview, and since 24 Dec link to an account, a group (its lead without an account), edit the group; phone a team, link, a group, edit the group. 25 Dec: each item taken back on its own; the receipt with the club’s identity |
| P9.08 Categories | ✓ full, rename, merge, merged (Undo), add, name taken, and since 23 Dec a category without items and not saved; phone full, and since 23 Dec options, rename, add, merge |; 9 Dec: category codes, code taken
| P9.09 My loans | ✓ phone full, nothing; PC full. 25 Dec: items open for whoever sees the inventory |
| P9.10 Add from a file (replaces Import, R111) | ✓ PC choose (columns explained, template), can't be read (F-415), no Name column (F-400), reading, check: new, added to items you have (same name without a code asks), not added (download the rows), adding, added (Undo this file), undo, can't undo while lent, and since 24 Dec photos being sent and not sent, the same file found again, undone, not saved, the inventory changed meanwhile; phone choose, check (new, not added), added, and since 24 Dec photos not sent, not saved |
| P9.11 Public components | ✓ member, with counts (power), manage (hidden item), synced, one component, nothing found, and since 24 Dec manage in the app (without Sync), add one, removed (Undo), loading, not loaded, no components yet; phone member, with counts, and since 24 Dec manage, one component, add one |

| P8.05 Year recap (9 Dec) | Story screens redrawn in A, one trace: opening, year, numbers, stars, pictures and videos, one picture, ones you took, the light (before the tap and a flashing motion frame), thank you; saved, not saved, long name, loading, not ready, didn't load. |
| P8.10 Your pictures and videos (9 Dec) | Full, videos only, loading, didn't load (D-503), PC full. Nothing tagged: the entry doesn't show. |
| P8.11 Recap templates and screens (9 Dec) | Templates list, add a template, editor on a screen, a text layer, a number shown as stars, background not read (F-415), add a screen, add a layer. PC only; phone read-only list noted. |
| P1.07 Ticket (9 Dec, R128) | Full (QR small), code open, offline (open), checked in, loading. Old QR-only frames in Archive. |
| P5 videos (9 Dec, R127) | Album tiles with length (P5.01), uploading with a video (P5.02 phone and PC), a video in review (P5.03 PC and phone), a video paused, playing, didn't load, can't be played (P5.04 phone; playing on PC). |
| P5.14 Upload limits (9 Dec, R130) | Phone: full, both limited, none limited, error (no size), saved. PC: full. P5.02 "too big" screens kept. |
| P9.03 and P9.10 same code (9 Dec, R131) | P9.03: same code, other name (flag); added to the same code. P9.10: row with another name for a known code. |
| P2.19 Results to send (9 Dec, R134) | PC: full, waiting list, not accepted, one person's own message, sending, sent, some emails not sent (N-500), over the daily email limit. Phone: full, message to accepted. P2.04: done, held to send. |
| P2.20 Link GitHub | ✓ not linked, asked from Inbox, waiting for GitHub, linked, unlink, used by another account (G-409), cancelled, error (G-502); PC in Settings |
| P2.21 Telegram groups | ✓ PC full, add a group (code), waiting, linked, bot removed (T-403), remove the group, none yet; phone list |
| P2.22 Link Discord (9 Dec, R144) | ✓ not linked, asked from Inbox, waiting for Discord, linked, unlink, used by another account (G-409), cancelled, error (G-502); PC in Settings |
| P8.02 Inactive members (R138) | ✓ the remove dialog says where each person ends up ("After: Member" or "an account with no title"); new frame keeps Member |


## Both devices (9 Dec, R144)

Every screen now has phone and PC frames for every state, in all four versions. PC frames added for P0.15, P0.19, P1.02, P1.05, P1.06, P1.07, P1.13 to P1.18, P1.21, P1.22, P1.24, P2.11, P2.15 (Windows notifications), P3.02, P3.03, P3.04, P3.06, P5.05, P5.06, P6.03, P6.21. Phone frames added for P0.32 to P0.36, P0.40 to P0.44, P1.11, P1.19, P2.13, P4.09, P8.09, P8.11. Shown inside another screen on the other device (note in each section): P0.04/P0.05, P0.06, P1.10, P2.03, P2.04, P3.07, P7.05, P7.08.

# Wameedh app: Figma file structure and screen map

Draft 1, 7 Dec 2026. Written from `docs/your-vision.md` v3, `docs/design-rules.md` v3 and the identity guide v1.0. **Status: approved by abdallah on 7 Dec ("all recommended"), with the changes of 7 Dec folded in** (sign-up and the profile form, audience rules, view and edit powers, tagging, copper only on the trace, fonts; see [decisions/2026-12-07-review-answers.md](decisions/2026-12-07-review-answers.md)). Sections 6 and 7 record how each item was settled.

---

## 1. Who uses the app, and what they see

| Person | Account | What they get | How they become it |
|---|---|---|---|
| **Visitor** | None | Workshops (browse, read, share), Club (achievements, projects, opportunities, About, sponsor page), public certificate check. Asked for an account only when they apply, then sent back to where they were | Opens the app |
| **Account holder** (not a member) | Yes | Visitor + apply to workshops, tickets, reminders, inbox, learning space of workshops they're in, certificates, tickets to allowed targets, profile, settings | Signs up |
| **Member** | Yes + title Member | Account holder + members-only events, member card, points, projects to join | App admin gives the title |
| **Board / power holder** | Yes + titles and powers | Member + a **Manage** area showing only the tools their powers open (club-wide or for one event). Locked tools stay visible with the reason | App admin gives titles and powers |
| **Workshop team** (lead, teacher, mentor, scanner, reviewer…) | Yes + powers for one event | The tools of that one workshop, inside its page | Workshop lead or app admin adds them |
| **App admin** | Yes + App admin | Everything, plus People, titles and powers, delegation, suspensions, handover, audit log | Fixed account (and whoever they delegate to) |
| **Chairman** (teacher) | Yes + title Chairman | Member-level app + open tickets, request meetings, Teacher on chosen workshops | App admin |
| **Sponsor / company** | None needed | Sponsor page with live impact numbers, deck download, partnership form (becomes a ticket for Sponsoring, R117) | Opens the app or wameedh.tech |
| **Other club's representative** | Yes (normal account) | Submit an opportunity (hackathon, competition) with their own registration link; goes to an approval queue | Signs up, then "Post an opportunity" |
| **Alumni** | Yes + title Alumni | Question 7.6 | App admin |

### Navigation (recommendation, question 7.3)

**Phone** (bottom bar, plain with a thin indicator, max 5):

| Person | Tabs |
|---|---|
| Visitor | Workshops, Projects, Club, Me (sign in lives in Me) |
| Account holder and member | Workshops, Projects, Club, Me |
| Anyone with at least one power | Workshops, Projects, Club, **Manage**, Me |

**[Changed 8 Dec, R64]** Projects (projects to join, opportunities) is its own tab; Club keeps Achievements, Members' projects, About, Sponsors and the First-year guide. **9 Dec (R136, R137):** Club also lists News, Calendar, Members and Meetings at the top; a team's page (P6.25) opens from Members and from Me for the teams you're in. Inbox is a bell with its count at the top right of every tab. Tickets live at the top of Workshops on the day ("recognition over recall") and in Me. The member card lives in Me. The scanner opens from Manage and from a workshop's page.

**PC** (left sidebar 256 wide, collapsible to icons; mirrored to the right in Arabic):
Workshops, Projects (Projects, Opportunities), Club (News, Calendar, Members, Meetings, Achievements, Members' projects, About, Sponsors, First-year guide), Inbox, Me, then a **Manage** group listing only what the person's powers open: People, Workshop management (in preparation, running and past workshops with their feedback; abdallah 12 Dec, was "In preparation" and "Workshops"), Check-in, Media, Certificates, Logistics, Tickets, Contacts, Official papers, Timetables, Audit log (Figma P0.05, 12 Dec). Settings and the account at the bottom. `Ctrl+K` opens the command palette everywhere. Real Windows / GNOME window frame.

**Web** (proposed 7 Dec: the same Rust interface compiled to WebAssembly; also how iPhone users reach the app): under 840 px wide it uses the phone layout, above it the PC layout without a window frame. Question 7.4.

---

## 2. Figma file structure

One design file, **"Wameedh app"**, in your drafts (or the team project once your seat is Full, section 6 of the reply). Pages:

| Page | Holds |
|---|---|
| `Cover` | File name, status per phase (in progress / for review / approved with date), links to every page |
| `0 Identity` | Variables (Theme collection with Night and Frostlight modes; spacing, radius, stroke, motion as number variables), text styles (Latin and Arabic scales), logo and wordmark masters imported from `identity/`, copper flat and brushed, the trace and vias |
| `1 Components` | Buttons, fields, rows, sheets, dialogs (Windows and GNOME order), tab bar, PC sidebar, window frames, icons (Lucide set to 1.5 / 2, club icons), QR plate, trace, skeletons, every component's states |
| `2 Patterns` | Cross-cutting screens used everywhere: states (loading, empty, error, long text, offline, blocked, partial), export sheet, share link, missing-info check, people picker, undo bar, sign-in-needed sheet, `Ctrl+K` palette, 404 |
| `3 Flow map` | Drawn 9 Dec (R140, full pass R142). Sections 1 to 11: where everything lives, 42 journeys (getting in, attendee, projects and club, tickets and time, organising, certificates and media, app admin, logistics, ways in from outside, every kind of person: account holder, member, one power, workshop team, Chairman, app admin and delegates, another club, sponsor, alumni, suspended or closed). Sections 12 to 21: every exit of all 171 screens, phase by phase (722 exits), read from the buttons in their frames. Each box shows the screen number and state count and links to it. States stay inside screens; an error is drawn when it sends you elsewhere |
| `4 Directions` | The 3 to 5 directions for each key screen (home, workshop page, member card, achievements, sponsor page), with the most conventional one flagged; the chosen one is marked and the others archived |
| `P0 Foundations` … `P9 Logistics` | One page per phase (section 4). P6 is `P6 Club and projects`; Logistics has its own page `P9 Logistics` (7 Dec) |
| `Archive` | Rejected directions and replaced versions, never deleted |

**On every phase page,** each screen is one Figma **Section** named with its id (for example `P0.10 Log in`). Inside a section (question 7.1 sets how many):

| Row | Frames |
|---|---|
| Phone, full | EN Night, EN Frostlight, AR Night, AR Frostlight, FR Night (where text length matters) |
| Phone, states | Loading, empty, error, long text, offline, blocked, partial, each in EN Night, plus AR Night where the layout changes |
| PC, full | Same as phone, 1440 × 900 window |
| PC, states | Same as phone |

Frostlight frames are the same frames with the Theme variable mode switched, so they never drift from Night. Arabic frames are mirrored copies (Figma can't flip a layout by mode). A state that doesn't exist for a screen is written as "Not applicable: reason" in the section instead of being invented (a log-in screen has no empty state).

Frame names: `P0.10 Log in / phone / night / en / full`. Phone frame 393 × 852 for the frames drawn so far; from 7 Dec phone frames are Android first (your S24+ is 384 × 832, Android status bar and gesture bar). PC 1440 × 900, Windows and GNOME (Linux) frames.

---

## 3. Shared rules for every screen in this map

- Each screen declares **Discovery** or **Operational** mode (design-rules 8). Marked **D** or **O** below.
- Every list has export (PDF and CSV) and, where public, a share link.
- Every tool a person can't use stays visible as **blocked** with the reason, inside Manage.
- **Real content** from the club: Roboko 2026 first place, Roboko 2025 third place, workshops like Embedded Systems (STM32), PCB design in KiCad, Python for engineers, Linux, Git and the terminal, rooms like A103 and Lab B12, the 82 real items of Ayoub's inventory, real names only with your permission (question 7.11).

---

## 4. Screens, by phase

Key screens with 3 to 5 directions are marked ★.

### Phase 0. Foundations

**First opening and shells**
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P0.01 | Launch with the flash | D | All | The flash (1 s), then the bulb rises and the name arrives under it, about 1.5 s; a tap skips it; once per cold start (11 Dec). Reduce Motion version. PC: inside the real window |
| P0.02 | First opening: language and the terms line | D | All | One screen: English / Français / العربية, "I agree to the terms and conditions" (link opens 404), continue. No other prompt |
| P0.03 | 404 "cold solder joint" | D | All | Where the terms link goes for now |
| P0.04 | Phone shell | O | All | Tab bar: Workshops, Projects, Club, Me for visitors and accounts (4), plus Manage for power holders (5), Inbox as the bell (R64, note updated 9 Dec); top bar plain and scrolled-under (glass) |
| P0.05 | PC shell | O | All | Sidebar expanded and collapsed, Windows and GNOME frames, split view template, empty inspector |
| P0.06 | Command palette `Ctrl+K` | O | All on PC | Recent, jump to, actions allowed by powers |
| P0.07 | Web shell | O | Browser, iPhone Safari | Phone and PC breakpoints, "Add to Home Screen" line in Me on iPhone Safari only (for push) |

**Accounts**
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P0.10 | Log in | O | Visitor | Username, email or phone + password; link to sign up and forgot password |
| P0.11 | Create an account | O | Visitor | Friendly no-commitment line; three fields only: full name, email, password (decided 7 Dec) |
| P0.12 | Verify your email | O | New account | Code entry (pasteable, autofill), resend, change email, expired code |
| P0.13 | Complete your profile | O | New account | Right after the account opens: the admin's profile questions (phone, student ID, unique username, IGEE student, level and group, where you heard about the app, what you knew about Wameedh). States: required vs optional, username taken, a question that locks once answered (says so before saving), partly done, "needed to apply" when coming from Apply |
| P0.14 | Forgot password | O | Visitor | Identifier → email sent → code → new password → signed in |
| P0.15 | Sign-in-needed sheet | O | Visitor | From Apply or any account-only action; returns to the same place |
| P0.16 | Two-factor code | dropped | | No two-factor (R88, 8 Dec) |
| P0.17 | Me | D | Account, member | Name, titles, level and group, my tickets, certificates, points (P8), member card entry, settings |
| P0.18 ★ | Member card | D | Member | Phone-first object with member number in Plex Mono, no copper except a drawn trace if a direction uses one, QR on a white plate; long-press resistor bands easter egg. PC: shown in Me, smaller |
| P0.19 | Edit profile | O | Account | Name, email and the profile questions; locked answers shown read-only with "ask an admin to change this"; what others can see |
| P0.20 | Settings | O | All | Language, theme, notifications by type, Telegram link (P2), privacy contact email, terms, about the app, sign out |
| P0.21 | Delete account | O | Account | What's removed (the login, the profile for other members) and what stays (everything they did and uploaded, certificates; 23 Dec), can't be undone |
| P0.22 | Session ended / suspended | O | Suspended person | Calm, says who to write to |

**Titles, powers and the admin people screen**
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P0.30 | People | O | Admin, powers | Phone list; PC dense table + inspector. Search by name and username; by email, phone or student ID only with the power. Filters by title, level, group, inactive |
| P0.31 | Person (admin view) | O | Admin | Titles, powers with scope, per-event powers, history, log entries, suspend or ban. "Doesn't want to appear in posts" is one of the Filled by admins fields, with a reason for the log; Media changes it too (8 Dec) |
| P0.31b | Same student ID, close an account | O | App admin | R138: two accounts with one student ID sit together in People (lighter background, a line on the leading edge, "Same student ID" under them, a filter); the person's page links the other account. Close the account: reason for the log; can't sign in, history stays, can be opened again; sign-in then shows "This account is closed" (P0.22, A-410) |
| P0.32 | Give a title | O | Admin, delegates | Pick person (privacy-aware picker) → pick titles → every power listed with a view and an edit tick, the title's defaults pre-ticked → club-wide or one event → review → save |
| P0.33 | Powers list | O | Admin | The full catalogue grouped (Workshops, People, Media, Club, Operations, Points), each with view and edit columns; per-event overrides |
| P0.34 | Titles | O | Admin | Create or edit a title, custom titles too; the powers it comes with are granted while the person holds it (R73) |
| P0.35 | Right to grant powers | O | Admin | Delegate and take back |
| P0.36 | Suspend or ban | O | Admin | What happens (sessions end, Telegram and Discord removal, history kept), reason, confirm |
| ~~P0.37~~ | ~~End of mandate~~ | O | Admin | **Archived 9 Dec (R138), replaced by P0.48 Handover.** Was: Snapshot outgoing board → review powers being lowered → new board from title defaults |
| P0.38 | Past boards | D | All (public part) | By year; also shown on About |
| P0.39 | Audit log | O | Question 7.9 | Filters (powers, attendance overrides, certificates, write-offs, bans), entry detail with old and new values; append-only note |
| P0.40 | Profile questions | O | Admin | The list of profile questions (reorder, required, who sees answers, locks once answered, autofills applications), preview as the person sees it |
| P0.41 | Profile question editor | O | Admin | Same field types as the application form builder (P1.20), plus lock and autofill settings |
| P0.40b | Filled by admins | O | App admin | The admin fields (Gender, Member card, Joined, Doesn't want to appear in posts); each: the person sees it or not, can change it or locked (editor in P0.41) |
| P0.42 | Unlock an answer | O | Admin | From the person (P0.31): unlock one locked answer, with a reason in the audit log |
| P0.43 | Audience rule editor | O | Admin, edit powers | "Who can see" and "who can apply": public (no account), accounts, members, titles, picked people, or conditions on profile answers and powers with and / or; live count of matching people. Reused by P1.14 and every audience field |
| P0.44 | Fonts | O | Admin | One Latin and one Arabic font per kind of text: club name (default: the drawn wordmark), large titles, headings, body, buttons, labels, numbers and codes (R18); upload a font file; preview; reset to IBM Plex. 9 Dec (R139): Use for all texts in the font menu |
| P0.45 | Public profile | D | All | Photo, titles, stars, public contacts, projects, achievements; opened from People search, past boards, teams, tags (R70, R74) |
| P0.46 | Send a notification | O | Notify people | To one person or a selection: a note or a warning, formatted text; Inbox and push (R71) Also by email switch for people with notifications off (R93, drawn 8 Dec). |
| P0.47 | Past years | O | App admin | Pick an academic year; who held which title (board, teams, everyone with a title); add people without an account and link them later; log (R102, drawn 9 Dec) |
| P0.49 | Give a star | O | Give stars | One star with a reason; the star shows on the public profile, the reason only in the log (16 Dec); badges are what show a reason in public (R72). Drawn inside P0.31 (Points and stars tab) |
| P0.48 | Handover | O | App admin (or delegated) | R136, direction A: titles down the trace, the next holder for each, hand over on a date (titles and powers move at 00:00, outgoing people become members, Past years keeps who held what); change or cancel until then. No elections (the club doesn't run them) |

### Phase 1. Creating workshops (and the attendee side they feed)

The vision's phase table doesn't place the attendee screens (home, workshop page, apply, ticket). They exist today and change with the new rules, so I put them here, next to the editor that produces them (question 7.5).

**Attendee side**
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P1.01 ★ | Workshops (home) | D | All | Next ticket on the day, what's open now, this week; visitor vs member vs power holder versions |
| P1.02 | Search and filters | O | All | Filters kept in the URL on web |
| P1.03 ★ | Workshop page | D | All | Led by its cover (or no image at all), custom artwork version, sessions as the trace, room, teachers; states: open, members only, set list (not on it), not eligible by a rule ("for IGEE students"), public competition seen without an account, closed, applied, accepted, full, past |
| P1.04 | Apply | O | Account | One-tap apply (no questions) or the form: every question type as the applicant sees it, file upload to Drive, required marks, errors |
| P1.05 | Application status | O | Applicant | Trace: applied → reviewed → accepted / waitlist / declined (calm wording), withdraw |
| P1.06 | My tickets | O | Account | Upcoming and past |
| P1.07 | Ticket | O | Accepted | 9 Dec (R128): a card like the member card with the QR small in the corner; tap the QR and it grows to full width with the code and name under it. QR on a white plate; "No connection. This ticket still scans." only when offline; "Checked in at 09:12" after scan |

**Creating (powers: create, edit)**
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P1.10 | Manage | O | Power holders | Today, workshops in preparation for my powers, my tools (locked ones with reason) |
| P1.11 | New workshop (name only) | O | Create | Creates the draft |
| P1.12 | Workshop editor | O | Edit | Parts with filled / missing; each missing part is a preparation ticket for the right power; who can see the draft |
| P1.13 | Basics | O | Edit, media, learning | Name, one-line summary, description, cover, background artwork |
| P1.14 | Audience | O | Edit | Who can see and who can apply, with the audience rule editor (P0.43): public, anyone with an account, members only, set list, or conditions on profile answers |
| P1.15 | Sessions and rooms | O | Edit | Default room; session list; session editor (title, date, start, end, room override, things to prepare, its text in the formatted text editor, files and links; built 26 Dec). Session content opens the same page: who was only asked for the content changes the text and files alone |
| P1.16 | Date and time picker | O | Edit | Calendar + clock with the faint start time while picking the end; 2 variants to judge (experimental) |
| P1.17 | Groups | O | Edit | Groups with their room and, rarely, their own times |
| P1.18 | Seats and closing | O | Edit | Seat count, private (default) / public; the 5 closing options |
| P1.19 | Form builder | O | Edit | No questions toggle; question list with reorder (drag + "Move to…"), duplicate, delete, required |
| P1.20 | Question editor | O | Edit | 11 types; file limits (format, size, count); auto-flag rule. **9 Dec (R136):** a 16th type, Picture or GIF, shown between questions with a caption; nothing to answer |
| P1.21 | Form preview | O | Edit | As the applicant sees it (with a picture, 9 Dec) |
| P1.22 | Workshops in preparation | O | Media, learning, events… | Preparation tickets by my powers; ticket → fill the part |
| P1.23 | Publish | O | Publish | Missing-info check → publish anyway → published, share link |
| P1.24 | Upload states | O | All uploaders | Uploading, done, too large, wrong format, failed with retry (pattern) |

### Phase 2. Running workshops
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P2.01 | Workshop manage | O | Workshop team | Tools by workshop powers, today's session |
| P2.02 | Applications | O | Review | Filters, sort, flagged applicants at the bottom with a quiet marker; PC table + inspector |
| P2.03 | Applicant | O | Review | Answers, files, reliability record, availability from schedules, reviewer notes |
| P2.04 | Decide | O | Review | Accept, waitlist, decline with reason; over-seat warning; bulk decisions |
| P2.05 | Groups, instructors and teams | O | Manage groups | Groups with one or more instructors; optional teams inside a group, each with a mentor (7 Dec, R28 R29). Unassigned, by hand, shuffle, move, lock and unlock. When built, add its teams to `app.loan_groups()` (a `union all`), so Logistics can lend to them |
| P2.06 | Scanner | O | Check in (phone); PC: ⋯ on Check in by hand (R51) | Camera, offline queue count; results: checked in, already in, not accepted, unknown code, saved offline |
| P2.07 | Check in by hand | O | Check in | Search by code, username, ID, phone, email or from the accepted list; optional reason |
| P2.08 | Attendance | O | Attendance | Per session: present, absent, justified absence with reason; waiting to sync |
| P2.09 | Message | O | Message | To present / accepted not yet present / all accepted / one person; also send on Telegram; sent list |
| P2.19 | Results to send | O | Review | Decisions held while "Hold results until we send them" is on; by group with one message each (Inbox and email), own message per person, send all or one group; sending, sent, bounced N-500, over Gmail's daily limit. Phone and PC (R134) |
| P2.10 | Reminders | O | Push reminders | Automatic 1 day and 1 hour, push one now |
| P2.11 | Reminder half sheet | O | Attendee | From the notification: Will be there / Can't come, optional note, no pressure |
| P2.12 | Answers to reminders | O | Organizers | Who's coming, free a seat, let someone in |
| P2.13 | Workshop team | O | Lead, admin | Add by identifier, workshop powers, teachers per group, mentors, lead |
| P2.14 | Inbox | O | Account | Decisions, reminders, messages, room changes, certificates, tickets; unread without colour alone |
| P2.15 | Notifications | O | Account | Android push designs (iOS skipped 7 Dec), each type switchable |
| P2.16 | Link Telegram | O | Account | Deep link to @WameedhClubBot, linked state, unlink |
| P2.17 | Workshop activity | O | Lead | The workshop's part of the audit log |
| P2.18 | Email people | O | See the list's people | From any list: one person, ticked people, or a filter; one email each, from the club Gmail; daily limit state (7 Dec, R27) |
| P2.20 | Link GitHub | O | Account | R138: from Settings and from the Inbox note when you join a project with a repository; GitHub sign-in in the browser; linked (account, repositories you're in), unlink, G-409 used by another account, G-502 |
| P2.21 | Telegram groups | O | App admin (Telegram groups power) | R138: groups get their people like an audience (title, team, people, condition); link with /link and a code after adding @WameedhClubBot as admin; the bot adds and removes people; T-403 bot not admin |
| P2.22 | Link Discord | O | Account | R144: from Settings, the Inbox note when you join a team with a channel, and My team (Join with Discord); Discord sign-in in the browser; linked (servers you're in), unlink (you stay where you are), used by another account (G-409), cancelled, error (G-502). Phone and PC |

### Phase 3. Learning space
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P3.01 | Learning space | D | Accepted | Task on top when there is one; trace through sessions with their tasks; no GitHub dependency (7 Dec, R34) |
| P3.02 | Task and hand-in | O | Accepted | Text, link, files; submitted, returned, done; handed in once; after hand-in or deadline the Hand in button shows disabled (R147) |
| P3.03 | Team task and mentor goals | O | When turned on | Only exists if the workshop uses them |
| P3.04 | Tasks (organizer) | O | Manage tasks | Create, edit, order, what counts for the certificate |
| P3.05 | Submissions | O | Validate tasks | Per task and per person; change status |
| P3.06 | My team | O | Mentor | The mentor's team, goals, sign-off for certificates |
| P3.07 | Session | O | Accepted | One session as a page: text, code, files uploaded in the app, its task; optional GitHub link (7 Dec) |

### Phase 4. Certificates
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P4.01 | Certificate design | O | Design certificates (media team) | Standard (D2) or a design made in other software and uploaded (PDF, PNG, JPG, SVG, A4, 20 MB); upload fonts; move and resize the name field (line 1 and line 2 shown), long names Line 2, Shrink or both, line spacing, smallest size; text zones with fields and per-word styling; image zones; preview with the longest name and Arabic. States: no file, wrong format F-415, too big F-413, not A4 F-422. Phone: view only |
| P4.02 | Certificates to confirm | O | Manage certificates | Made for everyone when the last session ends, no rules, hidden until confirmed. Tabs To confirm, Held, Confirmed, Team. Add someone (account or not), Download all PDFs, Export. Person: preview, sessions, tasks, sign-off, history; Fit the name, Edit this certificate, Download PDF; Confirm or Hold; after a fix, Send again; Withdraw (app admin). States: nothing yet, loading, offline Events use the same flow: certificates only after the organisers confirm (R90). |
| P4.03 | Fit a name | O | Manage certificates | Quick fix for one name: rewrite, two lines (default), shrink, size, drag; logged |
| P4.10 | Certificates (stand-alone) | O | Create / Edit / Confirm certificates | Manage, Certificates: all certificates, filter by workshop or event (or No event), kind, state; Export, Download PDFs; Designs tab (all uploaded designs, Upload a design opens P4.01). Create a certificate page: one person or a team (members), reason for the log only, text starts as the reason, design picker with Upload a design, elements shown on the check page (text, file, link, image) |
| P4.11 | Feedback setup (12 Dec) | O | Edit the workshop or event | A Feedback part in the workshop editor (P1.12): Off by default; the switch "Ask for feedback before the certificate"; Who is asked (everyone who gets a certificate, or chosen people: a searchable checklist with "12 of 24"); the questions; Edit questions opens the form builder (P1.19, P1.20) as Feedback questions, every type including Picture or GIF, Preview as a member. Nothing locks in feedback. Phone: the part opens full screen with Save |
| P4.12 | Feedback answers (12 Dec) | O | View feedback | Manage, Certificates, a third tab Feedback. By workshop / By person switch on the left list. By workshop: workshops and events with feedback (month, answered of asked); a summary per question (counts with plain bars, every written answer with its name; pictures skipped). By person: search, every feedback the person gave, newest first, and how often they were asked. Export of what is open (PDF, CSV). States: empty, loading, error D-503, offline (saved answers). Phone: list, then the workshop or the person full screen. Direction A picked by an agent while abdallah was away; B and C on the Directions page |
| P4.09 | Edit one certificate | O | Manage certificates | Everything P4.01 has, for one person: name, line, zones, size, extra zones, another design |
| P4.04 | Organiser and team certificates | O | Confirm certificates | Everyone with a role in a workshop or event appears automatically (Organisers tab): instructors, mentors, organisers, volunteers, exhibitors; line says what they did (taught, mentored a team in, organised). Also one certificate per team (competitions): the team name on it, the members on the check page |
| P4.05 | Certificate reveal | D | Attendee | The flash, a real moment, then the certificate Before the flash, the organisers' feedback form with Skip (R89, drawn 8 Dec). Changed 12 Dec: only when the organisers turned feedback on for that workshop or event and the person is among those asked (P4.11); the questions are theirs, pictures included. |
| P4.06 | My certificates | D | Attendee | In Me (phone and PC): confirmed certificates only; preview, Download PDF, Copy the check link, share, what the check page shows. States: offline (downloaded PDF still opens), updated after a fix |
| P4.07 | Verify page (web) | D | Public | wameedh.tech/verify/{id} (phone and PC) and wameedh.tech/verify to type a code: from Wameedh, name, student ID, workshop, month, plus what admins chose; team certificates list the members; withdrawn; unknown code C-404 |
| P4.08 | What the check page shows | O | Manage certificates | Whole workshop or one person: content, workshop GitHub, each task; project text, chosen hand-in files, extra files (README), the person's GitHub repo; empty parts hidden. Name, student ID, workshop and month always; email and phone never |

### Phase 5. Media library
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P5.01 | Media | D | By visibility | By workshop, session, event, competition, trip; session media rolls up. Media team home: search, Albums, To review, Hidden; Tags to confirm and Don't want to appear sit in the ⋯ menu. Inside an album: sessions as segments, every picture in a wall. Members open albums from the workshop page and see only what is shared with them |
| P5.02 | Upload media | O | Upload media | To Drive, progress, failures. Size limits set by the app admin (R130) |
| P5.03 | Review mode | O | Rate and hide | One by one, A B C F, hide, comment; keyboard on PC . 9 Dec: previous and next arrows on the photo, One by one / Grid switch (R119) |
| P5.04 | Picture | D | By visibility | Credit, people on it, comments, who can see it. 9 Dec: videos too (paused, playing, didn't load, can't be played F-406), R127 |
| P5.05 | Hidden | O | Rate and hide | |
| P5.06 | People on the picture | O | Tag (edit power) | One search field (8 Dec): name, username, student ID, email or phone; names appear after 3 characters (4 digits); results show name and username only. Guests type freely; existing tags hidden without the view power; a note shows on anyone who doesn't want to appear in posts |
| P5.09 | Tags to confirm | O | Media power | Guest tags waiting: match to a person, confirm, or drop |
| ~~P5.07~~ | ~~Pictures of a person~~ | | | Replaced 8 Dec by P5.13 Search pictures |
| P5.13 | Search pictures | D | Anyone who sees Media | One search at the top of Media: workshop, session, date or person; several terms; All of them (default) or Any of them. People terms only with the search-by-person power |
| P5.14 | Upload limits | O (app admin) | Media settings | One limit for pictures, one for videos: off or a size in MB or GB; shows Drive storage used. R130 |
| ~~P5.08~~ | ~~Ask to be removed~~ | | | Removed 8 Dec: handled by the admin flag on P0.31 |
| P5.11 | Don't want to appear in posts | O | Media power | The list of people with that field on; add with the people search and a reason; change one; also opens from a tagged person on a picture. Same field as P0.31 |
| P5.12 | Filter pictures | D | Anyone who sees the album | Order, rating and hidden (media power), people, session, photographer; a line says what's on, how many match, Clear |
| P5.10 | Export an album | O | Media power | CSV or PDF with the columns you pick (file name and album, rating and hidden, people, comments and description, photographer and date), and the pictures as a ZIP if ticked |
| P5.15 | Folders (vision 9, abdallah 11 Dec) | O and D | Media power to make; seeing by visibility | Built 23 Dec. Folders the media team makes and uploads into, tied to no event (files go to the club Drive); each folder has its own description and its own people (tagged on the folder, plus everyone tagged in its pictures). Folders hold folders, are picked in Upload pictures, and take uploads from inside (abdallah, 23 Dec). Open: linking a folder to an event later, who makes, sees and edits, review A to F for folder pictures |

### Phase 6. Club and projects
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P6.01 | Club | D | All | Hub: achievements, projects, opportunities, About, sponsors. Drawn 8 Dec (latest result on top, the hub list, PC split) |
| P6.02 | About Wameedh | D | All | Real people and roles, candid photos, past boards, bulb easter egg |
| P6.03 ★ | Achievements | D | All | Roboko 2026 first place, Roboko 2025 third place, years as the trace |
| P6.04 ★ | Achievement | D | All | Cover photo, team, project and GitHub, files, "About this competition", full-screen present mode |
| P6.05 | Achievement editor | O | Post achievements | Standard layout or custom artwork; covers and Moments from Media, Ask Media for pictures (a ticket), Add a part (R77, R78) |
| P6.06 | Projects (tab, R64) | D | All | Open projects to join; shown and hidden ones for the head. Drawn 8 Dec: head of projects gets New project, Shown, Hidden, Applications, and a ⋯ per project (edit, shown, show the team, delete). When built, add the projects to `app.loan_groups()` (a `union all`), so Logistics can lend to them |
| P6.07 | Project | D | All | Team (if shown), GitHub, apply to join. Drawn 8 Dec: Ask to join (the part, a short answer), asked, on the team, not accepted with a word, full, visitor gets the sign-in sheet |
| P6.08 | Project applications | O | Anyone with the power for that project (the project lead by default, R141) | Review. Drawn 8 Dec: Accept or Not this time (optional word); the answer goes to Inbox |
| P6.09 | Opportunities | D | All | Outside and club posts, link out to their form. Drawn 8 Dec; a club competition page carries Register a team, My team, or Teams for organisers |
| P6.10 | Post an opportunity | O | Account (other clubs) | Submitted → waiting for approval. Drawn 8 Dec: link checks, sent for review, declined with the reason in Inbox and email. Posts by the post-opportunities power go out at once |
| P6.11 | Opportunities to approve | O | Approve outside posts | Drawn 8 Dec: Open (as members see it), Decline with a reason, Approve |
| P6.12 ★ | Sponsors | D | Public | **Redone 8 Dec (R81)**: pictures, a letter from the president, Email us, Call us, the deck; every band personalised in P6.18, numbers off by default |
| P6.13 | Partnership form | O | Public | Written like a letter ("Dear Wameedh,"), then who it\'s from; becomes a ticket for **Sponsoring** (R81, R117). No account needed |
| P6.14 | Team registration | O | Captain | 3 to 4 members, other universities allowed; roster locks at the deadline. Drawn 8 Dec in 3 steps: team, members (people search, or name and email for another university), check; each member confirms |
| P6.15 | My team | O | Team members | Roster, Discord join (OAuth), announcements. Drawn 8 Dec, with confirm for a member who was added |
| P6.16 | Teams and Discord | O | Competition organizers | Teams list, channel status, archive after the event. Drawn 8 Dec: Export, Archive with a confirm (channels and roles removed, messages copied to Drive) |
| P6.17 | First-year guide | D | All | **Redone 8 Dec (R68)**: what clubs are, why and when to join, Wameedh, with videos (the way to the club room, the club explained, other activities). Formatted text (R69) |
| P6.18 | Sponsors page editor | O | Manage sponsor page | Bands: add, move, switch on or off, edit, publish. Numbers with icons and sources (app, Instagram, Telegram, by hand). Drawn 8 Dec (R63) |
| P6.19 | Project space | O | Project mentor, team | The project's objective, team, tasks (the learning-space task pattern), repository; the mentor manages tasks and applications (R65). Drawn 8 Dec: Tasks, Team, About; leave the project |
| P6.20 | Members' projects | D | All | Chosen work of the best members, for example bachelor projects (R67) |
| P6.21 | Members' project editor | O | Manage members' projects | Add, pick, order, show or hide |
| P6.22 | Members | D | Members | R133, R136: teams down the trace by default, A to Z switch; searching a skill shows who knows it; a person shows only the fields they chose to show. PC: list and person side by side |
| P6.23 | News | D | All (write: news power) | R133, R136: front page (newest large with its picture, the rest as a list); an item opens in place on tap. Write a post: title, formatted text, picture on top, who sees it (Everyone also goes to wameedh.tech later) |
| P6.24 | Club calendar | D | Account (audience rules apply) | R137, direction A: the coming days down the trace, today's via filled; reads sessions, meetings, competition deadlines, team task due dates, university periods; Everything or Mine; PC opens an item beside; PDF |
| P6.25 | Team page | D | Team members (edit), view power (read) | R137, a mix: this month's report on top (drafted from tasks done, shared by the head), work now, next and done by person, the month on the trace; tasks, files (team Drive folder), people, past reports |

### Phase 7. Operations
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P7.01 | Tasks and tickets | O | Account | Conversations (R83), switch For me, Opened by me, Due; everything in one place: tickets, tasks to myself, preparation tickets (P1.22), Ask Media, partnership letters; following only (R85) |
| P7.02 | New task or ticket | O | Account | Assign to yourself, anyone, or allowed titles and teams; optional due date; body built from the form builder's elements (text, files or links, choices, dates, people) (R82) Follow it switch, off by default, "Turn on if you need the result" (R97). |
| P7.03 | Ticket | O | Both sides | The conversation (R83): elements from the form builder, replies, status, follow, add people, Mark done; mirrored on Telegram for people who opted in (12.3) |
| P7.12 | Club tickets | O | See club tickets (board by default) | Tickets that aren't for you and aren't private; join the conversation, offer to help (R84) |
| P7.13 | Who can open tickets to whom | O | App admin | Targets by title, team or person, per opener title (powers 5.3: open tickets to allowed targets, answer for a target) |
| P7.14 | Meetings | O | Meetings power (Chairman too); invited people | R136: request a meeting (title, day, time, place, people by name, title or team, programme); invited get Inbox and push and see it under Upcoming; they add text, a picture or GIF, a file or any form element; the creator or anyone who came writes the report and ticks who came; the creator or app admin sets who can see it (invited, board, all members, nobody = closed even to those who came); History with report, PDF, CSV, print |
| P7.04 | Contacts (was External relations) | O | Read power, per group | People and organisations (companies, other clubs, institutions) with notes. **Changed 9 Dec (R117, R118):** one book shared by Sponsoring and External relations; every contact is in one or more groups (Sponsoring, External relations, and any the admin adds, for example Speakers, Engineers); read and write are separate powers per group; What they gave shows for Sponsoring contacts. Redrawn 9 Dec: a group, a club, Groups (admin) |
| P7.05 | Contact | O | Read / write | Notes, who added, shared with (people, and titles: everyone who holds one, 24 Dec) |
| P7.06 | Add entry | O | Write power | Writers see only their own and shared entries. 9 Dec: a person or an organisation; Groups field (the groups the writer can write to; the app admin can write a new one there, 24 Dec) |
| P7.07 | Archive | O | Archive | Secretary (called Official papers until 24 Dec, abdallah), status waiting / accepted / refused or archive-only A kept; waiting days in the list and Write a reminder (R107). |
| P7.08 | Paper | O | Archive | Scan, status timeline |
| P7.09 | Academic timetables and year calendar | O | Upload schedules | Per level and group, typed once or copied from another group (week starts Saturday, R98); periods: holidays, tests, exams, Ramadan. Drawn 8 Dec A's week or C's sheet (Week, Sheet switch) and D's year strip (R107). |
| P7.10 | My schedule | O | Account | Group timetable plus own times (not available, in class, free; this week or every week); the label is private. Drawn 8 Dec Day or Week: B's now and next on top of A's day list; Week shows the whole week (R107). |
| P7.11 | Who's free | O | See availability | A time → everyone's status; a person → their week Four views: A time (with Now), A person, Find a time, The week (heat map); people not free show what they're in from the timetable (R105, R107). |

### Phase 8. People
| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P8.01 | Badges and stars | D | Member; admin for rules | Badges earned from what you do, on Me and the public profile; admin: badge list and rules, give by hand; star rules from points (suggest or automatic), stars to give (R87) Redone 8 Dec (R94): To confirm queue, Shows without approval, text on hover, uploaded mark. Show before it's earned switch per badge (R101). |
| P8.02 | Inactive members | O | Board power | No automatic action; remove operational titles |
| P8.03 | Active again | O | Board power | Give titles back |
| P8.04 | Reliability record | O | Review power | Attendance tab in P0.31 Person: accepted, came, didn't come with or without a reason, late check-ins; mark an absence justified (drawn 8 Dec) |
| P8.05 | Year recap | D | Member | Story screens, pictures they're tagged in (respecting visibility). 9 Dec: motion A, one trace (R125); screens opening, the year, your numbers, your stars (how many, R126), pictures and videos with See all (R127), one picture, the ones you took, the light, thank you |
| P8.06 | Generate the recap | O | Admin | Year, templates (R124, 9 Dec; replaces what's in it and who gets one), when; preview as anyone; to Inbox and Me (drawn 8 Dec) Visible: forever or between two dates; Edit Amina's recap; contents as a checklist (R103, 9 Dec). |
| P8.07 | Interview mode | O | Interviewers | Skipped (R132): the board completes the person's admin-side profile at the interview |
| P8.08 | Alumni | D | Alumni | "We're working on it" in the error-page style: a trace routed half way, the rest a dashed unrouted line (R135, 9 Dec) |
| P8.09 | Edit one recap | O | App admin | Like P4.09: screens list (reorder, add, remove), texts, pictures (remove, add, replace), animation per screen; works after posting (R104, drawn 9 Dec) |
| P8.10 | Your pictures and videos | D | Member | Every picture and video they're tagged in and allowed to see, by album; from Me and from the recap's See all (R127, drawn 9 Dec) |
| P8.11 | Recap templates and screens | O | Generate the recap | Templates per batch, team, title or chosen people; screen editor: background, layers, animation menu, preview as anyone (R123, R124, drawn 9 Dec) |

### Phase 9. Logistics (own page since 7 Dec)
Ayoub's app is merged in for its **data and features** (`docs/logistics/ayoub-logistics-app-notes.md`). Its look is not kept: every screen is designed here, to the identity. Only people with a logistics power see this section (R15).

| Id | Screen | Mode | Who | Notes |
|---|---|---|---|---|
| P9.01 | Inventory | O | Logistics | Ayoub's 82 items by category, search and filters; PC dense table + inspector; CSV and PDF export Drawn 9 Dec: direction A with photo thumbnails, item panel on the right; List or Grid switch (icons, R121), item codes (category code + number, R114), Lent filter (R115), ⋯ menu with Export, Add from a file, Public components and Categories. Logistics tabs Inventory and Loans (R109, R110; Categories moved to ⋯ on 24 Dec). List and Grid are one word that names the other (24 Dec). Export opens one window: which rows, what appears, PDF or CSV; it asks before it closes with something changed. |
| P9.02 | Item | O | Logistics | Photo (Drive), description, stock, who holds it now, loan history, write-off Drawn 9 Dec: PC page (Open) and phone page; photo options Save, Change, Remove; write off needs a reason. 25 Dec: a switch, Shown on the public list, for who may change P9.11. |
| P9.03 | New or edit item | O | Logistics edit | Name, category, code, quantity, photo, description. Code: next free number of the category, unique (code taken state, R114). Drawn 9 Dec: photo from PC or phone camera (25 MB), Add a field (R78); remove only when nothing lent. |
| P9.04 | Lend | O | Logistics edit | To a person (account) or a team of accounts (one deduction), topic, quantity Drawn 9 Dec: several items in one loan; person, team, or someone without an account (linked later). 24 Dec: New group, a team or a project with its lead and members; teams of the app come from `app.loan_groups()` by themselves. 25 Dec: Lent on, an earlier day; items are added from a list with ticks. |
| P9.05 | Return | O | Logistics edit | Full or partial return, condition note Drawn 9 Dec: everything by default, lower a number for part of it. R141, R143: Pardon (Pardon a loan power, Head of logistics by default): pick how many of each component won't come back, they leave the stock, the rest stays lent; reason for the history. 25 Dec: two steps, which came back and how many of each; broken or not coming back is said per item, in the same save. |
| P9.06 | Loans | O | Logistics | Open loans and history, by person, team or item; overdue first Drawn 9 Dec: Logistics second tab (R110); Out now or History. 25 Dec: an item opens its page; a take back is corrected from its line in the history. |
| P9.07 | Borrower | O | Logistics | Everything one person or team holds, grouped receipt (PDF) Drawn 9 Dec: receipt preview (PDF, print), Write a reminder when late, Link to an account. 24 Dec: Edit the group, for a team or project written in Lend. 25 Dec: each item can be taken back on its own; the receipt is a page of the club, like the exports. |
| P9.08 | Categories | O | Logistics edit | Add, rename, merge. Each category has a 2 to 4 letter code that starts its items' codes (R114); code taken state. Drawn 9 Dec as a third tab; since 24 Dec opened from the ⋯ menu, with a way back, and a new one can be made in the item's form. |
| P9.09 | My loans | O | Account | What I hold, since when (any member) Drawn 9 Dec: from Me, only when there is something. |
| P9.10 | Add from a file | O | Logistics edit | **Changed 9 Dec (R111 to R113):** no import from the old app. A CSV or Excel sheet (Code, Name, Category, How many, Description, Photo), photos with it, as a .zip or as links; template to download; a check before adding (new, added to items you have, not added); only adds, never overwrites; same code adds to the same item; undo a file while its items are in the cabinet. Drawn 9 Dec: choose, can't be read (F-415), no Name column (F-400), reading, the three tabs, adding, added, undo, can't undo; phone choose, check, added. The old import screens are on the Archive page. |
| P9.11 | Public components | D | All | No counts unless the power; admin overrides; Sync Drawn 9 Dec: Club, Components (members), wameedh.tech; manage, hide, add, Sync.  9 Dec: Grid or List switch, list view (R120). 24 Dec: `/club/components` for members (from Ctrl K until Club is built in phase 6), changed at `/logistics/components`. The list is read from the inventory as it stands, so the app needs no Sync: Sync, "Last synced" and visitors' list come with wameedh.tech. |

### Everywhere (page `2 Patterns`)
Loading, empty, error, long text, offline, blocked, partial; export sheet (PDF, CSV); share link (respects powers); missing-info check; people picker (shows only name and username unless the power); undo bar; confirmation dialog in Windows, GNOME and Android order (iOS skipped, 7 Dec); sign-in-needed sheet; `Ctrl+K`; 404.

**Count:** about 150 screens, 5 key screens with 3 to 5 directions each.

---

## 5. Order of drawing

1. `0 Identity` and `1 Components` (step 4 of your message), checked against the identity checklist and design-rules section 25.
2. `4 Directions` for P0.18 Member card and P1.01 Home, since the shells depend on them.
3. Phase 0, then Phase 1, and so on. Each phase stops for your review.

---

## 6. Things found while reading that contradict each other

| # | Where | Contradiction | Recommendation |
|---|---|---|---|
| C1 | design-rules 5.1 and 26.4; vision 0.6 | Say the name is still to be drawn by hand (with vias as Arabic dots) and set in Plex meanwhile; the identity, CLAUDE.md and vision section 1 say the serif wordmark was chosen on 6 Dec | Identity wins: update design-rules and vision 0.6 **Settled 7 Dec:** the serif files win; design-rules and vision updated. |
| C2 | design-rules 25 checklist | "Lucide only, one size per mode, one stroke" vs two line weights and drawn club icons (11, identity 5) | Change the line to the two weights + club icons **Settled 7 Dec (all recommended):** two weights, drawn club icons. |
| C3 | identity sheet, icon sketch | Via rings drawn at 1.2 stroke: a third weight | Redraw at 1.5 when building the icon set **Settled 7 Dec:** redraw at 1.5 in the design system. |
| C4 | tokens `close` motion | `cubic-bezier(.4,0,1,1)` is an ease-in curve, which design-rules 14.2 bans | Use `(.2,.8,.2,1)` at 120 ms, or confirm close is the one exception **Settled 7 Dec:** close is `(.2,.8,.2,1)` at 120 ms; no ease-in anywhere, with sources in design-rules 14.2; tokens regenerated. |
| C5 | vision 20.8 | "Background artwork plus one accent" per workshop vs one accent per screen, mineral blue | Background artwork only, no workshop colour **Settled 7 Dec:** background artwork only. |
| C6 | design-rules 2 | "Header pins" and a "chip-and-traces illustration on welcome and empty states" (from v4) vs the identity: the trace is the only graphic besides the mark, no circuit wallpaper, mascot only if a member draws it | Drop both; empty states get a warm line, no illustration until a member draws one **Settled 7 Dec:** header pins and the chip-and-traces illustration retired in design-rules. |
| C7 | vision 10 | Tagging people on pictures "on by default even for guests" vs identity privacy (3.5): suggestions would show member names to people without an account | Question 7.10 **Settled 7 Dec:** view and edit are separate; `@` lookup; guest tags wait for an admin (P5.06, P5.09). |
| C8 | vision 6.6 | Alumni "Coming soon" vs "no placeholders" in CLAUDE.md | Question 7.6 **Settled 7 Dec:** no "Coming soon" screen. |
| C9 | vision 9.6 and 4 | The verify page shows the student ID, but sign-up never asks for it; log in by phone needs a phone that sign-up doesn't ask for | Question 7.2 **Settled 7 Dec:** sign-up asks name, email, password; phone and student ID come from the profile form (P0.13). |
| C10 | vision 3.11, identity 2, design-rules 14 | The flash at "an achievement reveal" (identity) vs "achievement or certificate" (vision, design-rules) | Both, it's a result someone earned **Settled 7 Dec:** the flash at both; no copper on certificates. |
| C11 | design-rules 18.3 | Website stack "open" vs Astro decided 6 Dec | Update the line **Settled 7 Dec:** Astro, update the line when touched. |
| C12 | vision, design-rules | Links point to `wameedh-identity/`, `wameedh-spec/`, `design-rules/concentric-border-radius.md`; the files are in `identity/` and `docs/design-rules-source/` | Fix the paths **Fixed 7 Dec** in design-rules and the vision. |
| C13 | vision 14.1 vs 14.3 and CLAUDE.md | Flutter list without web vs web version decided | Add web to 14.1 **Settled 7 Dec:** web is in. |
| C14 | vision 7.5 option 4 | "Close when seats run out", but accepting is manual and can exceed seats | Close when accepted people reach the seat count **Settled 7 Dec:** close when accepted people reach the seat count. |
| C15 | design-rules 5.1 | "Figma doesn't host Plex Sans Arabic": still true on your account (checked today) | Install the font (reply) or use Noto Sans Arabic as the stand-in **7 Dec:** abdallah installed the font; browser Figma needs the Figma font installer to see it. |
| C16 | your message | `identity/wordmark-drafts/` doesn't exist; the chosen files are in `identity/wordmark/` | Used `identity/wordmark/` **Settled.** |

---

## 7. Questions before drawing (with recommendations)

**Answered 7 Dec: "all recommended"**, except question 2 (sign-up is name, email and password; the rest is the admin-editable profile form) and question 10 (tagging works for guests too, with `@` lookup and admin confirmation of guest tags). For question 11, mockups use the names in the docs and invented but plausible Algerian names until real photos with credits arrive.

1. **How many frames per screen.** Your rule (every screen × Night/Frostlight × EN/AR × phone/PC × 7 states) is about 56 frames a screen, 8,000 for the app, more than one Figma file can open. **Recommendation:** full state in all 4 theme × language versions on phone and PC (+ French where text is long); the other states in EN Night on phone and PC, plus Arabic where the layout changes; key screens get everything. About 20 frames a screen.
2. **Sign-up fields.** Recommendation: full name, username, email, password at sign-up; phone, student ID, level and group optional and asked again at the first application (the verify page needs the student ID, log-in by phone needs the phone).
3. **Tabs.** Recommendation as in section 1 (Workshops, Club, [Manage], Inbox, Me; plain bar with a thin indicator, not the floating pill).
4. **Web layout.** Recommendation: phone layout under 840 px, PC layout above, no window frame.
5. **Attendee screens in Phase 1.** Recommendation: yes, next to the editor.
6. **Alumni.** Recommendation: no "Coming soon" screen; alumni keep their profile and history with an Alumni title, and the section appears when it's designed.
7. **Earlier ideas (vision 20.10).** Recommendation: keep the first-year guide (P6.17), postpone tracks, lab booking, polls, directory, news, Chronicles.
8. **Two-factor for board accounts.** Recommendation: yes, an email code at log-in on a new device.
9. **Who reads the audit log.** Recommendation: app admin all of it; board their area; workshop lead their workshop; kept for the mandate plus one year.
10. **Tagging people on pictures.** Recommendation: needs an account; suggestions show name and username only.
11. **Real names and photos in the mockups.** I'll use real workshop names, rooms, results and inventory. For people, may I use the names in the docs (Ayoub, Amina, Mahdi, you) and invented but plausible Algerian names for the rest, until you send real photos with credits?
12. **Outside posts need approval, Lead title kept, component borrowing postponed** (vision 20.6, 20.7, 20.16). Recommendation: yes, yes, yes.

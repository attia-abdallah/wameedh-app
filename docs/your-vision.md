# Wameedh: your vision (full app)

Version 3.1, 7 Dec 2026: abdallah's answers to the design review (accounts and the profile form, audience rules, read and write powers, tagging, copper only on the trace, no ease-in, fonts the admin can change), listed in section 22. Version 3, 6 Dec 2026 (evening). Audited line by line against abdallah's draft, the pasted review and every message in the project chat and threads, and updated with the visual identity approved on 6 Dec and Ayoub's logistics app. What changed in version 3 is listed in section 21.

Version 2 was written from abdallah's own draft and everything said since: the cleaned spec (v1), the review abdallah pasted on 6 Dec, the decisions of 6 Dec, the earlier master plan (25 Nov), the "plan and design system" doc (1 Dec), the anti-slop audit (4 Dec), the workshops app as it is today (v1.3.0) and the project chat.

This file is the single source of truth for **what** the app does. The club's visual identity (logo, colour, type, shape, voice, motion) is in [wameedh-identity-guide.md](../identity/wameedh-identity-guide.md), approved 6 Dec. How the app's screens look and behave is in [design-rules.md](design-rules.md), which applies that identity to the app. The original draft and the pasted review are copied word for word in the appendices at the end, so nothing is lost.

Marks used below:
- **[Decided]** settled by abdallah.
- **[Q]** open question, listed again in section 20.
- **[Later]** wanted, but not designed yet.
- **[Change]** differs from what the current workshops app does.
- **[Conflict]** two things said earlier don't agree. Each one is listed in section 20 with a recommendation.

---

## 0. How we work

1. **Order of work [Decided]:** planning, then refinement, then design, then building. Nothing is built until abdallah signs off on the design. Building comes "in a while".
2. **Quality first [Decided]:** saving tokens must never lower quality. The only savings are from avoiding waste, like reading the same thing twice or running duplicate work. One thread does the whole app.
3. **How a piece of work moves** (from the 1 Dec plan): ask, then a one-page spec that abdallah approves, then design in Figma checked against the design rules, then build on a branch (one pull request per feature, with screenshots in Night, Day and Arabic), then a test build on abdallah's phone, then ship with a changelog note.
4. **Who does what:** abdallah owns scope and approves each phase and tests on a real phone (Samsung S24+). A friend maintains the app with Antigravity, following the repo's rules (`AGENTS.md`, `.agents/rules/`, `DESIGN.md`). Claude plans, designs and builds, and writes rules clear enough for Antigravity to follow.
5. **Rules for working together:** one thing at a time, and new ideas mid-work go on a list for the next phase. Every decision is written down with its reason. Nothing that can't be undone (production database, releases, messages to members) happens without abdallah's yes.
6. **Visual identity [Decided 6 Dec]:** done and approved in its own thread. Guide, tokens (one generator writing the app's Dart file, the website CSS and the Figma variables) and logo masters (SVG and PNG, app icons, favicons) are in `wameedh-identity/`. **Copper updated 6 Dec, 20:37:** at abdallah's request copper is now a muted rose-brown metal, never orange: flat `#BF8C6E` / `#85533F` for traces. **Updated 7 Dec:** copper colour and texture are used only for the trace and its vias; no copper border on certificates, no brushed copper on badges or the member card, no foil (the brushed texture only inside a trace 32 px or wider). The wordmark (serif) and official names were settled 6 Dec. Still to come: real photos with the photographer's name and the list of achievements, which abdallah will send.

---

## 1. Decisions locked so far

| Topic | Decision |
|---|---|
| Languages **[Decided 6 Dec]** | English, French and Arabic (right to left). **Chinese is dropped.** |
| App framework **[Changed 7 Dec]** | **Rust, for Android, Windows and Linux.** iOS is skipped for now. **Tauri 2 + Leptos (decided 7 Dec):** the interface is written in Rust and compiled to WebAssembly, so the same code is the web version. iPhone users use the web version; a native iOS app is for the future, not this project. Replaces Flutter (6 Dec). |
| Backend **[Decided 6 Dec]** | Supabase, used only for what it does for free. Anything Supabase charges for goes to a free outside service instead. |
| Free outside services | Email sending already goes through Google (Gmail SMTP from the university Google account) instead of Supabase's paid or limited email. Push goes through Firebase Cloud Messaging (free). The same rule applies to every future need. |
| File uploads **[Decided 6 Dec]** | Placeholder account at first: abdallah's own Gmail, until the club picked the final one. All uploads (application files, media, scans, certificates, project files) go to the **club's Google Drive**, because files will get bigger over time. The upload goes through a server function that files them into folders (for example `/Workshops/{name}/Applications/` and `/Media/{event}/Session-{n}/`). The database keeps only the Drive file id, file name, size and a thumbnail link. Applicants never paste links to their own Drive (they forget to share them). **Correction (checked 6 Dec):** a Google service account has no storage of its own, so it can't fill a normal Gmail Drive. The upload has to act as the club's own Google account (a one-time sign-in whose key stays in Supabase's secrets), or go to a Shared Drive if the university Google Workspace allows one. Which Drive: **[Decided 8 Dec, R99]** a new club Gmail account the club owns, made by abdallah: **wameedhapp@gmail.com, created 11 Dec**, replacing the placeholder. |
| Website **[Decided 6 Dec]** | Astro for wameedh.tech (public site, same database, Vercel free plan). The app's web version **(decided 7 Dec):** the same Rust interface compiled to WebAssembly, at app.wameedh.tech. |
| Wordmark | Chosen 6 Dec: a classic serif WAMEEDH (like the website) with a matching Naskh وميض; files in `identity/wordmark/`. The app admin can swap them later. |
| Logistics **[Decided 6 Dec]** | Build on Ayoub's existing logistics app, which is on abdallah's PC at `local/material_managment/` (never pushed). Read on 6 Dec: Flutter v1.2.0 on a Neon Postgres database (details in 13.3). **Changed 9 Dec (R111):** Logistics (P9) is designed new inside the Wameedh app. **Changed again 9 Dec (R149):** when building starts, his stock and loans are migrated once into Supabase from his app's data, then his SSH key is deleted and his database retired. "Add from a file" stays for later stock. |
| Repository **[Decided 9 Dec, changed 10 and 11 Dec]** | Everything lives in `github.com/attia-abdallah/wameedh-app`: the plan, the identity, the design and the code. It becomes **public** (free builds and tests on GitHub Actions) after a secrets scan, and moves into the GitHub org `wameeedh` later. The website gets its own repo when it is designed. The old workshops app stays in its own repo as a reference. |
| Build decisions **[Decided 10 and 11 Dec]** | One Supabase project `wameedh` (the old `wameedh-workshops` was deleted, nothing migrated from v1.3); `postgrest-rs`; Rust server functions on Vercel's free plan next to the web app; database tests on GitHub Actions; offline cache and write queue on the device; files on the Drive of wameedhapp@gmail.com; the Figma design built exactly, screen by screen and state by state. Full list: `docs/decisions/2026-12-10-build-decisions.md`. |
| Board tools location **[Decided 26 Nov]** | The organizer and board tools stay inside the same app, shown only to people with the powers. No separate staff app. |
| Digits | Western digits (0 to 9) in every language, Arabic included, as students use in Algeria. |
| Consent and privacy **[Decided 6 Dec]** | **No consent prompts anywhere.** The only one is a single "I agree to the terms and conditions" when the app is first opened; the terms link opens a 404 page for now. Privacy is just a contact email people can write to if they have a problem, with no promise in the text about showing their data (members hear about it in the interview). Admins can change the visibility of anything (certificates, pictures, profiles, lists). |
| Who grants powers **[Decided 6 Dec]** | Only the **app admin**. The admin can give the right to grant powers to someone else. |
| Official name **[Decided 6 Dec]** | **Wameedh** in English and French, **وميض** in Arabic. |
| Themes | **Night** (default) and **Frostlight** (day). Chosen in Settings, in place: three language buttons (each language written in itself) and two theme tiles that preview the real colours; one tap applies. No "same as my device" option [Decided 11 Dec]. |
| Fonts **[Decided 7 Dec]** | IBM Plex is bundled as the default. The **app admin can change the app's font families from the app** (Latin, Arabic, mono) without new code; the app loads the choice at launch and falls back to Plex. The wordmark stays the artwork files. |
| Read and write **[Decided 7 Dec]** | Every power is split into **view** and **edit** across the whole app, so someone can be allowed to add to something without seeing what's already there (section 5.1). |
| Visual identity **[Decided 6 Dec]** | IBM Plex for all text, mineral blue "light" for one action or key fact, copper only for the trace and its vias (never orange, never a frame; 7 Dec), status neutral by default (no orange, amber or emerald), the logo flash, real photos, the club's friendly voice. Full guide in `wameedh-identity/`. |
| Cost **[Decided]** | abdallah doesn't pay for stores or services. No Google Play ($25) or App Store ($99 a year) for now. |

---

## 2. What Wameedh is, and who the app is for

**The club:** Wameedh Scientific Club (Club Scientifique El Wameedh), at IGEE (formerly INELEC), University M'Hamed Bougara of Boumerdès, Algeria. Practical electronics, electrical engineering, robotics, embedded systems, control, power, AI and computer engineering, telecom. A maker lab with 3D printers, CNC, laser cutting, soldering stations, oscilloscopes and VR stations. Active since at least 2016. Website wameedh.tech, GitHub orgs Wameeedh (current) and Wameedh-club (2016), Facebook wameedh.sc, contact wameedh.sc@gmail.com. "Wameedh" (وميض) means a flash of light.

**The main identity of Wameedh is projects: members build projects.** The app should show that.

**Who uses it** (abdallah, 25 Nov):
1. First-year students at IGEE, fresh from high school, who need clarity and structure and may not know what anything is about.
2. Club members, including new ones, who register for workshops and get reminded.
3. Senior members. There's no difference between new and senior members in the app; a strong senior gets upgraded to the board.
4. Board members, who add members, accept and decline people, and run things.
5. Other clubs that might collaborate.
6. Alumni.
7. Companies that might sponsor.

The real split is between **non-members** (who don't need an account, but can open one, for example to follow a workshop they joined) and **members**. Things unlock depending on the person, but the default app, with no account, has to be good on its own.

**Other people named:** Ayoub (logistics app, logistics team); a teacher who will be the club's **Chairman**; Amina and Mahdi (examples in the media section).

---

## 3. Rules that apply everywhere

1. **Nothing is mandatory unless stated.** Any field left empty is simply not shown. No placeholder picture, no "No description", no empty section, no stock image, no generated pattern. If a workshop has no cover, it has no image at all.
2. **Missing-info check, not blocking.** When publishing with empty fields, the app lists what is missing and asks to publish anyway. Yes publishes without it.
3. **Everything is a power** (section 5). Titles pre-tick a default set of powers; the app admin can untick or add any of them.
4. **Everything can be exported** (section 15): every list goes to a good-looking PDF and to CSV or Excel, and can be shared as a link that still respects permissions.
5. **Identity privacy.** Knowing one identifier (username, full name, student ID, email, phone) never reveals the others. A normal member can only see username and full name, in both directions. Searching by email, phone or student ID needs a power. Exception for public certificate verification: section 9.6.
6. **The app looks like Wameedh, not like a generated app.** No decorative tags or chips just to fill space (for example a person's group is stored as data and shown only where it's needed). The app carries the club's own identity: the logo masters, real photos, real names, real achievements. Full rules in the identity guide and design-rules.md.
7. **Every screen has all its states** (empty, loading, error, long text, offline, blocked, and so on), not only the happy path. See design-rules.md.
8. **Every sensitive action is logged** in an append-only log (section 17.4).
9. **Friendly, at the right volume [Decided 6 Dec].** The club is friendly and "keeps the kid inside alive". In the app that shows quietly: friendly microcopy, first names, a warm line on empty screens, a real celebration when someone finishes a workshop or gets a certificate, the member card, real photos. Forms, tickets, the scanner, schedules, admin and review screens stay calm. No confetti, emoji or "Oops!".
10. **Easter eggs [Decided 6 Dec].** Hidden surprises from Wameedh's own world that nobody needs: tapping the bulb on the About screen flips Night and Frostlight with the flash; long-pressing the member card shows the join year as resistor colour bands. Never in forms, tickets, the scanner or admin screens, and never touching anyone's data.
11. **The flash [Decided 6 Dec].** The logo lights up once, in motion, at app launch and when someone earns a result (achievement or certificate reveal). Never a static glow.

---

## 4. Accounts and sign-in **[Change]**
**[Decided 8 Dec, R88]** No two-factor login. Password plus email code only.


- **Creating an account and logging in are two separate screens.**
- Creating an account is **not** joining the club and doesn't commit either side. The sign-up screen says so in a friendly, low-pressure way, so nobody feels it's a decision. Example: "An account just lets you sign up for workshops and keep your tickets. It doesn't make you a member and doesn't commit you to anything."
- **Log in** with username **or** email **or** phone number, plus a password. This replaces today's passwordless 6-digit email code.
- **Sign-up asks for three things only [Decided 7 Dec]:** full name, email (a confirmation code is sent there) and a password.
- **Then: complete your profile [Decided 7 Dec].** The account opens, then asks the person to complete their profile. The questions are a form the app admin edits from the app (section 6.1): by default phone number, student ID, a unique username, "Are you an IGEE student?", "Where did you hear about the app?" and "What did you know about Wameedh?" (answered once, then locked; an admin can unlock it). The admin marks each question required or optional; required ones must be answered before the parts of the app that need them (for example applying to a workshop). Answers autofill workshop application forms.
- **Email verification** by email at sign-up and for **Forgot password**. Emails go through Google SMTP (section 1). Forgot password takes a username, email or phone; the code goes to the account's email, shown partly hidden (am…bk@gmail.com) unless the person typed it, so a username never reveals an address [Decided 11 Dec].
- Browsing needs no account. An account is asked for only when needed, for example when registering, and the person goes straight back to what they were doing (Apple guideline 5.1.1).
- In the profile form, people give their **level (L1, L2, L3, M1, M2) and group** (default questions the admin can edit).
- Account deletion is available in the app (required by Apple and Google).
- **First opening [Decided 6 Dec]:** one line, "I agree to the terms and conditions" (the link opens a 404 page for now). No other consent prompt anywhere. A privacy contact email sits in settings for anyone with a problem.
- **[Answered 7 Dec: not asked by default; the admin can add any of them as a profile question, or keep them as admin-only fields]** Optional data such as two favourite departments, skills, personal and interpersonal qualities, gender: the draft leans toward **not** asking (too many questions, some could feel odd) and letting admins fill it in the background, after the interview or from the name. These are admin-only fields, never public or on the profile. The review lists "2 favorite departments" as captured during recruitment. Default here: not asked at sign-up; admin-only fields.

---

## 5. Titles, powers and governance

### 5.1 The model
- A person has one or more **titles**: Member, Board member, Media team, Media head, Project head, Head of projects, Logistics, External relations, Learning department, Events department, Sponsoring, President, Vice-president, Secretary, Teacher, Chairman, App admin (app manager), and so on. **[Decided 8 Dec, R76]** Each title has "Shown on the board": only those titles appear in About's board and Past boards. On by default: President, Vice-president, Head of projects, Head of media, Head of logistics, External relations, Sponsoring, Events.
- When the app admin adds a person (member or board) and picks a title, **every power in the app is listed**, with the title's defaults **already ticked**. The admin can untick defaults or tick extra ones.
  - Example: Member gets "Apply to members-only events" ticked. Later the admin can add "Scan QR codes to mark attendance" club-wide.
  - Example: Media team gets "Upload workshop media" ticked; the admin can remove it, or add "Answer project management tickets".
- **Scope:** a power is **club-wide** or **for one workshop or event only** (for example someone scans QR codes for one workshop, which is not a club-wide authority). A club-wide power applies to all events by default (a media member uploads media for every event) but can be changed for one event.
- **View and edit are separate [Decided 7 Dec]:** every power comes as view, edit, or both, everywhere in the app. Someone can be allowed to add (tag people, add a document, log a contact) without being allowed to see what others added, and the app reconciles duplicates itself. The admin's power editor shows a view and an edit column for each power.
- **Workshop lead:** can give people powers for that workshop, even powers the lead doesn't hold club-wide (section 7.9).

### 5.2 Who controls powers
- The **app admin** (app manager account holder) gives every power. The admin can override almost anything.
- **Board members can't change each other's powers or remove each other**, and generally can't do whatever they want.
- **[Decided 6 Dec]** Only the app admin grants powers. The admin can give the right to grant powers to anyone they choose (for example the President); it isn't automatic for any title.
- **Chairman:** a teacher, with almost no admin power. Can request meetings and open tickets, and can be a Teacher in workshops (section 7.9).

### 5.3 Power catalogue (first draft, to refine)
- **Workshops and events:** create, edit, publish, close registration by hand, review applications, accept or decline, manage groups, check people in (scan), mark attendance by hand, message attendees, push reminders, manage the workshop team, manage tasks, validate tasks, manage certificates, see the seat count when private, export lists, apply to members-only events.
- **People:** add people and give titles (admin), see the member directory, search by email, phone or student ID, see availability and schedules, edit others' schedules, upload academic schedules, see the inactive list, remove operational titles, suspend or ban (admin).
- **Media:** upload media, rate and hide, change a picture's visibility, tag people on pictures (edit) and see who is tagged (view), separate powers; tagging is on by default for everyone who can see the picture, even guests (section 10), search pictures by person (high level, admin by default).
- **Club:** post achievements, manage projects, review project applications, post opportunities, approve outside posts, manage the public About and sponsor pages.
- **Operations:** open tickets (to allowed targets), answer tickets for a given target, contacts read and write per group (Sponsoring, External relations, others the admin adds; R118), archive documents, see component counts, edit the public components list, sync from logistics.
- **People and points:** grant points by hand, generate the year recap.

### 5.4 Annual board handover
**[9 Dec, R136, R138]** Drawn as Handover (P0.48): next year's holder per title, handed over on a date. End of mandate (P0.37) is archived.
At the end of a mandate, the outgoing board is saved as a snapshot (`past_mandates`: who held which title and powers, and when), then their operational powers are lowered cleanly. Their history stays intact: attendance, certificates, tasks, log entries and past titles are never rewritten. Roles belong to a term, not a person, so when a term ends access ends with it (from the 25 Nov master plan). The new board starts from title defaults. Past boards can be shown publicly.

### 5.5 Suspensions, bans and closed accounts
The app admin can suspend or ban someone. This ends their app sessions at once, removes them from linked Telegram groups and Discord servers (sections 12.3 and 7.11), and is written to the audit log. Their certificates and history stay.

**[Decided 9 Dec, R138]** The app admin can also **close** someone's account (for example a second account): a reason goes to the log, they can't sign in, history stays and isn't moved, and it can be opened again. Two accounts with the **same student ID** sit next to each other in People with a quiet mark ("Same student ID") and a filter, and each person's page links the other.

---

## 6. People, profiles and activity

### 6.1 Profile
Titles, badges, certificates, points. Level (L1 to M2) and group.

**[Decided 8 Dec, R70 to R74]**
- A **profile picture**, asked in Complete your profile and changeable in Edit profile.
- Contact methods (phone, email, LinkedIn, Instagram, Telegram, GitHub), each with **Public** on or off, off by default. Admins can change it too, mostly for board members.
- A **public profile** that everyone else opens: photo, titles, stars, public contacts, projects, achievements. Past boards open it.
- **Points** show only on the admin side. **Stars** are given one at a time with a reason by people with the power; the public profile shows the stars, and the reason goes in the log only. **[Decided 16 Dec, abdallah]** What carries a reason in public is the badges.
- A person can hold **several titles**; admins create **custom titles**; a title **comes with powers** (holding it grants them, removing it takes them away), and one person can get extra powers on top.
- People with the power send one person or a selection a **notification** (a note or a warning) to Inbox and push, for example a warning for missing too many sessions.
- Every long text an admin writes uses one editor with **bold, italic, underline and links**, plus a video where the page allows it (R69).

**Profile questions [Decided 7 Dec].** The app admin edits the profile questions from the app, with no new code, using the same field types as the application form builder (section 7.6): short and long text, number, phone, email, choice, multiple choice, dropdown, yes or no, date, file upload, and so on. For each question the admin sets: required or optional, who can see the answer, whether it **locks once answered** (an admin can unlock it for one person), and whether it fills a matching question in application forms. Defaults: phone number, student ID, unique username, IGEE student (yes or no), level and group, where they heard about the app, what they knew about Wameedh (locked once answered).

**Audience rules [Decided 7 Dec].** Anything that has an audience (workshops, competitions, events, projects, posts, opportunities, pages) can be limited by conditions on profile answers, titles, powers or account state, combined with and / or. Example: "Are you an IGEE student? = No" hides most workshops; the admin can still make a competition **public**, visible to anyone, even without an account. The group a person was assigned to in a workshop is stored as data and shown only where needed, never as a forced badge.

### 6.2 Points and year recap
**[Decided 8 Dec, R94]** Badges: a rule suggests, an admin confirms in a queue before the member sees it; a badge can be set to show without approval (for example "came to a workshop", condition: scanned the QR). Each badge has an optional text shown on hover or tap, and a mark that is uploaded or picked from the icons.

**[Decided 8 Dec, R86, R87]** The recap follows the year on the copper trace (A), with a contact sheet of the pictures you're in and a thank-you at the end. Stars are given by admins from the points they see and from knowing the person, or by a rule (suggest or give on its own). Badges are separate from stars: earned automatically from what a person does, with rules the admin edits, or given by hand (rules to confirm).

- Points from verified QR check-ins, completed department tickets, volunteering at events, and similar.
- At year end, a **recap** like YouTube Recap or Spotify Wrapped, which can include pictures the person appears in (through the "people on the picture" tags, section 10).

### 6.3 Inactivity
- A member with **zero QR check-ins and zero completed tasks** over a set window (default: one full semester) is flagged as inactive.
- **No automatic action [confirmed 9 Dec, R138]:** nothing happens on the person's side without an admin. The admin removes the titles they choose; the person becomes a Member, an account with no title, or whatever the admin left. The board sees them on an Inactive list and can remove operational titles (Member, Media and so on). Certificates and history stay.
- When an inactive person becomes active again (for example a QR check-in), they don't get their titles back automatically. They show up on a list so the board can give titles and powers back.
- Each person also has a reliability record: how often they were accepted and didn't come, justified absences, and so on (section 7.7).

### 6.4 Schedules and availability
**[Decided 8 Dec, R98]** The week starts on Saturday. **[17 Dec, abdallah]** Saturday is a normal school day; only Friday is the weekend: the Workshops week shows Saturday to Thursday, and Friday only when something is on it. **[17 Dec, abdallah]** The Workshops timetable has a Week / Month switch (week the default); a session can last several days (a last day after its first) and shows as one bar across them, like Google Calendar. **[23 Dec, abdallah]** Workshops opens on All: every workshop as a box with its picture, name, next session and where applying stands; Week and Month are a press away and the last choice is remembered. A posted workshop can be deleted (its pictures stay in Media). An archived one leaves the lists but keeps its page for anyone it was meant for.

- The app admin (and people given the power) uploads the default **academic timetable** for each level and group. It's the default and doesn't reflect weekly changes.
- The admin also uploads the **academic year calendar**: holidays, exams, tests (contrôles), Ramadan, and so on.
- Each person can adjust their own schedule (sessions, or simply not available). The admin can edit anyone's.
- Uses: see if someone is free before accepting them into an event or when needed; pick a time and see everyone's status at that time.

### 6.5 Recruitment and interview mode **[9 Dec, R132: interview mode skipped; the board completes admin-only profile fields at the interview. R134: results are held and sent together from Results to send]**
- During the application to join the club, maybe ask for two favourite departments (data for the board only). See section 4 for the open question on extra fields.
- **Interview mode:** the interviewer opens an applicant, enters the person's name, sees all their answers, and fills interviewer-only fields. Not urgent this year.

### 6.6 Alumni **[Later]**
A "Coming soon" section for now. The goal is to keep the emotional link with the club, without board powers, so alumni are ready to talk, mentor or donate. Ideas from the 25 Nov master plan for later: alumni status kept when a member graduates, alumni profile (company, city, how they can help), offers to host a talk or visit, mentoring, pledges (no payments until the legal route is clear).

---

## 7. Workshops and events

### 7.1 Who can apply **[Change]**
- **No open registration.** "Open registration" meant: accept anyone automatically in order of arrival, then a waitlist up to a number, then reject the rest. The club won't run events like that. Every event is reviewed.
- Audience options:
  1. **Anyone** (members or not).
  2. **Members only** (a tick box; needs the "apply to members-only events" power).
  3. **A set list of people**: by title or position (for example only board members) and/or people picked by full name, username, student ID, email or phone.
  4. **People matching conditions [Decided 7 Dec]**: rules on profile answers (for example IGEE students only, L2 and above), titles or powers (section 6.1).
- Seeing an event and applying to it are separate: an event can be **public** (seen by anyone, even without an account) while only some people can apply.

### 7.2 Creating a workshop: drafts and preparation tickets
- Only the **name** is required to create a workshop.
- Every other part can be filled now, or left for the people with the right power. A part left empty becomes a **preparation ticket** in an admin-only "Workshops in preparation" section, visible only to the relevant power holders (mostly the board members of the departments concerned):
  - Cover picture: media team.
  - One-line summary and description: learning department, events department or project manager, depending on the power.
  - Sessions, rooms and times: people with "edit workshop".
- **Tickets are sent by hand (decided 16 Dec, replaces the automatic tickets above).** No ticket is made by itself. In the workshop editor each missing part has "Send as a ticket to…": a list of only the people holding the power that covers that part, none ticked, pick one or some. "Send all tickets" sends every missing part to everyone with the covering power, after showing how many and to whom. A sent part shows who has it and when, with "Send again" and "Change who". A ticket closes by itself when the part gets filled. Built with the tickets step (P1.22), drawn in Figma first.
- A draft is visible only to people with the relevant powers until it's published. Publishing runs the missing-info check.
- **Custom look per workshop:** by default the standard layout with images, texts, files and media plugged in. Often, though, the media team designs a custom look for a workshop (for example a Python workshop with a snake), carried across its page and its certificate. Simplest path: they upload background artwork. ~~[Q] how far beyond backgrounds~~ **Answered 7 Dec: background artwork only (section 20, #8).**

### 7.3 Sessions, rooms and groups
- One **default room** at the top (for example A103) applies to all sessions. Any session can override it with its own room.
- Each session can have: title, date, start and end time, content, things to prepare, files. All optional. Empty ones don't show on the attendee side.
- **Time picker:** keep the clock and the calendar. While picking the end time, the chosen start time shows faintly on the clock in a different colour as a reminder (and the other way round). abdallah isn't sure about this one; design it and judge.
- **Groups:** a workshop can have several groups, each in its own room. Almost always the same times (99.99%), but a group can have its own times.
- **Assigning accepted people to groups:** leave it for later, assign by hand, or assign randomly and then move people by hand. Same tool as mentor assignment (7.9).
- **[Added 16 Dec, abdallah] Who goes in which group, in more detail.** A workshop may **not care** which group an accepted person goes to, or it may care and assign. Assigning can happen **in advance**, from the admin side (automatic shuffle, picking by hand, locking someone to a group and shuffling the rest), or **on the day**, at check-in: the person scanning first says which room (which group) they are scanning for, and everyone they scan is put in that group. When a group has a seat limit (private, as seats are), the person scanning sees how close that group is to its limit, so they can send people to another room. People are always **accepted into the workshop first**, whatever the group; the group comes after. Once assigned, a person **sees their group** (room, times, instructor) and, when there are teams, their team and its mentor (the sub-groups of 7.9 and R29: an instructor per group, a mentor per team of about 4 or 5). The app admin and the workshop managers can always **move someone to another group**.

### 7.4 Seats
- The seat count is **private by default** (99% of the time) or **public**. Private means only people with the power see it: not attendees, not accepted people, not workshop helpers.
- When seats run out, the app warns before accepting someone beyond the limit, but still allows it. People can be put on a waitlist by hand.
- **[Added 16 Dec, abdallah] The number of seats is a recommendation, not a hard limit**, for the workshop and for each group. Nothing is ever refused because of it: going over it is shown as a note (for example "23 people are already accepted" under a seat count of 20), never an error. The workshop's number is set in the workshop editor, Seats and closing; each group's in its group editor (Sessions and rooms, the group, Seats). Shuffle fills groups up to their number; moving someone by hand past it only says so. "When seats fill" (7.5) still closes applications once that many have applied, if that way is chosen.
- **[Added 16 Dec, abdallah] People per team.** Each team (each mentor) has its own number of people too, set when the team is made or by tapping its name (Name, Mentor, People). Like seats, it is a recommendation for the automatic shuffle, which fills each team up to it; moving someone by hand past it is shown ("6 of 5"), never refused. A new team starts with the number of the team made before it.

### 7.5 When registration closes (pick one)
1. A chosen date and hour (calendar).
2. When the first session starts.
3. When the last session starts (rare).
4. When seats run out.
5. No closing time shown; closed by hand by someone with the power.

### 7.6 Application form builder (like Google Forms)
- Option to ask **no questions at all** (one-tap apply).
- Each question: mandatory or not, delete, duplicate, reorder.
- Types: short answer, paragraph, file upload (limits on format, size and number of files), date, time (date and/or time), multiple choice (one answer), checkboxes (several answers), linear scale, rating, multiple-choice grid, checkbox grid.
- **Auto-flag rule:** on a question like "Are you an IGEE student?", the answer "No" sends the applicant to the **bottom** of the list with a quiet, distinct marker. Not deleted and not declined automatically: reviewers can still accept if someone mis-clicked.
- File uploads go to the club Google Drive (section 1).

### 7.7 Running the workshop
- **Check-in:** scan the person's ticket QR, or type the code, or pick from the accepted list, or search by username, ID, phone or email.
- **Offline-first:** check-in must work in an amphitheatre with dead Wi-Fi. Scans are saved on the phone and sent when signal returns, through the same database permissions (section 17.3).
- A manual check-in can carry an optional **reason** (for example the phone battery died, or the person already knows the content).
- Attendance statuses: **Present**, **Absent**, **Justified absence** (with a reason). These feed the person's record (accepted but didn't come, and so on).
- **Messages** to: present people only (for example to send a file during the session), accepted people not yet present (to remind them or tell them about a change), all accepted, or a specific person. Messages can also go out on Telegram (section 12.3).
- **Reminders:** automatic 1 day and 1 hour before (exists today). Organizers can also **push a reminder any time**.
- Tapping a reminder opens a **half sheet**, not the full app, where the person can tap **Will be there** or **Can't come** and optionally write a note (no pressure). Organizers see the answers and can free seats, and may let in someone who wasn't accepted.

### 7.8 Applications review
Filter, sort, see auto-flagged applicants at the bottom, accept, waitlist, decline (with reason). The warning when seats run out (7.4). Availability lookup from schedules (6.4). From the earlier plan: notes per reviewer.

### 7.9 Workshop team
- Add people by full name, username, phone or email, with workshop powers such as: check people in, review applications, message attendees, edit the workshop.
- **Teachers** (several allowed, and a teacher can be set per group or classroom; the Chairman can be one, usually on workshops or courses open only to set people or the board), **mentors**, and an optional **Lead** title. ~~[Q] keep Lead?~~ **Kept (answered 7 Dec)**, because the lead can give workshop powers they don't hold club-wide.
- Board members only have their own powers in a workshop (for example a media member uploads media for all events because the admin gave that power), changeable per event.
- **Mentor assignment** section:
  - Assign mentees by hand.
  - Shuffle randomly (for example N people per mentor).
  - Move people by hand after a shuffle.
  - **Lock** someone to a mentor or group so shuffles skip them; unlock later.

### 7.10 Team-based competition registrations
For competitions such as ART (robotics), the C Hackathon and HolyTech: a **team captain** registers a team of 3 to 4 students, from IGEE or other universities. The roster **locks** after the registration deadline. Teams then get Discord channels (7.11). The 25 Nov plan also proposed an ART module with teams, robots, heats, scores, a live public leaderboard and judges scoring in the app **[Later]**.

### 7.11 Discord for national competitions
- Registrants join the club's competition Discord automatically (Discord OAuth2 with `guilds.join`).
- Each team gets its own private text and voice channels and a role, created automatically.
- The competition's `#announcements` mirrors announcements from the app.
- After the event, one click archives and removes the team channels and roles.
- A ban or suspension also removes the person from Discord (5.5).
- **[Decided 9 Dec, R144]** Discord is linked like GitHub and Telegram: from Settings (P2.22), from the Inbox note when you join a team with a channel, or from My team. Any linked account (GitHub, Telegram, Discord) can be **unlinked** from Settings; you stay in the servers, groups or repositories you're in, and new teams or projects don't add you until you link again.

### 7.12 Shareable and exportable
Every workshop has a shareable public link. Every list (applicants, accepted, attendance, tasks, and so on) exports to PDF and CSV or Excel (section 15).

---

## 8. Learning space

- Each workshop is a **learning space**, one for the whole workshop, shared by all groups because the content is the same (100% the same).
- Mostly **individual tasks**, like Google Classroom. Optional **team tasks**. Optional **mentor and team sub-goals** for the mentor and their mentees to find. Most workshops are individual tasks only, with no team or mentor part, so those parts appear only when turned on.
- People **hand in tasks in the app**. Tasks get marked done, and organizers can change the status.
- [Decided 9 Dec, R147] A task is **handed in once**; there is no "hand in again". Once handed in, and once the deadline passes even if nothing was handed in, the Hand in button stays in Your work but greyed out (disabled), so it's clear it won't work; no extra sentence (abdallah found the sentence version weird). Only an organizer reopening the task for someone (P3.04 Reopen hand-ins) lets them hand in after the deadline.
- [Decided 9 Dec, R146] The whole app also exists in **French** (Night, phone and PC), beside English and Arabic.
- Tasks count toward the certificate.
- "Progressive tickets" and course progress are included.
- A workshop's content is written in the app, session by session (text and files); a link to GitHub is optional (R33, R38).

---

## 9. Certificates

### 9.1 Design
- Each certificate can have its **own design**, mostly made by the media team, possibly using background pictures for ease. Standard template otherwise.
- The person's name fills in automatically. It can be edited and repositioned per person before confirming (for example when a long name doesn't fit).
- Output: PDF for the person.
- **No copper border or frame [Decided 7 Dec].** A certificate can carry the copper trace of the sessions it took; its moment is the flash when it is earned.

- **[Decided 7 Dec]** The standard certificate shows only the name, the workshop and the month, signed by the president; the QR is printed in ink, bottom right. No counts, no instructors, no student ID on the paper. Custom designs are uploaded as PDF, PNG or SVG (A4 landscape) by whoever has "Design certificates".

- **[Decided 7 Dec, R44]** Designs are made in other software and uploaded; the app only places zones (name, line, QR, code, extra text or images). Long names go on two lines and/or shrink. Any single certificate can be edited, re-sent after a fix (people report name mistakes by email), downloaded, or withdrawn (app admin only). People can be added by hand, with or without an account. No qualification rules: the person with the power decides.

### 9.2 Approval before release **[Change]**
**[Decided 8 Dec, R89, R90]** Before the certificate opens, a short feedback form shows with Skip. **[Changed 12 Dec, `docs/decisions/2026-12-12-feedback.md`]** Feedback is off by default: the admin switches it on per workshop or event, chooses who is asked, and writes the questions with the form builder (pictures included); a Feedback section lists the answers by workshop or event and by person, with filters. Designed in Figma now, built in phase 4. Events can give certificates too (participant, volunteer, winner), only after the organisers confirm who gets one; nothing appears to members automatically.

- Certificates are generated automatically for everyone, but they **don't appear on the person's side** until confirmed.
- People with the power see, per person: sessions attended, sessions missed (with any justification), task status, and whether the mentor (or whoever has that authority) validated them. Then they confirm or not.
- Today the certificate unlocks right after feedback; that changes.

### 9.3 Mentors and organizers
Mentors and organizers can get certificates too. **[Decided 7 Dec, R46]** Everyone with a role in a workshop or event (including exhibitors at an exposition) appears automatically in the Organisers tab.

### 9.3b Certificates on their own **[Decided 7 Dec, R46]**
Manage, Certificates lists every certificate, filtered by workshop or event. Anyone with the Create certificates power (app admin, president, or whoever the app admin gives it to) can create one tied to nothing. Create, Edit, Confirm and Design are separate powers; Withdraw is app admin only. The reason typed when creating or adding someone only goes to the log.

### 9.4 Public verification
A QR code on each certificate opens a public verification page (`wameedh.tech/verify/{id}`).

### 9.5 Showing the work
For each workshop, task or person, the club chooses which tasks show on the verification page, and their submitted solutions (for example GitHub links), like freeCodeCamp does.

### 9.6 Privacy on the verification page **[Decided 6 Dec]**
The verification page may show **full name and student ID (matricule)** to tell apart people with the same name; email and phone stay hidden. **No consent checkbox** (the review's suggestion is dropped). Admins can hide anything else on any certificate. **[Decided 7 Dec]** The student ID always shows: it is not private information.

---

## 10. Media library
**[Decided 9 Dec, R129, R130]** The app admin sets one upload limit for pictures and one for videos (off, or a size), sized to the Drive storage the club buys; a limit only affects future uploads. Filter by type, length and size.
**[Decided 9 Dec, R127]** Media holds **videos** as well as pictures: uploaded, tagged, rated, hidden and shown the same way. Every member can see **all the pictures and videos they are tagged in** (only those they're allowed to see), from Me and from the year recap; searching other people stays an admin power (R91).
**[Decided 8 Dec, R91]** Searching a person to see every picture they are in is a power, app admin only by default.


- The media team uploads media for a **session, event, workshop, competition the club takes part in, or trip**, and so on. Files go to a dedicated folder in the club Google Drive.
- Media uploaded per session rolls up into the whole workshop's media.
- **Review mode:** pictures one at a time, in a filter mode. Rate each one **A, B, C or F**. **Hide** a picture: from then on it shows only in the Hidden section, not the main one (for example a bad picture). **Comment** on each picture.
- **Who can see each picture:** for example only the app admin (Amina is in the picture and doesn't want it posted), or the media team only, or the board, or everyone who can see that event's media. **[Asked 23 Dec, built 24 Dec]** Or a list of specific people, picked by name; the media team still sees it.
- **People on the picture:** pick the names of people who appear in it. Suggestions come from members and people added before. Members can be found by username, ID or email (with the right power). Anyone who can see a picture can tag the people they know in it; it's a power, on by default even for guests, removable by title or for one person.
- **How tagging works [Decided 7 Dec]:** tagging (edit) and seeing who is tagged (view) are separate powers, so someone can tag without seeing the existing tags; the app merges duplicates. Typing `@` with a username, student ID or phone number shows the matching person's name to confirm. A logged-in member gets full-name suggestions (for example ATTIA ABDALLAH). A guest types a name freely, and the tag waits for an admin with the media power to confirm or match it to a person.
- **Tagging is a search [Decided 8 Dec]:** one field, no `@`. Type part of a name, username, student ID, email or phone; once there are 3 characters (4 digits for an ID or phone) matching people appear and you pick one without finishing. Results show the full name and username only, never the ID, email or phone that matched.
- **People who don't want to appear [Decided 8 Dec]:** there is no "ask to be removed" button. People tell the media team by email or in person while the pictures are taken. An admin then switches on "Doesn't want to appear in posts", with a reason kept in the log. Whenever that person is tagged, the media team sees a note on the picture and in review. **[Asked 21 Dec, built after the plan]** The person sees a note on their own side too: we do our best not to post them, though they may be in the background of a picture sometimes.
- **The person never sees it [Decided 9 Dec, R143]:** nothing in the app tells them the field exists, not even on their own profile; they ask the media team face to face.
- **It is one of the fields admins fill in [Decided 8 Dec, later]:** "Doesn't want to appear in posts" is a Yes or no field under "Filled by admins" on the person's page (P0.31), and the media team changes the same field from Media (P5.11, or from a tagged person on a picture); a change in one place shows in the other. Every admin-filled field has two settings in Profile questions, Filled by admins (P0.40, P0.41): the person sees it or not, and the person can change it or it stays locked. A field shown to the person appears on Edit profile under "From the club".
- **Review and filters [Decided 8 Dec]:** Media home A (contact sheet) and Review A (light table) are chosen. Review has a Grid view on PC and phone to select many pictures and press A, B, C, F or H (hide) at once. Albums and review have a Filter: order (newest, oldest, rating A first, rating F first), rating (A, B, C, F, not rated, hidden), people on the picture, session, photographer.
- **Search pictures by person** (type a name, see every picture they're in): a very high-level power, app admin only by default, who can give it to others.
- **One search for pictures [Decided 8 Dec]:** a search at the top of Media takes a workshop, a session, a date or a person (people only with the power above). Several terms can be combined: All of them (default) shows pictures that match every term, Any of them shows pictures that match at least one. It replaces the separate "Pictures of a person" screen. Tags to confirm and Don't want to appear move to the ⋯ menu beside the title, so the home stays about the albums.
- **Export metadata without the pictures:** file name, location, rating, hidden or not, people tagged, notes and description. Useful for analysis.
- **Export [Decided 8 Dec]:** CSV or PDF, pick the columns (file name and album, rating and hidden, people, comments and description, photographer and date), and optionally the pictures themselves as a ZIP. Drive's own "download as ZIP" stays the usual way for big albums.
- **Photographer credit [Decided 8 Dec]:** chosen at upload from the media team, or **Other** with an optional name, for when an admin uploads pictures and nobody knows who took them. With no name, the picture shows no credit. **[Asked 23 Dec, built 24 Dec]** Under Other, typing three letters finds any member, and names typed before are offered again.
- ~~People can ask to be removed (goes to Media)~~: replaced 8 Dec by the admin flag above.
- **Folders [New 11 Dec, abdallah; to design in Figma before phase 5]:** besides media published with an event, a small entry in Media opens **Folders**: folders the media team makes and uploads into (the files go to the club Drive), looking like folders and following the identity. A folder has **its own description**, separate from each picture's or video's description, and **its own people**: people can be tagged on the folder itself, and the folder's list also shows, automatically, everyone tagged in the pictures inside it. **[Asked 23 Dec, abdallah]** Folders can hold folders, need no workshop, can be picked in Upload pictures, and take uploads from inside. Open questions for when it is drawn: can a folder be linked to an event later; who can make, see and edit folders (a power, as for the rest of Media); do folder pictures get review (A to F, hide) like event pictures.

---

## 11. Club-facing sections

### 11.1 About Wameedh
For sponsors, other clubs, collaborators and new students to get to know the club. Real people with names and roles, candid photos, past boards (5.4). The bulb on this screen is the light-switch easter egg.

### 11.2 Sponsor and partner portal
- **Impact dashboard** (public, live): reach, members, events and other numbers computed from the database, never typed by hand, plus a downloadable **sponsorship deck**.
- **The page is made of bands** (decided 8 Dec, R62 and R63): top (title, introduction, deck and partner buttons), numbers (as a datasheet or as cards), a letter signed by someone from the board, pictures (strip or wall), a big picture, text and buttons. The manage-sponsor-page power adds, moves, switches on or off and edits bands, then publishes. Each number is on or off and has an icon; it comes from the app, from Instagram or Telegram (updated every day), or is typed by hand with the date it was true. Default: datasheet (direction A), the president's letter, the picture strip.
- **Partnership intake form**: structured, and each request becomes a ticket for External Relations or the board. **[Changed 9 Dec, R117]** It goes to the **Sponsoring** department: Sponsoring and External relations are two departments.
- **[Decided 8 Dec, R81]** The sponsor page is pictures, a letter from the president, Email us and Call us buttons and the deck download, all personalised from the bands editor; the numbers band is off by default. The partnership form is written like a letter ("Dear Wameedh,"), then who it's from.
- Ideas from the 25 Nov plan **[Later]**: sponsorship tiers and packages, partner portal with agreed deliverables and proof, post-event sponsor report.

### 11.3 Achievements
- Must be outstanding, because it's what the club uses to show off. Example: **1st place at Roboko 2026** (and 3rd place in 2025).
- Cover-worthy pictures and others, the project (sometimes on GitHub), files and media.
- A small button to **learn more about the event**, so people see why it's a strong result, and maybe want to take part next time.
- Easy to present with (for example full-screen).
- Standard layout with images, texts, files and media plugged in, plus custom designs when the media team makes them.
- ~~[Q] visual design to be explored separately~~ **Settled: A, years on the trace, with D's posters as Present mode on PC (R62, confirmed 9 Dec).**
- **[Decided 8 Dec, R75, R77]** On PC an achievement opens in the right pane with **Full screen**. Each has a cover (picture or video) and more media picked from the Media library; if the pictures aren't ready, **Ask Media for pictures** opens a ticket to the Media team and the achievement can be published without them.

### 11.4 Projects
- A list of projects to build. People apply to join the team building one; the head of projects reviews.
- The head can show or hide each project, show or hide its member list, and add or remove projects.
- A GitHub link at the end.
- **[Changed 8 Dec, R64 to R66]** Projects and Opportunities have their own tab, **Projects**, apart from Club: they are things a student joins. Every member joins a team and does a project at some point, even a basic one.
- The **manage-projects** power (default with the Head of projects title, can be given to the president or others) creates projects (name, objective, who they look for, places, visibility, show the team), reviews applications and assigns each project a **mentor**. The mentor manages that project: its team, its tasks and its applications.
- Nobody gives a GitHub link to apply. Each project gets a repository in the Wameedh GitHub organisation when it is created; accepted members are added as collaborators automatically once they've linked GitHub in their profile (Inbox asks them to otherwise). The mentor is a maintainer. **Link GitHub drawn 9 Dec (P2.20, R138).**

### 11.4b Our members' projects **[Decided 8 Dec, R67]**
- In Club. Chosen work of the best members, for example bachelor projects: title, member, year, pictures, a short text, links. A power adds and picks them.

### 11.5 Opportunities and outside events
**[Decided 8 Dec, R92]** Outside posts wait for someone with the approve-outside-posts power.

- Representatives of other clubs can post their hackathons, competitions and events. Registration isn't in the app: it links to their own form, usually Google Forms.
- The president might negotiate that they accept a team from Wameedh (not sure), but at least they can post.
- Wameedh can also post opportunities and competitions for its members when appropriate.
- ~~[Q] do outside posts need approval?~~ **Yes (R92).**

### 11.6 From the earlier plans **[Decided 9 Dec, R133: member directory and news now; tracks, lab booking, polls, Chronicles postponed]**
The 25 Nov master plan and the 1 Dec plan also proposed: a first-year guide (first semester explained, glossary, campus map, which workshop first; **changed 8 Dec, R68**: only about clubs, what they are, why and when to join, and Wameedh, with videos such as the way to the club room), learning tracks with ordered modules, a digital member card with QR (**now in**: the identity uses it as a focal object and an easter egg, and the 6 Dec review lists the digital member ID as phone-first), lab and machine booking with safety-training badges, polls and votes, a member directory (opt-in fields), news and announcements, Chronicles (photo archive). abdallah's draft doesn't mention them. **Answered:** first-year guide and member card kept (7 Dec); member directory and news (R133, R136); club calendar and team pages (R137); tracks, lab booking, polls and Chronicles postponed.

**Drawn 9 Dec (R136):** Members (P6.22): teams down the trace by default, an A to Z switch, a skill search shows who knows it. News (P6.23): a front page, items open in place. Money: dropped. Meetings (P7.14): whoever has the power (the Chairman too) requests a meeting with a place, a time and the people concerned; they get a notification and see it as upcoming; they can add to it (text, pictures, files, any form element); the creator or anyone who came writes the report; the creator or app admin can change who sees it at any time, down to nobody; history with report, export and print. Handover (P0.48): titles down the trace, hand over on a date; no elections, the club doesn't run them. Formatted text everywhere gains lists, tables, pictures (GIF too) and links; the form builder gains a Picture or GIF element. **9 Dec (R137):** a club calendar (the coming days down the trace; Everything or Mine) and a page per team (this month's report, the work by person, the month on the trace, tasks, files, people). These are the last new parts.

---

## 12. Communication

### 12.1 In the app
Push notifications and an inbox (decisions, reminders, messages, room changes, certificates, tickets, and so on). Reminders 1 day and 1 hour before, plus manual reminders any time. The RSVP half sheet (7.7).

### 12.2 Tickets between people
**[Decided 8 Dec, R97]** When you open a ticket to someone else, a Follow it switch lets you choose whether to follow it.

**[Decided 8 Dec, R82]** Tickets and tasks are one thing, usable club-wide (not only in workshops and projects), in a **Tasks and tickets** section: opened by me, assigned to me, due. Assign to yourself or to anyone (and to titles, teams, roles). Due date optional. The body uses the form builder's elements (text, formatted text, files or links to them, choices, dates, people...), as many as needed. Drawn in Phase 7. **[8 Dec, R83 to R85]** Shown as conversations. Whoever opens a ticket chooses whether it appears in **Club tickets** (seen by a power, board by default) or stays private; people there can join the conversation or offer help, and the owner or the board adds people. Opening a ticket doesn't mean following it: Follow is a choice.

Anyone can open a ticket to allowed targets, defined by title and so on: the board, the media head, the whole media team, the president, a specific person like Ayoub. Example: External Relations opens a ticket to the head of projects for the list of components a sponsor needs.

### 12.3 Telegram bridge
**[Decided 8 Dec, R95]** The bot and the competition Discord server don't exist yet; abdallah creates them when building starts.

- Messages (7.7), tickets, announcements and overdue alerts can also go out on Telegram.
- Personal messages go to people who opted in through a deep link to the bot `@WameedhClubBot`.
- Groups: department groups and forum topics, the Board group, a Newcomers group. **[Drawn 9 Dec, P2.21, R138]** The admin links each group with the bot and picks who goes in, like an audience; the bot adds and removes people.
- The app comes first; Telegram mirrors it.
- Sending goes through a rate-limited queue so big broadcasts don't hit Telegram's limits (HTTP 429).
- A ban or suspension also removes the person from the Telegram groups (5.5).

### 12.4 Email
**[Decided 8 Dec, R93]** Email is a fallback the admin chooses when sending a notification, to one person or many, for people without app notifications.

Verification and password reset (section 4), through Google SMTP. Other email uses: an email fallback the admin chooses (R93), and results sent by email (R134).

---

## 13. Operations

### 13.1 External relations

**[Decided 9 Dec, R117, R118]** Sponsoring and External relations are two departments. **External relations** handles the club's relations with outside organisations and other clubs. **Sponsoring** handles the sponsor page, the partnership letters, what each sponsor gave, and asking companies for components (it opens the ticket to the head of projects). Both use one shared **Contacts** book (P7.04, was "External relations"): people and organisations with notes, each in one or more **groups** (Sponsoring, External relations, and any the admin adds, such as Speakers or Engineers who bring opportunities). Reading and writing are separate powers **per group**. The notes below still apply, per group.

- Notes on the people they met: name, contact details, who they are, where, speciality, interests, anything useful for future generations of the club.
- **Shared with titles [Decided 24 Dec]:** a contact is shared with people, and with titles: whoever holds the title for the club reads it, from the day they get it until they lose it. A title held for one event doesn’t count.
- **Your own groups [Decided 24 Dec]:** the four groups it starts with are not fixed. The app admin writes a new one right in a contact’s Groups field, or in Groups, and it is an option everywhere from then on; who reads and writes it is chosen in Groups.
- Past sponsors: how they agreed and what they gave. Some companies don't give money: they give components, so External Relations opens a ticket to the head of projects to get the list of components needed.
- **Read and write are separate powers.** Many people can be allowed to write. Writers can read only what they added plus entries shared with them, unless they have full read.
- The President has read by default, unless the app admin removes it.

### 13.2 Secretary: the archive of official papers (named so on 24 Dec)
- The president, the secretary or others sometimes file requests with the head of security, the director or others: let an outsider into INELEC, book a room at a certain time, and so on.
- Scan these papers and follow their status (for example waiting, accepted, refused) with updates.
- Some papers are only archived, for example the list of material requested at the start of the year, as a reference for future generations.

### 13.3 Logistics and components
**[Decided 9 Dec, R141]** A loan can be **pardoned**, in any number of any of its components (a part burned or lost): those leave the stock and the borrower no longer holds them, the rest stays lent; the reason goes to the history (R143). Only with the **Pardon a loan** power (Head of logistics by default). A late loan gets a reminder, then a ticket from logistics.

**[Decided 25 Dec, after abdallah tried Loans]** An item in a loan opens its page (in My loans, only for whoever sees the inventory). Taking back is two steps: which items came back, then how many of each, starting at all; each can also be taken back on its own. Condition isn't asked: "Something happened" under an item says how many **came back broken** (back, then written off) or **won't come back** (pardoned, with that power), all in one save with one Undo. A take back can be **corrected** later from its line in the history, by whoever may edit the inventory, for as long as the pieces are in the cabinet: the first line stays and the correction is a line of its own. A loan can start on an **earlier day**, never a future one. The receipt has the club's identity. Pages reached from another page have a back arrow, on PC too.


**What Ayoub's app is today (read on 6 Dec 2026 from abdallah's PC):**
- **Stack:** a Flutter app (v1.2.0, Android, Windows and Linux builds released through GitHub Actions) that talks **straight to a Neon Postgres database** (US East) with the database owner's login. There's also an unused Go backend (`wameedh_backend/main.go`, a small REST API over the same tables), an old PyQt desktop prototype on SQLite (`logistics_app.py`), and a leftover delivery-time C++ demo (`routing_engine.cpp`) that the club doesn't need.
- **Data, 3 tables:**
  - `categories (name)`: Sensors, Microcontrollers, Resistors & Capacitors, Motors, power, Communication, Output & Display, Input & Control, Converters & Interfaces, others.
  - `inventory (id, name, quantity, category, date, image_data, description)`. Photos are stored as base64 text inside the row.
  - `borrowers (id, person_name, email, phone, inventory_id, item_taken, topic, quantity_taken, date, borrower_type individual or team, team_name, team_members)`. Team members are a comma-separated text field, and a return deletes or shrinks the row, so there is no loan history.
- **About 82 items** in the 26 Oct export (17 sensors, 13 power, 8 motors and so on).
- **Features to keep:** categories (add, rename, merge); item photo, description and stock; loans to a person or a team (one deduction per team); partial returns; "who holds this item"; grouped receipts per borrower; search and filters; CSV and PDF export; phone and PC layouts.
- **What changes when it moves into the Wameedh app:**
  - Borrowers become real accounts (or teams of accounts) instead of typed names and phones.
  - Loans become a history table (loaned, returned, by whom, when) instead of being deleted on return.
  - Photos move to the club Drive (section 14 file rules) instead of base64 in the database.
  - Access goes through powers and database rules, never a shared database password inside the app.
  - The design follows design-rules.md (the current app uses emoji, orange and green badges and pills, which the rules ban).
- **[Changed 9 Dec, R111 to R114]** No import from Ayoub's app: the Wameedh app never connects to it. Stock comes in by hand or **from a file**: a CSV or Excel sheet (Code, Name, Category, How many, Description, Photo; only Name and How many needed), photos with it, as a .zip or as links, from a template. A file only adds: a known code adds its count to that item whatever its name, a new or empty code makes a new item, and nothing is overwritten or removed; a check shows everything before it is added, and a file can be undone while its items are still in the cabinet. Every item has a **code**, category code + number (SEN-001), set in Categories. Inventory has a Lent filter (R115).
- ~~**Migration:**~~ (replaced by the line above) a one-time import script from Neon into Supabase (categories, items, open loans matched to accounts by email or phone where possible), run after Ayoub checks the counts. Ayoub's team keeps using the old app until the import is done.
- **Database password (noted 6 Dec, accepted for now):** the owner password is in the repo's build workflow and bundled in the builds. abdallah's call: fine for now, since only the logistics team, who already know the password, have the app. It must not carry over: the Wameedh app never ships a database password, and the Neon password gets reset once the import into Supabase is done.

- Built from **Ayoub's app and database**, already used by the logistics team, merged into the Wameedh app so they switch to it (by importing its data or another route).
- **Public components list** is separate from the logistics data. Counts are hidden from anyone outside the logistics team and the project department, which is a power, pre-ticked for those two departments' board members and changeable.
- The admin can override almost anything: hide a component the club owns from the public list, or show a component the club doesn't have. Since 25 Dec an item also has the switch "Shown on the public list" where it is opened in Logistics (abdallah).
- A **Sync** button pushes logistics data onto the public list after many changes, still with counts hidden.
- **Component borrowing [Later, undecided].**
- Component write-offs are logged (17.4).

---

## 14. Platforms

### 14.1 Phone and PC are designed differently
- **Phone first:** QR scanner, digital member ID, the RSVP half sheet, bottom tab bar.
- **PC (Windows and Linux):** fixed or collapsible left sidebar, split view with a list and a detail inspector, dense tables, a `Ctrl+K` command palette, full keyboard navigation, the system's own window frame (never fake macOS traffic-light buttons). The QR scanner is hidden or moved out of the way on PC.
- Never stretch the phone layout onto a monitor, or squeeze the PC layout into a phone.

### 14.2 The website
`wameedh.tech` will use the **same database** and show the public part of the app. Everything on the site exists in the app; the app has more than the site. **[Decided 6 Dec]** The public site is built with **Astro**, reads the public data from Supabase and stays on Vercel's free plan; the app's web version is (decided 7 Dec) the same Rust interface compiled to WebAssembly, so iPhone users can still use the app in Safari while iOS is skipped. Claude writes the code; publishing it needs abdallah's Vercel account once.

### 14.3 Getting the app to people for free
- Android: share the APK (WhatsApp, Drive, GitHub Releases). Google Play costs $25 once; abdallah doesn't want to pay.
- Windows and Linux: downloads from GitHub Releases (installer or zip for Windows; AppImage or .deb for Linux), as Ayoub's app already does.
- iPhone and web **[Paused 7 Dec]:** abdallah skipped iOS for now; the plan below stays for when it comes back. Was decided 6 Dec: yes. The app's web version (Flutter web) works in any browser, and iPhone users add it to their home screen. Push on iPhone works only after it's added to the home screen (iOS 16.4 and later). The App Store costs $99 a year unless the university publishes it, so no App Store for now.

---

## 15. Exports and sharing
- Every list can be downloaded as a good-looking PDF and as CSV or Excel: applicants, accepted, attendance, tasks, components, media metadata, and any other list.
- Lists and pages can be shared as links. A link to something restricted still needs the right power to open.
- Each workshop, event, achievement and project has a shareable public link.

---

## 16. What exists today
- **The workshops app v1.3.0** (Flutter, iOS and Android), private repo `attia-abdallah/wameedh-workshops-app`, main at commit ddd5063. Workshops home, search, workshop page, register or apply sheet, application status, waitlist and seat offers, offline QR tickets, reminders, inbox, feedback, certificates, Me and preferences; organizer tools (organize, offline scanner, live attendance, applications, messages, organizers with chosen permissions, activity log, roster, feedback summary); create and edit a workshop in 5 steps with cover upload. The friend added a logo pack, exports and an About screen. Design: IBM Plex, OKLCH status colours, copper only on traces, skeletons and retry. It still has Chinese and the old tokens; both change when building starts (design-rules.md 26.7).
- **Backend (deleted 11 Dec by abdallah; the new app uses the project `wameedh`, nothing migrated):** Supabase project `wameedh-workshops` (free plan, Europe), 9 tables with row level security, server functions, append-only activity log, storage bucket for covers, scheduled jobs for seat offers and feedback requests, the `notify` push function. Firebase for push (Android and iOS apps registered). Email through Gmail SMTP from the university Google account, sender "Wameedh". A later migration added board and club member lists (invites). Supabase free plan pauses after a week without activity; sign-in emails are limited to about 80 an hour.
- **Website today:** wameedh.tech, English only, "Sanctuary" dark theme with its own `wameedh_design.md`, now replaced by the identity guide. Registrations go to Google Sheets through Apps Script; check-in used a shared passcode link that leaked in the public repo, and short ticket ids that can collide. The 25 Nov plan says to move all of that into the shared database.
- **Design files:** Figma file "Wameedh app – Design" (v1 to v4 and the workshops MVP page) and "Wameedh workshops app redesign v1.3" (tokens, LTR and RTL components, 10 screens in English and Arabic).
- **Known feedback (5 Dec):** a non-technical friend said the app still looks like what Claude generates. The answer: removing tells isn't enough; it needs the club's own identity (real photos, names, logo, one bold layout idea). Specific leftovers abdallah spotted on the ticket screen: a "Works offline" chip and a green "Present" chip (both to remove), plus too many chips, repeated cover art, the floating pill tab bar and uniform rhythm (details in design-rules.md).

---

## 17. Technical rules

### 17.1 Supabase on free tiers only
Use Supabase for the database (Postgres with row level security), sign-in, realtime and server functions within the free plan. For anything it charges for or limits too much, use a free outside service: Gmail SMTP for email (done), Google Drive for files (decided), Firebase Cloud Messaging for push (done), Telegram and Discord bots for messaging, GitHub Actions for builds and releases.
- **Known free-plan limits to design around:** the project pauses after a week with no activity (a free scheduled ping, for example from GitHub Actions, keeps it awake); the database and bandwidth have size caps, which is one more reason files live on Drive; Gmail has a daily sending limit, so big announcements go through push and Telegram, with email kept for verification and password reset.

### 17.2 Files
Uploaded from the app to the club Google Drive through a server function acting as the club's Google account (or into a Shared Drive), sorted into folders. The database keeps the Drive file id, name, size and thumbnail. Rules per upload (format, size, count) are enforced before upload.

### 17.3 Offline-first check-in
A local queue on the phone (for example a SQLite write queue, or a sync layer such as PowerSync) records scans and manual check-ins offline and replays them through Supabase's permissions when the connection returns. Tickets are signed so the scanner can check them without a connection (the 25 Nov plan proposed Ed25519-signed tokens). No shared passcodes.

### 17.4 Append-only audit log
Every sensitive action is written by the database itself in the same transaction, and nobody can edit or delete entries. It covers today's events (decisions with reasons, check-ins, manual and undone check-ins, edits with old and new values, cover changes, messages, publishing, organizer changes) plus: **power and title changes, manual attendance overrides, certificate overrides, component write-offs, suspensions and bans**. ~~[Q] who can read it~~ **Answered 7 Dec:** the board and the workshop lead (a view power); kept for the mandate plus one year.

### 17.5 Security
Row level security on every table, checked by SQL tests that try each blocked action as the wrong role. No secrets in the repo. Two-factor for board accounts (from the 25 Nov plan): **no (R88)**.

### 17.6 States
Every screen handles every state: loading, empty, error with retry, long text, offline, blocked (no permission), partial and full. Details in design-rules.md.

### 17.7 Code structure (from the 1 Dec plan, to confirm when building)
**[Changed 7 Dec]** Rust; the structure below was written for Flutter and gets redone once the Rust framework is chosen. Feature-first code (one folder per feature that can import shared core code but not other features), one state store, one router with deep links from notifications and QR codes, one token file as the source for app and Figma, custom lint rules and golden screenshots in CI, `AGENTS.md` and `.agents/rules/` for Antigravity, and one short file per decision in `docs/decisions/`.

---

## 18. Legal and privacy context (from the 25 Nov master plan)
Algeria's Law 18-07 (amended by Law 11-25 in July 2025) asks for a declaration to the ANPDP, explicit consent, a named data protection officer, breach notice within 5 days, and authorization or consent for storing data abroad (Supabase runs in the EU). The plan also asked whether Wameedh is a university club or a registered association, which decides who can sign agreements, receive money and publish the apps. **Decided 26 Nov and 6 Dec:** no consent prompts; one terms-and-conditions agreement at first opening (link to a 404 page for now) and a privacy contact email. Noted, not a blocker: the law points the other way, and Apple and Google ask for a working privacy policy link if the app is ever published on their stores. This isn't legal advice.

---

## 19. Order of work after sign-off
Planning and refinement, then design, then building in this order, one screen group at a time. **[9 Dec 2026] Design signed off by abdallah** ("i think we are done with the design finally"); build decisions made 10 and 11 Dec and building started 11 Dec with phase 0 (see `docs/decisions/2026-12-10-build-decisions.md`). **[21 Dec 2026] Build order changed by abdallah:** 0, 1, 5, 7, 9, 2, 3, 4, 8, then 6; the numbers stay the same.

| Phase | What | Needs |
|---|---|---|
| 0. Foundations | Accounts (sign-up, log-in by username, email or phone with password, email verification, forgot password, level and group), titles and powers with per-event scope, admin people screen, power checks in the database, handover and bans, audit log extension. Swap in the identity tokens and logo masters, the flash at launch, real photos, one bold layout idea. Phone and PC shells. | Identity done 6 Dec (wordmarks, official names and photos still to come); Ayoub's schema read 6 Dec |
| 1. Creating workshops | Name-only drafts, preparation tickets, audiences, groups and per-session rooms, clock with ghost start, seats, closing options, form builder with auto-flags, Drive uploads, missing-info check | 0 |
| 2. Running workshops | Review with flags, groups and mentor assignment, offline check-in by any identifier with reasons and justified absence, targeted messages, reminders on demand and RSVP half sheet, workshop team, Telegram bridge | 1 |
| 3. Learning space | Tasks, hand-ins, validation, mentor goals, GitHub links | 2 |
| 4. Certificates | Custom designs, auto-generation, review, per-person edit, PDF, public verification | 3 |
| 5. Media library | Drive uploads, review mode, ratings, hide, visibility, people tags, search by person, metadata export | 0 |
| 6. Club showcase | About, sponsor portal and intake form, achievements, projects, opportunities, team competitions and Discord | 0, 5 |
| 7. Operations | Tickets, external relations, archive, schedules and availability, logistics and components | 0 |
| 8. People | Points, badges, inactivity lists, year recap, interview mode, alumni "coming soon" | 2 to 5 |
| Everywhere | Exports, sharing links, all screen states, Night, Frostlight, Arabic, phone and PC | |

---

## 20. Open questions and conflicts

| # | Question | Recommendation |
|---|---|---|
| 1 | ~~Consent~~ | **Answered 6 Dec:** no consent prompts; one terms agreement at first opening (link to a 404 page for now); a privacy contact email; admins control visibility |
| 2 | ~~Who grants powers~~ | **Answered 6 Dec:** the app admin, who can delegate the right to others |
| 3 | **Ayoub's logistics app**: stack and data | Answered 6 Dec (13.3). ~~Closed 9 Dec (R111): no import~~ **Changed 9 Dec (R149):** a one-time migration of his data into Supabase when building starts; his app is in `local/material_managment/` |
| 4 | ~~Website stack~~ | **Decided 6 Dec: Astro** for the public site (fast pages Google can index, reads the public data from Supabase, renders `/verify/{id}` on request, uses the same `wameedh-tokens.css`), and the app's web version as Flutter web at a separate address (for example app.wameedh.tech). Keep hosting on Vercel's free plan, where the domain already is; Cloudflare Pages or Netlify are free alternatives |
| 5 | ~~Extra sign-up data~~ | **Answered 7 Dec:** sign-up asks name, email and password; the rest is the admin-editable profile form (6.1); departments, skills, gender not asked by default |
| 6 | ~~Lead title~~ | **Answered 7 Dec:** keep |
| 7 | ~~Outside posts need approval~~ | **Answered 7 Dec:** yes |
| 8 | ~~Custom workshop look~~ | **Answered 7 Dec:** background artwork (a real photo or the workshop's own art) only; the layout and the one mineral blue accent stay the same, so every workshop page reads as Wameedh |
| 9 | ~~Audit log~~ | **Answered 7 Dec:** read by the board and the workshop lead (a view power); kept for the mandate plus one year |
| 10 | ~~Earlier ideas~~ | **Answered 7 Dec:** keep the first-year guide and the member card; postpone the rest |
| 11 | ~~Day theme name and Night tokens from the review~~ | **Answered 6 Dec by the identity:** Frostlight, Night `#080C12` / `#121A26` |
| 12 | ~~Achievements design~~ | **Answered 7 Dec:** 3 to 5 directions in Figma |
| 13 | ~~Two-factor sign-in~~ | ~~Answered 7 Dec: yes for board accounts~~ **Changed 8 Dec (R88): no two-factor**; password plus email code only |
| 14 | **Which Google Drive** gets the uploads | **Placeholder decided 6 Dec:** abdallah's own Gmail, until the club picked the final account. **Settled:** a new club Gmail (8 Dec, R99), wameedhapp@gmail.com, created 11 Dec. |
| 15 | ~~iPhone users~~ | **Answered 6 Dec:** yes, an iPhone version and a web version. **Changed 7 Dec:** iOS skipped for now; web version paused with it |
| 16 | ~~Component borrowing~~ | **Answered 7 Dec:** postponed; logistics loans by the team cover it |
| 17 | ~~Official club names~~ (answered 6 Dec: Wameedh in English and French, وميض in Arabic). Wordmark answered 6 Dec: classic serif, files in `identity/wordmark/` | Done |
| 18 | **Telegram and Discord**: does the club already have the bot `@WameedhClubBot` and a competition Discord server? | **Answered 8 Dec (R95):** neither exists yet; abdallah creates them when building starts. Both are free |
| 19 | ~~Linux and the app's web version~~ | **Linux answered 7 Dec: yes, in Rust.** Web: abdallah asked for the best tech. Recommended: no separate web app; the app's own Rust interface (Leptos) compiled to WebAssembly and served as static files at app.wameedh.tech on Vercel's free plan. Same screens, same code, Arabic handled by the browser. It is also how iPhone users get the app while iOS is skipped (Safari, add to home screen). **Decided 7 Dec: yes.** |
| 20 | ~~Rust UI framework~~ | **New 7 Dec.** Recommended: **Tauri 2 + Leptos.** Tauri packages the app for Android, Windows and Linux; Leptos writes the interface in Rust and compiles it to WebAssembly, so the same code also runs as the web version. The browser engine underneath handles Arabic shaping and right to left fully. Alternatives: Dioxus (also one Rust codebase for web, desktop and mobile; younger, smaller ecosystem), Slint (fully native; right to left still limited, risky for Arabic), egui (no real Arabic support). **Decided 7 Dec: Tauri 2 + Leptos.** Native iOS: future, out of scope. |
| 21 | ~~Certificate language~~ | **Answered 8 Dec:** English. Each design's text is written freely in the design editor once the design is placed |
| 22 | ~~Hidden sections~~ | **Clarified 8 Dec:** a section is hidden only when the person has no power for it (for example the logistics section for a member without a logistics power). A section the person can use but that has no data yet stays visible and says so (Me, Certificates: "None yet") |
| 24 | ~~Asking to be removed from pictures~~ | **Answered 8 Dec:** no button in the app. People tell the media team; an admin marks them "Doesn't want to appear in posts" with a reason in the log, and the media team gets a note when they are tagged. Later the same day: it's an admin-filled profile field, also editable from Media (P5.11). |
| 23 | ~~Scanning on PC~~ | **Answered 8 Dec:** the member QR shows on PC too (on Me and full screen), and the PC can scan with its camera. The PC scanner sits in the ⋯ menu of Check in by hand, out of the way; the phone stays the main scanner |

---

## 21. What changed in version 3 (audit of 6 Dec, evening)

Every line of the draft (Appendix A), the review (Appendix B) and abdallah's messages in the project chat and threads was checked against sections 0 to 20. Nothing from the draft or the review was missing; these were added or corrected:
- **Visual identity** approved and linked everywhere; Night and Frostlight; old design-rules items it settles are closed (sections 0.6, 1, 3, 20.11).
- **Friendly vibe, easter eggs and the flash** (section 3, rules 9 to 11).
- **Member card** moved from "to confirm" to in (11.6, 20.10).
- **Teachers per group or classroom**, and the Chairman's workshops usually open to set people only (7.9).
- **Ayoub's logistics app** read and described, with the import plan and the accepted password note (13.3).
- **Drive correction:** a service account alone can't store files in a normal Drive; uploads act as the club's account or use a Shared Drive (1, 17.2, new question 14).
- **Free-plan limits** and how to live with them (17.1); Windows and Linux downloads (14.3).
- **Answers of 6 Dec, 20:35:** placeholder Drive account (abdallah's Gmail), yes to iPhone and web versions, Astro for the website (approved at 20:45), and copper changed to a real brushed copper, not orange (done in the identity; section 0.6).
- **Answers of 6 Dec, 20:08:** no consent prompts (one terms agreement at first opening, linking to a 404 page for now), privacy contact email only, admins control visibility, only the app admin grants powers and can delegate that, official name Wameedh / وميض (sections 1, 5.2, 9.6, 18, 20).
- **New open questions** 14 to 18 (which Drive, iPhone web version, component borrowing, official names and wordmarks, Telegram and Discord accounts).

---

## 22. What changed in version 3.1 (answers of 7 Dec)

From abdallah's answers to the design review (details and reasons in [decisions/2026-12-07-review-answers.md](decisions/2026-12-07-review-answers.md)):
- **Accounts:** sign-up asks full name, email (code) and password; then "complete your profile" (section 4).
- **Profile form and audience rules:** the admin edits the profile questions in the app with the form-builder field types, can lock answers, and can limit anything by conditions on answers; anything can be public (6.1, 7.1).
- **View and edit** are separate powers across the whole app (5.1); tagging works by `@` lookup, guest tags wait for an admin (10).
- **Copper** only for the trace and its vias; no certificate border (0.6, 9.1).
- **Motion:** no ease-in curve, with sources (design rules 14.2).
- **Fonts:** the admin can change them without new code (1).
- **"All recommended"** for the screen map and for open questions 5 to 10, 12, 13 and 16 (section 20).
- Still open: 3 (Ayoub's repo and agreement), 14 (final Drive account), 18 (Telegram bot and Discord). Keys, data migration and services are for later, after the design.

---

## 23. Changed on 7 Dec, later: Rust, Android and Windows

- **The app is built in Rust for Android, Windows and Linux** (abdallah, 7 Dec; Linux confirmed the same day). This replaces Flutter. Reason given: abdallah's choice of stack; the design work continues unchanged.
- **iOS is skipped for now.** No iPhone build; the web version, which existed for iPhone users, is paused with it.
- **Decided the same day:** Tauri 2 + Leptos, the same Rust interface on every platform including the browser (questions 19 and 20). iPhone users use the web version; a native iOS app is future work, not this project.
- **Design keeps its options:** every direction stays visible in Figma; the choices still open before code are listed in `docs/decisions/before-building.md`.
- **What it changes in the design:** phone frames become Android first (status bar, gesture bar, Material back), PC frames keep Windows and GNOME (Linux), and the web shell (P0.07) stays, since the web version is how iPhone users reach the app. Everything else in the screen map stays.
- **What it changes later in the build:** the token generator writes a Rust or CSS token file instead of Dart; Supabase has no official Rust client (community `postgrest-rs`, or `supabase-js` inside a Tauri interface); push on Android goes through Firebase Cloud Messaging with a Tauri or native plugin. The live workshops app stays Flutter until the new app replaces it.

## Appendix A: the original draft, word for word

(Copied exactly from "my prompte.docx", 6 Dec 2026.)

````text
Let’s work on wameedh app:
the log in and sign in are each there thing
sing in does not mean you are a member and does not represent an
engagement from either sides (tell them in a friendly way so they don’t
feel signing in is a decision to make or idk)
once signed in , you can log in with username , email , phone number +
password
it uses email verification (sending an email to ur email) during sign up
or if you forgot your password
in our app an important tool for the club is workshop management (it’s a
power)
(for word power : I ant that when the present / app manager add board
member / members every single power shows up so they can give them what
they want , with the ones relevant to the position or tag he selected
pre ticked (but he can remove them or give more)) ex a media team member
by default can upload media but u can remove it from him , or also give
him power of answering to project management tickets I think we will
give that only to app manager not president idk) if to president then
vice president too should be able to do it (I think we will go with this
approche)
for what bid or registration to workshopes we don’t need open
registration
we won’t have such events (by open registration it means it auto accept
anyone who applied in chronological order then other ppl go in wait list
for a certain number then the rest get rejected , no we won’t have that
and don’t need it )
we will have either events to which anyone can apply (member or not ) or
events to which one members can apply
btw in application review we can filter / auto reject for a certain
response ex : are you an IGEE student , if he answers no he get’s auto
rejected (I mean he goes in the very bottom of the application list in a
distinct visual marker so responsibles reject him tho they can accept if
someone miss filled smth)
besides the option to tick that says only members can apply
we can have events open only to a set list of ppl (for example by
position (ex only board members can apply) or a list of ppl that we
search by there name / user name / student id / email / phone number)

When registering first section is basic information :

Here you should be able to fill them on the spot or
begin able to post the workshop in a pending way that only show to ppl
with relevant powers meaning it will mostly be the relevant board
members (members of set departements ) lmouhim those who have the
relevant power

What I mean by that is :

When adding a new workshop I just have to put the name of it (have for
the name of the workshop) for the rest I can either write it on the spot
if I already have the informations or post for the pending way as is
(like it creates a ticket for the ppl with relevant power)
the workshop shows up for a sction only for admins ya3ni as ticket idk ,

And then the picture can be added by the media team (u know I man the
ppl with the relevant power)
for the section of one line summary and description of the workshop to
the learning department or event department or project manager (depends
on the relvent power)
and please informations are not mandatory
if something is missing it tellms me so I confirm I still want to post
it without filling that missing thing it and it post without it (the app
has to handle edge cases like not having a pic it does not show a pic no
need for a stock one)

When the app admin add a member or board he gives them relevant power
and title , the relevant powers of a certain title are by default ticked
but he can revmoque them

Ex : member I give him title of member

A power that gets auto ticked , he can apply to events for member only

And then I can add him anytime the power to scan qr codes to mark
attendance for workshopes (or in a certain workshope I can add someone
to scan qr codes so not a club wide authority but that’s something else)

Then for session and rooms of workshopes and sessions and all

There multiple things to be accounted for ,

First creating workshopes and editing them is a power

And when creating a workshope I can select just room( ex A103) for the
workshop that applies to all sessions (when I create new ones to which I
can if I want to assign time and title and content maybe things to
prepare maybe a file but none is mandatory and when is missing it does
not show up on the user side as an empty thing it simply does not be )
so :

Yes I do have one room in top that should in principe be for all
sessions but I should still be able to assign a custom room for a given
session

I like the time selection throught the clock , and the canldar

One thing I’d like when selecting the time in the clock say I selected
starting time first (works aswell for end time with a diff color) , when
I chose the begning time , when I am filling the end one the start shows
up almost transpartant to show what the begning time was idk visual cue
I am not even sure of this option

An other thing is sometimes a same workshope can have more then a group
, each in it’s own room

In general all have the exact same time (99.99%) but we can have a group
that study in a different time set

When I accept ppl I can either not assign groups and let it for later
idk or assign myself them to a group or let it begin done randomely with
my ability to change it for them as u want man

For the number of seat and registration

The number of seats I can set it to public so all ppl see , or private

For private : 99% of the time the number of seats is private , its rare
that we let public see it (I mean even ppl who got in or ppl I add as
helping me in this workshope)

Also when the seats run out , it just tell us and show smth before
accepting someone else above our limit (but still let us exceed the
limit) also we can assign to wait list idk

For registration closure :

I can select a date and an houre from the calendar where it closes

Or make it when the first session starts

Says it stays open till the last session (very rare and unlikely to ever
be used tbh)

On other option when seats run out

Or not show ppl the time of closure of resitration (and here I would be
the one manually closing the registations (power))

For the question to ask for the application
I need to have the option to either not ask any question

Or the opitons I usually use from google form

1/ not have any question

2/ mark questions as mandatory not so I can delete , copy , clone,
change order of an existing question

Have as type of questions

Short answers paragraph , long paragraph answers , file upload (and I
can limit them in the format , size , number of file if I want to ) ,
date selection and time (not nessesarly both ) , multi choice (either
single or multiple allowed ) , checkboxes , linear scale , rating ,
multiple choice grid) checkbox grid

That got me thinking for the file upload what tech we will use , to our
drive ? or they upload to there own drive and give us the link but they
would have to activate share or idk

Then , it is greate for the workshope to have a scanner

Live attendcance is marked either by scanning there ticket , or manually
by code or from the list of accepted ppl or there user name , id ,phone
number , email

I can (not mandatory) put a reason when marking manually (ex if someone
already knows what is in the session or the batterie of there phone died
I mark them)

E may also have status justified absence idk

(cause we will be building profile and how much does a person get
accepted and don’t come and so on the app shall be a goated app)

Then the section to send messages we can select the attendees or
whatever

Ex selecte :

Present ppl only (ex If I want to send a file during the session) , or
ppl that got accepted but are not present yet (ex to remind them to come
or tell them abt a change of plan for ex ) or send to all accepted
members or specific person

Also have (we said we have a reminder a day and an hour before the
workshope) I can push a reminder whenever I want

It sends a notification

When they click on those reminders it shows them half a menue or idk not
nessesarly open the full app

Where they can write us something (not mandatory or stressing them xd)
and they can select

Will be present , won’t come for us orgnisers to see the slots maybe we
make someone enter if we want to even if not accepted

In the section of orgnisers

No , board members can not always do everything

A board member can do his power (ex a media that the app admin activated
the option upload media for workshop when adding him) can add indeed for
all events (well that can be changed for each event individually if
needed)

I can tho add ppl (using there full name , username , phone number ,
email)

To idk for example check ppl in , review applications , message
attendees , edit workshop

I can add ppl to be teachers / mentors for the workshop

I can change and give the title of lead of the workshop (or we don’t
need it that title idk or we do so he can add ppl with powers they don’t
have over the whole club for the workshopes )

I can add mentors and assign them to ppl

By assign them to ppl I mean : assign ppl to the mentor because each
mentor will have ppl they are with

I think we should have a disagnated section for the assignment with
those options available to us

-   I assign manually

-   I can shuffle randomely (the assignement is done randomely by ex
    number of ppl by mentor)

It also is important for me to be able to change and move ppl myself
after the shuffle

Or once a person is assigned to a group lock them in it and shuffle and
he is not part of the shuffling , and I can unlock him if I want to

Then a workshop is a learning space where we will have space for the
whole workshope a (not for group in different classes since the content
should be 100% the same)

Tho each accepted member has a tag maybe or idk as a data base info
showing in which group we assigned him (please not the ai looking things
for that or forced information showing)

L’essentialle let’s keep moving

We should have a section for sab goals meong the mentor and the assigned
ppl to find

And the whole team can have a task (that they deliver in the app to get
marked as done tho we can modify the status hehe) or and mostly
individual tasks (they they also deliver in the app)

Most workshopes are just individual tasks all the way and does not have
team job nor mentor and team thing

Tasks should be like classroom (as mostly individual) so yeah

It will count tward the certificate generation

The course the system of of allowing progressice ticket and all are to
be in

Board members in general can not change the ahtorisation of each other
or remove each others.
they also generally can’t do whatever they want to admin each power in
to be given by the account of the app manager holder .
certificates , we can have a unique disagn for each certificate and get
generated automatically for all ppl but does not show up on there side
(as a created certificate) but rather on the related board (ppl with
relevant power) board member with information about attended session ,
missed ones (with potential justification written) status of the tasks
(done or not) and if validated by the mentor / the one given the
authority for it so that we can confirm or not them getting the
certificate (btw mentors too and orgnisers maybe we make them there
certificates) we could add a qr code that get generated for public
verification

Btw we have a teacher that will be the chairman (but he won’t have
actual power maybe beside begin able to request meetings or open tickets
)

Tho he will sometimes do whorkshopes or courses generally only open for
registration for set ppl / board member depends (he will be the teacher
for that workshop a title we already have for all workshopes for each
classroom even and we can have many teachers in a workshopes in general
u know)

And for each workshope / task / person

We can chose what tasks tasks can show up the verification and what they
submitted for it (I mean for the qr code of verification of
certifications ) when scanned we can chose to make for set ppl or
workshopes we see that tasks they did (or some we chose to show) and
there solution (maybe through git hub) something like free code camp
does

(the content of workshopes btw will be in git hub I am not telling u
that for the certificate tho its for incorporating it once its done)

We also need a section for :

Maybe so ppl get to know wameedh for potential sponsor , or other club
and collaboratiors or new students and all

I even thought of including the ability for representative of other
clubs to publish there heckathons / competitions / events on our app
(the registration won’t be natively in our app it will be through there
own link it generally is done through google form)

I thought the president could even negotiate that they have to accept a
team from wameedh when they do (not sure we will but at least we will
make them able to post ) and also we should be able to post for our
members opportunities and competitons there when appropriate

That reminds me our workshop need to have sharable link and all lists
and all can be downloaded or shared as pdf csv (excel) or link (tho
links don’t work for anyone if its to access smth restricted xd)

For the logistics part we will build from the app and data base of ayoub
: ) since it already is used by the logistics team we will incorporate
it into our app so they switch to it (maybe by downloading the data set
or idk man)

And I am thinking of doing a section to borrow components (but not sure
we do)

If we do then the number of components of those we have should not be
seen by the public (meaning anyone not from the logistic team / project
departement (tho it’s a power you know the drill preselected for board
of those two departements but always flexible))

And the admin can override anything ta9riban

Hide a componenet from our components we own (to public) maybe let a
compoenent visible even if we don’t have and all

Public data is not nessesarly what is on the logistics team

And they should have a button to synch (if they changed too many things
they click on it and what is on logistics team get pushed override stuff
of course with numbers still hidden and all))

For the media team :

Should be able to upload the media of specific session , events ,
workshopes , competitions the club participate in or trips the club
makes and so on

That sends the media to a dedicated folder in the google drive of the
club for example

We can also if a workshope had multiple sessions upload the media of
each session independently and then see the media of the whole workshope
tighter

We can have a dedicated mode (genre to filter) where I have the pics
shown one by one

[]

And then I can rate each genere A, B , C, F

And have an option hide , that means from now this pic will only show up
in the hidden pic section (not the main) example if the pic is not good

Also for each picture we can write a comment

We can also define who can see it (ex : I can for a certain pic change
who can see them ex : amina is in the pic and she does not want to be
posted so I just make that only the app admin can see it) , or I can
change for certain pic that finalement not only the media team can see
it anyone can see it in the media of that event or such or make the
board can see it or so on

Also a good option is people who appeared on the picture

The ability the select the name of the ppl that appeared in it

I mean by that the media team see the pic know that this guy is mahdi
they can add that section (ppl on the pic mahdi and all members / ppl
previously added shows up in suggestion filtred xd) if member they can
also be searched by username , id , email .
also having one of those infos should not give u any way of finding
there other informations (besides username from full name and opposite
if ur a normal member)

And anyone who can see a pic can add the ppl he knows that appeared on
it (and it’s a power that can be remove by title or specific person but
by default even guest can I guess)

And the ability to search through images by for example writing the name
of someone and then see all pics they were in is a very high level
priviliage only app admin have it by default tho he can make ppl able to
do it

Also when ppl join and all they will say if they are in L1, L2, L3 , M1
, M2 and there group

We can have for the app admin (and ppl he set) upload the academic
schedule of each of those groups (it’s the default and do not reflect
the weely changes in there schedule)

Tho ppl can change there own schedule (soi sessions or just not
available) (I app admin can edit ther’s too xd)

Anyways that is data is useful

Ex we can see when someone is available and when he isn’t ex before
accepting in an event or if we think we might need him

Or in a specific time we search and see each person status at that time

App admin will upload the academic year schedule too like vactions exams
controls ramadan and so on

Also for archiving purposes (like the secretary or the president idk)

When the president / other sometimes

We need to file a demend to the head of security or director or other ex
to allow outsider from inelec to inter , or to have a room available at
a certain time so its good to scan those papers and follow if we have
for certain status or maybe update like a demend waiting to be accepted
or sometimes a paper is just meant to be saved that’s it ex list of
material we requested in begning of year (ex could be useful reference
for future generation of the club)

Idk maybe during application we can make them select there favorite two
departements (that is just data for us to see) and maybe we ask abt
there skills and personal and interpersonal qualities idk yet abt this
but this is for admins only to have data not public or for profile just
like M or F during application maybe we don’t even ask them (not to ask
too many questions that might even seem weird) we make the admin assign
in the background in the data base by himself in the interview or simply
from the name in many cases xd (khalina mn hada )

There is the interview mode where they see the application enter the
person name and see his answers to all question and have fields the
person doing the interview has to fill himself xd (that’s to be seen in
the future its not that much important at this point of the year I
guess)

For ppl they have profile with titles , badges and certificate

Btw each certificate can be custm disagned mostly by media team

And ppl get points from verified QR code scan , complete departement
ticket , colontering in events and so on , and at the end of the year we
can generate them smth like youtube recap or spotify wrapped , maybe
include pics of them from the events (throught the ppl appeared on the
pic thing)

We should have inactivity decay

Zero QR check in , and zero completed tasks for a defined winows of time

Does not triger any aautomatic action

But on the side of board it shows they are inactive members and we can
remove operational tags (member / media and so on) (certifications and
that stuff stays tho u know)

When the get a qr code check in for example or suck they don’t become
active member again automatically they show up so we can give them there
title and power back we could make the inactivity window smth like a
full semester

Alumni :

Section idk yet what to do (maybe just we write coming soon till we
actually disagn it and finish it)

The ida is to keep the emotional connection to the club but not give
them powers like the board member and such , maybe so they are ready to
speak or donate throught that emotional connection kept

External relationship departement :

They should have there section (president see it (I mean it’s a power we
on and off just that its on by default for him unless the app admin
remove it)) and read and write power are separate so we can give the
power to write to many ppl but not the one to read (or maybe make they
can read the ones they added only and some others we add them to)

Anyways

External and all write the ppl they met , write there contact
information , who they are , where maybe there speciallity , there
interest (any info useful for future generation to use) , past sponsors
how they accepted what they gave

We also have to know that some companies don’t give money , u have to
give them list of component (ex by the exteranal dep opening a ticket
for the project departement head) so they get provided with the list of
components needed

That reminds me it might be a good idea that each person can open a
ticket to anyone (actually not anyone to who get defined by title and
all ex board member / media head / whole media team / president / ayoub)

We also need a section for achievement that mush be PEAK as it will be
what we use to flex

Ex : we won first position in roboko 2026 (we also won 3^(rd) place in
2025) we have pictures and all ones worthy of cover pages and others the
project sometimes even available on git hub

When they enter an achievement they could have a small button s they
click and learn more abt that event (so they know if its good
achievement xd) or maybe they get interested in participating in the
future idk

Anyways idk yet how to disagn it so it absolutely is peak , even
visually and easy to present with and all

That reminded me that certification / workshope (events in achievements
and all) we do have standard from the app sure with just pluging in the
images and texts and files and pictures and media but we also sometimes
(quite often too) disagn custom things for each ex custom certificate
and so on

Ex : python workshop will have its disagn with maybe a cerpant and all
in all workshop pages certificate and all (disagned and uploaded by the
media team , they customize as they want or maybe we make it using
background pictures ? for ease ? ) certifictions too get custom disagned
for each thing /could personalize for a person and the name get
automatically filled , but we can manually edit and modify when we need
(ex don’t fit and all) before confirming it and they have the user the
pdf of it)

It also reminded me that the main identity of wameedh is the project and
that members does projects

By that I mean we might consider making a section where ppl see the
available projects to make and apply to join the team that are making it
(reviewed by the head of project) (he can make the list of ppl In it
public or hidden) (can show projects or hide them ) can add new or
remove and all

And it can contain the git hub of it at the end and all

Ah also important that I can download stuff , but that I mean lists of
applicants , of components , of accepted of tasks of and of … into pdf
nice looking or csv and appropriate format

And for media for example I can download a file that does not contan the
images just there name location rating , hidden status or not , names of
ppl tagged as appeared on it , and notes or description we puted on it
idk its useful maybe if we want to analyse but without having all the
pics
````

## Appendix B: the review pasted on 6 Dec, word for word

````text
Claude's cleaned spec is sharp on the workshops, powers, media, and internal ops—it captured your draft accurately. What it's missing are the platform architecture, external integrations, governance guardrails, and concrete design rules we already defined, plus a couple of small contradictions that will trip Claude up during implementation.

1. Missing Features & Integrations (Already Decided, Not in Claude's Spec)

* Telegram Bot Bridge: Completely absent. Claude needs to know that messages in §3.7 (and tickets/announcements/overdue alerts) can be pushed from the app to Telegram (individual DMs via `@WameedhClubBot` opt-in deep link, department groups/forum topics, Board group, Newcomers) with app-first mirroring and a rate-limited queue so broadcasts don't hit `429` errors.
* Discord Automation for National Competitions: Completely absent. Missing OAuth2 (`guilds.join`) auto-join for competition registrants, auto-provisioned private team text/voice channels + roles, mirrored `#announcements`, and one-click post-event archive/teardown.
* Team-Based Event Registrations: §3 covers workshop groups and optional team tasks, but not team-based competition sign-ups (e.g., ART, C Hackathon, HolyTech) where a team captain registers 3–4 students from IGEE or other universities and rosters lock after the registration deadline.
* Sponsor & Partner Portal: §6 only lists a generic public "About" page. Missing the live Impact Dashboard (reach/member/event metrics + downloadable sponsorship deck) and a structured Partnership Intake Form that routes directly into External Relations / Board tickets.

2. Missing Cross-Platform & Web Architecture

* Phone vs. PC (Linux & Windows) Divergence: Claude's spec doesn't mention desktop at all. Without this, it will stretch a mobile UI onto a monitor (or vice versa). It needs explicit rules:
   * Mobile-promoted: QR scanner, Digital Member ID, RSVP half-sheet, bottom tab bar.
   * PC-promoted: Fixed/collapsible left sidebar, split-view master-detail inspectors, dense tables, `Ctrl+K` command palette, keyboard navigation, native Linux/Windows window chrome (zero fake macOS traffic lights), and demoting/hiding the QR scanner on PC.
* `wameedh.tech` as a Shared-DB Subset: Claude doesn't know the website will plug into the exact same database and mirror the public subset of the app (everything on the site exists in the app, not vice versa).

3. Missing Design System & Anti-Slop Enforcement
§0.6 currently has only one sentence ("No AI-looking UI"). That is too vague—Claude will still drift into generic defaults across 30+ screens. It is missing:

* Wameedh Visual Tokens: Night (`#080c12` / `#0d141f`) and Day (Frostlight) ramps, single accent, and your explicit rule banning harsh Tailwind orange/red status pills (use neutral typography, monospace metadata, icons, and desaturated mineral semantics only for true exceptions).
* Geometry & Density: The Concentric Border Radius formula (no parent/child radius matching) and Dual Density Modes (airy Discovery Mode for Events/Achievements vs. compact Operational Mode for Logistics/Tickets/Review queues).
* Motion Physics: Weight-matched durations (`<300ms` UI, snappier/0ms on high-frequency PC actions, no idle pulses, `prefers-reduced-motion`).
* RTL & Multilingual Rules: Exact Arabic rules (`0` letter-spacing, `1.6–1.8` body line-height, `<bdi dir="ltr">` for signed numbers, `IBM Plex Sans Arabic`). (Also double-check Chinese in §0.7—if it's just leftover from the MVP, remove it now so you don't pay the font-bundling and translation tax on every new screen.)
* Mascot & 3D Guardrails: Allowed in Onboarding, Empty States, Achievements, and Certificate Unlock celebrations; strictly banned in Operational views (QR scanner, inventory, ticket boards).

4. Missing Technical, Offline & Governance Rules

* Offline-First QR Check-In: §3.6 hints at Supabase, which has no built-in offline support. Without specifying a local queue/sync layer (e.g., PowerSync or a local SQLite write queue that replays through Supabase RLS when signal returns), QR check-ins inside an IGEE amphitheater with dead Wi-Fi will fail.
* 6 Mandatory UI States: Claude isn't required to design Empty, Loading (skeletons), Error, Long-Text Overflow, Offline, and Blocked states alongside the happy path.
* Annual Board Handover: Missing the end-of-mandate workflow to snapshot the outgoing board into `past_mandates` and cleanly downgrade outgoing operational powers without breaking historical records.
* Append-Only Audit Log & Bans: Missing an audit trail for power changes, manual attendance overrides, certificate overrides, and component write-offs—plus how Suspensions / Bans invalidate app sessions and trigger Telegram/Discord removals.

5. Two Small Contradictions to Clean Up in Claude's Spec

1. §0.5 Privacy vs. §3.10 Public Certificates: §0.5 states "Knowing one identifier (username, full name, student ID, email, phone) never reveals the others." Add an explicit carve-out so public certificate verification (`wameedh.tech/verify/{id}`) is allowed to show Full Name + Student ID (matricule) to prevent name collisions (backed by a consent checkbox at registration), while still hiding email and phone.
2. Unresolved `[Q]` Items That Block Phase 0: Before Claude starts Phase 0, lock in the target frontend framework (Flutter vs. React Native + Tauri/Next.js), confirm Supabase vs. Firebase, and answer the `[Q]` on Ayoub's logistics DB (tech stack + export format) so Phase 0 doesn't build an incompatible schema.

Want me to write a compact Addendum (`§10–§13` + `CLAUDE.md` design rules) that you can paste straight into Claude so it has the complete picture in one go?This is a complete, real-world club OS—not a toy app. Before turning it into your `CLAUDE.md` and ordered Figma/Claude Code prompts, here is the **clean, implementation-ready `SPEC.md**` organizing every rule you wrote, plus a quick answer to your file-upload question.

### Quick Tech Verdict: File Uploads (Forms & Media)

**Do not** ask applicants to upload to their own Google Drive and paste a link—half of them will forget to set *"Anyone with the link can view"* and your reviewers will hit broken links.

Instead, let users upload directly inside the Wameedh app, and have your backend stream the file via a **Google Drive API Service Account** straight into Wameedh's official club Drive (auto-sorted into `/Workshops/{Name}/Applications/` and `/Media/{Event}/Session-{N}/`). Your database stores only the Drive `file_id`, filename, size, and thumbnail URL—zero storage bills on your main DB, and the club owns every file.

---

# `SPEC.md` — WAMEEDH Club Platform (Phone + PC + `wameedh.tech`)

## 1. Authentication & Accounts

* **Separate Login & Sign-Up Flows:** Distinct screens. Sign-up displays calm, friendly copy clarifying that creating an account **does not** make the user a club member and carries **zero commitment** from either side.
* **Multi-Identifier Login:** Users log in with **Username, Email, or Phone Number** + Password.
* **Email Verification:** Mandatory email verification code/link on Sign-Up and Forgot Password flows.
* **Privacy Floor on User Search:** Looking up a user by name, username, student ID, email, or phone (for tagging, team invites, etc.) must **never** expose their other private fields. Standard members can only resolve `Full Name ↔ Username`.

---

## 2. The "Powers" Authorization Engine (RBAC)

* **Title + Pre-Ticked Powers:** When the **App Manager** (or **President / VP**) assigns a Title (e.g., `Member`, `Media Team`, `Board`, `Logistics`), that title's default powers appear **pre-ticked**—the admin can uncheck defaults or grant extra powers individually.
* **Strict Governance Boundary:** Board members **cannot** edit each other's powers or remove each other. Only the **App Manager** (and President/VP where permitted) manages global powers.
* **Global vs. Scoped Powers:**
* *Global:* Applies across the club (e.g., Media member can upload media to all workshops—still overridable per event).
* *Workshop/Event-Scoped:* A Workshop Lead or Admin can grant a specific user temporary powers for **one** workshop only (QR scanner, application reviewer, attendee messaging, workshop editor, teacher/mentor).


* **Chairman (Faculty Advisor):** Dedicated title with no operational admin powers by default, except requesting meetings and opening tickets. Can be assigned as a **Teacher** on specific workshops/courses (often restricted to Board or selected members).

---

## 3. Workshop & Event Management

### Creation & Pending Ticket Flow

* **Only Workshop Name is Mandatory:** An organizer can fill all fields immediately *or* save in **Pending Mode** (visible only to relevant power holders as an internal ticket).
* Automatically routes missing pieces to power holders: Media Team (cover image / custom theme), Learning/Events/PM (1-line summary & description).


* **Graceful Omission (Zero Stock Placeholders):** If an organizer publishes with missing optional fields, the app shows a confirmation prompt. On the user side, missing elements (no cover photo, no prep files, no description) simply **do not render**—never show empty boxes or stock filler images.
* **Custom Event Theming:** Standard app layout by default, plus the ability for Media to upload custom background artwork/themes per workshop (e.g., a custom Python workshop visual carried across its page and certificate).

### Eligibility & Registration Rules (No Auto-Accept)

* **No Open FCFS Auto-Accept:** Every application goes through organizer review.
* **3 Audience Modes:**
1. Open to anyone (members & non-members).
2. Members only (requires the `apply_member_events` power).
3. Restricted list: filtered by **Title/Position** (e.g., Board only) OR a hand-picked list searched by name, username, student ID, email, or phone.


* **Seat Limits:** Configurable as **Public** or **Private** (**default: Private**, hidden from both accepted attendees and workshop helpers). Attempting to accept past the seat cap triggers a warning modal but **still allows exceeding** the cap. Supports Waitlist status.
* **5 Registration Closure Modes:** (1) Specific calendar date & time, (2) When Session 1 starts, (3) When last session starts, (4) When seats fill, or (5) Hidden closure date (manual close by power holder).

### Application Form Builder (Google Forms Parity)

* Option for **zero questions** (one-tap apply).
* Per-question controls: Mandatory toggle, Delete, Copy/Clone, Drag-to-Reorder.
* Supported types: Short answer, Long paragraph, File upload (configurable format, max size, max count), Date, Time (independent or paired), Multiple choice (single/multi), Checkboxes, Linear scale, Rating, Multiple-choice grid, Checkbox grid.
* **Smart Auto-Flag Filter:** Organizers can set a disqualifying rule on a question (e.g., *"Are you an IGEE student?"* → `No`). Matching applicants automatically sort to the **bottom** of the review queue with a quiet, distinct visual marker for fast rejection—while still allowing manual acceptance if someone mis-filled.

### Sessions, Rooms, Time Picker & Groups

* **Default Room + Override:** One room set at the workshop level (e.g., `A103`) inherits to all sessions, with per-session custom room override. Session title, time, content, prep notes, and files are all optional.
* **Ghost-Cue Clock Picker:** When picking an end time on the clock UI, display the selected start time semi-transparently on the dial as a visual reference (and vice versa).
* **Multi-Group Support:** A workshop can split into multiple groups in separate rooms (usually same schedule; supports rare independent group schedules).
* **Group Assignment:** On acceptance, leave unassigned, assign manually, or random-shuffle—with manual move overrides and a **Lock** toggle to freeze specific members during re-shuffles.

### Unified Learning Space, Mentors & Tasks

* **Single Learning Space:** All groups share one unified workshop learning space (identical content, linked/synced from **GitHub**). A member's assigned group is stored as clean metadata (no noisy badge clutter).
* **Mentors & Teachers:** Multiple teachers/mentors per workshop. Dedicated **Mentor Assignment** view: assign mentees manually or shuffle randomly by `N` people per mentor, with manual moves and **Lock/Unlock**.
* **Sub-Goals & Classroom Tasks:** Optional mentor–mentee sub-goals section. Classroom-style tasks (mostly individual, optional team tasks) submitted in-app with editable status; counts toward certificate eligibility.

### Live Attendance, Reminders & Messaging

* **Check-In:** QR ticket scanner + manual check-in (by code, accepted list, username, ID, phone, or email) with an optional reason note (e.g., *"phone battery dead"*).
* **Attendance Statuses:** `Present`, `Absent`, and **`Justified Absence`**—feeds into each member's internal reliability profile (acceptance-to-attendance ratio).
* **Targeted Messaging:** Message `Present only` (e.g., drop a live session file), `Accepted but not present yet`, `All accepted`, or a specific user.
* **Smart Reminders:** Auto-sent 24h and 1h before a session + manual push anytime. Tapping a reminder opens a **lightweight half-sheet** (no full app load) with an optional note field and two quick taps: **`Will be present`** / **`Won't come`** so organizers can backfill open slots.

### Certificates & Public Verification

* **Custom Media Templates:** Media uploads a custom certificate design per workshop; names auto-fill, with a **manual text-fit/position editor** before final confirmation.
* **Approval-Gated Release:** Certificates auto-generate in a **Pending Review** state (invisible to attendees). Reviewers inspect sessions attended, missed sessions + justifications, task completion, and mentor sign-off before confirming release. Also supports Mentor & Organizer certificates.
* **QR Public Verification (`wameedh.tech/verify/{id}`):** Configurable per workshop, task, or person to optionally display completed tasks and their submitted **GitHub solutions** (freeCodeCamp style).
* **Exports & Shareable Links:** Shareable links (strictly RBAC-enforced) plus **PDF** and **CSV** exports for all lists.

---

## 4. Core Club Modules

| Module | Key Capabilities & Rules |
| --- | --- |
| **Projects Hub** *(Club Core Identity)* | Directory of club projects members can apply to join (reviewed by Head of Projects). Project Head can show/hide projects, show/hide team member rosters, add/remove projects, and link final GitHub repos. |
| **Achievements ("PEAK" Showcase)** | High-impact flagship portfolio (e.g., *1st Place Roboko 2026*, *3rd Place 2025*) with cover-worthy photography, GitHub links, and a *"Learn more about this event"* button to explain the competition's prestige. |
| **Logistics & Hardware** | Integrates/migrates Ayoub's existing logistics app & DB. Optional member borrowing catalog where **stock quantities are strictly hidden** from non-Logistics/Project power holders. Supports admin overrides (hide owned items, display unowned items) and a **Sync** button pushing logistics updates while preserving public visibility rules. |
| **Media Team (DAM)** | Upload photos per session/event/trip directly to club Google Drive; session media rolls up into workshop view. **1-by-1 Triage Mode:** rate `A / B / C / F`, **Hide** (moves to Hidden folder), comment, and set per-photo **Visibility** (`App Admin Only`, `Board`, `Media`, `Public`). **People Tagging:** autocomplete from members/past tags (default allowed for anyone who can view the photo; revocable). **Search all photos by person** = App Manager power by default. |
| **Academic Schedules** | Member profile stores level (`L1–M2`) + Group. App Admin uploads default weekly group schedules + Academic Year calendar (vacations, exams, controls, Ramadan). Members customize personal availability (Admin editable). Organizers can query who is free at any time slot or during event review. |
| **External Clubs & Opportunities** | External club reps can publish hackathons/competitions linking out to their own registration forms (e.g., Google Forms). Club admins can also post curated opportunities for members. |
| **External Relations (CRM)** | Separate `read` and `write` powers (many can log contacts; `read` can be scoped to *own added + shared* vs. full read). Logs contacts, specialties, interests, past sponsors, and donation type—including **component sponsorships** (opens a ticket to Project Head for the parts list). |
| **Universal Ticketing** | Members/Board can open structured tickets targeted to a Title, Department, or specific user (e.g., `Media Head`, `Media Team`, `President`, `Ayoub`). |
| **Admin / Secretary Archive** | Scan and store official university paperwork (security/director demands, outsider entry permits, room requests, annual material lists) with optional status tracking (`Waiting` → `Approved`) or Archive-Only mode. |
| **Profiles, Points & Wrapped** | Profiles display Titles, Badges, Certificates, and Points (QR scans, tickets, volunteering). **Year-End Recap (Spotify Wrapped style)** combining annual stats + photos the user was tagged in. |
| **Recruitment, Inactivity & Alumni** | Recruitment captures 2 favorite departments + optional admin-only skills/qualities (Interview Mode scoped for a later phase). **Inactivity Decay:** zero QR check-ins + zero tasks for 1 semester **flags** the member on the Board dashboard—**no automatic role removal or auto-reactivation**; Board acts manually (certificates always remain). **Alumni:** *"Coming Soon"* placeholder for now (emotional connection, no operational powers). |

---

## Before I Generate Your Claude + Claude Code + Figma Kit

Two quick confirmations so `CLAUDE.md` and the build prompts match your exact setup from line 1:

1. **Target Tech Stack for Phone + PC (Linux/Windows):** Are you building with **Flutter** (single codebase for Android, iOS, Linux, Windows + separate Next.js/web for `wameedh.tech`) or **React Native (Expo) + Next.js + Tauri** (shared TypeScript across Phone, PC, and `wameedh.tech`)?
2. **Backend:** Stick with **Firebase (Firestore + Auth + Cloud Functions)** or switch to **Supabase (PostgreSQL + RLS)** given how relational your Powers, Workshops, Attendance, and Logistics tables are?

Once you call those two (and flag anything in `SPEC.md` you want tweaked), I'll generate the full handoff pack (`SPEC.md`, `CLAUDE.md`, updated `wameedh-tokens.json`, and the ordered Figma + Claude Code prompts).


i am thinking of opening a new project and new chat and all with you , but i don't know what to upload there so i can start working i like the workshope app you made honestly u learned my way quite well
````


## 24. Decided on 7 Dec, evening: review of Phase 0 and Phase 1

Full list with reasons: `docs/decisions/2026-12-07-design-review-p0-p1.md` (R1 to R22).

- **Picks:** member card A (bigger QR), home B (timetable, with a dot on days that have a workshop), workshop page A.
- **One QR per person:** the member card's QR is scanned at every session. There are no per-session ticket codes.
- **Sections without any power don't appear at all.** The blocked state is only for links that point into one.
- **Suspension is never automatic.** The president or app admin writes a private log reason and a message for the person. The person reads it once ("Understood") and carries on as a normal member.
- **Profile answers:**
  - Once confirmed, they can't be changed; a lock shows that.
  - Mistakes go to wameedh.sc@gmail.com.
  - Only the app admin unlocks, one question at a time.
- **Student ID:** the bac year followed by the bac number (e.g. 202431211504).
- **Person page (admin):**
  - Tabs: Person, Titles, Powers, Log.
  - The Person tab holds the profile answers and admin-only fields, which admins can add.
  - Admin-only notes on log entries.
- **Who does what with people:** only the app admin gives titles. The president sees profiles and internal notes.
- **Fonts:** set per kind of text (club name, headings, body, buttons, labels, numbers, and the Arabic of each).
- **Required questions:** marked `*`.
- **Settings:** Telegram, Discord and GitHub links, all optional.
- **Deleting an account:** removes the login and hides the profile from other members. Everything the person did or uploaded stays, certificates included (abdallah, 23 Dec).
- **Errors:** one standard error page with a code; the meanings are in `docs/error-codes.md`, which moves to GitHub later.
- **Club email:** wameedh.sc@gmail.com.
- **Projects:** stay inside Club.

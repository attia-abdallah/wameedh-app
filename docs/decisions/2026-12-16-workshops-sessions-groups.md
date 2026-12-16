# Workshops: sessions, rooms, time, groups, instructors (16 Dec 2026)

abdallah, 16 Dec: "bring all what is in vision and guidelines and all about workshops and make it properly". Checking the first build of P1.15 and P1.16 against the vision showed that Figma itself had dropped parts of it. This note gathers everything decided about how a workshop is set up and run, says what Figma had, and fixes the gaps. Figma is changed first, then the code.

## 1. Everything decided, in one place

From `docs/your-vision.md` (7.2, 7.3, 7.4, 7.9, 8), the design review (R28, R29, R32, R33, R37) and `docs/screen-map.md` (P1.12 to P1.18, P2.05, P2.13):

**A workshop**
- Only the name is required; every other part can wait, and a missing part can be sent by hand as a ticket to people with the covering power (7.2, decided 16 Dec).
- A draft is seen only by people with the relevant powers until published; publishing runs the missing-info check (7.2, P1.23).

**Sessions and rooms** (7.3, P1.15)
- One **default room** at the top (A103) applies to every session; any session can have **its own room** instead.
- A session has a title, date, start and end, content, things to prepare, files. **All optional**, and empty ones never show on the attendee side.
- Content and files are uploaded straight into each session from the app, saved to Drive; GitHub is an optional extra (R33, R38).

**Time picker** (7.3, P1.16, R32)
- "I like the time selection through the clock, and the calendar." While picking the end, the start shows almost transparent on the clock as a reminder, and the other way round. abdallah wasn't sure about it: design it and judge.
- The screen map: "Calendar + clock with the faint start time while picking the end".
- R32 chose variant A: the calendar and both times in one sheet.

**Groups** (7.3, R29, P1.17, P2.05)
- A workshop can have **several groups, each in its own room**. 99.99% of the time they share the sessions' times, but a group **can have its own times**.
- Each group is taught by **one or more instructors** (R28: an instructor teaches a group; a mentor supervises a small team inside a group).
- A group can be split again into **teams**, each with a mentor; the default is no teams (R29).
- **Who is in which group**, after accepting: leave it for later, assign by hand, or shuffle randomly then move people by hand; **lock** someone so shuffles skip them (7.3, 7.9, P2.05).
- **One learning space** for the whole workshop, shared by all groups: the content is 100% the same (8). A person's group is quiet information, not a badge.
- Instructors write tasks for everyone, a group, a team or chosen people (R37).

**Workshop team** (7.9, P2.13)
- Add people by name, username, phone or email, with workshop powers (check in, review, message, edit). Teachers, several allowed, **one per group or classroom** possible; mentors; an optional Lead.

**Seats** (7.4, P1.18)
- Private by default (99%), or public. When seats run out the app warns before accepting more, but allows it; waitlist by hand.

**Who goes in which group** (abdallah, 16 Dec, added to vision 7.3)
- A workshop may not care which group someone is in, or it may care and assign.
- **In advance**, from the admin side: automatic shuffle, picking by hand, locking someone to a group and shuffling the rest (P2.05).
- **On the day**, at check-in: the scanner first picks which room (group) they are scanning for; everyone they scan joins that group. With a group's seat limit (private), the scanner sees how close the group is to it, to send people to another room (P2.06).

- People are accepted into the workshop first, whatever the group (abdallah, 16 Dec). Once assigned they see their group (room, times, instructor) and their team with its mentor. The app admin and workshop managers can always move someone.
- abdallah, 16 Dec: give groups more space and weight, a place of their own; keep creating the workshop, splitting into groups and editing each group as a whole or session by session.

**Directions for the Groups place**, to choose from (artifact "Wameedh: workshop groups, directions"): B group pages (list, then the chosen group with its room, times, instructor, seats and teams), C the trace splits into lanes (the workshop's copper trace branches into one lane per group, vias at the sessions, a group's own times written under its vias, people not in a group on a short stub), D groups by sessions (a table, a row per group, a column per session; a click on a row edits the group, on a cell that session for that group). The most conventional, columns of people per group, is what P2.05 already drew; it was dropped as a direction. All three share: "People get a group: It doesn't matter, We assign them, At check-in, by room", Shuffle the rest (locked people stay), teams under the chosen group. Around them: the scanner's "Scanning for Group B, Lab B12, 19 of 30", someone from another group (send them to their room, or move them here), a room nearly full, and what an accepted person sees.

**abdallah's model, 16 Dec, later (replaces the three directions; not the trace version)**
- Accepted into the workshop first; the list of everyone accepted.
- "It doesn't matter" is gone: a workshop with no groups simply has none. Kept: we assign them, and at check-in by room.
- Pick a group (Group A), then every name tapped in the accepted list goes into it; or hold a name and drag it there, as with profile questions. Animated. Pick Group B, and the names tapped go to B.
- Once someone has a group (by shuffle or by hand), Lock keeps them there when shuffling; Unlock lets them go.
- Teams (sub-groups) are optional, never imposed: inside a group, its people; create teams (named by number) with their mentor; shuffle or assign by hand, same tap, drag and lock.

**How it fits the rest, and the corrections (agent, 16 Dec; overrule any)**
1. Teams also exist without groups: a workshop with one room can still have teams with mentors (vision 8, R29, R40). Teams hang off a group, or off the whole workshop when there are no groups. Same screen.
2. No setting for "at check-in": scanning puts in the scanner's group only people without a group; someone already in a group gets "send to A103" or "move here". So part can be assigned ahead and the rest at the door (Tesler: the app decides what it can).
3. Shuffle fills each group up to its seat limit and skips the locked; shuffling again re-deals only the unlocked. Moving by hand doesn't lock.
4. Moving someone to another group takes them out of their team. Locks are per level (group, team).
5. Instructors (P2.13) write tasks for their group, mentors for their team (R37, R40); the mentor's sign-off feeds certificates (R43). The person sees their group (room, own times, instructor) and their team and mentor on the workshop page and the ticket. A change after they were told sends an Inbox note; with "Hold results until we send them" on (R134) it waits with the results.
**abdallah's answers, 16 Dec**
- Teams without groups: yes.
- Shuffle respects each group's seat limit; a move by hand past the limit says so ("Group B is at 9 of 8 seats") but never blocks.
- A move by hand to another group takes the person out of their team.
- Someone who attends another group's session (they couldn't come with theirs): the scanner offers "Check in here, for today". They are marked present for that session, and stay in their own group and team, where their work is. "Move to group B" is a separate, quieter choice.

**Where it lives (abdallah asked: change the flow or the screen? Agent, 16 Dec: the screen)**
The flow is already signed off: Workshop management, the workshop (P2.01), "Groups and instructors" (P2.05), a group, its teams. The prototype in the artifact left that flow (its own sidebar, tabs, lock buttons), so it felt foreign. P2.05 keeps its columns ("Not in a group", then a column per group) and takes the idea in with the app's own pieces: tap a group's heading to make it the target (the selected outline), then every name tapped slides into it; drag works too, as with profile questions; Lock, Move to and Take out live in the row's menu (the chevron the rows already have); a locked row shows a small lock; seats read "28 of 30". Teams are the same screen one level down, with "Not in a team" and a column per team under its mentor. A workshop without groups opens on its teams. Phone: "Putting people in" with a picker for the group or team, then the names to tap.

**abdallah, 16 Dec, later: satisfied with P2.05 as drawn (769:792203, 769:792389, 769:792595)**
- Moving someone is animated and smooth, by tap or by drag. A tap sends the name to the group (or team) selected last; the target stays selected until another is picked, and on opening it is the one used last, else the first group. Motion per the identity: the row leaves its column and settles in the target in 360 ms on `cubic-bezier(.2,.8,.2,1)` (reveal; ease-in-out for the move itself, ease-out as it lands), the counts change at the same time, the rows closing the gap move in 180 ms; dragging follows the finger. Reduce Motion: the row appears in its place at once. Never ease-in.
- Groups of one workshop keep the sessions' times by default ("Same times as the sessions" is pre-chosen; "Its own times" is the rare case). Rooms differ by default: a new group asks for its own room, the default room goes to the first group, and two groups in the same room at the same time get the room check's warning.

6. Every move can be undone from the note at the bottom ("Amina is in group B. Undo"), as design-rules 12.3 asks for reversible actions; no "are you sure".

## 2. What Figma had, and what was missing

| Part | In Figma before 16 Dec | Missing against the vision |
|---|---|---|
| P1.15 Sessions and rooms | Default room, session list, session editor, delete | The room only as a dropdown: no way to type a new room. Delete the session was a quiet text button. Nothing about groups. |
| P1.16 Date and time | A: calendar plus two typed time boxes. B: the clock with the faint start, on its own screen | A lost the clock, so the faint start was gone too. |
| P1.17 Groups | A list (Group A, 12 seats, A103, same times; Group B, Lab B12, Thu and Sun at 16:00 instead), Add a group | No group editor at all: no name, room, seats, instructors, own times. Not reachable from the workshop editor's parts. |
| P2.05 Groups and instructors | People in columns per group, instructors under each, shuffle, lock, teams | Fine (phase 2). |
| P2.13 Workshop team | "Instructor of group A" | Fine (phase 2). |

## 3. The fixes (agent decisions, 16 Dec; overrule any)

1. **The time sheet keeps A and gets the clock.** One sheet, three boxes at the bottom: **Date, Start, End**, the one being set outlined in ink. Date shows the calendar; Start or End shows the clock, with **the other time's hand faint** and the length under it ("3 hours"). The clock is 24-hour: **12 to 23 on the outer ring** because sessions are mostly afternoons and the outer ring is easiest to hit, 00 to 11 inside. After the hour, the clock turns to minutes in fives (00 to 55); a tap on the box types the time exactly instead. An end before the start says so and Done waits.
2. **Rooms are typed.** The room box is a text box: type any room; the rooms already used in the club come up under it as you type, to pick. For a session, an empty room means the default, and another room reads "Lab B12, instead of A103".
3. **Groups live in Sessions and rooms**, under the sessions, because the vision groups them ("Sessions, rooms and groups") and a group is about where and when. The part's caption becomes "3 sessions, 2 groups, A103" when there are groups. One group (the whole workshop) is the default and shows nothing extra.
4. **A group editor** (P1.17): name, room (typed, default the workshop's), seats (optional; the groups' seats add up beside the workshop's), instructors (picked from people, the same people P2.13 shows as "Instructor of group A"), and times: **Same times as the sessions** (default) or **Its own times**, which lists each session with its own date, start and end for this group, set with the same time sheet. Delete the group. Who is in it comes later, from P2.05, after accepting.
5. **The room check** looks at the group's room and times too: a room is taken when any session of another workshop, or another group, uses it at an overlapping time.
6. **People in groups**, following abdallah's 16 Dec words: the group editor has no list of people (they come after accepting). Its seats are the private limit check-in counts against. P2.05 keeps shuffle, by hand, lock and shuffle the rest; P2.06 Scanner gets "Scanning for: Group B, Lab B12" picked before scanning, a scan puts the person in that group, and the count "19 of 24" shows how close the group is to its limit. A workshop that doesn't care has one group and none of this shows.
7. **Delete the session** is a destructive button beside Save, so it reads as a delete.

## 4. Order
Figma: P1.16 clock states, the typed room box, groups under Sessions and rooms, the group editor and its states, in Night and Frostlight, English, French and Arabic, phone and PC. Then the code: P1.15, P1.16, P1.17 together, with the database (groups, their rooms, seats, instructors and own times).

## abdallah, 16 Dec, evening: numbers are recommendations

- Seats (the workshop, each group) are a recommendation, not a hard limit: going over is a note, never an error (P1.18 "more accepted than seats" redrawn as a note).
- Each team has a number of people (per mentor), used by Shuffle only. Figma: "3 of 5" on each team card (769:792595) and the team sheet with Name, Mentor, People (798:539). A new team copies the number of the team before it (agent call).

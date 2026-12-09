# Wameedh workshops app: first release (MVP)

**Figma:** [Workshops app · MVP page](https://www.figma.com/design/riTLZ4Xye3FgceF3mAW3UF?node-id=47-2) · same file as the full app, same v4 Kit and Theme variables.
**Platforms:** iOS and Android · **Languages:** English, Arabic (RTL), French, Chinese · **Modes:** Night (default), Day

## Scope
In: browse workshops, search, workshop detail, register (open) or apply (limited seats), application status, waitlist seat offers, reminders and inbox, offline QR tickets, feedback, certificates, profile and preferences, and the board's tools to create, run and check in workshops. There is no consent step (decided 26 Nov).
Out (later releases): member card, learning tracks, projects, departments, lab booking, polls, member directory, board tools other than check-in.

## Navigation
- Attendee tab bar: Workshops (home), Tickets, Inbox, Me.
- Organizer tab bar: Workshops, Check-in, Inbox, Me. Board members and added organizers see it.
- New kit component: "Tab bar · workshops app" with Role (attendee, organizer) and Active variants, on the App v4 · Kit page.

## Screens (41)
1. Get started: Welcome and language, Sign in, Email code. After the code, the person goes straight to their ticket.
2. Find and register: Workshops, Search, Workshop detail, Register sheet, Application status.
3. Reminders and notifications: 1-hour reminder push, Inbox, Seat opened push, Confirm seat, Reminder settings.
4. Tickets, feedback and certificates: Tickets, Ticket (offline QR), Feedback, Certificate, Me, Preferences and data.
5. Board and organizers: Organize today, Scanner (offline), Already checked in, Live attendance, Organizers, Add organizer, Activity log, and Create a workshop in 5 steps (type, basics, sessions and room, seats and registration, review and publish).
6. States: offline, no tickets, loading, form error, no results.
7. Day mode (2) and Arabic right to left (3).

## Prototype flows
1 Attendee first launch and register · 2 Attendee signed in · 3 Reminder 1 hour before · 4 Waitlist seat opened · 5 Board: create a workshop · 6 Organizer check-in day · 7 Arabic.
Hero card to detail uses Smart Animate; pushes slide, tickets and the scanner open as sheets, tabs cross-fade (0.2 s). The coded app should turn motion off when Reduce Motion is on.

## Decisions
- Workshops is the home tab, with "Next up for you" at the top, so there's no separate Today screen in this release.
- Reminders (1 day and 1 hour before) are scheduled on the phone when the ticket is saved, so they arrive offline. Each type can be switched off.
- Inbox only holds workshop events: reminders, decisions, seat offers, feedback requests, certificates, room changes. Unread items use a heavier title plus an accent time, not colour alone.
- The organizer scanner works offline and syncs later. Live attendance shows Present or Not yet as a word, and it allows marking someone by hand.
- Feedback after the last session unlocks the certificate.

## Who can organize (decided 26 Nov)
- The organizer tools stay inside this same app.
- Every board member can organize any workshop or event and do anything in it.
- The head of a project or event can add organizers for that one workshop or event, and choose what they can do: check people in, review applications, message attendees, edit the workshop.
- The board creates workshops from Organize > New workshop, and edits them from the same steps (Edit on Organize). Publishing alerts everyone who has new workshop alerts on.
- The activity log records everything, with who did it and when: publishing and every edit (old and new value), accepting, waitlisting or declining each applicant (with the reason), check-ins, manual check-ins (with a reason), undone check-ins, messages sent, and organizers added or removed. Entries can't be edited or deleted. Filters: All, Applications, Check-in, Edits, Organizers.
- Screens: Organize (New workshop, Edit, Organizers and Activity log), the 5 create steps, Organizers, Add organizer, Activity log.

## Accessibility checks
- Touch targets are at least 44 pt (rows 64, tabs 54, buttons 52).
- Status always has a word (Present, Not yet, Accepted, Waitlist), not colour only.
- Token contrast is unchanged from v4 (AA or better). The QR code stays on a white plate.
- The Arabic tab bar is mirrored with Readex Pro labels.

## Open items
- Who can read the activity log (draft: board and the workshop lead) and how long it is kept.
- Native-speaker review of the Arabic, French and Chinese copy.

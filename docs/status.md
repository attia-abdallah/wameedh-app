# Where the work stands

Read this first. Short on purpose; the main session updates it at every commit, merge, agent start and agent stop (agents report, they don't edit it). Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 24 Dec 2026, morning.

## Merged and live
- Phase 0, and phase 1 except the leftovers below.
- Phase 5: albums, All, Hidden, a picture, review, upload, tagging, search, export, upload limits, don't want to appear in posts, delete.
- The speed cleanup (one module per section, shared pieces); Past keeps finished workshops with their pictures; one ⋯ for a workshop's options; Archive for any posted workshop.
- Database tests on this PC: `python tools/db-tests.py` (every migration and test, about 20 seconds; the online ones stay).
- Folders in Media (P5.15): make, edit, delete, one inside another, their people, All's filter, Upload. Replaced, deleted and refused files go to the Drive's trash. A deleted account keeps everything it did.
- Any member as photographer, and "Specific people" for who can see a picture (P5.02, P5.03, P5.04).
- A tagged person opens from the picture and from Review (P5.11); Media's ⋯ pages beside the album list; menus inside dialogs show whole.
- Contacts (P7.04 to P7.06): the list, a contact's page, adding and editing, groups, sharing with people, files.
- Last migrations applied (24 Dec): up to `media_seen_by` (20261227010000), then `contacts_book`, `contacts_write`, `contacts_files` (20261230120000). Last code pushed and green: `dfa84c0`. Not tried yet: a real file leaving the real Drive, a real account deletion, an upload for specific people, a contact's file.

## Being built now
| Who | Phase, screen | Branch | Folder |
|---|---|---|---|
| Main session | Your pictures and videos (P8.10, R127) and agent B's contacts work: being pushed; then migrations `20261228010000_my_pictures` and `20261230130000_contacts_titles_and_groups`, applied once the online checks pass. Next: phase 5's French and Frostlight checks and its Figma leftovers | `main` | the main folder |
| Agent A | Phase 9, Logistics: started 23 Dec, P9.01 Inventory checked and approved, the item page, adding and editing and categories are built, last checks running; then the inventory is merged | `worktree-agent-a70395a2a8cbb73a7` | `.claude/worktrees/agent-a70395a2a8cbb73a7` |
| Agent B | Phase 7: Contacts is live; sharing with a title and writing a new group are merged. Now Archive (P7.07, P7.08), then Timetables; tasks, meetings, Inbox (P2.14) last | `worktree-agent-ae72058b56e9f32f0` | `.claude/worktrees/agent-ae72058b56e9f32f0` |

Migration dates: main 24 to 29 Dec 2026, agent B 30 Dec, agent A 31 Dec (`2026MMDD…`). Database test numbers: main 100 and up, agent A 80 to 89, agent B 90 to 99. Dev server ports: main 1420, agent A 1430, agent B 1440.

## Half done
- **Phase 5, still to do after Folders:** French and Frostlight checks of the whole phase; Figma leftovers.
- **Phase 1 leftovers:** a question's picture, session files, editors for session content and instructors, a few Figma frames.

## Waits for abdallah
- The steps in "Steps only you can do" of `docs/for-abdallah.md`.

## Next, in order
1. Phases: 5, 7, 9, 2, 3, 4, 8, 6. Then "First to tackle after the plan".
2. **Phase 2, Running workshops** (applications with accept, waitlist and decline, groups and teams, check-in, attendance, messages, reminders, the workshop team): goes to the first agent whose phase is finished, merged, pushed and green, in a fresh worktree from the latest main. The Inbox (P2.14) stays with phase 7; if it isn't merged yet, phase 2 is built without it and connected once it is. If the main session gets to phase 2 before an agent is free, it builds it itself and tells abdallah.
3. The second agent to finish gets a remaining phase that relies on nothing unfinished (check the screen map and the vision). None left: it stops, and a new agent starts once the work it needs is merged.

## Rules for several sessions
- What an agent reads first: `docs/agents-brief.md`.
- Two agents at most; never two sessions on one phase; nobody builds on, or guesses, unmerged work. The main session too: if its next phase needs phase 2, it takes another first.
- Agents: own worktree and branch, own phase's Figma page only, no push, no migration on the real database. Their first finished screen is checked before they go on; not good enough, they're stopped and abdallah is told.
- One finished feature is merged at a time: review, all checks and Figma comparisons again on the merged code, push, migrations once CI is green, then the agents update from main.

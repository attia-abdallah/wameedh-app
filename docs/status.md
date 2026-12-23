# Where the work stands

Read this first. Short on purpose; the main session updates it at every commit, merge, agent start and agent stop (agents report, they don't edit it). Details: `docs/for-abdallah.md`; every frame: `docs/build-ledger.md`.

**Updated:** 23 Dec 2026, evening.

## Merged and live
- Phase 0, and phase 1 except the leftovers below.
- Phase 5: albums, All, Hidden, a picture, review, upload, tagging, search, export, upload limits, don't want to appear in posts, delete.
- The speed cleanup (one module per section, shared pieces); Past keeps finished workshops with their pictures; one ⋯ for a workshop's options; Archive for any posted workshop.
- Database tests on this PC: `python tools/db-tests.py` (every migration and test, about 20 seconds; the online ones stay).
- Last migration applied: `archive_any_posted` (20261224040000). Last code pushed and green: `84cdb7e`.

## Being built now
| Who | Phase, screen | Branch | Folder |
|---|---|---|---|
| Main session | Phase 5, Folders (P5.15) | `main` | the main folder |
| Agent A | Phase 9, Logistics: started 23 Dec, on its first screen, P9.01 Inventory, then it stops to be checked | `worktree-agent-a70395a2a8cbb73a7` | `.claude/worktrees/agent-a70395a2a8cbb73a7` |
| Agent B | Phase 7: Contacts, Archive, Timetables first; tasks, meetings, Inbox (P2.14) last. Started 23 Dec, P7.04 Contacts checked and approved, now P7.06 and P7.05, then Contacts is merged. Its migration takes the club-wide contacts power from Sponsoring and External relations: check who holds them before applying | `worktree-agent-ae72058b56e9f32f0` | `.claude/worktrees/agent-ae72058b56e9f32f0` |

Migration dates: main 24 to 29 Dec 2026, agent B 30 Dec, agent A 31 Dec (`2026MMDD…`). Database test numbers: main 76 to 79, agent A 80 to 89, agent B 90 to 99. Dev server ports: main 1420, agent A 1430, agent B 1440.

## Half done
- **Folders in Media (P5.15), files leaving the Drive, deleted accounts keep everything:** built, compared with Figma, tests pass; committed on the main PC, **not pushed**. Until its migrations are applied, Folders shows an error on the dev site. Left: walk Folders in the real app (`node tools/walk.mjs <copy of a finished build> out.json --only media/folders`, also `media/f1`, `media/f2`, `media`, `delete-account`; the first try copied a build that wasn't finished, so it proved nothing), rerun UI clippy and the cargo tests (code was formatted after the last run), push. Once CI is green, apply in this order: `media_folders`, `deleted_accounts_stay`, `server_files` (the last one makes Delete account work, so it never goes before the second).
- **Phase 5, still to do after Folders:** any member as photographer; "Specific people" for who can see; Media's ⋯ pages as redrawn (tags to confirm, no posts, upload limits beside the album list on PC); search from a tagged person; French and Frostlight checks of the whole phase; Figma leftovers.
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

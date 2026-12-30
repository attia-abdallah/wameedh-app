# Build ledger

Every Figma frame is built and checked against Figma. This file is how none gets forgotten (abdallah, 11 Dec 2026: "screen by screen state by state everything everything").

**How to read it.**
- Each row is one state of one screen.
- Every state exists in five variants in Figma: Night English, Night Arabic, Night French, Frostlight English and Frostlight Arabic. French is Night only, because Frostlight only changes colours.
- **Devices** says whether the state is drawn for phone, PC (or web), or both. A state drawn for one device only is still built for the other from the same rules: the phone layout under 840 px, the PC layout above (screen map 1).
- **Figma** gives the node ids of the Night English frames. Open one with `https://www.figma.com/design/3uarixcxdouE5SGY4vUOf7?node-id=<id with - for :>`.
- **Built** is ticked when the state is in the code.
- **Matched** is ticked when the screenshots below were put next to their Figma frames and every difference was fixed.

**How states are checked (from 15 Dec, abdallah; rows matched before then followed the older rule or say what they covered):**
- English: every state on PC; on phone, the main state and every state with its own phone layout (a sheet, a bottom bar, a banner that moves).
- Arabic: the main state on PC and on phone, and every sheet or bottom bar on phone.
- French: once per phase, for text that is too long (a phase row at the end of each phase says when).
- Themes: Night per screen; Frostlight once per phase.
- Screenshots: `node tools/shot.mjs <address> <file.png> <width> <height>` against the dev build, which draws the page at exactly that size. Headless Edge alone can't make a window under about 490 wide, so a 393 phone sat inside a wider page and right-to-left sheets came out shifted; that is fixed (15 Dec) and the Arabic sheets of Unlock (P0.42) and Suspend (P0.36) were shot again and are right.

A phase is done only when every row has both ticks and abdallah has signed off the phase's pre-release build.

Rows for each phase are filled from the Figma file just before that phase starts (listed 11 Dec for P0: 1,805 frames).

## Shared controls (Figma page `1 Components`, 7:80)

Built in `crates/ui/src/controls/`, styled in `crates/ui/styles/controls.css`, shown in every state in a debug build at `http://localhost:1420/#gallery` (add `-ar`, `-fr`, `-day` to the address for the other languages and Frostlight).

| Component | Figma | Built | Matched |
|---|---|---|---|
| Button | 11:54 | yes | 11 Dec: Night and Frostlight, en and ar, default, disabled, loading. Hover, pressed and focus are in code, not yet checked live |
| Icon button | 11:79 | yes | 11 Dec, same |
| Status tag | 11:95 | yes | 11 Dec |
| Text field | 13:53 | yes | 11 Dec, all six states |
| Code field | 13:105 | yes | 11 Dec, all four states |
| Search field | 13:118 | yes | 11 Dec |
| Select | 13:138 | yes | 11 Dec |
| Checkbox | 14:47 | yes | 11 Dec |
| Switch | 14:56 | yes | 11 Dec |
| List row | 14:117 | yes | 11 Dec |
| Top bar | 14:134 | yes | 11 Dec, large; scrolled state in code (glass and hairline), not yet checked live |
| Tab bar | 15:144 | yes | 11 Dec. The Figma variant named 3 shows 4 tabs (Projects was added later); which tabs each person sees is set by the shell screen from the vision |
| State block | 17:226 | yes | 11 Dec: empty, error, offline, blocked (no power is the blocked layout with its own words) |
| Skeleton | 17:182 | yes | 11 Dec, row and card |
| Sheet | 15:145 | yes | 11 Dec, en and ar, Night and Frostlight, with the scrim used on P1.04 (page at 60%). Opening, closing and swipe in code, not yet checked by hand |
| PC sidebar | 15:293 | yes | 11 Dec, expanded and collapsed, en and ar, Night and Frostlight. The Arabic lockup's size is checked against the Arabic PC frames when the shell screen is built |
| Command palette | 16:155 | yes | 11 Dec, placed as on P0.06 (108 below the window top, page scrim at 60%). The P0.06 screen's own states are its ledger rows |
| Mention field, QR plate, Audience rule, Question row, Section header | 14:91, 17:227, 20:545, 20:563, 20:577 | no | Built with the first screen that uses each (P1 onward) |
| Status bar (25:444), Title bar (25:480), Window frame (16:221) | | not built | The phone status bar and the window caption buttons belong to Android, Windows and GNOME themselves; the app draws inside them |

Questions for abdallah, found while building (nothing changed until Figma changes):
1. ~~Switch in Arabic.~~ **Answered 11 Dec:** "arabic is not simply the english version with different text, it should mirror things". The Switch component gained Direction=LTR/RTL; 1,364 switches in 478 Arabic frames set to RTL; the code mirrors it.
2. ~~P0.02 Arabic and French language lists.~~ **Fixed in Figma 11 Dec** (abdallah's yes): the first language reads English and the selection sits on the current language, in all 9 frames.
3. ~~P0.03 in Arabic.~~ **Fixed in Figma 11 Dec:** "الخطأ W-404" with the Arabic word in the Arabic face, and the cold joint is a whole mirror (74:20202, 74:20225, 74:20251, 74:20280).

4. ~~The launch flash (P0.01).~~ **Decided 11 Dec:** abdallah found it too long and too strong ("a light in a round shape only"), played five versions and picked "From the filament": 600 ms, a spark on the centre trace's via and the light spreading out through the glass. Changed in the identity guide, design rules, identity sheet, `gen_tokens.py` and the Figma frames (the five 360 ms frames are now 150 ms), then in the code.
5. ~~Home indicator height.~~ **Fixed in Figma 11 Dec** (abdallah's yes): the tab bar's home indicator area is 24, like every other phone frame, in all 6 Tab bar variants.
6. ~~What collapses the PC sidebar.~~ **Decided by abdallah 11 Dec (option F, compared as clickable and animated options):** a sidebar toggle at the end of the logo row (the start side in Arabic). Folded, there is no extra row: hovering anywhere on the sidebar turns the bulb into the toggle, and clicking it opens the sidebar. Added the same day: clicking anywhere on the folded sidebar that isn't an icon opens it too. Ctrl B and a "sidebar" command in Ctrl K do the same; the choice is remembered on the device. Figma first: the PC sidebar component gained the toggle and a Hover property; P0.05 gained "collapsed, hover" frames. **Changed later on 11 Dec (abdallah, after his friend's advice): option E, with the folded layout B.** Folded, the bulb stays at the top and the open button sits under it, always visible (E); the rail is 56 wide with 36 square rows and full hairlines, as the design rules ask (32 to 36 tall rows); the open sidebar's rows went to 36 as well. The Hover property now only shows the open button's hover. Clicking any empty part of the folded sidebar still opens it. **Then made one object (abdallah, 11 Dec: open and folded felt like two different things, switching at once).** Both states share one layout: padding 10, rows padded 8, so every icon and the bulb sit 28 from the edge in both; folded is the open sidebar clipped to 56, with the folded parts (the lockup's own bulb, the open button in the jump field's slot, hairlines in the gap and the Manage label's slot) fading in where their open counterparts fade out. Folding clips the sidebar and the section slides with its edge; only clip-path, transform, opacity and colour move (design rules: never width). Opening 180 ms (--t-ui), folding 120 ms (--t-close), at once with reduce motion. Checked: bulb and icons at the same pixels open and folded, English and Arabic; a frame captured mid-opening shows the edge, labels and highlight growing from the rail. Also 11 Dec (abdallah): the logo is a button that goes home (Workshops) and never opens the folded sidebar; every other empty part of the folded rail does. The slide never shows a scrollbar (the shell clips sideways).
7. ~~P0.06 palette slips.~~ **Fixed in Figma 11 Dec:** in "no results" the message floated outside the palette panel, now inside; in "recent" the person row read "People" with a workshop icon, now "Ayoub Bensalem", note "People", person icon. Every language and theme.
8. ~~P0.06 Arabic palette not mirrored.~~ **Fixed in Figma 11 Dec:** full, recent, no results and searching (Night and Frostlight) had the search icon and row icons on the left and the status running into the title; mirrored like the offline frame.
9. ~~P0.07 Settings row caption.~~ **Fixed in Figma 11 Dec:** in the iPhone Me frame the Settings row carried a workshop date as its caption; removed.
10. **P0.07 web at PC width (decided 11 Dec, abdallah).** No conflict: the web frames show the list before anything is picked; picking a workshop opens the inspector beside it, as on P0.05. So the web and the desktop app are one layout in two moments: nothing picked (one list, 640 wide) and picked (list 440 and inspector). abdallah (11 Dec): these are two states of one screen, the same on the desktop app and the web, not a PC and a web layout. So the desktop app also opens with the list alone; the empty-inspector frame 27:1451 gets folded into that in Figma when P0.07 is built. Missing in Figma: a loading frame for P0.07 (the web downloads the app before anything shows, the slowest start of all); the launch frame now shows while it downloads (no blank page), and the data skeleton follows P0.05's.
11. **P0.07 iPhone frame without a tab bar (decided 11 Dec, abdallah: as recommended).** The web on iPhone keeps the phone app's tab bar, sitting just above Safari's own bar, with Me selected in the Me frame; Me has no bell, as on the phone (R64: the bell is on Workshops, Projects and Club). The Add to Home Screen card stays first in Me, only in Safari before Wameedh is on the Home Screen. Done in Figma first in all 5 iPhone frames (27:2174, 137:35085, 137:35102, 137:35161, 470:113881); the stray date under Settings was also removed in the four that still had it.

From 11 Dec every comparison also checks direction in Arabic: element order, control states, directional drawings and icons start from the right. The logo files are never flipped; only where they sit moves. A script compares each English phone frame with its Arabic twin and flags elements whose start, end or centre is not mirrored; its flags are a lead, and every flagged screen is looked at before it is built. Found on P0 (11 Dec), to fix in Figma when each screen comes up:
- P0.44 Fonts, Arabic (457:13108 and its states): the rows are squeezed and words wrap letter by letter; the layout needs rebuilding right to left.
- P0.17 Me, Arabic (44:20710): the "@amina.bk" handle scrambles the punctuation around it; Latin inside Arabic text must be isolated.

## Phase 0. Foundations (Figma page `P0 Foundations`, 7:84)

| Screen | State | Devices | Figma (phone / pc) | Built | Matched |
|---|---|---|---|---|---|
| P0.01 Launch | 0 ms | phone | 26:203 | yes | 11 Dec, redone with R150 (`#launch-0`): the mark almost dark at Raised; the same frame shows while the app loads (`index.html`), so the wait is the start of the opening. Figma first: the five 0 ms frames moved from Muted to Raised |
| P0.01 Launch | 400 ms (was 150 ms) | phone | 26:223 | yes | 11 Dec, R150 (`#launch-400`): the spark full on the via, the light at 72% of its spread on the reveal curve; Figma redrawn first (the lit circle and the moment's name) |
| P0.01 Launch | full | phone, pc | 26:244 / 26:285 | yes | 11 Dec, R150 (`#launch-3000`): the bulb risen and at 0.75, the bilingual name under it as drawn; within 2 px of Figma on phone (205 by 177) and PC. About 1.5 s, a tap skips it. Figma first: the stacked end state on every full and PC frame |
| P0.01 Launch | reduce motion | phone | 26:264 | yes | The stacked end state at once, no spark, 0.7 s before moving on; Figma reduce motion frames redrawn to the end state |
| P0.02 First opening | full | phone, pc | 26:312 / 26:412 | yes | 11 Dec: phone en/fr/ar and Frostlight (26:580) side by side, rows within 1 px; PC panel 520 wide in the window's middle, segments as Figma. Hover added on PC (design-rules 265) |
| P0.02 First opening | not ticked | phone | 26:363 | yes | 11 Dec: the state it opens in; Continue at 40% until ticked |
| P0.03 404 | full | phone, pc | 26:462 / 26:488 | yes | 11 Dec: phone en, ar, Frostlight (74:20188) and PC side by side. Copper only through `controls/trace.rs`. Opens from the P0.02 terms link; Go back keeps the tick. 12 Dec: the top-bar arrow plus Go back as plain text under the code (abdallah, A and B merged), Figma first in all 10 frames; PC headline hugs one line as in 26:488 |
| P0.03 404 | an address that doesn't exist | phone, pc | 26:462 / 26:488 | yes | 23 Dec (you): the web version has real addresses (`crates/ui/src/addresses.rs`); a wrong one, or one whose power you don't have, shows this page |
| P0.04 Phone shell | full | phone | 27:705 | yes | 11 Dec: en, fr, ar and Frostlight side by side (`#shell-full-phone`), rows within 1 px. Figma fixed first (30 frames): the title sat 32 in, the Top bar's padding doubled; now 16 like every tab screen, bell 4 from search. List cards now carry Figma's hairline border |
| P0.04 Phone shell | visitor | phone | 27:816 | yes | 11 Dec: 4 tabs, Manage only with a power. The app opens here after P0.02 until accounts exist (phase 0 sign-in) |
| P0.04 Phone shell | account, 4 tabs | phone | 27:905 | yes | 11 Dec: same tabs as a visitor (`Who::Account`) |
| P0.04 Phone shell | scrolled | phone | 27:990 | yes | 11 Dec: en and ar; glass once the large title passes under the bar, hairline just below the 52 bar on glass as Figma's stroke. Figma fixed first: the glass bar now spans the width. Content sits 1 px higher than the frame, because the real scroll stops where the title has fully passed |
| P0.04 Phone shell | loading | phone | 27:1084 | yes | 11 Dec: skeleton rows match to the pixel |
| P0.04 Phone shell | offline | phone | 27:1164 | yes | 11 Dec: the offline line above the bar, raised, 18 px icon |
| P0.05 PC shell | full | pc | 27:1264 | yes | 11 Dec: en, fr, ar and Frostlight side by side (`#pcshell-full`), sidebar, list and inspector within 1 to 2 px. The title bar is the system's own (design-rules: real window frame), so the app starts under it. From 840 wide the app shows this shell instead of the phone one. Figma fixed first: the sidebar had no right-to-left version, so Arabic frames showed it unmirrored with the Latin lockup; it now has Direction=LTR/RTL (RTL: items, search field and Manage from the right, the Arabic lockup, hairline on the left), set in every Arabic frame of P0 to P9 (1,486 sidebars) |
| P0.05 PC shell | empty inspector | pc | 27:1451 | yes | 11 Dec: icon 32 and one line, centred in the inspector |
| P0.05 PC shell | collapsed, GNOME | pc | 27:1587 | yes | Redone 11 Dec (abdallah: option B with E, folded sidebar didn't follow the rules): 56 wide, bulb then the open button under it, 36 square rows, full hairlines; open rows 36 too. Figma component changed first, every folded instance resized |
| P0.05 PC shell | collapsed, hover, GNOME | pc | 557:141692 | yes | 11 Dec, option B with E: the open button under the bulb takes the raised background on hover (`#pcshell-hover`); clicking any empty part of the folded sidebar opens it, Ctrl B toggles, the choice is kept on the device. The icon mirrors in Arabic. Also 557:141920 frostlight en, 557:142111 night ar, 557:142339 frostlight ar, 557:142530 night fr |
| P0.05 PC shell | loading | pc | 135:28544 | yes | 11 Dec: 7 skeleton rows in the list, 4 in the inspector |
| P0.05 PC shell | offline | pc | 135:28744 | yes | 11 Dec: the message sits in the list pane, under the title, with Figma's longer PC wording |
| P0.06 Command palette | full | pc | 27:1748 | yes | 11 Dec: en, fr, ar and Frostlight (`#palette-full`) side by side within 1 px over the PC shell, scrim at 60%. Figma fixed first: the Arabic palette frames were not mirrored (search icon and row icons on the left, the status running into the title); now mirrored like the offline frame, in every Arabic state. The panel's 1 px border now sits outside its content, as in Figma |
| P0.06 Command palette | recent | pc | 27:1897 | yes | 11 Dec: empty field with its placeholder, Recent then Actions (`#palette-recent`), en, fr, ar, Frostlight Arabic |
| P0.06 Command palette | no results | pc | 27:2033 | yes | 11 Dec: the line and its hint inside the panel, padding 20 (`#palette-none`); the hint ends with the suggestion when there is one |
| P0.06 Command palette | searching | pc | 135:28906 | yes | 11 Dec: 4 skeleton rows under the field (`#palette-searching`) |
| P0.06 Command palette | offline | pc | 135:29089 | yes | 11 Dec: the message under the field, then what is saved on this PC (`#palette-offline`) |
| P0.07 Web shell | iPhone Safari, Me | phone | 27:2174 | yes | 11 Dec (`#iphone-full`): en and ar side by side, rows within 2 px. Figma fixed first: the tab bar (Me selected) above Safari's bar (question 11), the stray date under Settings removed, the card text fills the card (it was pinned at 313). Me draws its own title, no top bar. The card shows only in iOS Safari before Wameedh is on the Home Screen (`needs_home_screen`); not yet seen on a real iPhone. Arabic in Figma is Noto Sans Arabic (Plex Arabic is missing there), so lines wrap a little differently |
| P0.07 Web shell | iPhone Safari, Me, loading | phone | 573:893 | yes | Added 11 Dec (abdallah: loading was missing): the card stays (it is local), the rows are 3 skeleton rows (`#iphone-loading`). Also 573:1414, 573:1606, 573:1796, 573:2318. Skeleton lines start from the right in Arabic, fixed in every Arabic loading frame of the file |
| P0.07 Web shell | full | web | 27:2222 | yes | 11 Dec (`#web-full`): nothing picked, the list alone (question 10: the same state opens the desktop app; picking brings the inspector, P0.05). Matches Figma side by side. Figma fixed first: the search field was missing (P0.05's list has it). The browser bar is the browser's own |
| P0.07 Web shell | loading | web | 573:757 | yes | Added 11 Dec: title, field, 7 skeleton rows 640 wide (`#web-loading`); before the app's code arrives the launch frame shows (no blank page). Also 573:1278, 573:1556, 573:1746, 573:2182 |
| P0.07 Web shell | offline | web | 135:29262 | yes | 11 Dec (`#web-offline`): the line across the whole width with the web wording (the web says what was loaded; the app keeps P0.05's wording), then the field and rows. Matches Figma |
| P0.10 Log in | full | phone, pc | 29:2094 / 29:2275 | yes | In the app from Me (11 Dec): a right password keeps the session on the device and returns to Me signed in; an unverified email waits for P0.12, a closed account for P0.22. 11 Dec (`#login-full`, `-phone`): phone and PC side by side within 2 px, en, ar, fr, Frostlight. Back returns to where an account was asked (browsing needs no account, vision 4). Enter submits. Talking to Supabase: `public.check_login` finds the account from a username, email or phone, counts wrong passwords (5 lock it 15 minutes) and gives the email only for the right password, then the password grant (`#login-live`; pgTAP `01_accounts`) |
| P0.10 Log in | error | phone, pc | 29:2135 / 131:17935 | yes | 11 Dec (`#login-error`): the message in the error tint, the password field in error with the count of 5; matches in en and ar |
| P0.10 Log in | loading | phone, pc | 29:2186 / 131:17994 | yes | 11 Dec (`#login-loading`): the button's spinner, label kept |
| P0.10 Log in | offline | phone, pc | 29:2228 / 131:18041 | yes | 11 Dec (`#login-offline`): neutral message, the button waits; what was typed stays |
| P0.10 Log in | error, unknown account | phone, pc | 131:17847 / 131:18093 | yes | 11 Dec (`#login-unknown`): only the first field in error, no message |
| P0.10 Log in | error, too many tries | phone, pc | 131:17892 / 131:18146 | yes | 11 Dec (`#login-many`): neutral message with the lock and A-429, the button waits. Figma note 29:2320 said 60 seconds; fixed to 15 minutes to match the frame and error-codes.md |
| P0.11 Create an account | full | phone, pc | 29:2322 / 29:2597 | yes | 11 Dec (`#signup-full`, `-phone`): phone and PC side by side within 2 px, en, ar, fr, Frostlight. Same layout as Log in. Figma first: the PC panels had lost "Already have one? Log in" (added to 25 frames), Arabic email label unified to البريد الإلكتروني. Supabase sign-up with the name in the metadata; the trigger makes the profile (`#signup-live`) |
| P0.11 Create an account | empty | phone | 29:2367 | yes | 11 Dec (`#signup-empty`): the hints show, the button waits until the three fields are filled |
| P0.11 Create an account | error, email taken | phone, pc | 29:2412 / 131:18288 | yes | 11 Dec (`#signup-taken`): the email field in error with its message; typing in it again clears it. Supabase answers a taken email with a user without identities, read as taken |
| P0.11 Create an account | error, short password | phone, pc | 29:2461 / 131:18342 | yes | 11 Dec (`#signup-short`): caught before sending; the hint turns into the error; 8 characters clear it. Supabase also set to 8 (config.toml) |
| P0.11 Create an account | long text | phone | 29:2510 | yes | 11 Dec (`#signup-long`): the long email stays on one line and is cut at the field's padding (it scrolls when typing), keeping the email keyboard and autofill; abdallah's yes, Figma changed first (the 5 long-text email fields detached to show the clip). Figma also: the name field had lost its hint in those frames, restored |
| P0.11 Create an account | sending | phone, pc | 131:18197 / 131:18396 | yes | 11 Dec (`#signup-sending`): the button's spinner, label kept |
| P0.11 Create an account | offline | phone, pc | 131:18240 / 131:18444 | yes | 11 Dec (`#signup-offline`): the same neutral message as P0.10 under the subtitle, the button waits |
| P0.12 Verify your email | full | phone, pc | 29:2645 / 29:2816 | yes | 11 Dec (`#verify-full`, `-phone`): phone and PC side by side within 2 px, en, ar, fr, Frostlight. The sixth digit verifies by itself; paste and autofill fill all six. Reached after Create an account, and after a log in whose email was never verified (a fresh code is sent). Verified: signed in, back to Me until P0.13 is built. Back and Change email return to Create an account with what was typed. Figma first (abdallah 11 Dec): PC hint now the phone text |
| P0.12 Verify your email | just sent | phone | 29:2690 | yes | 11 Dec (`#verify-sent`): the countdown to a new code (60 s, Supabase's limit) in place of the link |
| P0.12 Verify your email | error, wrong code | phone, pc | 29:2728 / 131:18678 | yes | 11 Dec (`#verify-wrong`): the boxes in error and the message under them; typing clears it. Figma first (abdallah 11 Dec): the PC red box above the code replaced by the error under the boxes, as on phone; same in P0.14 |
| P0.12 Verify your email | expired | phone, pc | 29:2772 / 131:18732 | yes | 11 Dec (`#verify-expired`): Supabase answers wrong and expired alike, so past 10 minutes since the code was sent it is expired; Verify waits for a new code. PC button disabled in Figma to match |
| P0.12 Verify your email | verifying | phone, pc | 131:18497 / 131:18786 | yes | 11 Dec (`#verify-verifying`): the button's spinner |
| P0.12 Verify your email | resent | phone, pc | 131:18538 / 131:18836 | yes | 11 Dec (`#verify-resent`): the success-tint message; focusing the boxes selects the old digits so the new code replaces them |
| P0.12 Verify your email | offline | phone, pc | 131:18583 / 131:18888 | yes | 11 Dec (`#verify-offline`): the neutral offline message, Verify waits |
| P0.12 Verify your email | error, too many tries | phone, pc | 131:18631 / 131:18943 | yes | 11 Dec (`#verify-many`): Supabase's limit (A-429), the lock message, Verify waits until a new code |
| P0.10 Log in | error, server | phone, pc | 678:763 / 678:814 | yes | 12 Dec (`#login-server`): new state, Figma first (abdallah found sign-up failing silently): the error tint, the server's fault said plainly, the code |
| P0.11 Create an account | error, code not sent | phone, pc | 678:397 / 678:454 | yes | 12 Dec (`#signup-notsent`): N-500 when Gmail refuses to send the code (Supabase answers 500 "Error sending confirmation email"); says the account wasn't created, so trying again is safe. Other server errors say D-500 |
| P0.12 Verify your email | error, server | phone, pc | 679:214 / 679:264 | yes | 12 Dec (`#verify-server`) |
| P0.14 Forgot password | error, code not sent | phone, pc | 679:543 / 679:583 | yes | 12 Dec (`#forgot-notsent`): the same message on steps 2 and 3 when the server fails there |
| P0.13 Complete your profile | full | phone, pc | 30:2578 / 30:2857 | yes | 11 Dec (`#profile-full`, `-phone`): side by side in en, ar, fr, Frostlight. Questions come from `profile_questions` (admin-editable), and "Where did you hear about the app?" (drawn in every frame 11 Dec, half width on PC) is the eighth default. The count is real: Figma's sample says 3 of 8 with 4 answers shown (partly done says 5 with one more). Lock after the label of the answers that lock (Figma first, 11 Dec). Opens after P0.12; Later goes to the app. 12 Dec: locks before saving are open locks (abdallah, B; Icon/lock-open 628:6601), sub says "an open lock", Figma first in every P0.13 frame |
| P0.13 Complete your profile | partly done | phone | 30:2645 | yes | 11 Dec (`#profile-partly`): saving with answers missing is allowed; required answers are asked again at Apply |
| P0.13 Complete your profile | error, username taken | phone, pc | 30:2711 / 132:56702 | yes | 11 Dec (`#profile-taken`): the database's two free usernames; formats are checked here first, so the taken username and the student ID show together under "2 answers need a look" (Arabic dual form) |
| P0.13 Complete your profile | error, phone taken | phone, pc | 611:203 / 611:391 | yes | 11 Dec (`#profile-phonetaken`): drawn 11 Dec (abdallah: "yes draw"); the database checks the number past row-level security, yes or no only |
| P0.13 Complete your profile | error, phone format | phone, pc | 611:2077 / 611:2209 | yes | 11 Dec (`#profile-phoneformat`): drawn 11 Dec; in Arabic the example number is kept left to right with direction marks (it read 93 27 41 0550) |
| P0.13 Complete your profile | needed to apply | phone | 30:2791 | yes | 11 Dec (`#profile-apply`): built as a purpose of the screen; Apply (phase 1) opens it |
| P0.13 Complete your profile | full, scrolled to the end | phone | 30:3101 | yes | 11 Dec (`#profile-end`): Save stays in the footer while the body scrolls |
| P0.13 Complete your profile | saving | phone, pc | 132:56513 / 132:56768 | yes | 11 Dec (`#profile-saving`) |
| P0.13 Complete your profile | error, not saved | phone, pc | 132:56573 / 132:56836 | yes | 11 Dec (`#profile-notsaved`): the answers stay |
| P0.13 Complete your profile | offline | phone, pc | 132:56637 / 132:56908 | yes | 11 Dec (`#profile-offline`): Save waits |
| P0.13 Complete your profile | photo added | phone | 241:112146 | yes | 11 Dec (`#profile-photo`, a drawn stand-in for the portrait): the picture is checked, sent to Drive, and shown once Drive has it |
| P0.13 Complete your profile | photo uploading | phone | 241:112219 | yes | 11 Dec (`#profile-uploading`): while the picture goes to Drive |
| P0.13 Complete your profile | photo too big | phone | 241:112296 | yes | 11 Dec (`#profile-big`): over 5 MB, F-413 |
| P0.13 Complete your profile | photo wrong type | phone | 241:112378 | yes | 11 Dec (`#profile-type`): JPG or PNG only, F-415 |
| P0.13 Complete your profile | photo didn’t upload | phone | 613:719 (Frostlight 613:809, ar 613:899 / 613:989, fr 613:1079) | yes | 11 Dec, drawn and built (`#profile-failed`): the Drive upload stopped (F-500) or Drive refused it (F-502). The photo now uploads as soon as it is picked and shows once Drive has it |
| P0.14 Forgot password | 1 identifier | phone, pc | 30:2927 / 132:57240 | yes | 11 Dec (`#forgot-ident`): starts with what was typed on Log in |
| P0.14 Forgot password | 1 sending | phone, pc | 132:56981 / 132:57285 | yes | 11 Dec (`#forgot-sending`): the button spins |
| P0.14 Forgot password | error, no account | phone, pc | 30:3032 / 132:57332 | yes | 11 Dec (`#forgot-unknown`): only the field in error; typing clears it |
| P0.14 Forgot password | offline | phone, pc | 132:57011 / 132:57385 | yes | 11 Dec (`#forgot-offline`): the message, the button waits |
| P0.14 Forgot password | 2 code | phone, pc | 30:2959 / 132:57437 | yes | 11 Dec (`#forgot-code`): the email partly hidden (am…bk@gmail.com) unless it was typed; countdown to a new code; the sixth digit checks by itself. Figma first: PC lost P0.12's "Change email" and "Sent to…" helper, as on phone |
| P0.14 Forgot password | 2 error, wrong code | phone, pc | 132:57046 / 132:57485 | yes | 11 Dec (`#forgot-wrong`): checked by the server, which counts wrong codes |
| P0.14 Forgot password | 2 expired | phone, pc | 132:57089 / 132:57539 | yes | 11 Dec (`#forgot-expired`): past 10 minutes, told by the server from the time sent |
| P0.14 Forgot password | 2 too many tries | phone | 132:57132 | yes | 11 Dec (`#forgot-many`): the fifth wrong code stops it (A-429) until a new one |
| P0.14 Forgot password | 3 new password | phone, pc | 30:3000 / 132:57593 | yes | 11 Dec (`#forgot-new`): saving logs this device in and other devices out |
| P0.14 Forgot password | 3 error, short password | phone, pc | 132:57174 / 132:57685 | yes | 11 Dec (`#forgot-short`): under 8 characters, checked before sending |
| P0.14 Forgot password | 3 saving | phone, pc | 132:57210 / 132:57638 | yes | 11 Dec (`#forgot-saving`) |
| P0.15 Sign-in-needed sheet | full | phone, pc | 30:3068 / 453:278048 | yes | 11 Dec (`#signin`): the Sheet control, and on PC the same sheet as a 520 panel in the middle (no grabber, body at the phone's 345 measure). The title names the action; Apply opens it in P1, which also brings the screen behind it and the return to it after logging in |
| P0.17 Me | full | phone, pc | 32:3992 / 32:4414 | yes | 16 Dec (`#me-full`, `-phone`, `-qr`): a member. The line ends with the titles held club-wide ("@amina.bk. L3, group 2. Media team"; not Member or App admin), from `my_card`. Phone: a Member card row (its number) opens P0.18; PC: Me in a 520 column, the card in its own column 40 to the side under "Member card"; its QR opens full screen. Workshops attended joins My tickets and Certificates for members; the three say "None yet" until their phases (Figma's counts) |
| P0.17 Me | visitor | phone, pc | 32:4095 / 591:3150 | yes | 11 Dec, built ahead of order so Log in is reachable in the app (`#me-visitor`): Log in and Create an account open the real P0.10 and P0.11. Figma first: the PC visitor frames were missing, drawn in 5 variants from the PC Me and the phone visitor (Manage hidden, member card column removed); French "About Wameedh" translated. Settings and About open nothing until P0.20 and their screen |
| P0.17 Me | account, not a member | phone | 32:4155 | yes | 11 Dec (`#me-account`): name, then "@username. L3, group 2" with each part only when answered (no group question by default, so usually "@amina.bk. L3"). The rows open their screens with P0.19, P0.20 and P4.06 | 11 Dec (`#me-account`): name from the profile, @username when set, the four rows. Level and group join with P0.13; the rows open their screens with P0.19, P0.20 and P4.06 |
| P0.17 Me | partial, profile not complete | phone | 32:4245 | yes | 12 Dec (`#me-partial`): the card while questions are left, counted as P0.13 counts them; Finish opens P0.13. Figma first: the Arabic Finish was untranslated (أكمل) |
| P0.17 Me | loading | phone | 32:4339 | yes | 12 Dec (`#me-loading`): five skeleton rows, only the first time (afterwards Me opens on what the device remembers) |
| P0.17 Me | offline | phone, pc | 131:16220 / 131:16537 | partly | 12 Dec (`#me-offline`): the note on top over what the device last showed. The member card and ticket rows join with their phases |
| P0.17 Me | error | phone, pc | 131:16325 / 131:16697 | partly | 12 Dec (`#me-error`): name kept, the state block with the code and Try again. The headline may use the block's padding, as Figma lets it. Member card joins with its phase |
| P0.17 Me | long text | phone | 131:16438 | yes | 12 Dec (`#me-long`): the name wraps |
| P0.18 Member card | full | phone | 73:26282 | yes | 16 Dec (`#card-full-phone`, `-ar`): the card as Figma, trace and vias in copper (trace.css), the number in mono 48/52, the QR drawn in the app on the white plate. The QR holds the number (W-0142) until the scanner (phase 2) brings the signed token (R21). Arabic starts the trace from the right. Long-press resistor bands (easter egg) not yet |
| P0.18 Member card | QR full screen | pc | 73:26573 | yes | 16 Dec (`#me-full-qr`): the QR on Me's card opens it: 72% scrim, the 468 plate, the number, the name, Close; Escape closes |
| P0.18 Member card | loading | phone | 131:16859 | yes | 16 Dec (`#card-loading-phone`): only before the card was ever read on this device |
| P0.18 Member card | offline | phone | 131:17154 | yes | 16 Dec (`#card-offline-phone`): the device keeps the card (like Me), so it shows offline with the note |
| P0.18 Member card | long text | phone | 131:17451 | yes | 16 Dec (`#card-long-phone`): the name wraps; the trace moves down |
| P0.19 Edit profile | full | phone, pc | 32:4562 / 453:48218 | yes | 12 Dec (`#edit-full`, `-phone`): en, ar, fr, Frostlight, PC side by side. Opens from Me. Figma draws one locked answer after Contact; the app shows every profile question there (screen map: "the profile questions"), locked ones with "Locked. Ask an admin to change this." Save is off until something changes. Changing the email opens the P0.12 code screen for the new address (no own frames: asked abdallah) |
| P0.19 Edit profile | saving | phone, pc | 131:15655 / 453:48754 | yes | 12 Dec (`#edit-saving`) |
| P0.19 Edit profile | saved | phone, pc | 131:15706 / 453:49290 | yes | 12 Dec (`#edit-saved`): goes once something changes again |
| P0.19 Edit profile | error | phone, pc | 131:15759 / 453:49828 | yes | 12 Dec (`#edit-error`) |
| P0.19 Edit profile | offline | phone, pc | 131:15814 / 453:50368 | partly | 12 Dec (`#edit-offline`): the message; Save waits for the connection as on P0.13. Opening Edit profile offline needs the answers cached (offline pass) |
| P0.19 Edit profile | long text | phone, pc | 131:15869 / 453:50908 | yes | 12 Dec (`#edit-long`) |
| P0.19 Edit profile | contact | phone, pc | 241:112852 / 453:51442 | yes | 12 Dec (`#edit-contact`): "Public" above the card went; each switched row says "On your profile" or "Only admins see this" (abdallah's feedback, direction A, Figma first). The phone line now reassures ("Not public…"). contacts table (migration contacts, R70: off by default). Telegram shows only once linked (bot, phase 2) |
| P0.19 Edit profile | add Instagram | phone, pc | 241:112946 / 453:51934 | yes | 12 Dec (`#edit-instagram`): a link or a username, kept as the username. Figma first: French title was untranslated (Ajouter Instagram) |
| P0.19 Edit profile | not a LinkedIn link | phone, pc | 241:113062 / 453:52459 | yes | 12 Dec (`#edit-linkedin`): tapping a filled row opens Change |
| P0.19 Edit profile | GitHub linked | phone, pc | 241:113175 / 453:52980 | partly | 12 Dec (`#edit-github`): Supabase identity linking, then sync_github copies the username. "You’re in the … repository" comes with projects (phase 3); until then "GitHub linked." Needs abdallah to switch on GitHub sign-in in Supabase. Figma first: Arabic Link button was "الرابط" (now "اربط") |
| P0.19 Edit profile | GitHub refused | phone, pc | 241:113276 / 453:53477 | yes | 12 Dec (`#edit-refused`): G-502; a GitHub account already on another Wameedh account says the same with G-409 |
| P0.20 Settings | full | phone, pc | 32:4619 / 135:29685 | yes | 12 Dec (`#settings-full`, `-phone`, `-visitor`): en, ar, fr, Frostlight, PC side by side. Language and theme apply at once and are remembered on the device; each theme tile is drawn in its own theme. Phone opens from Me, PC from the sidebar (the sidebar now stays in place while a page scrolls, so Settings is always at its foot). Partly: notification choices are kept on the device until push (phase 2); Telegram and Discord rows link in phase 2 (P2.20 to P2.22); GitHub starts the P0.19 linking; Terms opens the 404 page; the version is the build's real one (Figma shows 2.0.0). A visitor sees Display and About without Log out |
| P0.20 Settings | logged out, undo (was signing out) | phone, pc | 131:15920 / 676:117438 | yes | 12 Dec (`#settings-undo`): no sheet any more (abdallah, rule 318): Log out signs out at once and "You’re logged out. Undo" stays 6 seconds; Supabase hears of it when the bar goes; Undo brings the session and Me back. Earlier note: 12 Dec (`#settings-signing`): Log out asks in the sheet; Sign out forgets the session and Me's saved copy, tells Supabase, and returns to Me as a visitor. PC says "on this computer" (Figma draws the phone only) |
| P0.20 Settings | offline | phone | 131:15967 | yes | 12 Dec (`#settings-offline`) |
| P0.21 Delete account | full | phone, pc | 32:4703 / 135:29886 | yes | 12 Dec (`#delete-full`, `-typed`, `-email`; en, ar, fr, Frostlight, PC): from the last row of Settings (Delete account under Log out, added to every Settings frame first: the note said it, no frame drew it). The button unlocks when the username is typed, in any case; an account without a username types its email ("Type your email to confirm", agent pick 12 Dec, in the Figma note) |
| P0.21 Delete account | code | phone, pc | 131:16068 / 135:30087 | yes | 12 Dec (`#delete-code`; abdallah: typing and an email code, a way out on every step, Figma first): replaces the confirm sheet. The 6-digit field of P0.12 with "We sent it to am…k@gmail.com. It works for 10 minutes.", then "Keep my account" and "Delete for good". Step 1 is "Email me a code" beside "Keep my account" (`#delete-typed`, `-sending`). /api/account/delete-code checks the typed text and emails the code (hashed in `app.delete_codes`, 10 minutes, 5 tries, one a minute) |
| P0.21 Delete account | error, code not sent | phone, pc | 685:1112 / 685:1664 | yes | 12 Dec (`#delete-notsent`): Gmail refused, N-500, P0.14's words; other codes say "The server answered with an error" |
| P0.21 Delete account | error, wrong code | phone, pc | 685:1167 / 685:1809 | yes | 12 Dec (`#delete-wrong`): P0.12's words; a new digit clears it |
| P0.21 Delete account | expired | phone, pc | 685:1231 / 685:1963 | yes | 12 Dec (`#delete-expired`, `-many`): "Go back to send a new one"; Delete for good is off. Five wrong codes say the same with A-429 |
| P0.21 Delete account | deleting | phone | 131:16097 | yes | 12 Dec (`#delete-deleting`): /api/account/delete checks the typed text and the code again, moves the person's Drive files to the trash, deletes the sign-in (everything else follows by cascade) |
| P0.21 Delete account | error | phone | 131:16136 | yes | 12 Dec (`#delete-error`): D-500, or D-503 without a connection |
| P0.21 Delete account | deleted | phone | 131:16179 | partly | 12 Dec (`#delete-deleted`): the device forgets the session at once. "A copy of this goes to your email" shows only when the server sent it: Gmail needs SMTP_USER and SMTP_PASSWORD in Vercel (abdallah); until then the line is left out. Close the app ends the app; on the web it returns to Me as a visitor |
| P0.22 Session ended or suspended | suspended | phone, pc | 32:4748 / 135:29387 | yes | 12 Dec (`#standing-suspended`, `-open`; en, ar, fr, Frostlight, PC): shows over everything when Me finds a suspension not yet read (`my_suspension()`, never the log reason); Understood marks it read and it never shows again (R12). Dates in Algeria time, Algerian month names in Arabic. The admin side that writes it is P0.36 |
| P0.22 Session ended or suspended | session ended | phone, pc | 32:4773 / 135:29438 | yes | 12 Dec (`#standing-ended`): shown when this device's session is refused on opening (a new password elsewhere, P0.14); without a connection the session is kept instead of being dropped. Log in opens P0.10 |
| P0.22 Session ended or suspended | account closed | phone, pc | 416:63765 / 416:63788 | yes | 12 Dec (`#standing-closed`, `-bare`): Log in with the right password on a closed account shows which account and since when, and the student ID line only when P0.31b linked the other account (`closed_other`); a refused session on a closed account shows it too. Figma's sample said "Tue 9 Dec 2026", a Wednesday: fixed to Wed in P0.22 and P0.31b first |
| P0.30 People | full | phone, pc | 33:3758 / 33:3516 | yes | 14 Dec (`#people-full`, `-phone`, `-ar`): side by side, phone and PC. PC from Manage loads `people_list` and, for the picked person, `person_card` (titles, powers held). Filters take their choices from the list itself. Power names are the catalogue's ("Pictures and tags"), not Figma's sample ("Media"). Open (P0.31) and Give a title (P0.34) wait for those screens; phone Manage routing waits for the Manage tab 24 Dec: the panel closes from an X in its corner and with Esc, drawn and compared. |
| P0.30 People | empty, no match | phone | 33:3869 | yes | 14 Dec (`#people-empty-phone`) |
| P0.30 People | opened from a link, no power | phone | 33:3946 | yes | 14 Dec (`#people-nopower`): Figma slip fixed first (the frames said Check-in), now "People isn’t yours", A-403 |
| P0.30 People | loading | phone, pc | 33:4009 / 132:57778 | yes | 14 Dec (`#people-loading`): filters stay, skeleton rows and inspector, still (no shimmer, motion rules) |
| P0.30 People | error | phone, pc | 132:58840 / 132:58078 | yes | 14 Dec (`#people-error`): filters stay, Try again reloads |
| P0.30 People | offline | phone, pc | 132:58957 / 132:58336 | yes | 14 Dec (`#people-offline`): the time of the last load; Give a title, Open off |
| P0.30 People | long text | phone, pc | 132:59070 / 132:58592 | yes | 14 Dec (`#people-long`): one line in the table with an ellipsis, the inspector wraps |
| P0.30 People | filter open | phone, pc | 699:55750 / 699:54581 | yes | 14 Dec (`#people-full-open`, `-ar`, `-phone`): drawn first (abdallah: no browser list). `ChoiceMenu`, shared with every Select (`#profile-full-open`) |
| P0.30 People | same student ID | phone, pc | 415:93220 / 415:92930 | yes | 14 Dec (`#people-same`, `-phone`, `-ar`): the pair sits together with the 3 Copy bar and the caption; the newer account is picked with Open the other and Close this account. The filter shows on PC only, as drawn |
| P0.31 Person | full | phone, pc | 132:59783 / 73:13663 | yes | 14 Dec (`#person-full`, `-phone`, `-ar`): side by side, phone and PC. Opens from People (Open on PC, a row on a phone; the phone page has no tab bar, as in Figma). Reads `person_page` (profile answers, Filled by admins, internal notes, contacts) and the same `person_card` as People. Labels shortened as Figma has them ("IGEE student", "What she knew about Wameedh" by the Gender field); a locked long answer shows "Locked. Unlock" (a caption with a chevron on a phone). Give a star, Send a notification, Suspend, Add a field and Add a note show only once their screens are built (P0.49, P0.33, P0.36, P0.40b, notes editor): the debug page shows them. Phone tabs are a row of choices at 14 (label), PC tabs underlined. Points and stars, Attendance and Log open with their phases |
| P0.31 Person | titles tab | pc | 73:13841 | yes | 14 Dec (`#person-titles`): one row per title, "Since 1 Oct 2026, club-wide". Give a title waits for P0.34 |
| P0.31 Person | powers tab | pc | 73:13970 | yes | 14 Dec (`#person-powers`): Power, View, Edit, Where, in the left column (532). Every power of the catalogue is listed, ticked where held. Where says "One workshop" until workshops exist (phase 1), then the workshop's name as Figma shows ("Embedded Systems"). The note column beside it in Figma is a design note, not built |
| P0.31 Person | powers | phone | 1346:163298 | yes | 30 Dec: `#person-powers-phone`: drawn 30 Dec (the table of the PC broke its words); the row of sections keeps its height on a long page. Arabic and French on phone |
| P0.31 Person | log tab | pc | 73:14156 | yes | 16 Dec (`#person-log`, `-ar`, `-phone`): the entries about this person from the audit log (`person_log`, the audit log power), each from the person's side, the reason when there is one, who and the day; the app admin's note under the leading line, or Add a note (R17, `set_log_note`, a sheet to write it); "Notes on log entries: app admin only." beside. The tab shows only to whoever reads the audit log |
| P0.31 Person | points and stars tab | pc | 242:112581 | yes | 16 Dec (`#person-points`, `-ar`): side by side. Points (the points power) and Stars (the stars and badges power) read `person_stars`; the tab shows only to whoever holds one of the two. The total in mono 48/52; points stay 0 until check-ins (phase 2), tickets (phase 6) and volunteering (phase 8) exist. Each star: what it was for, who gave it and the day; More takes it back (stars and badges, edit). Give a star in the header and in the tab, for whoever may give Redone 16 Dec (abdallah): several stars at once, the reason for the log only; Figma first (all 16 star frames). |
| P0.31 Person | loading | pc | 132:59177 | yes | 14 Dec (`#person-loading`): the header's name as two skeleton lines, the tabs, skeleton rows in both columns |
| P0.31 Person | error | pc | 132:59405 | yes | 14 Dec (`#person-error`): the name and line People already had stay in the header; "Amina’s profile didn’t load", Error D-503, Try again |
| P0.31 Person | long text | pc | 132:59599 | yes | 14 Dec (`#person-long`): the long name wraps beside the photo, a long note wraps in its card. A long answer value now wraps at its end (rows everywhere: a value takes at most 60% and never squeezes its title) |
| P0.31 Person | posts, 1 reason | phone, pc | 174:80678 / 174:79936 | yes | 16 Dec (`#person-posts`, `-phone`): switching it on opens the reason; Cancel or closing puts the switch back. The field is one line (Figma wraps it on two) |
| P0.31 Person | posts, 2 on | phone, pc | 174:80783 / 174:80140 | yes | 16 Dec (`#person-postson`, `-phone`): "Since Tue 8 Dec. <reason>. Set by Rania Saidi from Media" ("from Media" when set through the pictures power, not people). `set_no_posts`: the people or pictures power (edit) |
| P0.31 Person | posts, error | pc | 174:80332 | yes | 16 Dec (`#person-postserror`): the banner above Filled by admins, the switch back off |
| P0.31 Person | posts, log entry | pc | 174:80528 | yes | 16 Dec (`#person-postslog`): built like the other entries (who and the day as a caption, not under the note line; a hairline under it), see for-abdallah |
| P0.31 Person | send a notification | pc | 242:112870 | yes | 16 Dec (`#person-notify`): from the Person page on PC, a dialog over the page (the same form as P0.46: Note or Warning, Title, Text with B, I, U and link), no To and no "Also by email", as drawn. The full page (P0.46) stays for a phone and for a selection |
| P0.31 Person | notification sent | pc | 242:113261 | yes | 16 Dec (`#person-sent`): the dialog closes onto "Sent to Amina. It's in their Inbox" under the tabs. Figma says "Inbox and a push": push isn't built (as P0.46). A failure stays in the dialog with its code |
| P0.31 Person | give a star (P0.49) | pc | 242:112985 | yes | 16 Dec (`#person-givestar`): `give_star`, 1 to 200 characters; empty says "Say what it's for". Not to oneself. The shared dialog sits a little lower than Figma's (as every Sheet) Redone 16 Dec (abdallah): several stars at once, the reason for the log only; Figma first (all 16 star frames). |
| P0.31 Person | star given (P0.49) | pc | 242:113063 | yes | 16 Dec (`#person-stargiven`): the success line over the tab, the list reloaded. Amina's Inbox note says who gave it, not what for (R151) Redone 16 Dec (abdallah): several stars at once, the reason for the log only; Figma first (all 16 star frames). |
| P0.31 Person | take a star back (P0.49) | pc | 242:113496 | yes | 16 Dec (`#person-takeback`): `take_back_star`. Text changed in Figma first for R151: "Amina's public profile shows one star less. The log keeps what it was for." The star keeps its row, marked taken back, for the log Redone 16 Dec (abdallah): several stars at once, the reason for the log only; Figma first (all 16 star frames). |
| P0.31 Person | fill a field | pc (phone and Arabic as the posts reason sheet) | 747:487 | yes | 16 Dec (`#person-fill`, `-ar-phone`), abdallah: "why can't i fill it?". A click on a field admins fill in opens "Gender for Amina Belkacem": a list for One choice, boxes for Several choices, a switch, a box for text, number, email, month, long text; a reason under it when the field asks for one (only the log keeps it). Empty clears it. People power (edit), or Pictures where the field lets the media team change it. `set_admin_answer`, the fit check now knows every answer type. Files wait for uploads (P1.24). Arabic title "الجنس، أمينة بلقاسم" |
| P0.31b Person (admin view) | close the account | phone, pc | 415:94326 / 415:93345 | yes | 14 Dec (`#close-full`, `-phone`, `-ar`): Close the account in the person's PC header, the app admin's only (never on themselves or the app admin). The 480 confirm on PC, a sheet on a phone with the buttons stacked full width, the action first. The other account with the same student ID is named when there is one ("@rayan.b isn't touched"), otherwise that part is left out. The reason is optional, for the log only. The phone has no way in yet: Figma draws no Close button on the phone's person page |
| P0.31b Person (admin view) | closing | pc | 415:93593 | yes | 14 Dec (`#close-closing`): "Signing Rayan out of this account everywhere.", the button spins, no Cancel |
| P0.31b Person (admin view) | closed | pc | 415:93835 | yes | 14 Dec (`#close-closed`): when, by whom, the reason, "It's in the log."; Open it again, Done. The date keeps its year ("Wed 9 Dec 2026"), as every date in the app; Figma's sample leaves it out. On a closed account the same button opens this, so it can be opened again later |
| P0.31b Person (admin view) | not closed | pc | 415:94078 | yes | 14 Dec (`#close-error`): the banner across the dialog, Cancel, Try again |
| P1.10 Manage (built ahead of order) | full | phone | 57:3214 | yes | 14 Dec (abdallah: on the phone web, Manage showed nothing): `#manage-full`. Your tools only, the tools the powers open, in the sidebar's order and names, each with its line. Figma first: P1.10's Tools list had only Workshops and Check-in; it now lists all eleven with their lines in every full and "nothing for you" frame (en, fr, ar, Night and Frostlight), "Workshops" renamed Workshop management (12 Dec). People opens the phone People list; the other tools open with their screens. Coming up and In preparation for you come with workshops (phase 1); loading, nothing for you, error and offline then too |
| P0.32 Give a title | 1 person | phone, pc | 455:1366 / 134:19832 | yes | 14 Dec: `#give-person`. Who searches name and username (email and student ID too when the list holds them); each result is a card with the line and the first title. |
| P0.32 Give a title | 2 titles | phone, pc | 455:1549 / 134:20090 | yes | 14 Dec: `#give-titles`. Titles already held and titles not mine to give (President, all powers) are left out; built-in titles carry their line. "New title" waits for P0.34. |
| P0.32 Give a title | 3 powers | phone, pc | 455:1046 / 33:4316 | yes | 14 Dec: `#give-powers`. Catalogue groups, the titles' own powers ticked and fixed, extras tickable; edit without view allowed. 24 Dec: Select all (then Clear all) at the end of each section, drawn and compared; en, ar, phone and PC. |
| P0.32 Give a title | 4 where | phone, pc | 455:1762 / 134:20372 | yes | 14 Dec: `#give-where`. The whole club; Until: end of this mandate (September to August) or no end. |
| P0.32 Give a title | 4 where, one event | phone, pc | 455:1950 / 134:20633 | no | Waits for workshops (phase 1): the choice shows once events exist. |
| P0.32 Give a title | 5 review | phone, pc | 455:2148 / 134:20900 | yes | 14 Dec: `#give-review`. Person, Title, Where; Powers, the title's first; the Inbox note line. |
| P0.32 Give a title | 5 giving | phone, pc | 455:2364 / 134:21179 | yes | 14 Dec: `#give-giving`. The button busy, steps locked. |
| P0.32 Give a title | 5 error | phone, pc | 455:2582 / 134:21460 | yes | 14 Dec: `#give-error`. The banner with the code, the button reads Try again; nothing changes (one transaction). |
| P0.32 Give a title | done | phone, pc | 455:2807 / 134:21745 | yes | 14 Dec: `#give-done`. Heading and banner (gendered), Give another title and Open her profile; the list and card reload. |
| P0.33 Powers list | full | phone, pc | 455:8968 / 33:4557 | yes | 14 Dec: `#powers-full`, `-phone`, `-ar`. Every power in the catalogue's order with its description, Can edit (names), Can view (count), Per event (names). The app admin and titles with every power are left out of the rows (they hold everything). PC opens it from Ctrl K, "Powers", for whoever sees Titles and powers; Figma draws no other way in, and none on the phone yet. Figma's "2 guests waiting" comes with Media. |
| P0.33 Powers list | loading | phone, pc | 455:9860 / 132:59850 | yes | 14 Dec: `#powers-loading`. Eight skeleton rows under the lead. |
| P0.33 Powers list | error | phone, pc | 455:10063 / 132:60056 | yes | 14 Dec: `#powers-error`. "Powers didn’t load", the server line with its code, Try again. |
| P0.34 Titles | full | phone, pc | 455:11340 / 34:4293 | yes | 14 Dec: `#titles-full`, `-phone`. The list (App admin left out: the club account's, never edited), each line says who holds it; the editor beside it (PC) or over it (phone), the first title open on PC. Every power in the catalogue's order; a title with every power shows them all ticked and fixed. PC opens it from Ctrl K, "Titles", for the app admin (titles are the app admin's); Figma draws no other way in. A renamed built-in title shows its new name in every language. |
| P0.34 Titles | new title | phone, pc | 455:11428 / 134:22028 | yes | 14 Dec: `#titles-new`, `-phone`. Empty name, nothing ticked; Delete title closes the editor. |
| P0.34 Titles | error, no name | phone, pc | 455:11540 / 134:22250 | yes | 14 Dec: `#titles-noname`. Save with an empty name: "Give the title a name" under the field; nothing is sent. |
| P0.34 Titles | saving | phone, pc | 455:11828 / 134:22471 | yes | 14 Dec: `#titles-saving`. Save busy. |
| P0.34 Titles | saved | phone, pc | 455:12110 / 134:22686 | yes | 14 Dec: `#titles-saved`. Figma's words, counted ("1 person ... keeps"); "Saved." when nobody holds it. |
| P0.34 Titles | error, not saved | phone, pc | 455:12395 / 134:22903 | yes | 14 Dec: `#titles-failed`. The banner with the code; the changes stay. |
| P0.34 Titles | delete | phone, pc | 455:12684 / 134:23122 | yes | 14 Dec: `#titles-delete`. The 480 confirm; holders counted ("Nobody has it" when none). President and Member have no Delete: the app relies on them. |
| P0.35 Right to grant powers | full | phone, pc | 455:18639 / 34:4502 | yes | 14 Dec: `#grant-full`, `-phone`, `-ar`. The app admin first ("Always"), then everyone given the right, since when. PC opens it from Ctrl K for the app admin; Figma draws no other way in. Phone columns fixed so names don't break mid-word (Figma's phone frame squeezes them: slip). |
| P0.35 Right to grant powers | add someone | phone, pc | 455:19331 / 134:23191 | yes | 14 Dec: `#grant-add`. The 480 dialog; Who matches name or username among people who can't yet; the button names who will be added and stays off until someone matches. |
| P0.35 Right to grant powers | take back | phone, pc | 455:19524 / 134:23235 | yes | 14 Dec: `#grant-take`, `-ar`. Says he, she or they from Gender; what they gave stays. |
| P0.35 Right to grant powers | error | phone, pc | 455:19708 / 134:23274 | yes | 14 Dec: `#grant-error`. The banner above the table. |
| P0.36 Suspend or ban | full | phone, pc | 455:21567 / 34:4627 | yes | 14 Dec (`#suspend-full`, `-phone`, `-ar`): from the person's page (PC header, Suspend; only the president and the app admin see it, never on themselves or the app admin). Until offers 1 week, 2 weeks, 1 month (chosen), 3 and 6 months as dates. The reason is a field that grows (two lines on a phone, as Figma). "Removed from Telegram and Discord" shows only for someone who linked them (phase 2); the debug page shows it. Phone: Figma draws no Suspend button on the phone's person page, so the phone can't open it yet |
| P0.36 Suspend or ban | ban | phone, pc | 455:22311 / 134:23410 | yes | 14 Dec (`#suspend-ban`): Until goes away, title and button say Ban. Figma's ban frame sizes the two choices to their text; built as equal halves like the suspend frame (slip fix) |
| P0.36 Suspend or ban | suspending | phone, pc | 455:22486 / 134:23549 | yes | 14 Dec: the button spins (`busy`), the same Button state as everywhere |
| P0.36 Suspend or ban | done | phone, pc | 456:364 / 134:23685 | yes | 14 Dec (`#suspend-done`, `-phone`): the banner under the header, then End the suspension now (End the ban now after a ban). Sessions end at once in the database; a ban also stops signing in |
| P0.36 Suspend or ban | error | phone, pc | 455:22826 / 134:23825 | yes | 14 Dec (`#suspend-error`): the banner at the top of the sheet, D-500, nothing changed |
| P0.38 Past boards | full | phone, pc | 135:23980 / 34:4920 | yes | 14 Dec (`#boards-full`, `-phone`, `-ar`): each ended mandate newest first, its board in board order (the title's place, President first), as saved by the Handover (P0.48, `past_mandates`, only titles shown on the board, R76). Year as an 18 headline over a list card. Figma's rows open the public profile (P0.45), not built yet: until then the rows carry no chevron and don't open. Club isn't built, so it opens from Ctrl K "Past boards" for everyone (phone: no way in yet) |
| P0.38 Past boards | empty | pc | 135:23479 | yes | 14 Dec (`#boards-empty`): "The first one appears when you end the 2026–2027 mandate.", the mandate from today (September to August) |
| P0.38 Past boards | loading | pc | 135:23642 | yes | 14 Dec (`#boards-loading`): skeleton rows under the title |
| P0.38 Past boards | error | pc | 135:23818 | yes | 14 Dec (`#boards-error`): Past boards didn't load, the error code, Try again |
| P0.39 Audit log | full | phone, pc | 135:24654 / 34:5068 | yes | 14 Dec (`#audit-full`, `-phone`, `-ar`): the newest 500 entries (`audit_entries()`, the audit_log power; the app admin holds it), each written as a sentence in the reader's language: titles given and taken back, powers given, changed and taken back, titles made, renamed and deleted, what a title comes with, suspensions, bans, ends, accounts closed and opened again, boards saved. PC: When, Who, What, the first entry picked beside it. Phone: the kind as the row, "by: what. when" under it, no filters (Figma draws none). Opens from Ctrl K "Audit log" (no way in drawn; phone: none yet). Attendance overrides, certificates and write-offs are written from phases 1 and 9 24 Dec: the panel closes from an X in its corner and with Esc, drawn and compared. |
| P0.39 Audit log | loading | pc | 135:24035 | yes | 14 Dec (`#audit-loading`): the filters, skeleton rows |
| P0.39 Audit log | empty filter | pc | 135:24269 | yes | 14 Dec (`#audit-empty` when nothing is logged; picking filters that match nothing gives "No entries match these filters" with Clear the filters). Figma's body names a date range ("between 1 and 7 December"), but the design has no date filter, so the body says "Nothing like this happened yet." |
| P0.39 Audit log | error | pc | 135:24462 | yes | 14 Dec (`#audit-error`): The audit log didn't load, the code, Try again |
| P0.39 Audit log | entry | phone | 135:24705 | yes | 14 Dec (`#audit-entry-phone`): the kind as the title, By, For, When and Reason rows, then Old value and New value (each left out when there is none). PC shows the same beside the list |
| P0.40 Profile questions | full | phone, pc | 457:197 / 35:4970 | yes | 14 Dec (`#pq-full`, `-phone`, `-ar`): the real questions in order, each with its settings in words (kind, digits, required, unique, locks once answered, who sees it, fills applications), a lock only on answers that lock, More (Move up, Move down, Delete; never Delete for username and phone). PC: Complete your profile as people see it beside, which can be tried; phone: Preview opens it (`#pq-preview-phone`), Add question in the bottom bar. Opens from Ctrl K "Profile questions" (app admin), under Settings 24 Dec: the panel closes from an X in its corner and with Esc, drawn and compared. |
| P0.40 Profile questions | empty | phone, pc | 457:592 / 135:24749 | yes | 14 Dec (`#pq-empty`): No profile questions, with Add question |
| P0.40 Profile questions | moving | phone, pc | 457:777 / 135:24981 | yes | 16 Dec (you): the held row lifts (Raised, Stroke) and follows the finger or mouse, the others slide apart, and a faded copy in a dashed outline shows where it lands; Figma 135:24981 redrawn first (the phone frame 457:777 still shows the line, same idea). Drop saves the order at once |
| P0.40 Profile questions | delete | phone, pc | 457:1125 / 135:25203 | yes | 14 Dec (`#pq-delete`): Delete “Where did you hear about the app?”, how many answered, Cancel and Delete the question; "Nobody answered it yet." when none did |
| P0.40 Profile questions | error | phone, pc | 457:1483 / 135:25237 | yes | 14 Dec (`#pq-error`): the order didn't save, the list goes back, the banner with the code; `#pq-unloaded` when the list didn't load |
| P0.40b Filled by admins | filled by admins | phone, pc | 457:1839 / 174:80919 | yes | 14 Dec (`#pq-admins`): Gender, Member card, Joined the club, Doesn't want to appear in posts, each saying if the person sees it and if it's locked; Add a field; beside it, the fields as they sit on a person's page |
| P0.41 Profile question editor | full | phone, pc | 456:8712 / 35:5193 | yes | 14 Dec (`#qe-full`, `-phone`, `-ar`): the question in three languages (only English required), the answer type (a select, and on PC the list of types beside it, picking one sets it), Rules: Required, Locks once answered, Fills application forms, Who sees the answer; Save and Remove question (phone: in the bottom bar). Opens from Add question, a row, or More then Edit on Profile questions; the back arrow returns to the list. `#qe-new` is a new question |
| P0.41 Profile question editor | error, no question | phone, pc | 456:9826 / 135:25464 | yes | 14 Dec (`#qe-error`): Save with no English says "Write the question in English at least" under the field; the title keeps the saved name |
| P0.41 Profile question editor | saving | phone, pc | 456:10112 / 135:25710 | yes | 14 Dec (`#qe-saving`): Save shows Saving and keeps its width |
| P0.41 Profile question editor | saved | phone, pc | 456:10392 / 135:25934 | yes | 14 Dec (`#qe-saved`): "Saved. People see it the next time they open their profile"; the list behind is reloaded and the editor stays on what was saved |
| P0.41 Profile question editor | error, not saved | phone, pc | 456:10675 / 135:26160 | yes | 14 Dec (`#qe-failed`): "The question didn't save. Your changes are still here. Try again." with the code |
| P0.41 Profile question editor | admin field | phone, pc | 456:14370 / 174:81172 | yes | 14 Dec (`#qe-hidden`): a field (Field (English)...), Ask for a reason, The person sees it (off), The person can change it (greyed while the person doesn't see it), Note on tagged pictures, Who can change it |
| P0.41 Profile question editor | admin field, shown and locked | phone, pc | 456:14656 / 174:81402 | yes | 14 Dec (`#qe-field`): The person sees it on, can't change it |
| P0.41 Profile question editor | one choice | phone, pc | 743:210 / 742:228771 (ar 744:793) | yes | 16 Dec (you: "why can't i add the choices"): Figma first. One choice and Several choices list their choices under the type: three languages side by side on PC, stacked on a phone, drag by the handle, cross to remove, Add a choice. Choices already saved keep their value, so earlier answers still match; Group (follows Level) keeps its own. `#qe-choice`, `-phone`, `-ar` |
| P0.41 Profile question editor | error, too few choices | pc | 744:255 | yes | 16 Dec (`#qe-fewchoices`): "Add at least two choices" under the list, checked in the app and by the database |
| P0.42 Unlock an answer | full | phone, pc | 456:16658 / 35:5410 | yes | 14 Dec (`#unlock-full`, `-phone`, `-ar`): from a person's page, an admin with the people power (edit) taps a locked answer: the 520 dialog on PC (a sheet on a phone) with the question in quotes, "Amina can change it once, then it locks again", the reason (kept in the audit log), Cancel and Unlock; Unlock waits for a reason |
| P0.42 Unlock an answer | unlocking | phone, pc | 456:17322 / 134:23965 | yes | 14 Dec (`#unlock-unlocking`): Unlock shows Unlocking and keeps its width |
| P0.42 Unlock an answer | done | phone, pc | 456:17490 / 134:24086 | yes | 14 Dec (`#unlock-done`): the dialog closes, the page reloads and says "Unlocked. Amina can change this answer once; it locks again when she saves" under the name, 720 wide; the Audit log shows the unlock with its reason |
| P0.42 Unlock an answer | error | phone, pc | 456:17641 / 134:24209 | yes | 14 Dec (`#unlock-error`): "The answer is still locked. Try again. Error D-500" inside the dialog, the reason kept |
| P0.43 Audience rule editor | full | phone, pc | 457:7710 / 35:5524 | yes | 15 Dec (`#aud-full`, `-phone`, `-ar`): Who can see it (Anyone, no account; Accounts; Members; Conditions) and Who can apply (Same as who can see; Members; Conditions); conditions in boxes joined by "or", lines in a box by "and": a profile question, Title or Power, the comparison, the answer (several for "is one of"), a cross to remove; Add condition and Add group; Matches today beside (under on a phone) with the condition that keeps the most out. The editor is the reusable part: it is opened from a workshop's audience in P1.14 |
| P0.43 Audience rule editor | nobody matches | phone, pc | 457:8858 / 135:26388 | yes | 15 Dec (`#aud-nobody`): "Nobody can see it", "Nobody can apply", and what to check |
| P0.43 Audience rule editor | unfinished rule | phone, pc | 457:9143 / 135:26579 | yes | 15 Dec (`#aud-unfinished`): "The second condition has no answer picked. Pick one, or remove the condition"; the count leaves it out |
| P0.43 Audience rule editor | error | phone, pc | 457:9437 / 135:26776 | yes | 15 Dec (`#aud-error`): "The audience didn't save. Your conditions are still here. Try again. Error D-500" |
| P0.43 Audience rule editor | picked people (drawn 22 Dec) | phone, pc | 852:162934 / 851:162790 | yes | 22 Dec: `#aud-picked`. "Person is one of 24 people": the menu searches open accounts by name and username, picked first, "24 picked" under the list; on a phone the same rows in the menu sheet. Arabic and Frostlight frames still to draw |
| P0.44 Fonts | full | phone, pc | 457:12431 / 73:14296 | yes | 15 Dec: `#fonts-full`, `-phone`, `-ar`. PC table 190/380/200/200 as drawn, names wrap on two lines in the field; phone blocks with Latin and Arabic side by side, Upload in the bar. Arabic mirrored by the rules (its Figma frame is broken, listed above). Way in: Ctrl K for now, Settings section next (for-abdallah) |
| P0.44 Fonts | pick a font | phone, pc | 457:22061 / 421:93982 | yes | 15 Dec: `#fonts-pick`, `-phone`. Two lines a font (name, Bundled or Uploaded day), Use for all texts under a hairline; 298 menu on PC, sheet on phone. Figma's "Sun 7 Dec" was a Monday: the app says Mon. 30 Dec: on a phone the first letters were cut by the sheet; fixed |
| P0.44 Fonts | uploading | phone, pc | 457:13785 / 135:26973 | yes | 15 Dec: `#fonts-uploading`. Real progress from the upload (sent of total MB); the Upload button stays plain as drawn |
| P0.44 Fonts | wrong format | phone, pc | 457:14132 / 135:27203 | yes | 15 Dec: `#fonts-wrong`. Checked before sending (and again by the server): F-415; too big (over 10 MB) says so with F-413, same banner |
| P0.44 Fonts | uploaded | phone, pc | 457:14479 / 135:27433 | yes | 15 Dec: `#fonts-uploaded`. Wording: "Pick it in the Latin or Arabic column" (the app can't tell which script a file covers; Figma to follow) |
| P0.44 Fonts | applying | phone, pc | 457:14822 / 135:27661 | yes | 15 Dec: `#fonts-applying`. Apply busy |
| P0.44 Fonts | applied | phone, pc | 457:15162 / 135:27887 | yes | 15 Dec: `#fonts-applied`. Also after Reset all |
| P0.44 Fonts | all texts set | phone, pc | 457:22422 / 421:94236 | yes | 15 Dec: `#fonts-all`. The note above the table; every Latin kind but the club name set; previews in the picked font once its file loads |
| P0.44 Fonts | reset | phone, pc | 457:15505 / 135:28115 | yes | 15 Dec: `#fonts-reset`, `-phone`. The 480 confirm on PC, a sheet on phone |
| P0.44 Fonts | upload a font (abdallah, 16 Dec) | phone, pc | 724:159816 / 724:159240 | yes | 16 Dec: `#fonts-upload`, `-phone`, `-ar`; ar 724:160288 / 724:160576, fr 724:160770, Frostlight 724:161058. Drawn in Figma first: Upload a font file opens this dialog (a sheet on phone): Languages it covers (Latin, Arabic) and Kinds of text, one or more of each; Choose the file opens the picker. The font then shows only in those choosers, never applied. The uploaded line now says "Pick it in the texts you ticked, then Apply" (all 10 uploaded frames reworded) |
| P0.44 Fonts | upload, nothing ticked | phone, pc | 724:160052 / 724:159528 | yes | 16 Dec: `#fonts-uploadnone`, `-phone`. The error line under the ticks; ticking anything clears it |
| P0.45 Public profile | full | phone, pc | 243:113232 / 243:113852 | yes | 15 Dec: `#pp-full`, `-phone`, `-ar`. PC two 420 columns 48 apart (left: photo 88, name, titles, level line, Contact; right: stars, then projects and achievements). Stars (16 Dec, R151): "3 stars", then each star's day, newest first, never what it was for; Figma redrawn the same way (the old drawing kept beside it); phone one column, back and Share in the bar. Projects and achievements come with phase 6: until then those blocks have nothing and don't show (as "little filled"). Way in: a name in Past boards (Ctrl K for now); People search, teams and tags with their phases. A shared link `#/u/<id>` opens it after signing in |
| P0.45 Public profile | board member | phone | 243:113313 | yes | 15 Dec: `#pp-board-phone`. Email, Phone (stored +213, shown 0661 08 52 17), LinkedIn, Telegram (@handle); each row opens mail, call, the page or Telegram |
| P0.45 Public profile | little filled | phone | 243:113380 | yes | 15 Dec: `#pp-little-phone`: only the header |
| P0.45 Public profile | with admin powers | phone | 243:113411 | yes | 15 Dec: `#pp-admin-phone`: Admin view beside Share for the people power (view); it opens the Person page (P0.31). Drawn on phone only, so PC shows neither (for-abdallah) |
| P0.45 Public profile | loading | phone | 243:113492 | yes | 15 Dec: `#pp-loading`: a card with the photo's place and two bars, then 4 rows |
| P0.45 Public profile | not found | phone | 243:113592 | yes | 15 Dec: `#pp-notfound`: a closed or missing account (the database answers P0002, the app shows W-404), no button |
| P0.45 Public profile | error | phone | 243:113682 | yes | 15 Dec: `#pp-error`: D-503 with Try again |
| P0.45 Public profile | long text | phone | 243:113772 | yes | 15 Dec: `#pp-long-phone`: the name wraps on 3 lines, the titles wrap, the photo stays centred |
| P0.46 Send a notification | to a selection | phone, pc | 243:114342 / 243:114666 | yes | 16 Dec: `#notify-full`, `-phone`, `-ar`. 560 form, parts 12 apart; Note and Warning hug their words; the text box with B, I, U and link over a hairline; Also by email as a switch row; Cancel and Send to 12 on PC, Send in the bar on phone. The To line keeps one line (ellipsis). Way in: Send a notification on the Person page (one person), for the new Send notifications power; a selection from People comes with its phase. The link tool links the selected text when it reads as an address (no link field is drawn) |
| P0.46 Send a notification | no title | phone | 243:114397 | yes | 16 Dec: `#notify-notitle-phone`: Give it a title under the field, after pressing Send. The text may be empty |
| P0.46 Send a notification | sending | phone | 243:114461 | yes | 16 Dec: `#notify-sending-phone`: the button's spinner; the button stays full width in the bar (Figma shrinks it; the shared Button keeps its width) |
| P0.46 Send a notification | sent | phone | 243:114519 | yes | 16 Dec: `#notify-sent`: the success line above To, the text kept. Says "Inbox" (or "Inbox and an email"), not "and a push", until push is built (for-abdallah) |
| P0.46 Send a notification | not sent | phone | 243:114578 | yes | 16 Dec: `#notify-notsent-phone`: N-500, the text kept. If the Inbox notes went but the emails didn't, it says so with the code, so nobody sends twice |
| P0.46 Notification | received, warning | phone | 243:114639 | yes | 16 Dec: `#notify-received`: the icon and "Warning, from Nour Hamidi", the title, the text with its marks, the day and time. Opens from the Inbox when the Inbox is built |
| P0.47 Past years | full | phone, pc | 330:145699 / 330:142603 | yes | 16 Dec: `#past-full`, `#past-full-phone`, Arabic PC (the years kept left to right). Ctrl K, Past years, for the app admin; opens under People. Rows, tabs (Board, Teams, Everyone with a title), Export to CSV |
| P0.47 Past years | add someone | pc | 330:143116 | yes | 16 Dec: `#past-add`: accounts that match, then "Add Rania Bel without an account". The dialog sits centred, as every Sheet does (Figma has it higher) |
| P0.47 Past years | titles for the year | pc | 330:143653 | yes | 16 Dec: `#past-edit`, `#past-edit-ar-phone`: name, titles that year (Member offered unticked), Add a title, Link to an account (username or student ID), Remove, Cancel, Save. 30 Dec: on a phone Remove has its own line (it left the sheet) |
| P0.47 Past years | saved | pc | 330:144205 | yes | 16 Dec: `#past-saved`, with Undo (puts the person back as they were) |
| P0.47 Past years | a year with nothing | pc | 330:144722 | yes | 16 Dec: `#past-empty` |
| P0.47 Past years | not saved | pc | 330:145180 | yes | 16 Dec: `#past-notsaved`: "Not saved. Try again. Error D-500" above the list |
| P0.48 Handover | 4 of 5 chosen | phone, pc | 408:177283 / 408:177774 | yes | 16 Dec: `#handover-full`, `-phone`, Arabic PC (the trace on the right). Ctrl K, Handover, for the Handover power; opens under People. The day reads Thu 1 Jul: 1 July 2027 is a Thursday (Figma says Wed) |
| P0.48 Handover | choose who | phone | 408:177330 | yes | 16 Dec: `#handover-choose-phone`. The sheet's title is the shared form sheet's size, a little larger than drawn. Any row on the trace opens it, to change a name |
| P0.48 Handover | 5 of 5 chosen | phone | 408:177397 | yes | 16 Dec: `#handover-all-phone` |
| P0.48 Handover | confirm | phone | 408:177455 | yes | 16 Dec: `#handover-confirm-phone`, Arabic too. The counts come from the titles and the people holding them |
| P0.48 Handover | set for 1 Jul | phone | 408:177520 | yes | 16 Dec: `#handover-set-phone`: Cancel the handover keeps the choices |
| P0.48 Handover | done | phone | 408:177583 | yes | 16 Dec: `#handover-done-phone`: Open Past years opens the year just ended |
| P0.48 Handover | person left the club | phone | 408:177646 | yes | 16 Dec: `#handover-left-phone`. Reads 3 of 5 (Figma 4 of 5 while two vias are open) |
| P0.48 Handover | not saved | phone | 408:177710 | yes | 16 Dec: `#handover-notsaved-phone`: Figma's words for D-503; other codes say "Not set. Your choices are kept; try again." |

Shared parts used by these screens (page `1 Components`, 7:80, and `2 Patterns`, 7:81) are built first as Leptos components, each with every state and both directions, and matched against their Figma components.


12 to 14 Dec, sign-in screens on PC: Back at the window's top-start (16 in) on P0.10, P0.11, P0.12 and P0.14 (abdallah 14 Dec, Figma first), checked side by side with 132:57240 in English and Arabic (`#forgot-ident`, `-ar`).

14 Dec, P0.13 Group: Group after IGEE (all frames) and the new state "not from IGEE" (693:229158 to 693:229627), built (`#profile-full`, `#profile-notigee`, `-ar`), checked side by side. Known difference, older than this: the counter counts the IGEE answer, so the app shows one more answered than Figma (5 of 9 vs 4 of 9).

14 Dec, P0.30 People built, all eight states, phone and PC, en, ar, fr, checked side by side. Figma slip fixed first: the "no power" frames (33:3946 and its copies) said Check-in.

## Phase 1. Creating workshops (Figma page `P1 Creating workshops`, 7:85)

Filled from Figma 16 Dec, before the phase starts: every Night English frame, phone and PC paired by state. P1.10 Manage full is in the phase 0 table (built ahead of order).

| Screen | State | Devices | Figma (phone / pc) | Built | Matched |
|---|---|---|---|---|---|
| P1.01 Workshops | full | phone, pc | 73:26936 / 73:27439 | yes | 17 Dec: `#wh-full`, `#wh-full-phone`. The week from Saturday (R98); Saturday to Thursday always, Friday when something is on (you, 17 Dec: only Friday is the weekend; Saturday drawn on 30 Dec in the 40 week frames). Previous and Next week on PC; the phone shows the week of today (changing weeks on a phone isn't drawn). "You're in" comes with applications (P1.04, P1.05); a session opens its workshop page with P1.03 |
| P1.01 Workshops | visitor | phone | 73:27025 | yes | 17 Dec: `#wh-visitor-phone`. Without an account: what anyone can see, "open to apply" (applying asks to sign in) |
| P1.01 Workshops | day with nothing | phone | 73:27139 | yes | 17 Dec: `#wh-nothing-phone`. Names the next session. See past workshops waits for its screen (not in the plan's screens yet) |
| P1.01 Workshops | loading | phone, pc | 73:27239 / 138:103353 | yes | 17 Dec: `#wh-loading` |
| P1.01 Workshops | offline | phone, pc | 73:27344 / 138:103705 | yes | 17 Dec: `#wh-offline`. The week loaded last is kept on the device, with its time |
| P1.01 Workshops | error | phone, pc | 138:103171 / 138:103536 | yes | 17 Dec: `#wh-error` |
| P1.01 Workshops | long text | phone | 138:103267 | yes | 17 Dec: `#wh-long-phone`. A long name wraps in full (Figma cuts it at two lines with …; the whole name reads better, kept) |
| P1.01 Workshops | week, several days | phone, pc | 828:631 / 826:405 | yes | 17 Dec (abdallah: "an event from date to date shows like in Google Calendar"): `#wh-several`, `#wh-several-phone`. One bar across its days above the columns, stacked in lanes; on a phone under "Days" first, with "Sun 6 to Tue 8" in its line. Friday shows when something lasts over it |
| P1.01 Workshops | month | phone, pc | 828:433 / 827:336 | yes | 17 Dec: `#wh-month`, `#wh-month-phone`. Week / Month switch (week the default); the weeks from Saturday that hold the month; bars across days, two sessions a day then "1 more"; on a phone a grid with dots, the chosen day's list under it. Offline keeps the month loaded last too |
| P1.01 Workshops | All | phone, pc | 924:97293 / 924:97082 | yes | 23 Dec (you): `#wh-all`, `#wh-alllong`. What Workshops opens on; Week and Month a press away, the last choice remembered. The picture came with Artwork the same day. Arabic drawn 30 Dec (1344:795366); a text written in English keeps its full stop at its end |
| P1.01 Workshops | All, under way and past | phone | 927:97451 | yes | 23 Dec (you): `#wh-allpast` |
| P1.01 Workshops | All, loading | phone, pc | 927:97375 / 927:97216 | yes | 23 Dec (you): `#wh-allloading`. The week and the month load in their own shapes on PC (`#wh-loading`, `#wh-monthloading`, to draw) |
| P1.01 Workshops | All, none, error, offline | phone, pc | 1329:152833, 1329:152909, 1329:152985 / 1329:152363, 1329:152522, 1329:152681 | yes | 23 Dec (you): `#wh-all{none,error,offline}`, same blocks as the week |
| P1.02 Search | full | phone, pc | 53:1995 / 453:93698 | yes | 22 Dec: `#search-full`. From the phone's top bar and Ctrl K's "Search workshops". Every word must match, in the name, summary, session titles or rooms; accents and capitals don't matter. Past rows show their last day until check-in counts who attended. Topic waits for workshops to carry one |
| P1.02 Search | empty, recent | phone, pc | 53:2039 / 453:93885 | yes | 22 Dec: `#search-recent`. Five at most, kept per account on the device, saved when a result is opened |
| P1.02 Search | no results | phone, pc | 53:2079 / 453:94067 | yes | 22 Dec: `#search-none`. See past workshops picks When: Past; with Past already picked the button says Clear the filters |
| P1.02 Search | searching | phone, pc | 138:103870 / 453:94823 | yes | 22 Dec: `#search-searching`. 300 ms after the last letter |
| P1.02 Search | error | phone, pc | 138:103933 / 453:95036 | yes | 22 Dec: `#search-error` |
| P1.02 Search | offline | phone, pc | 138:103986 / 453:95233 | yes | 22 Dec: `#search-offline`. Looks through the week and month saved on the device; "on this PC" on a PC |
| P1.03 Workshop page | full | phone, pc | 55:1796 / 55:3008 | yes | 17 Dec: `#wpg-full`, `#wpg-full-phone`. Opens from any session in the week or month. The picture came 23 Dec with Artwork; 26 Dec: "Instructors: …" under the room, from the workshop team, nothing when nobody teaches. Seats show as "24 seats" until applications count what's left. PC: a back arrow above the list (Figma has none; the sidebar's Workshops is already chosen) |
| P1.03 Workshop page | members only | phone | 55:1890 | yes | 17 Dec: `#wpg-members-phone`. The note says "Members only." (the membership drive sentence is the club's own news, not stored yet) |
| P1.03 Workshop page | set list | phone | 55:1989 | yes | 22 Dec: `#wpg-set`. When who can apply is only picked people: "This one is for the 24 people the organisers picked. You’re not on the list." and "Open to a set list" |
| P1.03 Workshop page | not eligible | phone | 55:2088 | yes | 17 Dec: `#wpg-chosen-phone`. A general note ("Only the people the organisers chose can apply."); saying which rule the profile misses waits for the audience rules to explain themselves |
| P1.03 Workshop page | closed | phone | 55:2187 | yes | 17 Dec: `#wpg-closed-phone` |
| P1.03 Workshop page | applied | phone | 55:2279 | yes | 21 Dec: `#wpg-applied-phone`. "Applied Fri 4 Dec" with See status; no promised answer date (the app stores none) |
| P1.03 Workshop page | accepted | phone | 55:2373 | yes | 22 Dec: `#wpg-accepted`. Once the answer is sent: "You’re in. Session 1 is tomorrow at 14:00" (the next session from today) and Open ticket |
| P1.03 Workshop page | full, waiting list | phone | 55:2467 | yes | 21 Dec: `#wpg-seatsfull-phone`. The numbers show only when the organisers show the seats |
| P1.03 Workshop page | past | phone | 55:2561 | yes | 17 Dec: `#wpg-past-phone`. "Took place 8 to 13 Dec"; the attended count joins with check-in |
| P1.03 Workshop page | past, with its pictures | phone, pc | 935:158850, 935:158942 (ar) / 935:159034 | yes | 23 Dec (you): `#wpg-pastpictures`. The four newest on phone, six on PC; All 42 opens the album over the page (`/w/<name>/pictures`), with a way back |
| P1.03 Workshop page | public competition, no account | phone | 55:2710 | | competitions and team registration aren't built yet (phase of competitions); a visitor already opens any workshop anyone can see, and Apply asks to sign in |
| P1.03 Workshop page | long text | phone | 55:2767 | yes | 17 Dec: `#wpg-long-phone`. The description shows under the room |
| P1.03 Workshop page | loading | phone, pc | 55:2861 / 138:104242 | yes | 17 Dec: `#wpg-loading` |
| P1.03 Workshop page | offline | phone | 55:2908 | yes | 22 Dec: `#wpg-offline`. Each page opened is kept on the device per account; offline it shows with the note and Apply waits |
| P1.03 Workshop page | no picture, version 1 | phone | 74:7383 | yes | 17 Dec: `#wpg-nopicture`: a workshop without a picture |
| P1.03 Workshop page | no picture, version 2 | phone | 74:7440 | | |
| P1.03 Workshop page | error | phone, pc | 138:104035 / 138:104469 | yes | 17 Dec: `#wpg-error` |
| P1.03 Workshop page | not found | phone | 138:104138 | yes | 17 Dec: `#wpg-gone-phone`. A draft, or a workshop not for this reader, also reads "not here", so a link never tells that something hidden exists |
| P1.04 Apply | full | phone, pc | 56:2224 / 140:8864 | yes | 21 Dec: `#ap-full`, `#ap-full-phone`. Answers stay when going back and opening again, until the app closes |
| P1.04 Apply | one tap | phone | 56:2183 | yes | 21 Dec: `#ap-onetap-phone`. Every day in full ("Tue 8 Dec, Thu 10 Dec and Sun 13 Dec"); the line under the title says organisers read every application |
| P1.04 Apply | error | phone, pc | 56:2289 / 140:9360 | yes | 21 Dec: `#ap-error` |
| P1.04 Apply | uploading | phone | 56:2365 | yes | 21 Dec: `#ap-uploading-phone` shows Send waiting (the moving bar is the P1.24 row, `#up-all`). Not yet tried with a real file |
| P1.04 Apply | sending | phone, pc | 56:2433 / 140:9107 | yes | 21 Dec: `#ap-sending` |
| P1.04 Apply | sent | phone | 140:8657 | yes | 21 Dec: `#ap-sent`. No promised answer date. See my application opens P1.05 |
| P1.04 Apply | offline | phone | 140:8723 | yes | 21 Dec: `#ap-offline-phone` |
| P1.04 Apply | closed meanwhile | phone | 140:8794 | yes | 21 Dec: `#ap-closed-phone` |
| P1.05 Application status | full | phone, pc | 56:2500 / 453:33172 | yes | 21 Dec: `#st-full`, `#st-full-phone`. No "By Mon 7 Dec" (no answer date is stored). Opens from See status and See my application |
| P1.05 Application status | accepted | phone, pc | 56:2539 / 453:33393 | yes | 21 Dec: `#st-accepted`. Shows only once the organisers send the answers (P2). Open ticket joins with P1.07 |
| P1.05 Application status | waiting list | phone, pc | 56:2578 / 453:33614 | yes | 21 Dec: `#st-waiting`. The 12-hour offer isn't promised until it exists (P2) |
| P1.05 Application status | accepted, with their group and team | phone, pc | 1249:101459 / 1249:101515; ar 1249:101487 (new 26 Dec) | yes | 26 Dec: `#st-group`. Group and room, who teaches it, team and mentor (vision 7.3). Nothing before the answer is sent |
| P1.05 Application status | declined | phone, pc | 56:2617 / 453:33835 | yes | 21 Dec: `#st-declined`. "24 seats for 61 applications…" joins with the review of applications (P2) |
| P1.05 Application status | withdraw | phone, pc | 138:104682 / 453:34716 | yes | 21 Dec: `#st-withdrawing`, `#st-withdrawingfailed` |
| P1.05 Application status | withdrawn | phone, pc | 138:104721 / 453:34950 | yes | 21 Dec: `#st-withdrawn` |
| P1.05 Application status | loading | phone, pc | 138:104764 / 453:35172 | yes | 21 Dec: `#st-loading`; an error state too, `#st-error` |
| P1.05 Application status | offline | phone, pc | 138:104819 / 453:35400 | yes | 21 Dec: `#st-offline`. The status seen before going offline; not kept once the app closes |
| P1.06 My tickets | full | phone, pc | 56:2656 / 453:71242 | yes | 21 Dec: `#tickets-full`. From Me. Past rows show the last day; "Checked in 2 of 2" comes with check-in |
| P1.06 My tickets | empty | phone, pc | 56:2708 / 453:71713 | yes | 21 Dec: `#tickets-empty`. The button says See this week’s workshops |
| P1.06 My tickets | loading | phone, pc | 138:104865 / 453:73582 | yes | 21 Dec: `#tickets-loading` |
| P1.06 My tickets | offline | phone, pc | 138:104937 / 453:74052 | yes | 21 Dec: `#tickets-offline`. The list is kept on the device |
| P1.06 My tickets | error | phone, pc | 138:104995 / 453:74529 | yes | 21 Dec: `#tickets-error`, only when the device keeps none |
| P1.07 Ticket | full | phone, pc | 377:103089 / 453:80554 | yes | 21 Dec: `#ticket-full`. The member card’s code (R21) |
| P1.07 Ticket | with their group and team | phone, pc | 1249:101548 / 1249:101588; ar 1249:101568 (new 26 Dec) | yes | 26 Dec: `#ticket-group`. The group's own day, time and room replace the workshop's. The Arabic frames' trace now joins its vias in Figma, as the app already drew it |
| P1.07 Ticket | code open | phone, pc | 377:103380 / 453:81261 | yes | 21 Dec: `#ticket-open`. Brightness needs the Android app |
| P1.07 Ticket | offline | phone, pc | 377:103673 / 453:81967 | yes | 21 Dec: `#ticket-offline` |
| P1.07 Ticket | checked in | phone, pc | 377:103972 / 453:82679 | yes | 21 Dec: `#ticket-checked`. Shows for real with check-in (phase 2) |
| P1.07 Ticket | loading | phone, pc | 377:104267 / 453:83389 | yes | 21 Dec: `#ticket-loading` |
| P1.10 Manage | loading | phone | 140:9625 | yes | 22 Dec: `#manage-loading` |
| P1.10 Manage | nothing for you | phone | 140:9749 | yes | 22 Dec: `#manage-nothing`. Shows for those whose powers make workshops (Workshop management or Media) |
| P1.10 Manage | error | phone | 140:9850 | yes | 22 Dec: `#manage-error`. Try again reads it again |
| P1.10 Manage | offline | phone | 140:9960 | yes | 22 Dec: `#manage-offline`. The last copy is kept on the device per account |
| P1.10 Manage | full, coming up and in preparation | phone | 57:3214 | yes | 22 Dec: `#manage-full`. Coming up: the next 7 days' sessions of the workshops you work on, with how many applied while applications are open, accepted after. In preparation: tickets sent to you, then your drafts; a row opens the editor (a ticket at its part). A session opens the workshop page |
| P1.11 New workshop | full | phone, pc | 457:30056 / 57:3323 | yes | 16 Dec: `#nw-full`. French slips fixed in Figma first (Create draft and two errors were English). Name taken is D-409 beside the field |
| P1.11 New workshop | creating | phone, pc | 457:30724 / 140:10066 | yes | 16 Dec: `#nw-creating`. French slips fixed in Figma first (Create draft and two errors were English). Name taken is D-409 beside the field |
| P1.11 New workshop | error, no name | phone, pc | 457:30893 / 140:10186 | yes | 16 Dec: `#nw-noname`. French slips fixed in Figma first (Create draft and two errors were English). Name taken is D-409 beside the field |
| P1.11 New workshop | error, name taken | phone, pc | 457:31068 / 140:10312 | yes | 16 Dec: `#nw-taken`. French slips fixed in Figma first (Create draft and two errors were English). Name taken is D-409 beside the field |
| P1.11 New workshop | error, not created | phone, pc | 457:31243 / 140:10438 | yes | 16 Dec: `#nw-error`. French slips fixed in Figma first (Create draft and two errors were English). Name taken is D-409 beside the field |
| P1.12 Workshop editor | full | phone, pc | 57:3634 / 57:3436 | yes | 16 Dec: `#we-full`. Opens after Create draft and from a draft's row. Parts filled get a check, missing a cross with "Missing" (sent as a ticket by hand, 21 Dec). Seen by: workshops power, media team. Only Basics opens until the other parts are built; Preview, Publish and Add a part wait for P1.23 |
| P1.12 Workshop editor | loading | phone, pc | 140:11428 / 140:10562 | yes | 16 Dec: `#we-loading`. Opens after Create draft and from a draft's row. Parts filled get a check, missing a cross with "Missing" (sent as a ticket by hand, 21 Dec). Seen by: workshops power, media team. Only Basics opens until the other parts are built; Preview, Publish and Add a part wait for P1.23 |
| P1.12 Workshop editor | error, not saved | pc | 140:11018 | yes | 16 Dec: `#we-notsaved`. Opens after Create draft and from a draft's row. Parts filled get a check, missing a cross with "Missing" (sent as a ticket by hand, 21 Dec). Seen by: workshops power, media team. Only Basics opens until the other parts are built; Preview, Publish and Add a part wait for P1.23 |
| P1.12 Workshop editor | all parts filled | pc | 140:11226 | yes | 16 Dec: `#we-allfilled`. Opens after Create draft and from a draft's row. Parts filled get a check, missing a cross with "Missing" (sent as a ticket by hand, 21 Dec). Seen by: workshops power, media team. Only Basics opens until the other parts are built; Preview, Publish and Add a part wait for P1.23 |
| P1.12 Workshop editor | error | phone | 140:11550 | yes | 16 Dec: `#we-error-phone`. Opens after Create draft and from a draft's row. Parts filled get a check, missing a cross with "Missing" (sent as a ticket by hand, 21 Dec). Seen by: workshops power, media team. Only Basics opens until the other parts are built; Preview, Publish and Add a part wait for P1.23 |
| P1.12 Workshop editor | more menu, delete the draft | phone, pc | 831:877 / 830:696 | yes | 21 Dec, redone (abdallah: the red button did not follow our rules): `#we-more`. Drafts only. The ⋯ at the top holds Delete the draft; no confirm, Undo in the list instead |
| P1.12 Workshop editor | posted: more menu, delete | phone, pc | 928:97758, 927:97750 / 928:97529, 927:97518 | yes | 23 Dec (you): `#we-postedmore`, `#we-posteddelete`, Arabic sheet on phone. It asks only when people applied or it has pictures; then Undo in the list |
| P1.12 Workshop editor | missing parts, Send as a ticket | phone, pc | 840:2588 / 840:1607 | yes | 21 Dec: `#we-tickets`. Under each missing part; once sent it names who has it and since when. Send all tickets shows when two or more parts have nobody |
| P1.12 Workshop editor | ticket: choose who | phone, pc | 840:2684 / 840:1833 | yes | 21 Dec: `#we-ticketpick`. Nobody ticked at opening; Send waits for one |
| P1.12 Workshop editor | ticket: sent | phone, pc | 840:2812 / 840:2091 | yes | 21 Dec: `#we-ticketsent`. Change who, Send again. 23 Dec (you): Send to someone else here too (to draw) |
| P1.12 Workshop editor | ticket: send all | pc | 840:2338 | yes | 21 Dec: `#we-ticketall` |
| P1.12 Workshop editor | ticket: not sent | pc | 852:257912 | yes | 21 Dec: `#we-ticketfailed`. Same red line as Publish; drawn 22 Dec |
| P1.12 Workshop editor | ticket: send to someone else | phone, pc | 903:154784 / 903:154262 | yes | 23 Dec (you): `#we-ticketelse`. Anyone with an account, by name; the search is there from the start when nobody holds the power (`#we-ticketnobody`, not looked at) |
| P1.12 Workshop editor | ticket: someone else picked | phone, pc | 903:154918 / 903:154526 | yes | 23 Dec (you): `#we-ticketadded`, Arabic on phone. The ticket gives them this part of this workshop only |
| P1.13 Basics | full | phone, pc | 58:3594 / 453:4939 | yes | 16 Dec: `#wb-full`. Boxes grow with their text; summary over 90 is an error under it; name taken is D-409. Artwork is its own part (23 Dec) |
| P1.13 Basics | saving | phone, pc | 140:11650 / 453:5963 | yes | 16 Dec: `#wb-saving`. Boxes grow with their text; summary over 90 is an error under it; name taken is D-409. Artwork is its own part (23 Dec) |
| P1.13 Basics | saved | phone, pc | 140:11698 / 453:6221 | yes | 16 Dec: `#wb-saved`. Boxes grow with their text; summary over 90 is an error under it; name taken is D-409. Artwork is its own part (23 Dec) |
| P1.13 Basics | error, not saved | phone, pc | 140:11748 / 453:6481 | yes | 16 Dec: `#wb-notsaved`. Boxes grow with their text; summary over 90 is an error under it; name taken is D-409. Artwork is its own part (23 Dec) |
| P1.13 Artwork | full | phone, pc | 931:98544 / 931:98278 | yes | 23 Dec: `#wk-full`; ar 933:98553 / 933:98649. Drawn in Figma first |
| P1.13 Artwork | empty | phone, pc | 931:97935 / 931:97708 | yes | 23 Dec: `#wk-empty`. The part's row says Missing in the app; Figma's row still shows Filled in the frames without a picture |
| P1.13 Artwork | uploading | phone, pc | 931:98220 / 931:97991 | yes | 23 Dec: `#wk-uploading`; `#wk-changing` over a picture: 1329:154084 / 1329:153150 |
| P1.13 Artwork | stopped, wrong type | phone, pc | 931:98872, 931:99166 / 931:98639, 931:98934 | yes | 23 Dec: `#wk-stopped`, `#wk-wrong`, `#wk-big`, `#wk-refused` |
| P1.13 Artwork | removed | phone, pc | 931:99458 / 931:99227 | yes | 23 Dec: `#wk-removed`, `#wk-notremoved`; not removed 1329:154149 / 1329:153386; offline and for whoever can't change it: `#wk-offline`, `#wk-readonly`, 1329:154212, 1329:154274 / 1329:153620, 1329:153853 |
| P1.13 Basics | offline | phone, pc | 140:11800 / 453:6743 | yes | 22 Dec: `#wb-offline`. The note, Save waits; what was typed saves by itself when the connection is back |
| P1.14 Audience | full | phone, pc | 57:3724 / 453:198 | yes | 16 Dec (`#wa-full`, `-phone`, `-ar`): the P0.43 editor in the workshop editor's pane (a page of its own on a phone, with its back arrow); under the conditions a raised box "161 people can see it, 118 can apply, Counted now from profile answers", counted again as the rule changes once every condition has its answer; Save (`save_workshop_audience`), then the list's Audience line follows. Figma redrawn first (all 36 P1.14 frames): its older stacked form ("Base", a select per line) became the P0.43 editor, so one editor serves both |
| P1.14 Audience | nobody matches | phone, pc | 140:11853 / 453:1535 | yes | 16 Dec (`#wa-nobody`): "Nobody can see it" and why, in the box |
| P1.14 Audience | saving | phone, pc | 140:11944 / 453:1816 | yes | 16 Dec (`#wa-saving`): Save busy |
| P1.14 Audience | error, not saved | phone, pc | 140:12037 / 453:2099 | yes | 16 Dec (`#wa-notsaved`): Basics' message, "Your changes didn't save. They're still here. Try again. Error D-500" |
| P1.15 Sessions and rooms | full | phone, pc | 58:3642 / 453:10131 | yes | 22 Dec: `#ws-full`. Built to the 16 Dec redraw: Split into groups under the sessions (groups live here, 758:1157) |
| P1.15 Sessions and rooms | empty | phone, pc | 140:12148 / 453:10646 | yes | 22 Dec: `#ws-empty` |
| P1.15 Sessions and rooms | delete session | phone, pc | 140:12209 / 453:10900 | yes | 22 Dec: `#ws-delete`. "The 23 accepted people get a note in Inbox" joins with Inbox (P2.14) |
| P1.15 Sessions and rooms | saving | phone, pc | 140:12237 / 453:11160 | yes | 22 Dec: `#ws-saving` |
| P1.15 Sessions and rooms | error, not saved | phone, pc | 140:12289 / 453:11409 | yes | 22 Dec: `#ws-notsaved` |
| P1.15 Session editor | full | phone, pc | 58:3692 / 453:10378 | yes | 22 Dec: `#wse-full`. The room is typed (759:4689); "Add a part" isn't yet; its text and files are, in the rows below. 26 Dec, Figma: Date, Start and End two by two on phone in the 20 phone frames, as the app does (the date was cut), and the back arrow of the 8 Arabic PC frames above the parts, pointing right. The formatted text pattern (406:34859) has a code tool |
| P1.15 Session editor | room taken | phone, pc | 140:12345 / 453:11662 | yes | 22 Dec: `#wse-taken` |
| P1.15 Session editor | end before start | phone, pc | 140:12413 / 453:11936 | yes | 22 Dec: `#wse-endbefore` |
| P1.15 Session editor | last day | pc | 829:515 | yes | 17 Dec: `#wse-full`. Last day after Date, Start, End; its own calendar with the first day faint; picking the first day again makes it one day. Over several days the end time is on the last day, so it may be before the start. Phone puts the four boxes two by two (drawn 30 Dec in the eight phone frames of the editor, 58:3692 and on). 30 Dec, Figma and app: on PC the days are wider than the hours and Arabic goes two by two, since a date in Arabic was cut (23 frames, Last day in each) |
| P1.15 Session editor | saving | phone, pc | 140:12481 / 453:12210 | yes | 22 Dec: `#wse-saving` |
| P1.16 Date and time | A sheet with calendar | phone, pc | 58:3756 / 453:20620 | yes | 22 Dec: replaced by the clock of 16 Dec (756:203); the day has its own calendar (829:515) |
| P1.16 Date and time | B dial with the start shown faint | phone, pc | 58:3867 / 453:20923 | yes | 22 Dec: `#wdt-full`. The 16 Dec clock, 24 hours, start faint |
| P1.16 Date and time | A end before start | phone, pc | 140:12545 / 453:21159 | yes | 22 Dec: `#wdt-endbefore`, on the clock |
| P1.17 Groups | full | phone, pc | 58:3915 / 453:24024 | yes | 22 Dec: `#ws-groups`. Groups live in Sessions and rooms since the 16 Dec redraw (758:1157) |
| P1.17 Groups | delete group | phone, pc | 140:12663 / 453:24940 | yes | 22 Dec: `#ws-groupdelete`. Its own times go with it; the note to its people joins with Inbox (P2.14) |
| P1.17 Groups | saving | phone, pc | 140:12690 / 453:25182 | yes | 22 Dec: saves with the sessions: `#ws-saving` |
| P1.17 Groups | error, not saved | phone, pc | 140:12730 / 453:25413 | yes | 22 Dec: saves with the sessions: `#ws-notsaved` |
| P1.15 Sessions and rooms | with groups (16 Dec redraw) | pc | 758:1157 | yes | 16 Dec: `#ws-groups` (pc, phone, ar). Phone 1327:209100, Arabic phone 1327:209172 and PC 1327:209244 drawn on 30 Dec |
| P1.15 Session editor | no text, no files | phone, pc | 1238:58375 / 1238:60415 | yes | 26 Dec: `#wse-text` |
| P1.15 Session editor | text and files | phone, pc | 1238:58488 / 1238:60682 | yes | 26 Dec: `#wse-full` |
| P1.15 Session editor | bold | phone, pc | 1238:58634 / 1238:60982 | yes | 26 Dec: `#wse-bold` |
| P1.15 Session editor | a link in the text | phone, pc | 1238:58780 / 1238:61282 | yes | 26 Dec: `#wse-link` |
| P1.15 Session editor | a file being sent | phone, pc | 1238:58933 / 1238:61589 | yes | 26 Dec: `#wse-sending` |
| P1.15 Session editor | a file not sent | phone, pc | 1238:59085 / 1238:61895 | yes | 26 Dec: `#wse-notsent` |
| P1.15 Session editor | a file too big | phone, pc | 1238:59243 / 1238:62207 | yes | 26 Dec: `#wse-toobig` |
| Formatted text | lists, a table and a picture | phone | 406:34860 | yes | 26 Dec: `#rt-lists` |
| Formatted text | add a picture | phone | 406:34933 | partly | 26 Dec: `#rt-addpicture`. From Media waits for its picker, which isn't drawn |
| Formatted text | a GIF in the text | phone | 406:35007 | yes | 26 Dec: `#rt-gif` |
| Formatted text | add a table | phone | 406:35056 | yes | 26 Dec: `#rt-addtable` |
| Formatted text | editing a table | phone | 406:35118 | yes | 26 Dec: `#rt-table`. While somebody writes there is an empty line under the table: without it nothing could be written after it |
| Formatted text | a link | phone | 406:35186 | yes | 26 Dec: `#rt-link` |
| Formatted text | picture not read | phone | 406:35236 | yes | 26 Dec: `#rt-notread` |
| P3.01 Learning space | a task due; reopened; no tasks; all handed in; my team; I mentor; error; offline; loading; no sessions; long text | phone, pc | 94:2063 | yes | 29 Dec: `#learn-full`, `-reopened`, `-nosessions`, `-allin`, `-overdue`, `-runs`, `-mentorspace`, `-error`, `-offline`, `-loading`, `-long`; compared side by side, English every state, Arabic main and sheets |
| P3.02 Task and hand-in | to do; files put together; sending, stopped, too big; asking, handing in, not handed in; add, a link; handed in, late, done, closed, overdue, reopened; offline, loading, error; a team's | phone, pc | 94:2643 | yes | 29 Dec: `#learn-task…`; compared side by side, English every state, Arabic main and sheets |
| P3.03 My team, for a participant | the job, its files and tasks; no job yet; loading; error; offline | phone, pc | 99:2356 | yes | 29 Dec: `#learn-team…`; compared side by side, English every state, Arabic main and sheets |
| P3.04 Tasks | full; none; loading; error; offline; ⋯; changing the order, not saved | phone, pc | 96:2025 / 96:2099 | yes | 29 Dec: `#wtasks-full`, `-empty`, `-loading`, `-error`, `-offline`, `-menu`, `-order`, `-notordered`; compared side by side, English every state, Arabic main and sheets |
| P3.04 A task's editor | new; for groups, teams, people; closed; no title; saving, not saved; delete; loading, error, offline | phone, pc | 96:2025 | yes | 29 Dec: `#wtasks-edit`, `-new`, `-newteams`, `-groups`, `-nogroups`, `-people`, `-addpeople`, `-closed`, `-notitle`, `-saving`, `-notsaved`, `-delete`, `-editloading`, `-editerror`, `-editoffline`; compared side by side, English every state, Arabic main and sheets |
| P3.05 Hand-ins | to check, done, missing; of teams; nothing yet; nothing left; loading; error; closed; ⋯; close now; selecting | phone, pc | 92:968 | yes | 29 Dec: `#hands-full`, `-done`, `-missing`, `-teams`, `-empty`, `-checked`, `-loading`, `-error`, `-closed`, `-menu`, `-close`, `-select`; compared side by side, English every state, Arabic main and sheets |
| P3.05 One hand-in, and reopening | one, late, done, not in; saving, not saved; a file that won't open; offline; reopen for one, everyone, some, not saved | phone, pc | 92:968 | yes | 29 Dec: `#hands-one`, `-late`, `-comment`, `-saving`, `-notdone`, `-onedone`, `-notin`, `-notopened`, `-offline`, `-reopen`, `-reopenall`, `-reopensome`, `-reopennotsaved`; compared side by side, English every state, Arabic main and sheets |
| P3.06 My team, for its mentor | the team, their tasks, people, sign-off and its Undo; no team, no job; a person; the job's editor; loading, error, offline | phone, pc | 99:2178 | yes | 29 Dec: `#learn-mentor…`, `-person…`, `-job…`, `-checkone`, `-checkdone`; compared side by side, English every state, Arabic main and sheets |
| P3.04 A task's editor | add people | phone, pc | 1322:165589, AR 1322:165705 / 1322:165821, AR 1322:165945 | yes | `#wtasks-addpeople`; drawn on 30 Dec from the app, with the text toolbar over Instructions (122 frames, P3.06's job too) and a cross on the GitHub link |
| P3.06 My group | a group's tasks, people and sign-off | phone, pc | 1322:164993, AR 1322:165083 / 1322:165173, AR 1322:165381 | yes | 29 Dec: `#learn-mentorgroup`; compared side by side, English every state, Arabic main and sheets |
| P3.07 Session | full, before it starts, loading, error, offline; formatted text | phone, pc | 99:2356 / 1238:65035, 1238:65161 | yes | 29 Dec: `#learn-session`, `-sessionempty`, `-sessionloading`, `-sessionerror`, `-sessionoffline`, `#rt-read`; compared side by side, English every state, Arabic main and sheets |
| P3.01 to P3.07 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address of the phase in French, PC and phone: the job's title keeps its room beside its buttons |
| P3.01 to P3.07 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address photographed, PC and phone; learning space, hand-ins and tasks looked at: nothing to fix |
| P1.15 Session editor | typing a room | pc | 759:4689 | yes | 16 Dec: `#wse-room` |
| P1.16 Date and time | clock, end with start faint | phone, pc | 756:203 / 861:95964 | yes | 16 Dec: `#wdt-full`; PC drawn 22 Dec |
| P1.17 Group editor | same times / own times | pc | 758:868 | yes | 16 Dec: `#ws-group`, `#ws-groupown`; instructor per group waits for P2.13 |
| P1.17 Group session | own time and room | pc | 792:461 | yes | 16 Dec: `#ws-groupsession` |
| P1.18 Seats and closing | full | phone, pc | 58:3954 / 453:27772 | yes | 16 Dec: `#wsc-full`. Seats, shown publicly or not, and the five ways applications close (vision 7.5: "When the last session starts" replaced "Never (drop-in)" in Figma first). The chosen "On a date" opens the closing time sheet (796:586), "A set time before session 1" the hours sheet (796:739). "Fewer than accepted" is checked once applications exist (P1.25) |
| P1.18 Seats and closing | error, no seats | phone, pc | 140:12774 / 453:28792 | yes | 16 Dec: `#wsc-noseats`. Seats, shown publicly or not, and the five ways applications close (vision 7.5: "When the last session starts" replaced "Never (drop-in)" in Figma first). The chosen "On a date" opens the closing time sheet (796:586), "A set time before session 1" the hours sheet (796:739). "Fewer than accepted" is checked once applications exist (P1.25) |
| P1.18 Seats and closing | more accepted than seats (a note since 16 Dec) | phone, pc | 140:12841 / 453:29055 | yes | 16 Dec: `#wsc-more`. Seats, shown publicly or not, and the five ways applications close (vision 7.5: "When the last session starts" replaced "Never (drop-in)" in Figma first). The chosen "On a date" opens the closing time sheet (796:586), "A set time before session 1" the hours sheet (796:739). "Fewer than accepted" is checked once applications exist (P1.25) |
| P1.18 Seats and closing | saving | phone, pc | 140:12908 / 453:29318 | yes | 16 Dec: `#wsc-saving`. Seats, shown publicly or not, and the five ways applications close (vision 7.5: "When the last session starts" replaced "Never (drop-in)" in Figma first). The chosen "On a date" opens the closing time sheet (796:586), "A set time before session 1" the hours sheet (796:739). "Fewer than accepted" is checked once applications exist (P1.25) |
| P1.18 Seats and closing | error, not saved | phone, pc | 140:12969 / 453:29575 | yes | 16 Dec: `#wsc-notsaved`. Seats, shown publicly or not, and the five ways applications close (vision 7.5: "When the last session starts" replaced "Never (drop-in)" in Figma first). The chosen "On a date" opens the closing time sheet (796:586), "A set time before session 1" the hours sheet (796:739). "Fewer than accepted" is checked once applications exist (P1.25) |
| P1.18 Seats and closing | closing date and time | phone | 796:586 | yes | 16 Dec: `#wsc-date`, the P1.16 sheet with one time |
| P1.18 Seats and closing | hours before session 1 | phone | 796:739 | yes | 16 Dec: `#wsc-hours` |
| P1.19 Form builder | full | phone, pc | 457:33504 / 59:3762 | yes | 16 Dec: `#wf-full`, `#wf-full-phone`, `#wf-full-ar-phone`. The questions drag to reorder (the drag list is now shared with Profile questions); More shows Move to…, Duplicate, Required, Delete beside on PC; every change saves the whole form. The lock on each row was hidden in Figma first (it was on every row, so it said nothing). 24 Dec: the panel closes from an X in its corner and with Esc, drawn and compared. |
| P1.19 Form builder | no questions | phone, pc | 457:34636 / 140:13034 | yes | 16 Dec: `#wf-none`. Turning it on keeps the questions for when it goes off. |
| P1.19 Form builder | delete question | phone, pc | 457:34820 / 140:13241 | yes | 16 Dec: `#wf-delete`. How many answered comes with applications (P1.25); until then "Nobody answered it yet." |
| P1.19 Form builder | error, not saved | phone, pc | 457:35114 / 140:13280 | yes | 16 Dec: `#wf-notsaved`. The changes stay; the next change sends them again. |
| P1.19 Form builder | a question's menu (16 Dec) | phone | 806:644 | yes | 16 Dec: `#wf-menu-phone`. Drawn in Figma first: the PC panel's four rows in a sheet, titled with the question. |
| P1.20 Question editor | full | pc | 59:3961 | yes | 17 Dec: `#wf-qfile` against 816:501 (the three-language redraw of this frame). Every question's words in English, French and Arabic (abdallah, 16 Dec; Figma redrawn 17 Dec: 816:501, 816:1435, 817:928, 817:1311, 817:1725), the 16 types beside, Save writes the question into the form and saves it whole; Delete question asks in the builder |
| P1.20 Question editor | paragraph question | phone | 85:9333 | yes | 17 Dec: `#wf-qparagraph-phone`, with the six word fields of 817:1725; Auto-flag left out on a paragraph (only kinds with set answers can name one), "Flag answers that look machine-written" on |
| P1.20 Question editor | error, no question | pc | 140:13482 | yes | 17 Dec: `#wf-qnoquestion`, under Question (English) |
| P1.20 Question editor | error, no file types | pc | 140:13741 | yes | 17 Dec: `#wf-qnotypes`; Formats picks several (the Select learnt to) |
| P1.20 Question editor | saved | pc | 140:13998 | yes | 17 Dec: `#wf-qsaved` |
| P1.20 Question editor | error, not saved | pc | 140:14253 | yes | 17 Dec: `#wf-qnotsaved`, the form's save error |
| P1.20 Question editor | a picture or GIF | pc | 1035:178028 | yes | 24 Dec: `#wf-qpicture`, `-ar`, `-fr`, `-day`, `-phone`; compared. Redrawn with the caption in three languages (was 406:67175) |
| P1.20 Question editor | picture: none yet, uploading, stopped, none chosen | pc | 1035:178235, 1035:178442, 1035:178654, 1035:178868 | yes | 24 Dec: `#wf-qpicturenone`, `#wf-qpictureuploading`, `#wf-qpicturestopped`, `#wf-qpicturemissing`; drawn 24 Dec; compared |
| P1.20 Question editor | picture too big, not a picture | pc | not drawn | yes | 24 Dec: `#wf-qpicturebig` (F-413), `#wf-qpicturewrong` (F-415); the same row with other words |
| P1.20 Question editor | one choice, auto-flag (17 Dec) | pc | 816:1435 | yes | 17 Dec: `#wf-qchoice`. Choices side by side in three languages; each keeps a value, so renaming a choice keeps the rule and earlier answers |
| P1.20 Question editor | linear scale (17 Dec) | pc | 817:928 | yes | 17 Dec: `#wf-qscale` |
| P1.20 Question editor | grid (17 Dec) | pc | 817:1311 | yes | 17 Dec: `#wf-qgrid`; a grid needs a row and a column |
| P1.20 Question editor | paragraph (17 Dec) | pc | 817:1725 | yes | 17 Dec: `#wf-qparagraph` |
| P1.19 Form builder | questions missing a language (17 Dec) | pc | 818:203 | yes | 17 Dec: `#wf-languages`: the note above the list, "English only" at the end of their captions |
| P1.21 Form preview | full | phone, pc | 59:4183 / 453:40340 | yes | 17 Dec: `#wf-preview`, `#wf-preview-phone`. Preview as applicant opens it from the builder; Back to the builder (the bar on a phone) and the arrow go back. The questions are a shared part P1.04 Apply will reuse |
| P1.21 Form preview | long text | phone, pc | 140:14510 / 453:41294 | yes | 17 Dec: a long question wraps across the column; Figma's PC frame wraps it in a narrow strip, a drawing slip not followed |
| P1.21 Form preview | with a picture | phone, pc | 406:67443 / 453:42234 | yes | 24 Dec: `#wf-previewpic`, `-phone`, `-ar-phone`; compared. The whole picture at its own shape, 480 high at most; Figma changed from the 190 high cut (24 Dec) |
| P1.21 Form preview | every type (17 Dec) | pc | 823:1082 | yes | 17 Dec: `#wf-previewall`. Drawn first: only four types were drawn from the applicant's side. Date and time open the P1.16 sheet with one time (a date-only and a time-only sheet are to draw with P1.04). Choose a file shows the picked file's name and size; nothing is uploaded in a preview |
| P1.22 Workshop management | full | phone, pc | 59:4226 / 453:43182 | yes | 16 Dec: `#wm-full`. Redrawn in Figma first (16 Dec): "In preparation" became Workshop management with New workshop and the drafts (a row names the missing part when only one is left); 21 Dec: the preparation tickets, under "Tickets for you" (was "for the media team": they go to people, not teams) |
| P1.22 Workshop management | empty | phone, pc | 59:4266 / 453:43419 | yes | 16 Dec: `#wm-empty`. New copy: Nothing in preparation |
| P1.22 Workshop management | loading | phone, pc | 140:14552 / 453:44366 | yes | 16 Dec: `#wm-loading`. Ticket subtitle removed in Figma |
| P1.22 Workshop management | error | phone, pc | 140:14612 / 453:44619 | yes | 16 Dec: `#wm-error`. "Your tickets didn’t load" became "Workshop management didn’t load" in Figma |
| P1.22 Workshop management | draft deleted, undo | phone, pc | 838:1282 / 838:1316 | yes | 21 Dec: `#wm-deleted`, `#wm-deletefailed`. 6 seconds; the database deletes the draft when they are over |
| P1.22 Workshop management | a draft's tickets | phone, pc | 904:96777 / 904:96584 | yes | 23 Dec (you): `#wm-tickets`. Send tickets is in the ⋯ of each draft with parts missing |
| P1.22 Workshop management | published workshops, Archive | phone, pc | 59:4226 / 453:43182 | yes | 23 Dec (you): `#wm-full`, `#wm-archived`, `#wm-archivefailed`. Published after In preparation; Archive in a done workshop's ⋯; New workshop no longer shrinks on a long phone list |
| P1.22 Workshop management | the archive | phone, pc | 913:96861 / 913:97077 | yes | 23 Dec (you): `#wm-archive`, `#wm-archiveempty`, Arabic on phone (913:96969). Drawn; Frostlight with a note and its Undo since 30 Dec (1344:794697 and the four after it); French still to draw |
| P1.22 Workshop management | a workshop's options (⋯) | phone, pc | 935:99765, 935:99806, 935:99844 / 935:99873, 935:100064 | yes | 23 Dec (you): `#wm-options`, `#wm-optionsdraft`, `#wm-optionsarchive`, `#wm-hidden`; the same menu on its own page, `#we-overmore`. Replaces the loose words under each row. Show in Past, Archive or Bring back, Send tickets, Delete. Arabic, French and Frostlight of the open menu are still to draw |
| P1.23 Publish | missing info check | pc | 59:4298 | yes | 17 Dec: `#wp-missing`, `#wp-missing-ar-phone`. Publish under the editor's list (Preview beside it on PC, in the top bar on a phone, 57:3436 / 57:3634). Each missing part says what publishing without it means; with nothing missing, Publish publishes straight away |
| P1.23 Publish | published | phone | 59:4414 | yes | 17 Dec: `#wp-published-phone`. The address app.wameedh.tech/w/<name> (23 Dec: the app, not the website) is given at the first publish; Share opens the phone's share sheet, else copies. On PC the same column in the page, with the way back at the top: 1329:154334 |
| P1.23 Publish | publishing | pc | 140:14662 | yes | 17 Dec: `#wp-publishing` |
| P1.23 Publish | error, not published | pc | 140:14786 | yes | 17 Dec: `#wp-failed` |
| P1.24 Upload states | all states | phone, pc | 59:4444 / 453:47038 | yes | 17 Dec: `#up-all`, `#up-all-phone`. The row every uploader uses: uploading with its percent, saved with Remove, too large (F-413), wrong type (F-415), stopped with Retry (F-500). The form's file question refuses a file too large or of another type before sending. Workshop artwork, the question's picture and applicants' files upload once their server part is live (needs a server release, your yes) |

## Phase 2. Running workshops (Figma page 7:86)

Started 24 Dec. The other rows are listed when their screens start. French and Frostlight once at the end of the phase.

| Screen | State | Devices | Figma (phone / pc) | Built | Matched |
|---|---|---|---|---|---|
| P1.05 Application status | waiting, reviewed | phone, pc | reviewed: 1067:495178 / 1067:495234; fr 1067:495206 / 1067:495267 | yes | 24 Dec: `#st-*`: English and Arabic phone compared. The reviewed Arabic frames aren't drawn yet |
| P2.01 A workshop | full | phone, pc | 78:203 / 142:52871; ar 85:12589 / 143:7005 | yes | 24 Dec: `#managed-full`, `-phone`, `-ar-phone`; only the rows that exist: Applications, Results to send, Edit. 26 Dec: "Groups and instructors" with "2 groups, 3 instructors" |
| P2.01 A workshop | loading, not loaded, offline | phone, pc | 142:48324, 142:48423, 142:48508 | yes | 24 Dec: `#managed-loading`, `-error`, `-offline` |
| P2.01 A workshop | ended, nobody applied, may only edit | phone, pc | not drawn | yes | 24 Dec: `#managed-ended`, `-none`, `-editonly`; looked at |
| P2.02 Applications | full, empty, loading, not loaded, offline, long text | phone, pc | 78:320 / 78:508, 78:400 / 142:49058, 78:450 / 142:48845, 142:48589 / 142:49254, 142:48679, 142:48765; ar 85:12786 / 85:12994 | yes | 24 Dec: `#applications-full`, `-empty`, `-loading`, `-error`, `-offline`, `-long`; Arabic on phone. One ⋯, a + and one word for the other layout (abdallah, 24 Dec); Figma's PC top row redrawn 26 Dec (en, ar, fr, Frostlight) |
| P2.02 Applications | table and its filters | pc; filters on phone | 84:2753, 84:3015; ar 143:9193, 143:9622 | yes | 24 Dec: `#applications-table`, `-filter-phone`, `-filtered`; the Arabic table on PC not photographed |
| P2.02 Applications | Add someone: find, picked, note | phone, pc | 1067:493852, 1067:494048, 1067:494243, 1067:494295, 1067:494346 | yes | 24 Dec: `#applications-add`, `-addpicked`, `-addedone`; drawn 24 Dec; Arabic on phone drawn 30 Dec (1344:46072, 1344:46113), the main button on top in both languages as the app has it |
| P2.02 Applications | Add someone: found, the form, already there, added; nobody matches; view only | phone, pc | not drawn | yes | 24 Dec: `#applications-addfound`, `-addform`, `-addalready`, `-added`, `-nomatch`, `-tablenone`, `-readonly`; looked at |
| P2.02 Applications | Message for the people ticked, beside Email | pc | 84:2753, 143:9087, 143:9193, 143:9492, 471:270558 (drawn 26 Dec; the selection bar was under the window's edge there, now inside) | yes | `#applications-table`, `-several` |
| P2.02 Applications | "Free on" in an application | phone, pc | not drawn | yes | `#applications-full`; only for people with the power to see schedules |
| P2.03 An application | full, flagged, loading, not loaded, long answers | phone, pc | 78:736, 78:786, 142:49449, 142:49519, 142:49572; ar 81:1965 | yes | 24 Dec: `#applications-one`, `-flagged`, `-notes`, `-long`; 26 Dec: a sent file is pressed to save it, `-filenotopened` (its arrow added in 17 Figma frames) |
| P2.04 Deciding | several over the seats, decline, with a message, accepting, done, not saved | phone, pc | 78:874, 85:2929, 85:2966, 142:49615, 142:49715, 391:60266, 142:49817; ar 143:11539, 143:11623 | yes | 24 Dec: `#applications-several`, `-decline`, `-accepting`, `-done`, `-notsaved` |
| P2.05 Groups and teams | putting people in a group, a person's menu, teams, a team's sheet | pc; phone | 769:792203, 769:792389, 769:792595, 798:539; phone 83:11283, ar 85:13595 | yes | 24 Dec: `#groups-full`, `-menu`, `-teams`, `-team`; phone and Arabic phone. 26 Dec: "Groups and instructors", with who teaches each group under its name; French and Arabic say "encadrement" and "التأطير", as the workshop team does. Figma's phone frames (Teams without the boxed People and Teams, and Groups itself, which was never drawn) still to draw: Figma couldn't load IBM Plex on 24 Dec |
| P2.05 Groups and teams | nobody accepted yet, not saved, no teams | phone, pc | 142:49921, 142:50102, 142:50289 | yes | 24 Dec: `#groups-nobody`, `-notsaved`, `-noteams` |
| P2.05 Groups and teams | loading, not loaded, offline, moved (Undo), no place left, view only, long text, make teams, add a team, remove the teams | phone, pc | not drawn | yes | 24 Dec: `#groups-loading`, `-error`, `-offline`, `-moved`, `-leftout`, `-readonly`, `-long`, `-split`, `-newteam`, `-remove`; looked at |
| P2.05 Groups and teams | on a phone, as built | phone | 1251:45959, ar 1251:46050 | yes | drawn 26 Dec from the app |
| P2.06 Scanner | full, in, already in, not accepted, unknown code, saved offline, starting, blocked, no camera | phone, pc | 79:770, 79:804, 79:840, 79:876, 79:917, 79:955, 142:50338, 142:50372; pc 147:17841, 147:17979, 147:18117, 147:18257, 147:18397, 147:18542, 147:18684, 147:18826, 147:18966; ar 81:2373, 147:172787 | yes | 25 Dec: `#scan-*`. "Accepted list" and "Check in by hand" open the same page, so one button |
| P2.06 Scanner | which group, for a group, another group (drawn 25 Dec); not on the list, not sent, loading, not loaded, no session | phone, pc | 1141:137845, 1141:137811, 1141:137766, ar 1231:342184, 1231:340300, 1231:340336 (26 Dec); the others not drawn | yes | 26 Dec, Figma: the arrow on the group's line, and the camera's corners back in place in the 32 older Arabic frames, where mirroring had moved them |
| P2.07 Check in by hand | full, reason, no match, in, offline, more menu | phone, pc | 79:995, 79:1032, 142:50408, 142:50454, 142:50494; pc 142:53018, 147:17696; ar 81:2449, 143:7256, 143:13601 | yes | 25 Dec: `#hand-*` |
| P2.07 Check in by hand | before typing, looking, nobody accepted, loading, not loaded; Check-in's list of workshops | phone, pc | not drawn | yes | |
| P2.08 Attendance | full, waiting to sync, loading, before the session, not loaded | phone, pc | 79:1065, 79:1126, 142:50535, 142:50624, 142:50696; pc 142:53169; ar 81:2555, 143:7445 | yes | 25 Dec: `#attendance-*`. The sessions are plain words (rule 9.3) |
| P2.08 Attendance | during, menu, reason, view only, nobody, no session | phone, pc | not drawn | yes | |
| P2.09 Message | full, sending, sent, not sent, nobody, empty | phone, pc | 80:831, 142:50781, 142:50832, 142:50885, 142:50940, 142:50996; pc 142:53342; ar 81:2682, 143:7657 | yes | 25 Dec: `#message-*`. No Telegram until it exists |
| P2.09 Message | one person, some not told yet, view only, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P2.09 Message | the people selected in the applications | phone | 1252:46017, ar 1252:46038 | yes | `#message-picked` |
| P2.10 Reminders | full, sending, sent, not sent | phone, pc | 80:882, 142:51053, 142:51094, 142:51137; pc 142:53502; ar 81:3488, 143:7849 | yes | 25 Dec: `#reminders-*`. On a phone the times stand under the session, which Figma cuts |
| P2.10 Reminders | both off, view only, nobody expected, no session left, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P2.11 Reminder | full, answered, offline | phone, pc | 80:922, 142:51182, 142:51246; pc 453:275653, 453:276456, 453:276615; ar 81:3569, 453:276032 | yes | 25 Dec: `#reminder-*` |
| P2.11 Reminder | can't come, answer kept, not saved, too late, loading, not loaded | phone, pc | not drawn | yes | |
| P2.12 Who's coming | full, loading, nobody's answer yet, seat freed | phone, pc | 80:985, 142:51313, 142:51386, 142:51446; pc 142:53653; ar 81:3713, 143:8031 | yes | 25 Dec: `#coming-*`. "Let in" for everyone on the list |
| P2.12 Who's coming | the question before freeing, undo, nobody waiting, a seat free, letting in with its undo, let in, more than the seats, not freed, not let in, no session left, only looking, offline, not loaded | phone, pc | not drawn | yes | |
| P1.05 Application status | my seat freed | phone, pc | 1163:101565; pc 1163:101604 (new 25 Dec, English only) | yes | |
| P2.13 Workshop team | full, not found, remove, not saved | phone, pc | 457:37716, 457:38396, 457:38593, 457:38774; pc 80:1035, 142:51499, 142:51548, 142:51589; ar 457:38056, 85:13693 | yes | 25 Dec: `#wteam-*` |
| P2.13 Workshop team | someone's part and powers, own words, lead, powers not yours to give, nobody yet, view only, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P2.17 Activity | full, loading, nothing yet, not loaded | phone, pc | 80:1540; pc 142:53956, 142:52357, 142:52418, 142:52466; ar 81:4441, 143:8360 | yes | 25 Dec: `#activity-*` |
| P2.17 Activity | older ones, being read, not loaded, every kind of line, offline | phone, pc | not drawn | yes | |
| P2.18 Email people | full, sent, daily limit, sending, not sent, nobody picked, no subject | phone, pc | 85:3144, 85:3182, 85:3212, 142:52513, 142:52553, 142:52597, 142:52642; pc 85:3009; ar 85:14057, 85:13876; fr 471:278643 | yes | 25 Dec: `#email-*` |
| P2.18 Email people | by filter on PC, a file (going, there, too big, stopped), what was sent before, some refused, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P2.19 Results to send | accepted, waiting list, not accepted, own message, sending, sent, some not sent, over the limit | pc; phone main | 391:56228, 391:56723, 391:57200, 391:57677, 391:58174, 391:58668, 391:59167, 391:59668; phone 391:60170 | yes | 24 Dec: `#results-full`, `-waiting`, `-declined`, `-own`, `-sending`, `-sent`, `-failed`, `-limit`. Figma redrawn 24 Dec: the groups are words, no boxes, and the app's words in the three languages, both themes. Send stays in sight under a long list |
| P2.19 Results to send | a message | phone | 391:60228 | yes | 24 Dec: `#results-message-phone`, `-ar-phone` |
| P2.19 Results to send | loading, not loaded, empty, offline, not saved, not sent, preview, view only, results not held, the rest to send | phone, pc | not drawn | yes | 24 Dec: `#results-loading`, `-error`, `-empty`, `-offline`, `-notsaved`, `-notsent`, `-preview`, `-view`, `-nothold`, `-rest`; looked at, a few only on one size |

## Phase 4: Certificates

| Screen | State | Size | Figma | Built | Matched |
|---|---|---|---|---|---|
| P4.01 Certificate design | our own design, a text picked, a file uploaded, uploading, wrong kind, not A4, stopped | pc | 113:9895, 119:20557, 119:21084, 113:10356, 128:24410, 125:23429, 113:11616; ar 120:22144; fr 471:396579 | yes | 25 Dec: `#certdesign-*` |
| P4.01 Certificate design | main | phone | 145:41442 (ar) | yes | 25 Dec: `#certdesign-*` |
| P4.01 Certificate design | the standard one, view only, not saved, used by others too, nothing yet, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P4.10 Designs | the designs, a new one, uploading, uploaded, wrong kind, too big, not A4, failed | pc | 124:22427, 126:23532, 128:22628, 128:22751, 128:22885, 128:23006, 128:23127, 128:23253; ar 145:80358 | yes | 25 Dec: `#certs-*`, `#certdesign-new`. The list of certificates comes next |
| P4.10 Designs | first time, long names, view only, offline, loading, not loaded; the list on a phone | phone, pc | not drawn | yes | |
| P4.02 To confirm | the list with one open, confirmed with a name corrected, withdraw, add with and without an account, already has one, nothing yet, loading, offline, not loaded, confirming, confirmed, not confirmed | pc | 106:774, 113:13047, 113:13591, 113:14134, 113:14261, 128:25121, 113:14393, 113:14906, 113:15439, 144:24272, 144:24804, 144:25324, 144:25846; ar 114:9925 | yes | 29 Dec: `#cc-*`. Tasks and Sign-off wait for the Learning space |
| P4.02 To confirm | the list, one person, loading, not loaded, offline | phone | 106:1299, 106:1363, 144:26370, 144:26457, 144:26530; ar 114:10594, 145:31075 | yes | Organisers is a row of its own: four words don't fit on one line |
| P4.02 To confirm | held, making the PDFs, ticking on a phone, view only | phone, pc | not drawn | yes | |
| P4.04 Organisers | whole team, nobody, confirmed | phone, pc | 108:3312; pc 114:8093, 119:21588, 144:27808, 144:28246, 144:28670 | yes | `#cc-organisers`, `-organisersdone`, `-nobody` |
| P4.06 My certificates | main, offline, updated, loading, downloading, not loaded, none; Me's row | phone, pc | 108:2941, 108:3009, 114:7487, 114:7790, 144:29096, 144:29409, 144:29712, 144:30019; pc 114:7024, 144:30087, 144:30519, 147:171567 | yes | `#mc-*` |
| P4.06 My certificates | several on a phone, link copied, not downloaded | phone, pc | not drawn | yes | |
| P4.05 Reveal | the flash, full | phone | 108:2640, 108:2655; ar 145:58800, 114:12687; fr 471:401781, 471:401796 | yes | `#mc-flash`, `#mc-reveal`. Once per certificate, the first time it is opened; offline it waits |
| P4.05 Reveal | full | pc | 114:8821; ar 114:12995; fr 471:402081 | yes | The way back, and the buttons starting under the certificate, are in Figma since 30 Dec |
| P4.05 Reveal | link copied | phone, pc | not drawn | yes | On a PC "Share the link" copies it |
| P4.05 Reveal | 0 feedback: full, nothing answered, sending, not sent, with a picture | phone, pc | 316:192590, 316:192627, 316:192665, 316:192702, 642:1393; pc 316:192741; ar 316:312354, 651:47464 | yes | 30 Dec, compared: `#mc-ask`, `#mc-asknone`, `#mc-asksending`, `#mc-askunsent`, `#mc-askpicture` |
| P4.11 Feedback | off, everyone, chosen people, the questions | phone, pc | 640:99074, 640:99302, 640:99582, 642:983; phone 654:4048, ar 655:203 | yes | 30 Dec, compared: `#wfd-*` |
| P4.12 Feedback answers | by workshop, by person, empty, error, offline, loading | phone, pc | 647:99824, 647:100002, 647:100169, 655:3376, 655:3517, 655:3698; phone 654:4224, 654:4383, 654:4450; ar 651:45369, 651:46142, 655:702, 655:876, 655:1089 | yes | 30 Dec, compared: `#fdan-*`, `/certificates/feedback` |
| P4.07 Check page | from the club, no such code, withdrawn, type a code, loading, not loaded | phone, pc | 104:4623, 104:4690, 113:17657, 113:17675, 144:30921, 144:31021; pc 113:17699, 467:197, 467:259, 467:317, 467:557, 467:655; ar 120:21227, 120:21401 | yes | `#check-*`, `/verify/<code>` |
| P4.07 Check page | with a project, on its own | phone, pc | 104:4623, 126:23736; pc 113:17699, 467:474 | yes | `#check-project`, `#check-onitsown` |
| P4.08 What the check page shows | whole workshop, one person | phone | 120:20759, 120:20833; ar 120:23052, 145:62907; fr 471:407055 | yes | `#ckp-all`, `#ckp-one` |
| P4.08 What the check page shows | one person, saving, saved, not saved | pc | 120:20900, 144:31107, 144:31305, 144:31505; ar 145:63084 | yes | The way back is in Figma since 30 Dec |
| P4.08 What the check page shows | whole workshop on PC, no event, wrong repository, sending a file, view only, offline, loading, not loaded | phone, pc | not drawn | yes | `#ckp-own`, `#ckp-wrongrepo` and so on |
| P4.04 Team certificates | the list with one open, none yet | phone, pc | pc 119:21588; phone not drawn | yes | `#cc-teams`, `#cc-team`, `#cc-noteams` |
| P4.10 Create, a team | full, missing, adding a member | phone, pc | pc 124:21947; the rest not drawn | yes | `#certall-createteam*`, `#certall-createmember` |
| P4.04 Certificates to confirm | who only confirms: no Add someone, no Fit the name or Edit | phone, pc | not drawn | compared 30 Dec with the confirming page: only the three buttons are gone | `#cc-confirmonly` |
| P4.07 Check page | a team's | phone, pc | 119:22091; pc 467:386 | yes | `#check-team` |
| P4.03 Fit a name | full, saving, saved, not saved | pc | 107:2340, 144:26599, 144:27000, 144:27403; ar 114:11897; fr 471:399885 | yes | 30 Dec: `#one-fit*`. Opened from the person's certificate. Reset and Save wait for a first change |
| P4.03 Fit a name | full | phone | 107:2728; ar 114:12345 | yes | Reset beside the title, as in P4.09 |
| P4.03 Fit a name | saved when its owner already has it, no name, loading, not loaded; saved and not saved on a phone | phone, pc | not drawn | yes | |
| P4.09 Edit one certificate | full, saving, not saved | pc | 113:16798, 144:31707, 144:32132; ar 114:15727; fr 471:407975 | yes | 30 Dec: `#one-edit*` |
| P4.09 Edit one certificate | full, saving, not saved | phone | 457:40624, 457:42576, 457:43066; ar 457:331356 | yes | |
| P4.09 Edit one certificate | another zone picked, a text of its own, the standard page, view only, offline, loading, not loaded | phone, pc | not drawn | yes | |
| P4.10 Certificates | the list, one event, filter by event, loading, empty, no match, not loaded | pc | 122:19796, 122:20174, 122:19973, 144:32561, 144:32776, 144:32966, 144:33156; ar 122:31936; fr 471:410257 | yes | 30 Dec: `#certall-*`. Export and Download PDFs wait when no row shows |
| P4.10 Certificates | the list | phone | 122:31763; ar 122:32201 | yes | |
| P4.10 Certificates | one person beside the list, offline, view only | phone, pc | not drawn | yes | The panel is Certificates to confirm's; From and Date hide beside it |
| P4.10 Create | full, design menu, missing fields, creating, created, not created | pc | 124:20863, 124:21316, 128:24652, 144:33345, 144:33798, 144:34253; ar 145:77710 | yes | `#certall-create*`. The page, not the older dialog (122:20337). "Has an account, No account" stands where One person, A team will be; the check page's parts come with the team slice. The certificate fits the window (Figma cuts it at the edge). Once created, the list opens on the new one: staying on the form would make it twice |
| P4.10 Create | full, its preview | phone | 122:31822; ar 145:77555 | yes | The preview isn't drawn |
| P4.01 to P4.12 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address of the phase in French, PC and phone: "Copier le lien" (the PDF button left the screen of a phone), a certificate's code stays on one line; Figma's seven French frames of P4.06 said it in English |
| P4.01 to P4.12 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address photographed, the pages on PC looked at: the certificate had lost its hairline (114:13386), so its edge didn't show; it is back everywhere a certificate is drawn |

## Phase 5. Media library (Figma page 7:89)

Started 22 Dec with P5.11. The other rows are listed when their screens start.

| Screen | State | Devices | Figma | Built | Matched |
|---|---|---|---|---|---|
| P5.01 Media | full | phone | 157:204 | yes | 22 Dec: `#media-full-phone` |
| P5.01 Media | ⋯ menu | phone, pc | 190:30554 | yes | 22 Dec: `#media-menu-phone`, `#media-menu`. Tags to confirm added with P5.09; Upload limits added 22 Dec for the Media settings power |
| P5.01 Media | loading | phone, pc | 157:985 / 157:1789 | yes | 22 Dec: `#media-loading`. The ⋯ stays, as in empty and error, so the posts list can always be opened |
| P5.01 Media | empty | phone, pc | 157:1099 / 157:2014 | yes | 22 Dec: `#media-empty` |
| P5.01 Media | error | phone, pc | 157:1209 / 157:2222 | yes | 22 Dec: `#media-error`. No counts beside To review and Hidden: they didn’t load |
| P5.01 Media | offline | phone | 157:1317 | yes | 22 Dec: `#media-offline-phone` |
| P5.01 Media | long text | phone | 157:1417 | yes | 22 Dec: `#media-long-phone` |
| P5.01 Media | full, with an album open | pc | 157:425 | yes | 22 Dec: `#media-full` |
| P5.01 Album | full | phone | 157:313 | yes | 22 Dec: `#album-full-phone` |
| P5.01 Album | member | phone | 157:373 | yes | 22 Dec: `#album-member-phone`. Opening it from the workshop page comes with the first pictures |
| P5.01 Album | loading | phone | 157:1511 | yes | 22 Dec: `#album-loading-phone`. The tools and sessions come with the album: what it has isn’t known before |
| P5.01 Album | session empty | phone | 157:1583 | yes | 22 Dec: `#album-session-phone` |
| P5.01 Album | error | phone | 157:1654 | yes | 22 Dec: `#album-error-phone`, without the tools and sessions, as in loading |
| P5.01 Album | offline | phone | 157:1724 | yes | 22 Dec: `#album-offline-phone` |
| P5.02 Upload | 1 where | phone, pc | 160:1138 / 161:1353 | yes | 22 Dec: `#upload-where`. Who can see them grows to two lines instead of spilling out of its box |
| P5.02 Upload | 1 photographer list | phone, pc | 171:21089 / 171:21201 | yes | 22 Dec: the usual choice menu. 24 Dec: compared side by side; on the phone it opens as a sheet, as every choice menu |
| P5.02 Upload | 1 photographer other | phone, pc | 171:21149 / 171:21354 | yes | 22 Dec: `#upload-other-phone`; 24 Dec: `#upload-other`, the name now takes the whole row on PC |
| P5.02 Upload | 1 photographer typing | phone, pc | 979:243369 / 979:243437 (ar 979:243607 / 979:243675, fr 979:243845 / 979:243913) | yes | 24 Dec: `#upload-typing`. Members, then names typed before |
| P5.02 Upload | 1 who can see, list | phone | 983:62230 | yes | 24 Dec: "Specific people" is the last answer; pressed through on PC and phone |
| P5.02 Upload | 1 specific people | phone, pc | 983:62279 / 983:62483 (ar 983:62371, fr 983:62427 / 983:62571) | yes | 24 Dec: `#upload-people`. The same sheet opens from Review and a picture. The field is lit, as typing starts there |
| P5.02 Upload | 1 specific people chosen | phone, pc | 983:62335 / 983:62532 | yes | 24 Dec: `#upload-peoplechosen` |
| P5.02 Upload | error, no album | phone | 160:1411 | yes | 22 Dec: `#upload-noalbum-phone`. Says "Choose an album"; the drawing carried another screen’s words |
| P5.02 Upload | 2 chosen | phone, pc | 160:1186 / 161:1812 | yes | 22 Dec: `#upload-check` |
| P5.02 Upload | dragging over | pc | 161:3228 | yes | 22 Dec: `#upload-over` |
| P5.02 Upload | error, wrong type | phone, pc | 160:1465 / 161:3368 | yes | 22 Dec: `#upload-wrong`; same banner as too big. 24 Dec: compared side by side |
| P5.02 Upload | error, too big | phone, pc | 160:1525 / 161:3523 | yes | 22 Dec: `#upload-big-phone`. 24 Dec: compared side by side |
| P5.02 Upload | 3 uploading | phone, pc | 160:1240 / 161:2280 | yes | 22 Dec: `#upload-going` |
| P5.02 Upload | 3 uploading, with a video | phone, pc | 379:30946 / 379:31030 | yes | 22 Dec: `#upload-video-phone`. 24 Dec: compared side by side |
| P5.02 Upload | error, some failed | phone, pc | 160:1585 / 161:3678 | yes | 22 Dec: `#upload-failed` |
| P5.02 Upload | error, Drive refused | phone, pc | 160:1667 / 161:3834 | yes | 22 Dec: `#upload-drive-phone`. 24 Dec: compared side by side |
| P5.02 Upload | offline | phone, pc | 160:1747 / 161:3988 | yes | 22 Dec: `#upload-offline-phone`. 24 Dec: compared side by side |
| P5.02 Upload | 4 done | phone, pc | 160:1320 / 161:2753 | yes | 22 Dec: `#upload-done` |
| P5.02 Upload | done, member sees it later | phone | 160:1827 | yes | 22 Dec: `#upload-member-phone`. 24 Dec: compared side by side |
| P5.03 Review | full | phone, pc | 162:4417 / 162:3428 | yes | 22 Dec: `#review-full`, `-ar`. Filter added with P5.12; On the picture and Tag people added with P5.06 |
| P5.03 Review | grid, some selected | phone, pc | 177:22945 / 162:3934 | yes | 22 Dec: `#review-select-phone`, `#review-grid`, `-ar`. The chosen filter is lit; the drawing leaves it plain |
| P5.03 Review | grid | phone | 177:22853 | yes | 22 Dec: `#review-grid-phone` |
| P5.03 Review | rated A, opening the next | phone, pc | 162:6047 / 162:4475 | yes | 22 Dec: `#review-rated`. 24 Dec: compared side by side |
| P5.03 Review | hidden | phone, pc | 162:6104 / 162:4662 | yes | 22 Dec: `#review-hidden`; built from the frame’s words and sizes. 24 Dec: compared side by side |
| P5.03 Review | commenting | pc | 162:4855 | yes | 22 Dec: `#review-comment`. 24 Dec: compared side by side |
| P5.03 Review | all rated | phone, pc | 162:6167 / 162:5047 | yes | 22 Dec: `#review-done`. 24 Dec: compared side by side |
| P5.03 Review | nothing hidden | pc | 162:5245 | yes | 22 Dec: `#review-none`. 24 Dec: compared side by side |
| P5.03 Review | loading | phone, pc | 162:6235 / 162:5450 | yes | 22 Dec: `#review-loading`; the count shows once it is known |
| P5.03 Review | error, not saved | phone, pc | 162:6308 / 162:5661 | yes | 22 Dec: `#review-unsaved`. 24 Dec: compared side by side |
| P5.03 Review | offline | phone, pc | 162:6371 / 162:5854 | yes | 22 Dec: `#review-offline`. 24 Dec: compared side by side |
| P5.03 Review | a video | phone, pc | 379:30854 / 379:30637 | yes | 22 Dec: `#review-video`; the same player as the picture page. 24 Dec: compared side by side |
| P5.04 Picture | full | phone, pc | 163:3703 / 163:3785 | yes | 22 Dec: `#picture-full`, `-ar`. On the picture, its note and Tag people added with P5.06 |
| P5.04 Picture | a member's view | phone | 163:3757 | yes | 22 Dec: `#picture-member-phone`. 24 Dec: compared side by side |
| P5.04 Picture | photographer not known | phone | 171:21499 | yes | 22 Dec: `#picture-unknown`; built from the frame’s words. 24 Dec: compared side by side |
| P5.04 Picture | loading | phone, pc | 163:4263 / 163:4641 | yes | 22 Dec: `#picture-loading`; PC compared. The name and count show once they are known |
| P5.04 Picture | not found | phone, pc | 163:4338 / 163:4823 | yes | 22 Dec: `#picture-gone`. 24 Dec: compared side by side |
| P5.04 Picture | who can see it, saved | phone | 163:4403 | yes | 22 Dec: `#picture-saved`. 24 Dec: compared side by side |
| P5.04 Picture | specific people, saved | phone | 983:62620 (ar 985:62864, fr 985:62897) | yes | 24 Dec: `#picture-savedpeople`; PC shows the names in the field |
| P5.04 Picture | error, not saved | phone, pc | 163:4461 / 163:4991 | yes | 22 Dec: `#picture-unsaved`. 24 Dec: compared side by side |
| P5.04 Picture | offline | phone | 163:4521 | yes | 22 Dec: `#picture-offline`; built from the frame’s words. 24 Dec: compared side by side |
| P5.04 Picture | hidden | phone | 163:4581 | yes | 22 Dec: `#picture-hidden`. 24 Dec: compared side by side |
| P5.04 Picture | a video | phone | 379:30255 | yes | 22 Dec: `#picture-video-phone`. 24 Dec: compared side by side |
| P5.04 Picture | a video playing | phone, pc | 379:30322 / 379:30458 | yes | 22 Dec: `#picture-playing`; phone compared. Played, paused, moved and commented on in a browser with a made-up film; full screen not seen working yet |
| P5.04 Picture | a video, didn’t load | phone | 379:30391 | yes | 22 Dec: `#picture-lost-phone`; pressing the message tries again |
| P5.04 Picture | a video, can’t be played | phone | 379:31193 | yes | 22 Dec: `#picture-bad-phone`. 24 Dec: compared side by side |
| P5.05 Hidden | full | phone, pc | 166:4665 / 453:133859 | yes | 22 Dec: `#media-hidden`, `-ar`; PC without the second Media title and tabs |
| P5.05 Hidden | empty | phone, pc | 166:4742 / 453:134163 | yes | 22 Dec: `#media-hiddennone`. 24 Dec: compared side by side |
| P5.05 Hidden | selected | phone, pc | 166:4830 / 453:134454 | yes | 22 Dec: `#media-hiddenpicked`, `-ar`; the bar is above the tabs, not under them. Choosing and unchoosing tried in a browser |
| P5.06 Tag people | type a name | phone, pc | 170:21898 / 453:137399 | yes | 22 Dec: `#picture-tagtype`. 24 Dec: compared side by side |
| P5.06 Tag people | too short | phone, pc | 170:21929 / 453:137605 | yes | 22 Dec: `#picture-tagshort`. 24 Dec: compared side by side |
| P5.06 Tag people | found, by name, username, ID, email or phone | phone, pc | 170:21960 to 22092 / 453:137809 | yes | 22 Dec: `#picture-tagfound`; one state in the app, the five drawings differ in what is typed |
| P5.06 Tag people | added | phone, pc | 170:22123 / 453:138877 | yes | 22 Dec: `#picture-tagadded`, `-ar`; phone compared; adding tried in a browser |
| P5.06 Tag people | no one matches | phone, pc | 170:22161 / 453:139090 | yes | 22 Dec: `#picture-tagnobody`, `-ar`; phone compared |
| P5.06 Tag people | a guest types a name | phone, pc | 170:22192 / 453:139300 | yes | 22 Dec: `#picture-tagguest`, `-ar`; tried in a browser. 24 Dec: compared side by side |
| P5.06 Tag people | a guest’s name added | phone, pc | 170:22222 / 453:139508 | yes | 22 Dec: `#picture-tagwaits`. 24 Dec: compared side by side |
| P5.06 Tag people | people on the picture | phone, pc | 170:22488 / 453:139704 | yes | 22 Dec: `#picture-tagpeople`, `-ar`; compared |
| P5.09 Tags to confirm | full | phone, pc | 166:5870 / 166:4914 | yes | 22 Dec: `#names-full`, `-ar`; compared; a back arrow on PC. 24 Dec: rebuilt as redrawn |
| P5.09 Tags to confirm | empty | pc | 166:5387 | yes | 22 Dec: `#names-empty`. 24 Dec: rebuilt as redrawn, beside the album list. 24 Dec: compared side by side |
| P5.09 Tags to confirm | confirmed | pc | 166:5552 | yes | 22 Dec: `#names-confirmed`, `-ar`. 24 Dec: rebuilt as redrawn, beside the album list. 24 Dec: compared side by side |
| P5.09 Tags to confirm | error | pc | 166:5710 | yes | 22 Dec: `#names-error`. 24 Dec: rebuilt as redrawn, beside the album list. 24 Dec: compared side by side |
| P5.11 Don't want to appear in posts | full | phone | 175:101215 | yes | 22 Dec: `#np-full-phone`. 24 Dec: rebuilt as redrawn |
| P5.11 Don't want to appear in posts | 1 add, find | phone | 175:101269 | yes | 22 Dec: `#np-find-phone` |
| P5.11 Don't want to appear in posts | 2 add, reason | phone | 175:101317 | yes | 22 Dec: `#np-reason-phone` |
| P5.11 Don't want to appear in posts | 3 added | phone | 175:101363 | yes | 22 Dec: `#np-added-phone`. 24 Dec: rebuilt as redrawn |
| P5.11 Don't want to appear in posts | change one | phone | 175:101421 | yes | 22 Dec: `#np-change-phone`. Saving with the switch still on changes nothing, so who set it stays. 24 Dec: rebuilt as redrawn |
| P5.11 Don't want to appear in posts | error | phone | 175:101471 | yes | 22 Dec: `#np-error-phone`. The sheet closes so the message shows; what was typed stays for another try |
| P5.11 Don't want to appear in posts | empty | phone | 175:101531 | yes | 22 Dec: `#np-empty-phone` |
| P5.11 Don't want to appear in posts | from a tagged person | phone | 175:101564 | yes, 24 Dec | `#picture-person-phone`, ar and fr; a dialog on PC, `#picture-person`; also from Review |
| P5.11 Don't want to appear in posts | full | pc | 175:101613 | yes | 22 Dec: `#np-full`. 24 Dec: rebuilt as redrawn, beside the album list |
| P5.11 Don't want to appear in posts | add | pc | 175:102073 | yes | 22 Dec: `#np-find`, `#np-reason`. 24 Dec: rebuilt as redrawn, beside the album list |
| P5.12 Filter | choosing | phone, pc | 177:21851 / 177:22185 | yes | 23 Dec: `#album-filter`, `-ar`; compared. Clear and Show stay in sight at the bottom of the phone sheet |
| P5.12 Filter | filtered | phone, pc | 177:21962 / 177:22464 | yes | 23 Dec: `#album-filtered`; PC compared; tried in a browser |
| P5.12 Filter | no match | phone | 177:22027 | yes | 23 Dec: `#album-filternone-phone`; compared |
| P5.12 Filter | ordered by rating | phone | 177:22103 | yes | 23 Dec: `#album-filterrating-phone`, `-ar`; compared |
| P5.12 Filter | videos over a minute | phone | 380:33532 | yes | 23 Dec: the same sheet with other choices; no address of its own, not compared side by side |
| P5.12 Filter | Review, filtered | phone, pc | 177:22686 | yes | 23 Dec: `#review-gridfilter`, `#review-filter`; PC compared; the phone isn’t drawn |
| P5.10 Export an album | list only | pc, phone | 171:21563 / 171:22318 | yes | 23 Dec: `#media-export`, `-phone`, `-ar`; compared. The chosen format is lit; the drawing leaves both plain |
| P5.10 Export an album | with the pictures | pc | 171:21710 | yes | 23 Dec: `#media-exportpictures`; built from its measures. 24 Dec: compared side by side |
| P5.10 Export an album | preparing the ZIP | pc, phone | 171:21861 | yes | 23 Dec: `#media-exportzip`, `-ar`; compared. The line wraps; in Figma it runs out of the dialog |
| P5.10 Export an album | ready | pc, phone | 171:22014 | yes | 23 Dec: `#media-exportready`; compared. The line wraps |
| P5.10 Export an album | ZIP stopped (F-500) | pc | 171:22167 | yes | 23 Dec: `#media-exporterror`; compared |
| P5.10 Export an album | the list wasn't made | pc, phone | not drawn | yes | 23 Dec: `#media-exportlist`; same line as the ZIP's error |
| P5.01, P5.03, P5.05, P5.10, P5.12, P5.13 | the views | pc, phone | 157:425 / 157:204, 162:3428 / 177:22853 | yes | 23 Dec (you): words over a thin line instead of boxes; the chosen one was never marked in Figma, now it is. Redrawn on every frame, all languages and both themes. Also P0.40 (174:80878, 457:492) and P1.01 (826:559, 828:687) |
| P5.16 All | full, filter, filtered, no match, loading, error | phone, pc | 902:55359 / 902:56047 | yes | 23 Dec (you): `#media-all`, `#media-all{filter,filtered,none,rating,loading,error}`, Arabic main and sheet on phone. Clicked through on PC: albums added and taken off, Clear, all 681 drawn while scrolling. "Add an album" opens a list under it: that open list isn't drawn. Later on 23 Dec (you): the albums are a list to tick (to draw) |
| P5.17 Delete pictures | from a picture, choosing, deleted with Undo, not deleted | phone, pc | 1009:63079 to 1009:64747 | yes | 23 Dec (you): `#media-all{pick,deleted,kept}`, `#picture-full`, `#media-hiddenpicked`; Arabic on phone. Clicked through on PC: 3 chosen, deleted, Undo, Select all, a filter drops what it hides, Cancel. 24 Dec: drawn in Figma and compared side by side, English and Arabic |
| P5.01 Media | the list and the wall scroll on their own | pc | 157:425 | yes | 23 Dec: a long wall took the album list away with it; the ⋯ menu now opens over the search field |
| P5.03 Review, P5.04 Picture | the way back | pc | 162:3428 / 163:3785 | yes | 23 Dec (you): an arrow beside the title; Esc still works |
| P5.13 Search | typing a workshop | phone | 190:30284 | yes | 23 Dec: `#media-searchworkshop-phone`, `-ar`; compared |
| P5.13 Search | typing a person | phone, pc | 190:30332 / 190:30664 | yes | 23 Dec: `#media-searchperson`; PC compared. Only with the Search pictures by person power |
| P5.13 Search | typing a date | phone | 190:30367 | yes | 23 Dec: `#media-searchdate-phone`, `-ar`; seen in Arabic. 24 Dec: compared side by side |
| P5.13 Search | two terms, all of them | phone, pc | 190:30398 / 190:30896 | yes | 23 Dec: `#media-searchall`, `-ar`; compared. The chosen mode is lit; the drawing leaves both plain |
| P5.13 Search | two terms, any of them | phone | 190:30450 | yes | 23 Dec: `#media-searchany-phone`; the same page with the other mode lit. 24 Dec: compared side by side |
| P5.13 Search | no match | phone | 190:30502 | yes | 23 Dec: `#media-searchnone-phone`; compared |
| P5.13 Search | nothing found, loading, error | phone, pc | not drawn | yes | 23 Dec: `#media-searchnothing`, `-searchloading`, `-searcherror`; built from the same rules |
| P5.14 Upload limits | full | phone | 381:33505 | yes | 22 Dec: `#ul-full-phone`. 24 Dec: rebuilt as redrawn |
| P5.14 Upload limits | both limited | phone | 381:33549 | yes | 22 Dec: `#ul-both-phone`. 24 Dec: rebuilt as redrawn |
| P5.14 Upload limits | error, no size | phone | 381:33605 | yes | 22 Dec: `#ul-nosize-phone`. 24 Dec: rebuilt as redrawn |
| P5.14 Upload limits | saved | phone | 381:33665 | yes | 22 Dec: `#ul-saved-phone`. 24 Dec: rebuilt as redrawn |
| P5.14 Upload limits | none limited | phone | 381:33713 | yes | 22 Dec: `#ul-none-phone`. 24 Dec: rebuilt as redrawn |
| P5.14 Upload limits | full | pc | 381:33745 | yes | 22 Dec: `#ul-full`. Also loading, didn’t load and didn’t save, built from the same rules (not drawn). 24 Dec: rebuilt as redrawn, beside the album list |
| P5.15 Folders | full | phone, pc | 906:59899 / 947:59546 | yes | 23 Dec: `#folders-full`, `-phone` |
| P5.15 Folders | empty | phone, pc | 906:59998 / 947:59833 | yes | 23 Dec: `#folders-empty`, `-phone` |
| P5.15 Folders | inside | phone, pc | 906:60107 / 947:60097 | yes | 23 Dec: `#folder-full`, `-phone` |
| P5.15 Folders | inside, empty | phone, pc | 906:60211 / 947:60414 | yes | 23 Dec: `#folder-empty`, `-phone` |
| P5.15 Folders | loading | phone, pc | 946:59963 / 947:60688 | yes | 23 Dec: `#folders-loading`, `-phone` |
| P5.15 Folders | error | phone, pc | 946:60027 / 947:60973 | yes | 23 Dec: `#folders-error`, `-phone` |
| P5.15 Folders | offline | phone, pc | 946:60094 / 947:61235 | yes | 23 Dec: `#folders-offline`, `-phone` |
| P5.15 Folders | ⋯ | phone, pc | 946:60156 / 947:61526 | yes | 23 Dec: `#folder-menu`, `-phone` |
| P5.15 Folders | ⋯, empty folder | phone, pc | 946:60235 / 947:61670 | yes | 23 Dec: `#folder-menuempty`, `-phone` |
| P5.15 Folders | new | phone, pc | 946:60261 / 947:61765 | yes | 23 Dec: `#folders-new`, `-phone` |
| P5.15 Folders | name taken | phone, pc | 946:60354 / 947:61929 | yes | 23 Dec: `#folders-taken`, `-phone` |
| P5.15 Folders | edit | phone, pc | 946:60450 / 947:62096 | yes | 23 Dec: `#folder-edit`, `-phone` |
| P5.15 Folders | deleted, Undo | phone, pc | 946:60578 / 947:62289 | yes | 23 Dec: `#folder-deleted`, `-phone` |
| P5.15 Folders | the row in Media | phone | 906:59787 | yes | 23 Dec: `#media-full-phone` |
| P5.15 Folders | Arabic: full, inside, ⋯, new, taken, edit, the row in Media | phone | 947:63343, 63399, 63487, 63580, 63697, 63816, 63970 | yes | 23 Dec: the same addresses with `-ar-phone` |
| P5.15 Folders | Arabic: full, inside | pc | 947:64097, 947:64374 | yes | 23 Dec: `#folders-full-ar`, `#folder-full-ar` |
| P0.21 Delete account | what goes and what stays, new words | phone, pc | all P0.21 frames, EN, AR, FR | yes | 23 Dec: `#delete-full` |
| P1.10 Workshop management | options of a workshop, Arabic; of a done workshop; Archive; hidden from Past | phone, pc | 941:99429 / 941:99534; 942:99650 / 942:99762; 928:97758 / 928:97529; 942:99878 / 942:99909 | yes | 23 Dec |
| P0.01 to P0.47 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address, PC and phone: on a phone, in every language, a person's row of sections was squeezed and the Powers table broke its words, the fonts lost their first letters, Remove left the sheet of a past year; an error code ("A-403") never splits; "année-là" on one line |
| P0.01 to P0.47 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address, PC and phone, 329 pictures looked at: the font upload's error now stays in view above the buttons |
| P1.01 to P1.24 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address, PC and phone: "aujourd’hui" on one line in the month, days small inside a sentence ("Dim. 6 au mar. 8"), "Supprimer le brouillon" whole; the date whole in the time picker ("dim. 13 déc."); "Send all tickets" at the list's edge as drawn (every language); the trace no longer shows through the bar of a long workshop page (every language) |
| P1.01 to P1.24 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address photographed, 51 pages on PC looked at, nothing to change |
| P5.01 to P5.16 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address, PC and phone: "Suivante" in Review left the phone (in Figma too, 471:461821 and five more, corrected); a folder's name takes two lines beside its buttons |
| P5.01 to P5.16 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address, PC and phone, 278 pictures looked at: nothing to fix |

## Phase 7. Operations (Figma page 7:91)

23 Dec, all P7.04 frames redrawn first: People and Organisations are words, not boxes (rule 9.3); a ⋯ beside Add for Groups and the exports; “Contacts didn’t load” (R117). Night only; Frostlight and French at the end of the phase. “Company” is “Organisation” everywhere; a contact’s page starts with its groups. The Tickets row came with the club’s tickets (29 Dec).

| Screen | State | Devices | Figma (phone / pc) | Built | Matched |
|---|---|---|---|---|---|
| P7.04 Contacts | full | phone, pc | 291:40587 / 291:37192 | yes | 23 Dec: `#contacts-full`, `-ar`; both compared, English and Arabic. Phone and Email keep the hairline Figma drops after Groups. In Arabic the organisation comes first, from the right; Figma’s text runs put it last 24 Dec: the panel closes from an X in its corner and with Esc, drawn and compared. |
| P7.04 Contacts | organisations | phone, pc | 291:40661 / 291:37754 | yes | 23 Dec: `#contacts-organisations`, `-ar`; compared. The line under a name is the newest year only (“Sensors and small motors, list in progress 2026”), in Figma too. A year is a plain row: nothing opens, so no arrow |
| P7.04 Contacts | an organisation we do things with | pc | 361:79069 | yes | 23 Dec: `#contacts-club`; compared |
| P7.04 Contacts | one group | pc | 361:78817 | yes | 23 Dec: `#contacts-group`; compared |
| P7.04 Contacts | writes without reading | phone, pc | 291:40717 / 291:38246 | yes | 23 Dec: `#contacts-writer`; compared |
| P7.04 Contacts | no match | pc | 291:38781 | yes | 23 Dec: `#contacts-none`; compared |
| P7.04 Contacts | empty | phone, pc | 291:40764 / 291:39225 | yes | 23 Dec: `#contacts-empty`; compared. The app admin also has the ⋯ there, to make groups first |
| P7.04 Contacts | loading | phone, pc | 291:40801 / 291:39673 | yes | 23 Dec: `#contacts-loading`; compared |
| P7.04 Contacts | error | phone, pc | 291:40851 / 291:40138 | yes | 23 Dec: `#contacts-error`; compared |
| P7.04 Contacts | options | phone, pc | 945:79012 / 945:75979 | yes | 23 Dec: `#contacts-options`, `-ar`; compared, the phone sheet in Arabic too |
| P7.04 Contacts | groups | phone, pc | 945:79092 / 361:79257 | yes | 23 Dec: `#contacts-groups`, `-ar`; compared, the phone sheet in Arabic too. A long line wraps instead of being cut |
| P7.04 Contacts | a group open | phone, pc | 945:79194 / 945:76280 | yes | 23 Dec: `#contacts-edit`, `-ar`; compared, the phone sheet in Arabic too |
| P7.04 Contacts | a new group without a name; name taken | pc | 945:76630, 945:76982 | yes | 23 Dec: `#contacts-noname`, `#contacts-taken`; compared |
| P7.04 Contacts | a group not saved | pc | 945:77334 | yes | 23 Dec: `#contacts-failed`; compared |
| P7.04 Contacts | offline | phone, pc | 967:72093 / 967:72362 | yes | 23 Dec: `#contacts-offline`, `-ar`; compared. The line under Contacts goes when the form is open, which says it itself |
| P7.04 Contacts | blocked | phone, pc | 967:72189 / 967:72604 | yes | 23 Dec: `#contacts-blocked`; compared |
| P7.04 Contacts | a group deleted, Undo | phone, pc | 967:72237 / 967:72746 | yes | 23 Dec: `#contacts-deleted`; compared |
| P7.05 Contact | full | phone, pc | 291:40885 / 291:37192 | yes | 23 Dec: `#contact-full`, `-ar`; compared, English and Arabic. A long value wraps instead of pushing its label |
| P7.05 Contact | long text | phone | 291:40980 | yes | 23 Dec: `#contact-long`, `-ar`; compared |
| P7.05 Contact | read only | phone | 291:41075 | yes | 23 Dec: `#contact-readonly`; compared |
| P7.05 Contact | an organisation | phone, pc | 291:41157 / 291:37754 | yes | 23 Dec: `#contact-company`, `-ar`; compared |
| P7.05 Contact | options | phone, pc | 967:74726 / 967:75451 | yes | 23 Dec: `#contact-options`, `-ar`; compared, the phone sheet in Arabic too |
| P7.05 Contact | add a note | phone, pc | 967:74862 / 967:75741 | yes | 23 Dec: `#contact-note`, `-ar`; compared, the phone sheet in Arabic too. The box grows with the note |
| P7.05 Contact | note not saved | phone | 967:74987 | yes | 23 Dec: `#contact-notenotsaved`; compared |
| P7.05 Contact | empty note | phone | 967:75123 | yes | 23 Dec: Save on an empty note, pressed in the live test; no address of its own |
| P7.05 Contact | shared with | phone, pc | 291:41200 / 967:76335 | yes | 23 Dec: `#contact-shared`, `-ar`; compared, the phone sheet in Arabic too; `#contact-find` and `#contact-notshared` are the picker and its error |
| P7.05 Contact | share with a title | phone, pc | 994:87373 / 994:87125; AR 994:87759 / 994:87511; FR 994:88145 / 994:87897 | yes | 24 Dec: `#contact-sharetitle`, `-ar`, `-fr`; compared in the three languages. Titles are found on the device and come first, so the rows don’t move when people arrive |
| P7.05 Contact | shared with a title | phone, pc | 994:87456 / 994:87266; AR 994:87842 / 994:87652; FR 994:88228 / 994:88038 | yes | 24 Dec: `#contact-sharedtitle`, `-ar`, `-fr`; compared in the three languages |
| P7.05 Contact | delete; not deleted | phone, pc | 291:41312, 967:75230 / 967:76037 | yes | 23 Dec: `#contact-delete`, `-ar`, `#contact-notdeleted`; compared |
| P7.05 Contact | a file, not opened; delete, with files | phone, pc | 980:185566, 980:185674 / 980:185003, 980:185288; AR 980:186966, 980:187053 / 980:186533, 980:186690 | yes | 24 Dec: `#contact-filenotopened`, `#contact-deletefiles`, `-ar`; compared, English and Arabic. Its name saves the file on the device |
| P7.05 Contact | not found; loading; error; offline | phone | 291:41418, 291:41447, 967:75413, 967:75340 | yes | 23 Dec: `#contact-gone`, `#contact-loading`, `#contact-error`, `#contact-offline`; compared |
| P7.06 Add an entry | new | phone | 291:41492 | yes | 23 Dec: `#contact-new`, `-ar`; compared |
| P7.06 Add an entry | filled | phone, pc | 291:41538 / 291:42421 | yes | 23 Dec: `#contact-filled`, `-ar`; compared, English and Arabic. The shared text field is 2 px shorter than Figma’s |
| P7.06 Add an entry | edit | phone, pc | 971:77592 / 971:75464 | yes | 23 Dec: `#contact-edit`; compared |
| P7.06 Add an entry | add a part | phone, pc | 291:41634 / 971:75726 | yes | 23 Dec: `#contact-addpart`, `-ar`; compared, the phone sheet in Arabic too. “A file” since 24 Dec |
| P7.06 Add an entry | an organisation | phone, pc | 291:41772 / 291:42985 | yes | 23 Dec: `#contact-company2`, `-ar`; compared |
| P7.06 Add an entry | a link, a date and your own field | phone, pc | 971:77728 / 971:76768 | yes | 23 Dec: `#contact-parts`, `-ar`; compared. The date field is the shared one, with its calendar |
| P7.06 Add an entry | a file; a file refused | phone, pc | 980:182966, 980:183097 / 980:182357, 980:182656; AR 980:184730, 980:184861 / 980:184121, 980:184420 | yes | 24 Dec: `#contact-file`, `#contact-filerefused`, `-ar`; compared, English and Arabic, the refused one in French on PC. The rows are the shared ones of P1.24, whose caption is a little lighter and border a little darker than Figma’s |
| P7.06 Add an entry | no name | phone, pc | 291:41847 / 291:43528 | yes | 23 Dec: `#contact-noname`; compared |
| P7.06 Add an entry | wrong email | phone, pc | 291:41897 / 971:76276 | yes | 23 Dec: `#contact-wrongemail`; compared. The cross stays beside the field, not beside its error |
| P7.06 Add an entry | no group, no year | phone, pc | 971:77854 / 971:77047 | yes | 23 Dec: `#contact-incomplete`; compared |
| P7.06 Add an entry | share with | phone, pc | 291:41997 / 971:75852 | yes | 23 Dec: `#contact-sharewith`, `-ar`; compared, the phone sheet in Arabic too |
| P7.06 Add an entry | a group, written | phone, pc | 994:90457 / 994:89645; AR 994:90651 / 994:90157 | yes | 24 Dec: `#contact-groupwritten`, `-ar`; compared. The search menu of P0.43, as wide as the field; only the app admin is offered to add |
| P7.06 Add an entry | a group, added | phone, pc | 994:90554 / 994:89901; AR 994:90748 / 994:90307 | yes | 24 Dec: `#contact-groupadded`, `-ar`; compared. The group is made when the contact is saved |
| P7.06 Add an entry | saving; not saved | phone, pc | 291:42123, 291:42220 / 971:75994, 291:44046 | yes | 23 Dec: `#contact-saving`, `#contact-notsaved`; compared |
| P7.06 Add an entry | saved | phone, pc | 291:42322 / 971:76543 | yes | 23 Dec: `#contact-saved`; compared |
| P7.06 Add an entry | offline | phone, pc | 971:77959 / 971:77306 | yes | 23 Dec: `#contact-formoffline`; compared |
| P7.07 Archive | followed | phone, pc | 292:41342 / 292:41572; AR 294:49284 / 294:49475 | yes | 24 Dec: `#papers`, `-ar`; compared. Followed and Kept are words over a line; the ⋯ beside Add has the exports |
| P7.07 Archive | kept | phone, pc | 292:41400 / 292:42105; AR 294:91563 / 294:91931 | yes | 24 Dec: `#papers-kept`, `-ar`; compared |
| P7.07 Archive | options | phone, pc | 1012:153172 / 1012:152023; AR 1012:154614 / 1012:153462 | yes | 24 Dec: `#papers-options`, `-ar`; compared, the phone sheet in Arabic too |
| P7.07 Archive | loading | phone, pc | 292:41488 / 292:42585; AR 294:91745 | yes | 24 Dec: `#papers-loading`, `-ar`; compared. In Arabic the grey lines start from the right, which Figma can’t mirror |
| P7.07 Archive | empty; nothing kept | phone, pc | 292:41445, 1012:153415 / 1012:152739; AR 294:91659, 1012:154860 | yes | 24 Dec: `#papers-empty`, `#papers-nothingkept`, `-ar`; compared. Who only views gets the title alone (`#papers-noneread`) |
| P7.07 Archive | not loaded | phone, pc | 292:41538 / 1012:152956; AR 294:91832 | yes | 24 Dec: `#papers-error`, `-ar`; compared |
| P7.07 Archive | offline | phone, pc | 1012:153231 / 1012:152122; AR 1012:154673 / 1012:153561 | yes | 24 Dec: `#papers-offline`, `-ar`; compared. The last copy this device kept |
| P7.07 Archive | view only | phone, pc | 1012:153286 / 1012:152321; AR 1012:153760 | yes | 24 Dec: `#papers-readonly`; compared in English |
| P7.07 Archive | as a writer | pc | 1013:91175; AR 1013:91376; FR 1013:91577 | yes | 24 Dec: `#papers-limited`, `-ar`; compared. Edit without view: only the papers they added |
| P7.07 Archive | no power | phone, pc | 1012:153345 / 1012:152527; AR 1012:154787 | yes | 24 Dec: `#papers-blocked`, `-ar`; compared |
| P7.08 A paper | a paper (waiting, accepted, refused, kept, gone) | phone, pc | 292:43052, 43134, 43222, 43310, 43753; AR 294:92383 | yes | 24 Dec: `#papers-paper`, `-accepted`, `-refused`, `-keptpaper`, `-gone`, `-ar`; compared on the phone, on PC with the options |
| P7.08 A paper | its options | phone, pc | 1032:92743 / 1032:91586; AR 1032:94219 / 1032:93062 | yes | 24 Dec: `#papers-more`, `-ar`; compared. "Write a reminder" is in the ⋯ on the phone only, and only while it waits |
| P7.08 A paper | update the status; the answer’s scan | phone, pc | 292:43358, 1032:92997 / 1032:91675; AR 294:93136, 1032:94473 | yes | 24 Dec: `#papers-update`, `#papers-answerscan`, `-ar`; compared; also at 1366 by 560 |
| P7.08 A paper | write a reminder | phone, pc | 1032:92795 / 1032:91764; AR 1032:94271 | yes | 24 Dec: `#papers-remind`, `-ar`; compared. A text to copy or open in the mail app: the app sends nothing |
| P7.08 A paper | delete | phone, pc | 1032:92847 / 1032:91853; AR 1032:94323 | yes | 24 Dec: `#papers-delete`, `-ar`; compared. The dialog on PC has the shared 24 around, as every delete |
| P7.08 A paper | add; add a part | phone, pc | 292:43455 / 1032:91942; AR 294:93341 | yes | 24 Dec: `#papers-add`, `#papers-parts`, `-ar`; compared; the parts reuse the contacts’ sheet |
| P7.08 A paper | scanning with the camera | phone | 292:43505; AR 294:93440 | yes | 24 Dec: `#papers-camera`, `-ar`; compared; a page is taken with a made-up camera in the click test, not with a real phone |
| P7.08 A paper | camera blocked or missing | phone | 1032:92971; AR 1032:94447 | yes | 24 Dec: `#papers-nocamera`, `-ar`; compared. No camera at all (`#papers-missingcamera`) has the same layout with its own words |
| P7.08 A paper | uploading; stopped; too big | phone, pc | 292:43530, 1032:92945, 292:43587 / 1032:92031, 92120, 92209; AR 294:93504 | yes | 24 Dec: `#papers-uploading`, `-stopped`, `-toobig`, `-ar`; compared; Arabic for uploading |
| P7.08 A paper | no title; not saved | phone, pc | 292:43643, 292:43697 / 1032:92298, 92387 | yes | 24 Dec: `#papers-notitle`, `#papers-notsaved`; compared |
| P7.08 A paper | the form offline | phone, pc | 1032:92922 / 1032:92476 | yes | 24 Dec: `#papers-formoffline`; compared. Pages can still be added; they are sent with Retry |
| P7.08 A paper | edit | phone, pc | 1032:92899 / 1032:92565 | yes | 24 Dec: `#papers-edit`; compared |
| P7.08 A paper | an opened scan | phone, pc | 1032:92984 / 1032:92654; AR 1032:94460 | yes | 24 Dec: `#papers-scan`, `-ar`; compared. Over the whole window; pressing it brings it closer |
| P7.09 Timetables | the groups; one group’s week | phone, pc | 293:44478, 293:44547 / 293:40328; AR 294:96380, 294:96536 / 329:81282 | yes | 24 Dec: `#timetables-full`, `#timetables-group`, `-ar`, `-fr`; compared again after the views became plain words and Week or Sheet one word (design rules 9.3) |
| P7.09 Timetables | the week as a sheet; typing in it; a wrong cell | pc | 329:80462, 329:80809; AR 329:82970, 329:83641 | yes | 24 Dec: `#timetables-sheet`, `-typing`, `-badrow`, `-ar`; compared. On a phone sessions are changed in their own sheet |
| P7.09 Timetables | add or change a session | phone, pc | 1054:149742 / 293:40857, 1054:144147; AR 1054:150099 / 329:81819, 1054:145998 | yes | 24 Dec: `#timetables-session`, `-change`, `-nosubject`, `-sessionend`, `-sessionnotsaved`, `-ar`; compared; also at 1366 by 560 |
| P7.09 Timetables | copy from another group | phone, pc | 1054:149901 / 293:41432; AR 1054:150258 / 329:82415 | yes | 24 Dec: `#timetables-copy`, `-ar`; compared |
| P7.09 Timetables | options | phone, pc | 1054:149840 / 1054:144470; AR 1054:150197 / 1054:146321 | yes | 24 Dec: `#timetables-options`, `-yearoptions`, `-ar`; compared. Copying from another group is its first row on PC too |
| P7.09 Timetables | a group not added yet; no groups | phone, pc | 1054:150046 / 293:41958; AR 1054:150403 / 294:94899 | yes | 24 Dec: `#timetables-empty`, `-nogroups`, `-ar`; compared; no groups at all has the shared empty layout, with no frame of its own |
| P7.09 Timetables | deleted, with Undo; not deleted | pc | 1054:144743; AR 1054:146466 | yes | 24 Dec: `#timetables-deleted`, `-weekdeleted`, `-perioddeleted`, `-notdeleted`, `-ar`; compared |
| P7.09 Timetables | not saved | pc | 293:43477 | yes | 24 Dec: `#timetables-notsaved`; compared |
| P7.09 Timetables | offline; view only; no power | pc | 1054:145006, 1054:145275, 1054:145538; AR 1054:146729, 1054:146869, 1054:147006 | yes | 24 Dec: `#timetables-offline`, `-readonly`, `-readonlysheet`, `-blocked`; compared |
| P7.09 Timetables | loading; error | phone, pc | 293:44657, 293:44705 / 293:44012, 1054:145766 | yes | 24 Dec: `#timetables-loading`, `-error`; compared |
| P7.09 Timetables | the year calendar; no dates yet | phone, pc | 293:44590 / 293:42452, 1054:148678; AR 294:96634 / 294:95162, 1054:149020 | yes | 24 Dec: `#timetables-year`, `-nodates`, `-ar`, `-fr`; compared |
| P7.09 Timetables | add or change a period | phone, pc | 1054:149969 / 293:42947, 1054:148496; AR 1054:150326 / 294:95452, 1054:148838 | yes | 24 Dec: `#timetables-period`, `-changeperiod`, `-noname`, `-ar`; compared; also at 1366 by 560 |
| P7.09 Timetables | odd or even | pc | 1054:148590; AR 1054:148932 | yes | 24 Dec: `#timetables-oddeven`; compared |
| P7.09 Timetables | by level: the levels, a level’s groups and how far each is filled | phone, pc | 1200:213273, 1200:213308 / 1200:102483; AR 1206:109277, 1206:109360 / 1206:105208 | yes | 25 Dec: `#timetables-full`, `-level`, `-ar`, `-fr`, `-day`; compared. The PC opens a level’s groups under it; the older frames of the list show the levels too |
| P7.09 Timetables | a level without groups | phone, pc | 1200:213394 / 1200:202424; AR 1206:109453 / 1206:105638 | yes | 25 Dec: `#timetables-nolevelgroups`, `-groupsfirst`, `-ar`; compared |
| P7.09 Timetables | add, rename, order and remove groups; one with people or sessions asks first; not saved; a name taken | phone, pc | 1200:213466, 1200:213538 / 1200:202680, 1200:208390, 1200:208493; AR 1206:109502, 1206:109690 / 1206:105958, 1206:106484, 1206:107016 | yes | 25 Dec: `#timetables-groups`, `-groupsremove`, `-groupsnotsaved`, `-groupname`, `-grouptaken`, `-ar`, `-fr`, `-day`; compared; also at 1366 by 560. The same list as the profile question |
| P7.09 Timetables | who can change it, for a group or a level; their Timetables | phone, pc | 1200:213613, 1200:213660 / 1200:210069, 1200:210194, 1200:210246; AR 1206:109884, 1206:110008 / 1206:107567, 1206:108026, 1206:108460 | yes | 25 Dec: `#timetables-editors`, `-editorslevel`, `-leveloptions`, `-options`, `-limited`, `-ar`; compared; also at 1366 by 560. Someone given one group sees only it (`-limited`, no frame of its own) |
| P7.10 My schedule | now and next over a day; the group’s week | phone, pc | 294:41826 / 294:42208; AR 329:85792 / 294:50349 | yes | 24 Dec: `#schedule-full`, `-none`, `-ar`, `-fr`, `-day`; compared. The club session under the free time waits for phase 2 |
| P7.10 My schedule | the whole week, small | phone | 329:85655; AR 329:85945 | yes | 24 Dec: `#schedule-week`, `-ar`, `-day`; compared |
| P7.10 My schedule | add or change a time of one’s own | phone, pc | 294:41909 / 294:42692; AR 294:97058 / 294:97776 | yes | 24 Dec: `#schedule-time`, `-class`, `-add`, `-times`, `-sheetnotsaved`, `-ar`; compared; also at 1366 by 560 |
| P7.10 My schedule | no group yet; the group’s timetable isn’t in the app | phone, pc | 294:41985, 1106:296222; AR 294:97209 | yes | 24 Dec: `#schedule-nogroup`, `-notyet`, `-ar`; compared |
| P7.10 My schedule | exams, holidays | phone, pc | 294:42165; AR 294:97625 | yes | 24 Dec: `#schedule-exams`, `-holiday`; compared |
| P7.10 My schedule | loading; error; offline; not saved; removed, with Undo | phone, pc | 294:42017, 294:42065, 294:42115, 1106:296279 | yes | 24 Dec: `#schedule-loading`, `-error`, `-offline`, `-notsaved`, `-removed`; compared; offline has the club’s shared line |
| P7.10 My schedule | Change: a time of mine, a subject from another group, what I changed | phone, pc | 1200:213696 / 1200:212334; AR 1206:110110 / 1206:108880 | yes | 25 Dec: `#schedule-menu`, `-ar`, `-fr`; compared |
| P7.10 My schedule | take a subject out for good, with Undo; add one from another group or level; put back | phone, pc | 1200:213925, 1200:213763, 1200:213851 / 1200:212523, 1200:212630, 1200:212794; AR 1206:110352, 1206:110174, 1206:110283 / 1206:108953, 1206:109071, 1206:109195 | yes | 25 Dec: `#schedule-class`, `-taken`, `-mixed`, `-subject`, `-subjectnone`, `-subjectloading`, `-subjecterror`, `-subjectnotsaved`, `-changed`, `-notchanged`, `-ar`, `-fr`, `-day`; compared; also at 1366 by 560 |
| P7.11 Who’s free | a time: everyone by Free, In class, Not available, No timetable | phone, pc | 294:43194 / 294:43567, 1126:193554; AR 294:98104 / 294:98982, 1126:193776 | yes | 24 Dec: `#free-full`, `-unknown`, `-ar`, `-fr`, `-day`; compared. In the sidebar it is under Timetables, not People as drawn. 25 Dec: the back arrow on PC too (32 frames), and someone else’s own change only says its state |
| P7.11 Who’s free | nobody free; during exams; nobody has a title | phone, pc | 294:43346, 294:43416 | yes | 24 Dec: `#free-nobody`, `-exams`, `-empty`; compared |
| P7.11 Who’s free | loading; error | phone, pc | 294:43485, 294:43533 | yes | 24 Dec: `#free-loading`, `-asking`, `-error`; compared |
| P7.11 Who’s free | a person’s week; looking for them; their exams; no group | phone, pc | 294:43295 / 294:44077; AR 294:98333 / 294:99326 | yes | 24 Dec: `#free-person`, `-personnone`, `-personsearch`, `-personexams`, `-persononly`, `-ar`; compared |
| P7.11 Who’s free | find a time; no common time; adding people or a title; someone without a timetable | phone, pc | 329:76962 / 329:75805, 329:76085; AR 329:78904 / 329:77359 | yes | 24 Dec: `#free-find`, `-findnone`, `-findempty`, `-findadd`, `-findpick`, `-findunknown`, `-findexams`, `-ar`; compared. “Open a ticket for it” opens P7.02 with the people and the time (29 Dec) |
| P7.11 Who’s free | the week; an hour’s names | phone, pc | 329:77092 / 329:76354, 329:76651; AR 329:79100 / 329:78054, 329:78507 | yes | 24 Dec: `#free-week`, `-weekunknown`, `-hour`, `-ar`; compared |
| P7.01 Tasks and tickets | the list; opened by me; due; no Club tickets | phone, pc | 278:31188, 31298, 31367, 31465 / 278:31906; AR 294:44659 / 294:45004; FR 471:629792 | yes | 29 Dec: `#tasks-full`, `-opened`, `-due`, `-withoutclub`, `-parts`, `-ar`, `-fr`, `-day`; compared again side by side after the merge, English every state, Arabic main and sheets. A part of a workshop’s draft asked of someone is in the same list |
| P7.01 Tasks and tickets | nothing; loading; error; offline; long text | phone, pc | 278:31568, 31615, 31668, 31707, 31816 / 278:32480, 33001, 33458, 33945 | yes | 29 Dec: `#tasks-empty`, `-loading`, `-error`, `-listoffline`, `-listlong`, `-none`; compared again side by side after the merge, English every state, Arabic main and sheets. The sign over “Nothing for you” is a list, not the workshops’ sign as drawn |
| P7.02 New task or ticket | to a team, to yourself, who, due date | phone, pc | 288:33978, 34044, 34091, 34463 / 288:35068, 36256; AR 294:46337, 63664, 63785, 64325 / 294:46562 | yes | 29 Dec: `#tasks-formnew`, `-formself`, `-formwho`, `-formdue`, `-formedit`, `-ar`, `-fr`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.02 New task or ticket | add a part; parts added; a file too big | phone, pc | 288:34214, 34334, 34611 / 288:35640; AR 294:64054, 64572, 64894 | yes | 29 Dec: `#tasks-formaddpart`, `-formparts`, `-formtoobig`, `-ar`, `-fr`; compared again side by side after the merge, English every state, Arabic main and sheets. Each part also has its name (“Shot list” in P7.03) and each line a way to remove it, drawn on 30 Dec |
| P7.02 New task or ticket | no title; sending; not sent; offline | phone, pc | 288:34541, 34695, 34762, 34834 / 288:36853 | yes | 29 Dec: `#tasks-formnotitle`, `-formsending`, `-formnotsent`, `-formoffline`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.03 Ticket | to read; taken; the conversation; writing, sending, not sent, offline | phone, pc | 279:31972, 32070, 32170, 32250, 32350, 32460, 32576 / 286:32855, 36018; AR 294:45530 / 294:45837 | yes | 29 Dec: `#tasks-full` (PC), `-none`, `-took`, `-conversation`, `-writing`, `-sending`, `-notsent`, `-offline`, `-notdone`, `-ar`, `-fr`, `-day`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.03 Ticket | status; ⋯; add people; people on it; delete; done | phone, pc | 279:32689, 32801, 285:32424, 32667, 286:32786 / 286:33476, 34106, 34758, 35388 | yes | 29 Dec: `#tasks-status`, `-more`, `-addpeople`, `-people`, `-delete`, `-done`, `-ar`, `-day`; compared again side by side after the merge, English every state, Arabic main and sheets. People found show their username, not their title |
| P7.03 Ticket | loading; not found; error; long text; private; a note; a letter | phone, pc | 285:32776, 32821, 32850, 32881, 32976, 33046, 33092 / 286:36657, 37201 | yes | 29 Dec: `#tasks-oneloading`, `-gone`, `-oneerror`, `-long`, `-private`, `-note`, `-letter`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.12 Club tickets | open; one team; done; nothing; loading; error | phone, pc | 289:35349, 35436, 35485, 35526, 35580 / 289:35796, 36326; AR 294:47284 | yes | 29 Dec: `#tasks-club`, `-clubteam`, `-clubdone`, `-clubempty`, `-clubloading`, `-cluberror`, `-ar`, `-fr`, `-day`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.12 Club tickets | not on it; offered to help; joined | phone, pc | 289:35623, 35677, 35734 | yes | 29 Dec: `#tasks-noton`, `-offered`, `-joined`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.13 Who can open tickets to whom | the table; one title; changed, saving, saved, not saved; loading; error; read only | phone, pc | 290:39436, 39492, 39562, 39636, 39711, 39786 / 290:35566, 36245, 36927, 37610, 38291, 38979; AR 294:47742 | yes | 29 Dec: `#ticketrules-full`, `-one`, `-changed`, `-saving`, `-saved`, `-notsaved`, `-loading`, `-error`, `-readonly`, `-ar`, `-fr`, `-day`; compared again side by side after the merge, English every state, Arabic main and sheets |
| P7.02, P7.03 Tickets | formatted text in a ticket, an album in a reply, titles under the names found | phone, pc | 288:33978, 279:32170, 279:32250, 285:32424 | yes | 30 Dec, compared: `#tasks-formtext`, `-formnew`, `-richtext`, `-replyadd`, `-replychosen`, `-replyalbum`, `-addpeople`, `-ar-phone`. The toolbar over Text is drawn since 30 Dec, in the 45 English and French frames and the Arabic ones; the choice behind + on 30 Dec too: 1324:107817, AR 1324:107886, PC 1324:107955, AR 1324:108272. An album chosen: 1331:108247, AR 1331:108343, PC 1331:108442, AR 1331:108751 |
| P7.14 Meetings | to come, history, none coming | phone, pc | 407:50272, 408:84872, 408:84928 / 408:85024; AR 408:244624 | yes | 30 Dec, compared: `#meetings-full`, `-history`, `-none`, and nothing found, loading, not loaded, offline |
| P7.14 Meetings | a meeting, what was added, closed | phone, pc | 407:50491, 408:84835 / 408:85024; AR 408:244915 | yes | 30 Dec, compared: `#meetings-open`, `-coming`, `-guest`, `-files`, `-closed`, `-gone`, `-long` |
| P7.14 Meetings | add to it | phone, pc | 407:50555 | yes | 30 Dec, compared: `#meetings-add`, `-addtext`, `-addfile`, `-addbig`, `-notadded`. "A question for everyone" is left for later |
| P7.14 Meetings | new, its people, place missing, not sent | phone, pc | 407:50306, 407:50396, 408:84989, 408:84947 | yes | 30 Dec, compared: `#meetings-formfilled`, `-formpeople`, `-formfound`, `-formnoplace`, `-formnotsent`, `-formedit`. Chosen people have a cross that takes them off, not an arrow |
| P7.14 Meetings | report, who came, saved, who can see it | phone, pc | 408:84604, 408:84673, 408:84727, 408:84782 | yes | 30 Dec, compared: `#meetings-report`, `-came`, `-saved`, `-see`, `-reportempty`, `-reportnotsaved` |
| P7.14 Meetings | the invitation in Inbox | phone | 407:50456 | yes | 30 Dec, compared: the note's kind `meeting`: invited, moved, added, cancelled |
| P7.01 to P7.14 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address of the phase in French, PC and phone: the timetable's ⋯ menu grows to its longest line (320 at most), the group sheet's button says Supprimer, two answers of the profile questions shortened, the meeting's buttons share the width |
| P7.01 to P7.14 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address photographed, PC and phone; meetings, tasks and tickets looked at: nothing to fix |

## Phase 8 (Figma page 7:92)

Started 24 Dec with P8.10, which phase 5 needed. The other rows are listed when their screens start.

| Screen | State | Form | Figma | Match | Notes |
|---|---|---|---|---|---|
| P8.10 Your pictures and videos | full | phone, pc | 375:60514 / 375:60698 | yes | 24 Dec: `#my-pictures-full`, `-phone`. Figma first: words over a line, newest album on top, a way back on PC. An album of another year says its year |
| P8.10 Your pictures and videos | videos | phone | 375:60586 | yes | 24 Dec: `#my-pictures-videos-phone` |
| P8.10 Your pictures and videos | loading | phone | 375:60640 | yes | 24 Dec: `#my-pictures-loading-phone`; the same on PC |
| P8.10 Your pictures and videos | didn't load | phone | 375:60671 | yes | 24 Dec: `#my-pictures-error-phone`; the same on PC. Says to check the connection only when there is none |
| P8.10 Your pictures and videos | Arabic: full | phone, pc | 375:63868 / 375:64321 | yes | 24 Dec: `#my-pictures-full-ar`, `-phone`. Figma's month and event words follow the app's (جانفي, حدث) |
| P8.10 Your pictures and videos | French: full | phone | 471:706933 | yes | 24 Dec: `#my-pictures-full-fr-phone` |
| P8.10 Your pictures and videos | the row in Me | phone, pc | 32:3992 / 32:4414 | yes | 24 Dec: `#me-full`, `-phone`; no row while nothing is tagged |
| P8.02 Inactive members | full | phone, pc | 300:37452 / 300:31187 | yes | 30 Dec: `#inactive-full`, `-phone`. The way back on PC drawn in Figma on 30 Dec; the entry rows in People too (715:158878, 715:159374, 715:159126, 715:159469) |
| P8.02 Inactive members | two picked | phone, pc | 300:37526 / 300:31692 | yes | 30 Dec: `#inactive-picked`; on a phone only Remove their titles, full width |
| P8.02 Inactive members | remove their titles | phone, pc | 300:37618 / 300:32207 | yes | 30 Dec: `#inactive-remove`, `-keeps`, `-removing`; Media team drawn in 415:94968 |
| P8.02 Inactive members | titles removed, with Undo | phone, pc | 300:37653 / 300:32751 | yes | 30 Dec: `#inactive-removed` |
| P8.02 Inactive members | not removed | pc | 300:33267 | yes | 30 Dec: `#inactive-notremoved`; the same on a phone |
| P8.02 Inactive members | nobody, loading, didn’t load, offline, a long name | pc | 300:33748, 34269, 34716, 35176 | yes | 30 Dec: `#inactive-empty`, `-loading`, `-error`, `-offline`, `-long`; the same on a phone. The empty page shows the person icon |
| P8.02 Inactive members | Arabic | phone, pc | 302:37725 to 302:43773 | yes | 30 Dec: `#inactive-full-ar`, every sheet and the bottom bar on a phone |
| P8.03 Active again | full, giving back, given, nobody | phone, pc | 300:37701, 37740 / 300:35622, 36078, 36555, 37005 | yes | 30 Dec: `#inactive-again`, `-give`, `-given`, `-againempty`; on a phone the row opens the sheet |
| P8.04 Attendance of one person | full, correcting, not saved, nothing yet | phone, pc | 301:122707, 122775 / 301:121546, 121797, 122066, 122275, 122500 | yes | 30 Dec: `#person-came`, `-camefix`, `-camenotsaved`, `-camenone`, `-cameloading`, `-cameerror`. “Checked in more than 15 minutes late” says what late means; a session whose attendance wasn’t taken says so (drawn 30 Dec, the open day’s row) |
| P8.04 Attendance of one person | Arabic | phone | 302:43773 | yes | 30 Dec: `#person-came-ar-phone`, `-camefix-ar-phone` |
| P8.01 Badges and stars | a member’s: full, a badge, one without a text, one to get | phone, pc | 316:52038, 52102, 52157, 52212 | yes | 30 Dec: `#my-badges-full`, `-one`, `-plain`, `-some`, `-ahead`; the page stays whole behind the sheet. On a team and Builder come with phase 6 |
| P8.01 Badges and stars | a member’s: none yet, loading, didn’t load, offline | phone, pc | 316:52277, 52339, 52391 | yes | 30 Dec: `#my-badges-empty`, `-loading`, `-error`, `-offline` |
| P8.01 Badges and stars | the note of a new badge | phone | 316:52366 | yes | 30 Dec: `#inbox-kinds` |
| P8.01 Badges and stars | the list, a new badge, by hand, too big, no name, saving, not saved | pc | 316:52445, 52955, 53476, 53997, 54472, 54947, 55472, 55994 | yes | 30 Dec: `#badges-full`, `-new`, `-edit`, `-two`, `-hand`, `-toobig`, `-noname`, `-saving`, `-notsaved`. The way back on PC drawn in Figma on 30 Dec |
| P8.01 Badges and stars | give a badge | pc | 316:56522; who has it 1320:59184, AR 1320:59314, phone 1320:59444, AR 1320:59559 | yes | 30 Dec: `#badges-give`; who has it, with a way to take it back: `-holders`, drawn on 30 Dec from the app |
| P8.01 Badges and stars | to confirm, three selected, confirmed, nothing | pc | 316:57063, 57563, 58074, 58553 | yes | 30 Dec: `#badges-waiting`, `-picked`, `-confirmed`, `-none` |
| P8.01 Badges and stars | star rules, stars to give, given, none | pc | 316:59002, 59469, 59939, 60402 | yes | 30 Dec: `#badges-rules`, `-every`, `-points`, `-addrule`, `-decide`, `-due`, `-stargiven`, `-duenone` |
| P8.01 Badges and stars | the whole admin side on a phone | phone | 1319:55553, 55841, 56169, 56453, 56759, 56957; AR 1319:55697, 56005, 56311, 56606, 56858, 57065 | yes | 30 Dec: the same addresses with `-phone`; Not now and Confirm go under the name, the chosen tab comes into view. Drawn on 30 Dec from the app |
| P8.01 Badges and stars | on the public profile | phone, pc | 316:60851 | yes | 30 Dec: `#pp-badges` |
| P8.01 Badges and stars | Arabic | phone, pc | 316:61357 to 316:67238 | yes | 30 Dec: `#badges-full-ar`, `#my-badges-full-ar`, every sheet on a phone |
| P8.05 Your year recap | a person’s own: opening, the year, numbers, stars, pictures, one picture, the ones they took, the light, thank you | phone, pc | 305:44961 to 45200, 374:30333 to 30462, 305:45530 | yes | 30 Dec: `#recap-opening`, `-year`, `-numbers`, `-stars`, `-pictures`, `-picture`, `-took`, `-light`, `-thanks`. Roboko and Hack It come with phase 6; views and places in a picture don’t exist |
| P8.05 Your year recap | loading, not ready, didn’t load, not on the Media team, no pictures, saved, not saved, long name | phone, pc | 305:45200, 45232, 45270, 45402, 45466, 375:29558, 29594, 29630 | yes | 30 Dec: `#recap-loading`, `-waiting`, `-later`, `-none`, `-lost`, `-error`, `-nomedia`, `-noposts`, `-saved`, `-notsaved`, `-long` |
| P8.06 Making the year recaps | full, someone with nothing, preparing, ready, sent, not sent | pc | 302:33222, 34341, 34855, 35414, 35970, 36528 | yes | 30 Dec: `#recapadmin-full`, `-nothing`, `-preparing`, `-ready`, `-sent`, `-notsent`, `-days`, `-reads`. The way back on PC and “Order and list” drawn in Figma on 30 Dec |
| P8.06 Making the year recaps | the note, the row in Me | phone | 302:37086, 37111 | yes | 30 Dec: `#inbox-kinds`, `#me-full` |
| P8.06 Making the year recaps | the same page on a phone | phone | 1319:57173; AR 1319:57283 | yes | 30 Dec: the same addresses with `-phone`. Drawn on 30 Dec from the app |
| P8.11 Recap templates | the list, add a template | pc, phone | 376:65655, 66148, 457:59868, 60086; removing one 1320:56319, AR 1320:56405, phone 1320:56509, AR 1320:56570 | yes | 30 Dec: `#recapadmin-templates`, `-add`, `-addnone`, `-remove`, `-notsaved`; the cross on each row, removing one and the way back on PC drawn on 30 Dec |
| P8.11 Recap templates | the editor: a screen, a text layer, stars, background not read, add a screen, add a layer | pc, phone | 377:58594, 58980, 59376, 59767, 60159, 60601, 457:60356 to 62420 | yes | 30 Dec: `#recapedit-full`, `-text`, `-number`, `-unread`, `-sending`, `-addscreen`, `-added`, `-addlayer`, `-without`, `-play` |
| P8.09 Edit one recap | a picture, the pictures, one removed, add a screen, added, empty text, saving, saved, not saved | pc, phone | 330:48866 to 53463, 457:46524 to 49523 | yes | 30 Dec: `#recapedit-person`, `-sheet`, `-removed`, `-choose`, `-personadd`, `-personadded`, `-emptytext`, `-saving`, `-saved`, `-notsaved`, `-reset`; drawn on 30 Dec from the app: Back to the template 1320:57080 (AR 1320:57328, phone 1320:57577, AR 1320:57825), choosing pictures 1320:57162 (AR 1320:57410, phone 1320:57660, AR 1320:57908), and the way back on PC |
| P8.08 Alumni | working on it | phone, pc | 395:35828, 395:35853; Arabic 395:35897, 395:35952; French 471:698718 | yes | 30 Dec: `#alumni`. In Arabic the trace starts from the right, in Figma too since 30 Dec. Opens from Ctrl+K and /club/alumni; its row in Club comes with phase 6 |

| P8.01 to P8.11 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address of the phase in French, PC and phone, 248 pictures: nothing cut; 34 marks (? : ;) kept on the line of their word, and a test for it |
| P8.01 to P8.11 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address of the phase in Frostlight, PC and phone, 248 pictures: nothing to fix |
## Phase 9. Logistics (Figma page 76:202)

| Screen | State | Devices | Figma | Built | Matched |
|---|---|---|---|---|---|
| P9.01 Inventory | full, an item open | pc | 334:41932 | yes | 23 Dec: `#inv-full`, `-ar` (365:76952), `-day`, `-fr`; English and Arabic compared. The stand-in picture is a smaller cut than Figma's, so its crop differs |
| P9.01 Inventory | full, no item open | pc | 1163:340347 | yes | 23 Dec: `#inv-closed`; Add an item is the blue button, as in the states without a panel. Drawn 25 Dec, Night English |
| P9.01 Inventory | an item with nothing lent | pc | 334:42565 | yes | 23 Dec: `#inv-nolent`; compared |
| P9.01 Inventory | an item without a photo | pc | 334:43184 | yes | 23 Dec: `#inv-nophoto`; compared |
| P9.01 Inventory | photo options | pc | 334:43809 | yes | 23 Dec: `#inv-photo`, `-ar`; English compared |
| P9.01 Inventory | photo being changed | pc | 948:128091 | yes | 23 Dec: `#inv-uploading`, `-ar` (954:302515); drawn 23 Dec; both compared |
| P9.01 Inventory | photo stopped, with Retry | pc | 948:128310 | yes | 23 Dec: `#inv-stopped`, `-ar` (954:302734), `-fr` (948:130416); all three compared |
| P9.01 Inventory | photo too big, not a picture, not saved | pc | 1163:340674, 1163:341024, 1163:341374 | yes | 23 Dec: `#inv-big` (F-413), `#inv-wrong` (F-415), `#inv-notsaved`; the same row and message with other words. Drawn 25 Dec, Night English |
| P9.01 Inventory | photo removed, with Undo | pc | 948:128531 | yes | 23 Dec: `#inv-removed`, `-ar` (954:302955); both compared |
| P9.01 Inventory | photo not removed | pc | 948:128748 | yes | 23 Dec: `#inv-notremoved`, `-ar` (954:303170); both compared |
| P9.01 Inventory | search | pc | 334:44449 | yes | 23 Dec: `#inv-search`; compared |
| P9.01 Inventory | running low | pc | 334:44970 | yes | 23 Dec: `#inv-low`; compared |
| P9.01 Inventory | lent out | pc | 355:70198 | yes | 23 Dec: `#inv-lent`; compared |
| P9.01 Inventory | nothing found | pc | 334:45472 | yes | 23 Dec: `#inv-nothing`; compared |
| P9.01 Inventory | no items for the filters | pc | 948:128968 | yes | 23 Dec: `#inv-nomatch`, `-ar` (954:303388); drawn 23 Dec; both compared |
| P9.01 Inventory | more | pc | 355:70544 | yes | 23 Dec: `#inv-more`; compared |
| P9.01 Inventory | grid | pc | 365:75993 | yes | 23 Dec: `#inv-grid`; compared |
| P9.01 Inventory | loading | pc | 334:45942 | yes | 23 Dec: `#inv-loading`; compared |
| P9.01 Inventory | not loaded | pc | 334:46441 | yes | 23 Dec: `#inv-error`; compared |
| P9.01 Inventory | offline | pc | 334:46892 | yes | 23 Dec: `#inv-offline`; compared |
| P9.01 Inventory | no items yet | pc | 334:47496 | yes | 23 Dec: `#inv-none`; compared |
| P9.01 Inventory | full | phone | 334:47948 | yes | 23 Dec: `#inv-full-phone`, `-ar` (365:82489); both compared. The app's bottom bar shows under it, as on the other Manage pages |
| P9.01 Inventory | grid | phone | 365:76456 | yes | 23 Dec: `#inv-grid-phone`; compared |
| P9.01 Inventory | search | phone | 334:48043 | yes | 23 Dec: `#inv-search-phone`; compared |
| P9.01 Inventory | loading | phone | 334:48090 | yes | 23 Dec: `#inv-loading-phone`; compared |
| P9.01 Inventory | no items yet | phone | 334:48148 | yes | 23 Dec: `#inv-none-phone`; compared |
| P9.01 Inventory | long names | phone, pc | 1163:342443 / 1163:341721 | yes | 23 Dec: `#inv-long`; names wrap, nothing is cut. Drawn 25 Dec, Night English |
| P9.01 Inventory | may only look | phone, pc | 1163:342082 | yes | 23 Dec: `#inv-view`: no Add an item, Lend, Edit or Categories. Drawn 25 Dec, Night English |
| P9.01 Inventory | more | phone | 976:73827 | yes | 23 Dec: `#inv-more-phone`, `-ar` (976:73917); drawn 23 Dec: Add an item is its first row, since a phone has no room for the button; both compared |
| P9.01 Inventory | item removed, with Undo | pc | 971:152560 | yes | 23 Dec: `#inv-gone`, Arabic drawn (971:154181); drawn 23 Dec; English compared |
| P9.01 Inventory | item not removed | pc | 1164:96117 | yes | 23 Dec: `#inv-notgone`; the same line in red. Drawn 25 Dec, Night English |
| P9.01 Inventory | item added | pc | 386:46052 | yes | 23 Dec: `#inv-added`; compared |
| P9.01 Inventory | own fields in the panel | pc | 1067:493106 | yes | 24 Dec: `#inv-fields`, `-ar` (1067:493431); drawn 24 Dec; both compared |
| P9.01 Inventory | grid, one height per row, the whole photo on white | phone, pc | 365:75993, 365:76456 | yes | 24 Dec: `#inv-grid`, `-phone`, `-ar`; changed 24 Dec from your remark; compared |
| P9.02 Item | full | pc | 335:32497 | yes | 23 Dec: `#it-full`, `-ar` (358:78738), `-fr`; all three compared. The stand-in picture is a smaller cut than Figma's, so its crop differs |
| P9.02 Item | nothing lent | pc | 335:32981 | yes | 23 Dec: `#it-nolent`; compared |
| P9.02 Item | no photo, no description | pc | 335:33439 | yes | 23 Dec: `#it-bare`; compared. Nothing is in the cabinet, so Write off is not there |
| P9.02 Item | own fields | pc | 975:72711 | yes | 23 Dec: `#it-fields`, Arabic drawn (975:73328); drawn 23 Dec; English compared |
| P9.02 Item | write off | pc | 335:33906 | yes | 23 Dec: `#it-writeoff`, `-ar` (358:79443); both compared |
| P9.02 Item | write off without a reason | pc | 335:34410 | yes | 23 Dec: `#it-noreason`; compared |
| P9.02 Item | written off, with Undo | pc | 335:34917 | yes | 23 Dec: `#it-writtenoff`; compared |
| P9.02 Item | not saved | pc | 335:35405 | yes | 23 Dec: `#it-notsaved`; compared |
| P9.02 Item | full | phone | 335:35895 | yes | 23 Dec: `#it-full-phone`, `-ar` (358:83315); both compared |
| P9.02 Item | no photo, no description | phone | 335:35956 | yes | 23 Dec: `#it-bare-phone`; compared |
| P9.02 Item | photo options | phone | 335:36003 | yes | 23 Dec: `#it-photo-phone`, `-ar` (358:83579); both compared |
| P9.02 Item | loading | phone | 335:36088 | yes | 23 Dec: `#it-loading-phone`; compared |
| P9.02 Item | more | phone | 975:72866 | yes | 23 Dec: `#it-menu-phone`, `-ar` (975:73408); drawn 23 Dec; both compared |
| P9.02 Item | write off | phone | 975:72908 | yes | 23 Dec: `#it-writeoff-phone`, `-ar` (975:73450); drawn 23 Dec; both compared |
| P9.02 Item | written off, with Undo | phone | 975:72977 | yes | 23 Dec: `#it-writtenoff-phone`, `-ar` (975:73519); drawn 23 Dec; both compared |
| P9.02 Item | own fields | phone | 975:73029 | yes | 23 Dec: `#it-fields-phone`, `-ar` (975:73571); drawn 23 Dec; both compared |
| P9.02 Item | not loaded, no longer there, offline, history loading and not loaded | phone, pc | 1164:94592, 1164:94756, 1164:94424, 1164:96637, 1164:96823, 1164:96459 | yes | 23 Dec: `#it-error`, `#it-gone`, `#it-offline`, `#it-historyloading`, `#it-historyerror`; the inventory's own blocks; looked at. PC loading `#it-loading` too. Drawn 25 Dec, Night English |
| P9.02 Item | long name | phone, pc | 1164:94292 / 1164:93963 | yes | 23 Dec: `#it-long`; it wraps, nothing is cut. Drawn 25 Dec, Night English |
| P9.02 Item | may only look | phone, pc | 1164:94359 / 1164:94138 | yes | 24 Dec: `#it-view` (no buttons; who has it opens the borrower). Drawn 25 Dec, Night English |
| P9.02 Item | shown on the public list, not saved | phone, pc | 1213:103193, 1213:103458 | yes | 25 Dec: `#it-listnotsaved`, `-phone`, `-ar` (1213:103373, 1213:103528); the row is in every item frame of P9.01 and P9.02; hidden: `#it-unlisted`; drawn 25 Dec; compared |
| P9.02 Item | add more | phone, pc | 1067:491594, 1067:491992 | yes | 24 Dec: `#it-addmore`, `-phone`, `-ar` (1067:491793, 1067:492087); drawn 24 Dec; compared |
| P9.02 Item | added more, with Undo | phone, pc | 1067:492580, 1067:492934 | yes | 24 Dec: `#it-added`, `-phone`; drawn 24 Dec; compared |
| P9.02 Item | write off: a typed number, more than are there | pc | 1067:492182 | yes | 24 Dec: `#it-writeall`; the number is typed above 10; drawn 24 Dec; compared |
| P9.03 New or edit item | new | pc | 339:36821 | yes | 23 Dec: `#itf-new`, `-ar` (365:104763); both compared |
| P9.03 New or edit item | filled | pc | 339:37456 | yes | 23 Dec: `#itf-filled`, `-ar` (365:105591), `-fr`; all three compared |
| P9.03 New or edit item | photo uploading | pc | 339:38095 | yes | 23 Dec: `#itf-uploading`; compared |
| P9.03 New or edit item | photo too big, not a photo | pc | 339:38732, 339:39368 | yes | 23 Dec: `#itf-big` (F-413), `#itf-wrong` (F-415); both compared |
| P9.03 New or edit item | photo stopped | phone, pc | 1164:98811 | yes | 23 Dec: `#itf-stopped` (F-502); the same line with other words. Drawn 25 Dec, Night English |
| P9.03 New or edit item | no name | pc | 339:40004 | yes | 23 Dec: `#itf-noname`; compared |
| P9.03 New or edit item | already there | pc | 339:40643 | yes | 23 Dec: `#itf-there`; compared |
| P9.03 New or edit item | same code, other name | pc | 355:73483 | yes | 23 Dec: `#itf-other`; compared |
| P9.03 New or edit item | own field | pc | 339:41288 | yes | 23 Dec: `#itf-own`, `-ar` (365:110579); both compared |
| P9.03 New or edit item | new field without a name | pc | 971:151691 | yes | 23 Dec: `#itf-newfield`, Arabic drawn (971:153312); drawn 23 Dec; English compared |
| P9.03 New or edit item | code used by another item | pc | 971:151958 | yes | 23 Dec: `#itf-codetaken`, Arabic drawn (971:153579); drawn 23 Dec; English compared |
| P9.03 New or edit item | fewer than are lent | pc | 971:152232 | yes | 23 Dec: `#itf-fewer`, Arabic drawn (971:153853); drawn 23 Dec; English compared |
| P9.03 New or edit item | saving, not saved | pc | 339:41928, 339:42568 | yes | 23 Dec: `#itf-saving`, `#itf-notsaved`; both compared |
| P9.03 New or edit item | remove blocked while lent | pc | 339:43213 | yes | 23 Dec: `#itf-remove`; compared. Open the loans waits for P9.06 |
| P9.03 New or edit item | new, filled | phone | 339:43822, 339:43875 | yes | 23 Dec: `#itf-new-phone`, `#itf-filled-phone`, `-ar` (365:118013, 365:118139); all compared |
| P9.03 New or edit item | edit | phone | 971:152506 | yes | 23 Dec: `#itf-edit-phone`, `-ar` (971:154127); drawn 23 Dec; both compared |
| P9.03 New or edit item | category menu, new category, already there | phone, pc | 1067:497577, 1067:497849, 1067:498126, 1069:86479, 1069:86546 | yes | 24 Dec: `#itf-category`, `#itf-newcategory`, `#itf-categorythere`, `-phone`, `-ar`; drawn 24 Dec; compared. 25 Dec: the menu ran to the window's edge, now as wide as its box, long names on two lines |
| P9.03 New or edit item | new field with the names offered, own fields and their order | phone, pc | 1067:498407, 1067:498686, 1069:86627, 1069:86705 | yes | 24 Dec: `#itf-names`, `#itf-order`, `-phone`, `-ar`; drawn 24 Dec; compared. A long value stays on one line in its box until the shared "Add a field" is in |
| P9.08 Categories | full | pc | 339:43930 | yes | 23 Dec: `#cat-full`, `-ar` (358:114727); both compared |
| P9.08 Categories | rename | pc | 339:44440 | yes | 23 Dec: `#cat-rename`, `-ar` (358:115083); both compared |
| P9.08 Categories | merge | pc | 339:44953 | yes | 23 Dec: `#cat-merge`; compared |
| P9.08 Categories | merged, with Undo | pc | 339:45478 | yes | 23 Dec: `#cat-merged`; compared |
| P9.08 Categories | add | pc | 339:45985 | yes | 23 Dec: `#cat-add`; compared |
| P9.08 Categories | name taken, code taken | pc | 339:46505, 355:73258 | yes | 23 Dec: `#cat-nametaken`, `#cat-codetaken`; both compared |
| P9.08 Categories | a category without items | pc | 971:152911 | yes | 23 Dec: `#cat-empty`, Arabic drawn (971:154460); drawn 23 Dec; English compared. Remove takes the place of Merge |
| P9.08 Categories | not saved | pc | 971:153116 | yes | 23 Dec: `#cat-notsaved`, Arabic drawn (971:154574); drawn 23 Dec; English compared |
| P9.08 Categories | full | phone | 339:47031 | yes | 23 Dec: `#cat-full-phone`, `-ar` (358:120957); both compared |
| P9.08 Categories | options, rename, add, merge | phone | 975:73075, 975:73137, 975:73204, 975:73271 | yes | 23 Dec: `#cat-options-phone`, `#cat-rename-phone`, `#cat-add-phone`, `#cat-merge-phone`, `-ar` (975:73617, 975:73679, 975:73746, 975:73813); drawn 23 Dec; all compared |
| P9.08 Categories | no name or code, not merged, none yet, loading, not loaded, offline, may only look | phone, pc | 1164:98557, 1164:97213, 1164:97398, 1164:97590, 1164:97803, 1164:97994, 1164:98223 | yes | 23 Dec: `#cat-noname`, `#cat-notmerged`, `#cat-none`, `#cat-loading`, `#cat-error`, `#cat-offline`, `#cat-view`; looked at, except loading. Drawn 25 Dec, Night English |
| P9.01 Inventory | export: which rows, what appears, PDF or CSV | pc | 1032:389528 | yes | 24 Dec: `#inv-export`, `-ar` (1034:78271), `-fr` (1034:80739); one window for every list (`shared/export`); compared |
| P9.01 Inventory | export, not made | pc | 1036:176320 | yes | 24 Dec: `#inv-exportfailed`; drawn 24 Dec; compared |
| P9.01 Inventory | export | phone | 1032:389860 | yes | 24 Dec: `#inv-export-phone`, `-ar` (1034:78603); drawn 24 Dec; compared |
| P9.01 Inventory | export: "Leave without exporting?" | phone, pc | 1101:88373, 1101:87227 | yes | 24 Dec: `#inv-exportleave`, `-phone`, `-ar` (1101:87609, 1101:88621); a click outside, Esc, Cancel, Back and pulling down ask it once something is changed; drawn 24 Dec; compared |
| P9.01 Inventory | the PDF's own page | file | 1042:342411 | yes | 24 Dec: Export on `#inv-export`, `-ar` (1042:342465), `-fr`; every exported list has this page; drawn 24 Dec; both compared |
| P9.04 Lend | to a team | pc | 336:33633 | yes | 24 Dec: `#le-team`, `-ar` (365:88795), `-fr`, `-day`; compared |
| P9.04 Lend | to a person, choose who, without an account, more than in the cabinet, saving, lent, not saved | pc | 336:34331, 336:35013, 336:35678, 336:36330, 336:37012, 336:37711, 336:38348 | yes | 24 Dec: `#le-person`, `#le-who`, `#le-noaccount`, `#le-more`, `#le-saving`, `#le-lent`, `#le-notsaved`; the "New group" row drawn 24 Dec; compared |
| P9.04 Lend | new group, adding a member, a lead without an account | pc | 1032:388767, 1032:389081, 1039:81363 | yes | 24 Dec: `#le-group`, `-ar` (1034:77514), `#le-groupadd`, `#le-groupphone`; drawn 24 Dec; compared |
| P9.04 Lend | to a team, choose who, new group | phone | 336:38989, 336:39060, 1032:389408 | yes | 24 Dec: `#le-team-phone`, `#le-who-phone`, `#le-group-phone`, `-ar` (365:95764, 365:95904, 1034:78151); compared |
| P9.04 Lend | Lent on and Back by, today and an earlier day | pc, phone | 1200:205166, 1200:205450 | yes | 25 Dec: `#le-team`, `#le-lenton`, `#le-lentday`, `-phone`, `-ar` (1200:206277, 1200:206561); drawn 25 Dec; compared. Back by before it: `#le-early`, its words under the field |
| P9.04 Lend | add items, a letter wrong | pc, phone | 1200:205513, 1200:205809, 1200:205915, 1200:206191 | yes | 25 Dec: `#le-add`, `#le-addwrong`, `#le-addnothing`, `-phone`, `-ar` (1200:206624, 1200:206920, 1200:207026, 1200:207302); drawn 25 Dec; compared |
| P9.05 Take back | everything | pc | 336:39105 | yes | 24 Dec: `#ba-all`, `-ar` (365:96217), `-fr`; compared; replaced 25 Dec by the two steps below |
| P9.05 Take back | part of it, saving, taken back, not saved | pc | 336:39785, 336:40466, 336:41147, 336:41784 | yes | 24 Dec: `#ba-part`, `#ba-saving`, `#ba-back`, `#ba-notsaved`; compared; replaced 25 Dec by the two steps below |
| P9.05 Take back | with Pardon, pardon, nothing picked, pardoned | pc | 429:47367, 434:48228, 434:48635, 429:48182 | yes | 24 Dec: `#ba-withpardon`, `#ba-pardon`, `#ba-pardonnone`, `#ba-pardoned`; compared; replaced 25 Dec by the two steps below |
| P9.05 Take back | part of it, with Pardon, pardon | phone | 336:42423, 429:48722, 434:49042 | yes | 24 Dec: `#ba-part-phone`, `#ba-withpardon-phone`, `#ba-pardon-phone`, `-ar` (365:104442, 429:52254, 434:51451); compared; replaced 25 Dec by the two steps below |
| P9.05 Take back | which came back, how many, something happened | pc | 1193:199230, 1193:199526, 1193:199802 | yes | 25 Dec: `#ba-tick`, `#ba-count`, `#ba-happened`, `-ar` (1193:200324, 1193:200620, 1193:200896); drawn 25 Dec; compared. One item: `#ba-one`, the second step alone |
| P9.05 Take back | which came back, how many, something happened | phone | 1193:200100, 1193:200180, 1193:200241 | yes | 25 Dec: `-phone`, `-ar-phone` (1193:201194, 1193:201274, 1193:201335); drawn 25 Dec; compared |
| P9.06 Loans | out now | pc | 337:35663 | yes | 24 Dec: `#lo-out`, `-ar` (358:99251), `-fr`; compared |
| P9.06 Loans | search, history, nothing out, loading, not loaded | pc | 337:36172, 337:36654, 337:37188, 337:37640, 337:38125 | yes | 24 Dec: `#lo-search`, `#lo-history`, `#lo-none`, `#lo-loading`, `#lo-error`; compared; with nothing out, a quiet History button is not in Figma |
| P9.06 Loans | out now, nothing out | phone | 337:38578, 337:38637 | yes | 24 Dec: `#lo-out-phone`, `-ar` (358:100832), `#lo-none-phone`; compared; More (History, Export) is not in Figma |
| P9.06 Loans | export what is out, and the history | phone, pc | 1108:88725, 1108:88946, 1108:89198 | yes | 24 Dec: `#lo-export`, `-ar`, `-phone`, `#lo-historyexport`; the same window; drawn 24 Dec; compared, the history in Arabic and French on PC only looked at |
| P9.06 Loans | items open, a take back corrected, correct, can’t be corrected | pc | 1200:202931, 1200:203130, 1200:203367, 1200:203513 | yes | 25 Dec: `#lo-out`, `#lo-historycorrected`, `#lo-correct`, `#lo-correctgone`, `-ar` (1197:200680, 1197:200879, 1197:201025, 1197:201171); drawn 25 Dec; compared |
| P9.06 Loans | the same | phone | 1200:203659, 1200:203743, 1200:203829, 1200:203870 | yes | 25 Dec: `-phone`, `-ar-phone` (1197:201317, 1197:201401, 1197:201487, 1197:201528); drawn 25 Dec; compared |
| P9.07 Borrower | a team | pc | 337:38676 | yes | 24 Dec: `#bo-team`, `-ar` (340:66086), `-fr`; compared |
| P9.07 Borrower | a person, without an account, receipt | pc | 337:39140, 337:39603, 337:40056 | yes | 24 Dec: `#bo-person`, `#bo-noaccount`, `#bo-receipt`; compared; the receipt's line to sign on was drawn first (337:40514); a reminder is hidden live until the Inbox |
| P9.07 Borrower | link to an account, choose and picked | pc, phone | 1023:74472, 1023:74533, 1023:74583, 1023:74626 | yes | 24 Dec: `#bo-link`, `#bo-linked`, `-phone`, `-ar` (1023:74955, 1023:74998); drawn 24 Dec; compared |
| P9.07 Borrower | a group, a lead without an account, edit the group | pc, phone | 1036:175984, 1039:81636, 1036:176174, 1036:176131, 1039:81732, 1036:176268 | yes | 24 Dec: `#bo-group`, `#bo-groupphone`, `#bo-editgroup`, `-phone`, `-ar` (1036:177206, 1036:177353, 1036:177490); drawn 24 Dec; compared; on phone what was given back keeps its two lines |
| P9.07 Borrower | a team | phone | 337:40527 | yes | 24 Dec: `#bo-team-phone`, `-ar` (340:66956); compared; on phone what was given back keeps its two lines |
| P9.07 Borrower | each item taken back on its own | pc, phone | 1200:211420, 1200:211577 | yes | 25 Dec: `#bo-team`, `-phone`, `-ar` (1200:211629, 1200:211786); drawn 25 Dec; compared |
| P9.07 Borrower | receipt, the page and its window | pc | 1200:211838, 1200:211877 | yes | 25 Dec: `#bo-receipt`, `-ar` (1200:211981, 1200:212020), `-fr`; the window shows the PDF’s own pages; the PDF itself opened in the three languages; drawn 25 Dec; compared |
| P9.09 My loans | full | pc | 337:40655 | yes | 24 Dec: `#ml-full`, `-ar` (340:46561), `-fr`; compared |
| P9.09 My loans | full, nothing | phone | 337:40571, 337:40625 | yes | 24 Dec: `#ml-full-phone`, `-ar` (340:46433), `#ml-none-phone`; compared |
| P9.09 My loans | items open, for whoever sees the inventory | pc, phone | 337:40655, 337:40571 | yes | 25 Dec: `#ml-full`, without links `#ml-nolinks`; a back arrow on PC; compared |
| P9.10 Add from a file | choose, not read, no Name column, reading, new, added to, not added, adding, added, undo, can't undo | pc | 356:67200, 356:67658, 356:68122, 356:68586, 356:69041, 356:69566, 356:70085, 356:70567, 356:71087, 356:71545, 356:71993 | yes | 24 Dec: `#sf-choose`, `#sf-notread`, `#sf-noname`, `#sf-reading`, `#sf-new`, `#sf-to`, `#sf-out`, `#sf-adding`, `#sf-added`, `#sf-undo`, `#sf-stuck`; compared. While adding, Cancel is greyed |
| P9.10 Add from a file | choose, added to, added | phone | 358:68359, 358:68404, 358:68466 | yes | 24 Dec: `#sf-choose-phone`, `#sf-to-phone`, `#sf-added-phone`, `-ar`; compared |
| P9.10 Add from a file | photos being sent, not sent, undone, not saved, the inventory changed | phone, pc | 1126:191130, 1126:191435, 1126:191758, 1126:192017, 1126:192482 | yes | 25 Dec: `#sf-photos`, `#sf-notsent`, `#sf-undone`, `#sf-notsaved`, `#sf-changed`, `-phone` (1126:191333, 1126:191647, 1126:191938, 1126:192349, 1126:192814), `-ar`; drawn 24 Dec; compared |
| P9.10 Add from a file | new, not added | phone | 1126:193998, 1126:194182 | yes | 25 Dec: `#sf-new-phone`, `#sf-out-phone`, `-ar`; drawn 24 Dec; compared |
| P9.10 Add from a file | too many rows, two names apart, the cabinet full, offline, long name | phone, pc | 1164:99157, 1164:99305, 1164:99513, 1164:99732; the cabinet full is `new` with more rows | yes | 24 Dec: `#sf-toomany`, `#sf-apart`, `#sf-full`, `#sf-offline`, `#sf-long`. Drawn 25 Dec, Night English |
| P9.11 Public components | member, with counts, list, one component, nothing found | pc | 340:42088, 340:42571, 364:74212, 340:44000, 340:44498 | yes | 25 Dec: `#pc-member`, `-ar` (365:119159), `#pc-counts`, `#pc-list`, `#pc-one`, `#pc-nothing`; compared. The public note is the app's long answer box, higher than drawn, as an item's Description; Manage shows at the top for who may |
| P9.11 Public components | manage, add one, removed, loading, not loaded, none yet | pc | 1138:91219, 1138:91394, 1138:91493, 1138:91665, 1138:91860, 1138:92033 | yes | 25 Dec: `#pc-manage`, `#pc-add`, `-ar` (1138:92206, 1138:92290), `#pc-removed`, `#pc-loading`, `#pc-error`, `#pc-none`; drawn 25 Dec; compared |
| P9.11 Public components | member, list, manage, one component, add one | phone | 340:44943, 364:74433, 1138:93519, 1138:93574, 1138:93663 | yes | 25 Dec: `#pc-member-phone`, `#pc-list-phone`, `#pc-manage-phone`, `#pc-one-phone`, `#pc-add-phone`, `-ar` (365:120710, 1138:93760, 1138:93815, 1138:93904); compared |
| P9.11 Public components | a note, no match, offline, an added one, no name, not saved | phone, pc | 1164:99942, 1164:100121, 1164:100306, 1164:100475, 1164:203123, 1164:203349, 1164:202920 | yes | 25 Dec: `#pc-note`, `#pc-nomatch`, `#pc-offline`, `#pc-added`, `#pc-noname`, `#pc-notsaved`. Drawn 25 Dec, Night English |
| P9.11 Public components | synced | pc | 340:43522 | no | Sync sends the list to wameedh.tech: with the website |
| P9.01 to P9.11 | French, once for the phase | phone, pc | the French frames | yes | 25 Dec: every Logistics address in French, PC and phone, 400 pictures looked at: nothing cut; Pardon renamed Excuser, no-break spaces before : ; ? ! |
| P9.01 to P9.11 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 25 Dec: every Logistics address in Frostlight, PC and phone, 400 pictures looked at: nothing to fix |
| Every list, Export | People, Past years, Applications, Contacts, Secretary, Timetables, the year calendar: the shared window | phone, pc | 1032:389528 (Loans' window, the same component) | yes | 25 Dec: Export on `#people-full`, `#past-full`, behind ⋯ on `#applications-full`, `#contacts-full`, `#papers-full`, `#timetables-full`, `#timetables-year`; Contacts on a phone, People in Arabic; a real PDF made from each and looked at. A long heading takes several lines; a column empty for everyone isn't on the page |
| Add a field | one of each kind, and the kinds offered | phone, pc | 1186:1628, 1188:1480, 1188:1530 | yes | 25 Dec: `#itf-kinds`, `#papers-parts`, `#contact-parts`, `#contact-addpart`, `-phone`, `-ar`; compared. File is offered only in Contacts, Person nowhere yet; the older frames of P7 and P9 still draw the earlier rows |
| P2.14 Inbox | full; a note open | phone, pc | 80:1172 / 80:1299; AR 244:370028 / 244:370145; FR 471:277378 / 471:277450 | yes | 25 Dec: `#inbox-full`, `-ar`, `-fr`, `-day`; Figma’s five notes. `#inbox-note`, `-message`, `-warning` on a phone: the note as it arrives (P0.46), with the way to what it is about |
| P2.14 Inbox | empty | phone | 80:1243, 244:375242 | yes | 25 Dec: `#inbox-empty`; the Inbox’s own mark in place of the workshop one drawn |
| P2.14 Inbox | loading; error | phone, pc | 142:51730, 142:51829 / 142:51987, 142:52157 | yes | 25 Dec: `#inbox-loading`, `-error` |
| P2.14 Inbox | offline | phone | 142:51910 | yes | 25 Dec: `#inbox-offline` |
| P2.14 Inbox | every kind the app writes; older notes, on their way, not loaded; signed out | phone, pc | not drawn | yes | 25 Dec: `#inbox-kinds`, `-olderloading`, `-olderfailed`, `-visitor`. 50 notes at a time |
| P2.01 to P2.19 | French, once for the phase | phone, pc | the French frames | yes | 30 Dec: every address, PC and phone: two menus cut ("Annuler ce qui est n…", "Scanner avec la ca…") now whole; the scanner's arrow in place; an error in Activity no longer touches its button; "Accepter 6" no longer leaves the phone when several are selected |
| P2.01 to P2.19 | Frostlight, once for the phase | phone, pc | the Frostlight frames | yes | 30 Dec: every address photographed, 80 pages on PC looked at, nothing to change |

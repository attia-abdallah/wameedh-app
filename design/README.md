# The Wameedh design

Signed off by abdallah on 9 Dec 2026. Figma is the source; this folder holds what can live outside it.

- **Figma file:** https://www.figma.com/design/3uarixcxdouE5SGY4vUOf7 (abdallah's Education team; file key `3uarixcxdouE5SGY4vUOf7`).
- **`screens/`:** every screen exported as an image, one folder per Figma page, plus `screens/index.csv` (page, screen, device, theme, language, state, file, Figma link). Made with `tools/export-figma.ps1`.
- **The whole file as `.fig`:** `design/figma/Wameedh app.fig`, 29 MB, saved 9 Dec and checked complete. To open it: Figma > Import. After changes in Figma, save a new local copy over it. Figma: main menu > File > Save local copy.
- **`stand-in-photos/`:** generated pictures used only in the mockups (`make_photos.py`). Never shipped: the app shows only real photos from the club Drive.

## How the file is organised

| Page | What it holds |
|---|---|
| Cover | File status and the self-check |
| 0 Identity | Colours in both themes, type scale (Latin and Arabic), spacing, radius and the concentric rule, the trace and vias, icons |
| 1 Components | Buttons, fields, rows, sheets, tab bar, PC sidebar, window frame, skeletons, state blocks, form-builder parts, each with every state and LTR/RTL |
| 2 Patterns | Phone shell, PC shell and other shared layouts |
| 3 Flow map | How screens connect, plus the hidden helper scripts and the dictionaries (English to Arabic, English to French) |
| 4 Directions | The options drawn for key screens; the chosen ones are listed in `docs/decisions/before-building.md` |
| P0 Foundations | Accounts, profile, titles and powers, people, settings, shells (P0.xx) |
| P1 Creating workshops | Workshops home, workshop page, editor, forms, applications (P1.xx) |
| P2 Running workshops | Review, check-in, messages, reminders, Telegram and Discord links (P2.xx) |
| P3 Learning space | Sessions, tasks and hand-ins, teams, mentors (P3.xx) |
| P4 Certificates | Designs, review, the certificate, public check (P4.xx) |
| P5 Media library | Library, albums, review mode, picture and video, tags (P5.xx) |
| P6 Club and projects | Club pages, achievements, opportunities, competitions, sponsors, projects, directory, news, calendar (P6.xx) |
| P7 Operations | Tasks and tickets, contacts, official papers, timetables, schedules, meetings (P7.xx) |
| P8 People | Inactive members, attendance, year recap, badges and stars (P8.xx) |
| P9 Logistics | Inventory, loans, categories, public components, add from a file (P9.xx) |
| Archive | Earlier versions kept on purpose |

Screen codes (P1.03 and so on) match `docs/screen-map.md`. Each phase page has one section per screen.

## Frame names

`CODE Name / device / theme / language / state`, for example `P3.02 Task / phone / night / en / handed in`.

- device: `phone` (393 × 852) or `pc` (1440 × 900); public web pages use their own width
- theme: `night` or `frostlight`
- language: `en`, `ar` (right to left) or `fr`. French exists in Night only: Frostlight only changes colours
- state: full, loading, empty, error, offline, blocked, long text, and the screen's own steps

About 9,250 screen frames in all: around 1,850 per theme and language, for about 170 screens.

## Exporting the screens again

After any change in Figma, run `tools/export-figma.ps1` (instructions at its top; you paste your own Figma token in your terminal, it is never saved). Default: Night English, every screen and state. `-Scope Night` adds Arabic and French.

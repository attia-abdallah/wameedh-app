# Wameedh design rules (full)

Version 3.1, 7 Dec 2026 (copper only on the trace, no ease-in with sources, admin-changeable fonts, the serif wordmark; see [decisions/2026-12-07-review-answers.md](decisions/2026-12-07-review-answers.md)). Version 3, 6 Dec 2026 (evening). **The club's visual identity was approved on 6 Dec: [wameedh-identity-guide.md](../identity/wameedh-identity-guide.md) v1.0, with its tokens in `identity/tokens/` and logo masters in `identity/logo/`.** The identity guide wins on logo, colour, type, shape, the trace, warmth, imagery, voice and motion. This file applies it to the app's screens and keeps the app rules the guide doesn't cover (states, right to left, phone and PC, accessibility, enforcement). The sections that changed with the identity are marked **[Identity]**.

Version 2 was written earlier on 6 Dec. Every design rule said or decided in this project, in one place: the unslop skill, the concentric radius rule, the anti-slop research abdallah shared on 4 Dec, the anti-slop audit and its OKLCH palette, the 1 Dec "plan and design system", the repo's `DESIGN.md` and `.agents/rules/design.md` (v1.3.0), the design rationale (v1 to v4), the 25 Nov master plan's guidelines, the 6 Dec review, and abdallah's own comments in chat.

**Stack changed 7 Dec:** the app is now built in **Rust for Android, Windows and Linux**; iOS is skipped for now, and the web version is proposed as the same Rust interface compiled to WebAssembly ([decisions/2026-12-07-rust-android-windows.md](decisions/2026-12-07-rust-android-windows.md)). The rules below are about how the app looks and behaves and still apply. Lines that name Flutter or Dart (`RoundedSuperellipseBorder`, `lib/theme/tokens.dart`, `wameedh_tokens.dart`, Flutter accessibility tests) describe the intent; the Rust equivalent is chosen with the framework. iOS lines are kept for when iOS comes back.

What the app does is in [your-vision.md](your-vision.md). This file is how it looks, reads, moves and behaves.

Where sources disagree, the rule below says which one wins and why, and section 26 lists what is still open. The full unslop skill and the full anti-slop research are copied word for word in the appendices, so nothing is lost.

---

## 1. The problem these rules solve

- On 5 Dec a non-technical friend said the app still "looks like the things Claude generates". abdallah's own observation: **each element on its own isn't a big deal, the combination is.**
- An app looks AI-made because unguided generation falls to the average of public templates. That happens in three layers:
  1. **First order**, the loud defaults: purple and indigo gradients, glowing orbs, unchosen Inter, three equal cards in a row, emoji icons, sparkle buttons.
  2. **Second order**, what happens when an AI tries not to look AI: the sterile "tasteful default" (white or #161616 cards, thin grey borders, coloured dots, four stat tiles over a chart), the cream-and-serif editorial look (cream background, Instrument Serif or Fraunces, terracotta or sage, one italic word in each heading), and the "fake Linear" look (near-black, one acid green or vermilion accent, monospace everywhere, `//` prefixes, `01 02` numbering, middle-dot meta lines, `WORD —` labels, `→` on every link). Also over-corrected copy (uniform short sentences, fake typos) and forced "boldness" on working screens.
  3. **Third order**, the cracks underneath: developer context leaking into copy, fake status (LIVE, ACTIVE, VERIFIED with nothing behind it), only the happy path designed, broken nested radii, sluggish or gimmicky motion, websites squeezed into phones, broken right-to-left.
- **Removing tells is only half the job.** A clean screen that could belong to any product is the next template. The app needs things only Wameedh has: the real logo (already in `assets/logo/`), real photos from workshops and competitions, real names, real achievements, and one bold layout idea a template wouldn't choose.
- Users rarely complain about gradients; roughly a quarter of low app-store ratings come from fixable design failures: broken layouts, hidden controls, moved buttons, missing states. So functional craft gets the same weight as looks.

**Two tests for everything on screen:**
- **One-sentence reason test.** Every colour, typeface, badge, prefix, divider, animation and container must have a product reason you can say in one sentence. If not, cut it. "A tell is a choice nobody made."
- **Logo test.** Cover the logo or swap in another product's name. If the screen still fits, push the direction harder in the copy, the visual and the signature detail.

---

## 2. Direction (decided 4 Dec, applies to every screen)

| Line | Decision | What it rules out |
|---|---|---|
| Product | The IGEE club's app: find a workshop, get a seat and a ticket; for members and the board, run the club day to day | Marketing heroes, feature grids, slogans inside the app |
| Mode | **Operate** everywhere (restrained, scannable, native). **Persuade** only on the welcome screen and public showcase pages (achievements, About, sponsor pages) | Drama, big display type and decoration on working screens |
| Character | **Exact, curious, generous.** Exact because it's an engineering club, curious because it teaches, generous because first-years should never feel lost | "Clean, modern, sleek, minimal, premium" (banned words) |
| World | **An electronics lab bench at night:** circuit boards, copper traces, solder points and solder mask, instrument LEDs, an oscilloscope trace on a dark screen, labelled parts drawers. Wameedh (وميض) means a flash of light, so light is used rarely and on purpose | Cream paper and serifs, acid-green terminals, purple space |
| Focal moments | The **workshop cover**, which opens into the workshop page, and the **certificate** (its moment is the flash when it is earned; no copper frame, decided 7 Dec). The 1 Dec plan also named the **member card**, built in code as a real object with the member number in mono; the identity keeps it (its join-year resistor bands are an easter egg, section 19.1). At most one moment per screen | Rich colour anywhere else |
| Signature | The **copper trace with vias**, only where steps happen in order: sessions, application steps, track modules, years on an achievement timeline. **[Identity]** Line 2 units, vias 12 units with a 2-unit ring, turns of 45° or 90° only, starts at a filled via, each next step an open via | Copper on anything that isn't the trace: tags, badges, cards, frames, eyebrows, borders, banners, icons or labels |

Retired v4 brand moments (7 Dec): header pins and the chip-and-traces illustration. Progress through a sequence is shown by the trace; welcome and empty screens use a warm line, a real photo or the mascot when a member draws it.

Everything around the moments stays quiet: neutral surfaces, one blue accent for actions and selection, no glow.

**Process when designing anything new** (from the research's four-layer blueprint):
1. Write or reread the direction above before drawing. Stop and check with abdallah if a new surface needs its own direction.
2. **Generate wide, choose narrow:** for new key screens (achievements, home, member card, sponsor page), make 3 to 5 genuinely different directions that don't share palette, grid or type treatment, flag the most conventional one, and discard it first.
3. Tokens and components first, then screens. The codebase is what an AI copies most faithfully, so the seed screens must be right.
4. Check against the checklist (section 25), render, compare, fix in one batch. At most 2 to 3 render rounds.

---

## 3. History: what was tried and why it changed

| Version | Date | What it was | Verdict |
|---|---|---|---|
| v1 | 25 Nov | Boxy, square cards | "Looks like it's bricked last min" |
| v2 | 26 Nov | Heavy glassmorphism: blurred colour orbs, frosted cards, glowing pill buttons, springy motion | "Looks trash, looks AI generated" |
| v3 | 26 Nov | Plain iOS style, solid surfaces, one accent | "Looks old" |
| v4 | 26 Nov | Middle ground from electronics: Bricolage Grotesque + Geist, copper PCB traces, header pins, bento Today, glass only on tab bar and action bar | Base of the workshops app |
| Friend's commit | 1 Dec | "Layered frosted glass UI with ambient canvas and specular rims": orbs, rims, sheen, glows, up to 20 blurs per screen, everything a pill, headings at 800 | Removed in v1.2.0 |
| v1.2.0 | 1 Dec | Unslop pass: flat content, glass only on floating controls, concentric radii, lighter headings, platform transitions, honest error messages | Shipped |
| v1.3.0 | 4 Dec | Anti-slop pass: OKLCH status colours, copper only on traces, IBM Plex, comma-joined meta, Western digits, skeletons and retry, instant tabs, no Supabase demo note, no "Verified" badge | Shipped. Friend still says it looks like Claude made it |

**Leftovers abdallah and the audit spotted after v1.3.0 (fix in the design phase):**
- The "**Works offline**" chip on the QR ticket: a feature claim dressed as a status, same tell as "Verified". Show offline only when it's true, as a quiet line under the QR ("No connection. This ticket still scans."), otherwise nothing.
- The green "**Present**" or "Registered" chip on the ticket: always green, so it says nothing; having a ticket already means you're registered. Show "Present" only after the scan, as a change in the ticket itself (for example "Checked in at 09:12" replacing the code line).
- **Too many chips**: one per card is decoration. One chip on a screen is a signal. Biggest remaining tell.
- **Repeated cover art**: the same copper-trace pattern with a square in the middle on every card. Under the new vision a workshop without a cover shows no image at all; real photos replace it.
- **The tab bar**: a floating glass pill with a filled pill for the selected tab is every recent app's default. Prefer a plain bar with a thin indicator.
- **Uniform rhythm**: every screen is title, chips, stack of equal cards. Break it: the QR full width and edge to edge with no card around it, the workshop page led by its cover, and so on.
- Bolt icon on the "Next up" eyebrow (drop it; words carry it).
- Hairline-bordered card on everything (tickets and organize rows): use rows on the page grouped by space; cards only where tapping opens something.
- Circular corners on iOS: use continuous corners (squircle, `RoundedSuperellipseBorder`) on iOS.

---

## 4. Colour

### 4.1 Tokens **[Identity]**

The source of truth is now `identity/tokens/gen_tokens.py`, which writes `tokens.json`, `wameedh-tokens.css` (website), `wameedh_tokens.dart` (app, replaces `lib/theme/tokens.dart`) and the Figma Night and Frostlight variables. The two themes are **Night** and **Frostlight** (day).

| Role | Night | Frostlight | Use |
|---|---|---|---|
| Page | `#080C12` | `#EEF2F8` | Screen background |
| Surface | `#121A26` | `#FBFCFE` | Cards, sheets, panels (no more pure white) |
| Raised | `#1A2434` | `#E3E9F2` | Active rows, inputs |
| Ink | `#E5ECF5` | `#0B1422` | Headings, key text, the mark |
| Copy | `#A7B5C7` | `#3E4C5E` | Body text |
| Muted | `#7F8DA0` | `#566578` | Captions and meta (new third text role) |
| Light (accent) | `#B7D4FA` | `#1D4ED8` | One action or one key fact per screen |
| Copper | `#BF8C6E` | `#85533F` | Thin trace lines only, flat (updated 6 Dec: a muted rose-brown metal, never orange) |
| Copper metal | `#94604A` / `#B07A5C` / `#C99880` | `#6E412E` / `#85533F` / `#9C6650` | Brushed copper texture (deep / base / lit streaks), only inside a trace 32 px wide or more (showcase visuals, posters). Never on badges, cards, certificates or frames (7 Dec). Static, never shiny or animated |
| Success | `#8BD19A` | `#296A3B` | Real exception only, with icon and word |
| Error | `#E99390` | `#A83630` | Real exception only, with icon and word |

- **Warning is retired.** "3 seats left" and deadlines are plain text with an icon. The old brass warning token goes.
- Contrast on its page (WCAG 2.2 AA needs 4.5:1): Night ink 16.5, copy 9.4, muted 5.8, light 12.9, copper 6.7. Frostlight ink 16.4, copy 7.8, muted 5.3, light 6.0, copper 5.7.
- Success and error keep their solid tints from v1.3.0 (`#172C1C` / `#DFF6E2`, `#381E1D` / `#FFE8E6`) until the generator adds them; tints are solid, never alpha.
- Stroke, hairline and glass keep their v1.3.0 recipes (ink at about 21% and 9%, surface at 72 to 78%) on the new values.
- Print values (CMYK) are in the identity guide.

### 4.2 Colour rules
- **Tokens only.** No raw colour values in screens; a lint rule fails the build.
- **One neutral ramp**, three text roles (ink, copy, muted). Not ten near-identical tints.
- Surfaces stay neutral graphite-blue; the world shows in the accent, the copper trace and the moments, never as a coloured background.
- **One accent**, used once or twice per screen, about a few percent of the screen and at most 10% of the chrome.
- On dark, the primary button can be an off-white from the ramp with dark text, keeping the accent for selection or a key figure. Choose per screen with a reason.
- **Copper, colour and texture, only for the trace and its vias** (identity guide section 6, decided 7 Dec). No frames or borders, not on certificates, badges or the member card. Never on tags, borders, backgrounds, eyebrows, icons, labels or as a glow **[Identity]**. Navy plus copper on tags and borders is the "fake Linear" pairing; it was in 18 places before v1.3.0.
- **Status colours only carry meaning** and only for exceptions or things in progress (an error, disconnected, syncing, a decision). Most things aren't news: the default `Tone` is neutral. Use neutral typography, quiet mono meta and icons for ordinary information. Never harsh Tailwind orange, amber, emerald or red pills. **[Identity]** Not Wameedh colours, for anything: orange `#F97316`, amber `#F59E0B` / `#FBBF24`, emerald `#34D399`, reds `#EF4444` / `#DC2626`, violet, cyan.
- **Status always has an icon and a word**, never colour alone.
- **Banned:** hue-to-hue gradients on surfaces, gradient text, glows, coloured shadows, blurred orbs or radial washes behind content, neon borders. A gradient is allowed only as a small tone step inside one neutral (an active row going from one shade to the next).
- **No pure black or white on screen** **[Identity]**: Frostlight surface is now `#FBFCFE`. Paper white is fine in print. The only gradient is the logo circle's tone step from `#121923` to `#1B2736`.
- Declare colours in OKLCH (with the hex value alongside for Flutter). Neutral ramps keep chroma around 0.005 to 0.01. Blends and gradients are computed in OKLCH, which avoids the grey dead zone of sRGB blends.
- Hairlines: primary text at 6 to 10% opacity.
- Depth on dark comes from surface steps and hairlines, not shadows (section 10).

### 4.3 Colour tiers
Primitives (raw OKLCH values), then semantic tokens (page, surface, ink, accent, success…), then component tokens (button background, tag text…). One name per meaning, no duplicate aliases, the same names in Figma variables and in code, generated from one `tokens.json`.

---

## 5. Type

### 5.1 Families (decided 4 Dec)
- **IBM Plex** throughout, bundled in the app (works offline, OFL licence): **Plex Sans** for Latin, **Plex Sans Arabic** for Arabic (Plex Sans as fallback for Latin inside Arabic text), **Plex Mono** only for codes people copy or compare: ticket codes, certificate IDs, member numbers **[Identity]**. Never mono in prose, captions, form inputs, buttons or Arabic sentences.
- One family drawn for Latin, Arabic and figures keeps one texture in mixed lines, and reads exact and technical.
- Chinese (Noto Sans SC) is **dropped** with the language.
- Figma in the browser only sees IBM Plex Sans Arabic through the Figma font installer; until it is visible, Figma files use Noto Sans Arabic as a stand-in.
- Retired: Bricolage Grotesque (a 2025 AI default, especially at 800), Geist, Readex Pro, WameedhSerif, Arial, JetBrains Mono.
- **The name (decided 6 Dec, confirmed 7 Dec):** the classic serif WAMEEDH with a matching Naskh وميض, as outlined artwork in `identity/wordmark/`. Never retyped in a font. Below 20 px cap height, the mark is used alone.
- **Fonts the admin can change (7 Dec):** the app reads its font families from an app setting at launch, so the app admin can swap the Latin, Arabic and mono families from the app without new code. IBM Plex is bundled as the default and fallback; a new family is downloaded once and cached. The type scale, weights 400 to 600 and every rule in this section apply to whatever is chosen. Figma has a `Font` variable for the same reason.

### 5.2 Scale **[Identity]**

| Role | Latin size / line | Arabic size / line | Weight |
|---|---|---|---|
| Display (showcase only) | 48 / 52 | 50 / 64 | 500 |
| Large title | 32 / 40 | 33 / 44 | 500 |
| Title | 24 / 32 | 25 / 34 | 500 |
| Headline | 18 / 24 | 19 / 26 | 500 |
| Body | 16 / 24 | 17 / 29 | 400 |
| Label | 14 / 20 | 15 / 22 | 500 |
| Caption | 12 / 16 | 13 / 20 | 400 |

- Weight 600 stays available but no role uses it by default.
- Posters may go to 56 to 72 for one headline; that's media, not the app.
- **French:** accented capitals (É, not E), « » quotes with thin no-break spaces.

### 5.3 Type rules
- **Weights 400 to 600 only.** No 700 to 900 headings, no ultra-thin low-opacity headlines. Hierarchy comes from size and colour, not weight.
- **Sentence case everywhere.** No uppercase tracked eyebrows (`NAVIGATION`, `PAID THIS MONTH`).
- **Tracking:** zero below 16 pt (small muted text may go slightly positive, about 0.01 em). Tight tracking only at 28 pt and above (about −1% on the large title; −2% from 40, −3% from 56 on display text). Never on Arabic.
- **No italic for emphasis.** No colored italic serif word inside a heading.
- **Numbers:** tabular figures, one format per screen, numerals not words ("3", not "three").
- Prose lines at most 65 to 75 characters wide.
- Text inputs at least 16 pt on phones (smaller triggers iOS zoom on web).
- Layouts tested at 200% system text size: nothing important truncates; rows grow instead.

### 5.4 Arabic type
- Plex Sans Arabic; never Cairo or Tajawal by default.
- **Letter spacing always 0**, display text included.
- Body line height 1.6 to 1.8 (app uses 1.7), headings 1.3 to 1.4 (app uses 1.35). The tight Latin hero line heights clip dots and vowel marks.
- Arabic sizes are 1 pt larger than Latin. Body 15 to 17, nothing below 13.
- No uppercase, no italic (browsers fake it by slanting), no justified short text, no tatweel stretching. Hierarchy from size, weight and colour.

---

## 6. Spacing and layout grid
- **4 pt grid.** Steps: 4, 8, 12, 16, 20, 24, 32, 40, 48, 64 (and 80, 96, 128 for showcase pages). Any multiple of 4 is fine; 2 pt only for nudges inside small controls.
- **Same thing, same size:** all rows in a list share one height and gap; sibling cards share one padding.
- **Space shows grouping:** space inside a group is smaller than between groups. A section label sits closer to its own items than to the section above (for example 24 above, 8 below).
- **Alignment:** icons in one column, labels on one line, numbers right-aligned (end-aligned in Arabic) in one column.
- Screen edges 20 on phone (24 to 32 on PC page edges). Card padding 16 (20 to 24 for larger cards). Compact panels and sidebars around 16.
- No one-off values (13, 7, 31…).
- Touch targets at least **48 by 48** (the repo's rule; 44 pt is the Apple floor), even when the visible control is smaller. Rows 64, tabs 54, buttons 52 in the workshops app.

---

## 7. Radius and the concentric rule

### 7.1 Standalone radii (repo `WRadius`)
| Element | Radius |
|---|---|
| Hero | 24 |
| Card | 16 |
| Sheet | 28 (1 Dec plan: sheet = the display's corner radius) |
| Input, button | 12 |
| Chip | 8 |
| Tag, keycap | 6 |
| Pill | Only the tab bar and segmented controls, where the shape means "one of these" |

Not everything is a pill. Buttons share the control radius; no square corners against the component style.

### 7.2 Concentric border radius (abdallah's rule, exact)
Never reuse a parent's radius on a nested child. Matching radii leave a corner gap wider on the diagonal than along the edges.

Variables: `R_outer` the parent's radius (from its outer edge); `B_outer` the parent's border width (0 if none); `P` the distance from the parent's inner border edge to the child's outer edge (padding plus any gap); `d = B_outer + P`; `R_own` the child's standalone radius.

1. **Tightly nested**, `d ≤ 0.5·R_outer`: `R_inner = R_outer − d` (strictly concentric).
2. **Floor**, `0.5·R_outer < d ≤ 1.25·R_outer`: `R_inner = 0.5·R_outer`.
3. **Transition**, `1.25·R_outer < d < 2·R_outer`: `R_inner = 0.5·R_outer + ((d − 1.25·R_outer) / (0.75·R_outer)) · (R_own − 0.5·R_outer)`.
4. **Independent**, `d ≥ 2·R_outer`: `R_inner = R_own`.

Borders count: a 12 radius card with a 1 border and 4 padding holds a 7 radius button.

| Parent | d | Child own | Child | Why |
|---|---|---|---|---|
| 12 | 1 + 4 = 5 | 8 | 7 | strictly concentric |
| 33 (pill tab bar) | 1 + 6 = 7 | 12 | 26 | tab item in a pill bar |
| 24 | 1 + 8 = 9 | 12 | 15 | button in a floating action bar |
| 16 | 1 + 12 = 13 | 12 | 8 | floor at half |
| 16 | 26 | 12 | 10 | halfway through the transition |
| 16 | 32 or more | 12 | 12 | independent |

In code: `concentric(outer, d, own:)` in `lib/theme/tokens.dart`, with tests. Components never hard-code an inner radius. In CSS (website): `border-radius: max(calc(var(--r-outer) * 0.5), calc(var(--r-outer) - var(--d)))` covers zones 1 and 2.

### 7.3 What follows from the rule
- Strokes drawn inside a shape use `radius − strokeWidth / 2`. Borders are painted inside the shape so their inner edge stays concentric.
- Focus rings drawn outside use `radius + offset`.
- Pills inside pills with equal padding stay concentric on their own.
- **The outermost shape is the screen:** a floating bar or sheet inset from the screen edge uses `deviceCornerRadius − inset` (Android 12+ reports it; iOS from a per-model table; 44 pt fallback).
- Images and thumbnails clipped inside a card follow the rule.
- Unslop's simpler form (inner = outer − padding, never below 4) is the same idea; the 4-zone rule above wins.

### 7.4 Corner shape
On iOS, use continuous corners (squircle, `RoundedSuperellipseBorder`) instead of plain circular arcs, which leave a faint seam where the curve starts. App icons are uploaded as full-bleed squares for the system to mask, never pre-rounded.

---

## 8. Density modes (from the 6 Dec review)
- **Discovery mode** (airy): events and workshops for attendees, achievements, projects, About, sponsor pages, welcome. More space, larger type, room for photos and the focal moment.
- **Operational mode** (compact): logistics, tickets, review queues, attendance lists, media triage, admin people screens, exports. Rows 32 to 44 tall (touch 44+ on phone), dense tables on PC, numbers in columns, no decoration.
- Each screen declares its mode before design. Marketing drama never leaks into operational screens; operational density never makes showcase pages feel like spreadsheets.

---

## 9. Layout and components

### 9.1 General
- Group with space and headings first. **Cards only when the content needs an enclosure** (it opens something when tapped, or holds a real object). Never cards inside cards. No border around every block. No coloured side stripes on ordinary blocks.
- **No three equal cards in a row**, no symmetrical sections of the same weight. Vary rhythm and widths.
- **One primary action per screen** (Hick's law), at most one secondary next to it; others go quieter or into a menu.
- **Main actions within thumb reach** on phones: bottom action bar, bottom sheets; nothing important only in a top corner.
- Long headlines align to the start; centre only one or two short lines.

### 9.2 Chips, tags and badges
- A chip is a signal: one on a screen at most, and only for an exception or in-flight state.
- Counts and meta are quiet text (often mono, muted), not pills.
- No `PRO`, `New ✨`, `Beta 🚀` badges. No fake status: never ACTIVE, LIVE or VERIFIED unless backed by live data or a real verification. (Examples removed: "Verified" on certificates; "Works offline" and a permanent green "Present" on the ticket.)
- Keyboard shortcuts appear as small keycaps (PC).

### 9.3 Specific components and screens
- **QR ticket:** the QR always sits on a solid white plate, in both themes. Full width, edge to edge, no card around it. State changes happen in the ticket itself.
- **Workshop cover:** the focal moment; the card expands into the workshop page (hero animation). No cover means no image.
- **Tab bar (phone):** at most 5 tabs; a plain bar with a thin indicator is preferred over the floating pill. Tabs switch instantly.
- **Views of one page** (abdallah, 23 Dec; Albums and Hidden, sessions, Not rated, Week and Month): plain words, 24 apart; the one shown is in Ink over the tab bar's 2 px line, the others in Copy. No boxes. A word that opens another page is a link with a chevron at the end of the row. A layout with only two choices is one word that names the other. Boxes are for answers in a form (Yes and No, CSV and PDF).
- **Copper trace with vias:** steps in order (sessions, application status, track modules, certificate steps).
- **Clock time picker:** while picking the end time, the start time shows faintly on the dial in another colour (and the other way round). Mark it experimental until tested.
- **RSVP half sheet:** opened from a reminder; two clear choices and an optional note; no pressure in the copy.
- **Auto-flagged applicants:** at the bottom of the list with a quiet, distinct marker (icon and word), not a red stripe.
- **Charts** (dashboards, impact page, year recap): one main chart clearly biggest, on a muted grid with muted mono labels; one accent for the thing that matters, the rest in neutral steps; the chart type fits the data (trend line, comparison bars, share as one stacked bar or a list with bars, single goal as a progress bar). Stat tiles are a label, a big figure and a change with what it compares to; no sparklines or icons added to fill them.
- **Logo [Identity]:** only the master files in `identity/logo/` (mark on dark or light, white, black, circle night or day, small mark under 24 px, app icons, favicons). Clear space a quarter of the mark's width. Never stretch, rotate, recolour, shadow or statically glow it.
- **Active state:** a small surface step with a hairline highlight, not a gradient with a glow. Hover and focus states exist and stay in the palette; a visible focus ring for keyboard users.
- **Editors are flexible (8 Dec, R78):** in every editor only the name or title is required, marked `*`. Every other field can stay empty and then renders nothing on the public side. Each editor ends its list of fields with **Add** (a fact, a link, a file, a person, a number, a text block), every optional row has a remove control, and rows whose order shows on the result can be dragged. Never a field that blocks saving because it's empty when the screen can live without it.

---

## 10. Materials, glass, depth and shadows
- **Two layers.** Content is flat and opaque. Only controls that float over scrolling content get glass: the tab bar, the top bar once content scrolls under it, the workshop action bar, sheets, the scanner panel.
- One glass component (`Glass`, `showGlassSheet`): about 24 sigma blur and a 72% tint. `BackdropFilter` nowhere else (lint rule). **At most 2 live blurs on screen.** Never glass on glass.
- Buttons and tags over photos sit on a solid dark plate, not a blur.
- Text on glass is checked against the worst backdrop (a white photo) and passes AA.
- With Reduce Transparency or high contrast on, or on Android phones that blur slowly, glass becomes a solid surface with the same layout.
- **Depth on dark:** surface steps and hairlines. An active row may carry a soft top highlight (`inset 0 1px 0` white at about 12%).
- **Light theme shadows:** neutral, soft and small (`0 1px 2px` at 5% for small things, `0 8px 24px` at 6% for floating ones). When shadows are used: one light source for the whole app, layered umbra and penumbra, offset and blur growing together with opacity falling at higher elevation, colour matched to the surface hue (lower saturation and lightness), never flat black.
- Note: the brand guide of wameedh.tech says "no glassmorphism". The app limits glass to floating controls; the website and the app must end up consistent **[open item 26.6]**.

---

## 11. Icons **[Identity]**
- **Lucide for common actions only** (search, back, share, close…), set to the identity's two line weights.
- **Club-specific icons are drawn new** by the shape rules: workshop, project, certificate, member, achievement, lab, component. Vias where something connects.
- **Two line weights only, 3 : 4:** 1.5 (detail) and 2 (contour) on a 24 grid. Never a third weight.
- Lines end in a via or a round cap; square ends only where a line meets another shape. No decorative arrowheads.
- Straight lines and true arcs only, turning at 45° or 90°. No blobs or waves.
- Size: 20 pt in rows and 24 pt in bars on phone; 16 to 18 on dense PC screens.
- Icons take the colour of their text role, never their own colours.
- Fixed icon box width per row and a fixed 8 to 10 gap to the label, so labels align.
- **No emoji anywhere in the interface.** No sparkle icon for anything.
- Drop icons that add nothing (an icon before every heading, the bolt on "Next up").
- Optically adjust asymmetric icons.
- **Right to left:** mirror icons that show direction or order (back and forward, chevrons, undo and redo, reply, send, list indent, sidebar toggle). Never mirror clocks, checkmarks, search, phone, media controls, download arrows, logos or anything with Latin letters.
- **The via** is the smallest brand element: step markers and points on a plan. Filled for "here" or the start, open ring for "next".

## 12. Copy

### 12.1 Voice
- Plain, specific, in the person's words. Natural sentences, not uniform 8 to 20 word blocks or staccato fragments, no fake casual typos.
- Headlines say what this is for whom, with Wameedh's own nouns.
- **No exclamation marks**, never `!!`.
- **No greeting headlines** ("Welcome back, Damir! 👋"); the title names the place or the period.
- Short labels: `Search`, not `Search anything...`.
- **No trailing period** on headlines, labels, buttons and captions; paragraphs keep theirs.
- **No hype words:** supercharge, seamless, unlock, magic, revolutionize, game-changing, AI-powered. In Arabic: ثوري، سحري، مذهل، بلا حدود، الأفضل على الإطلاق، بضغطة زر، مدعوم بالذكاء الاصطناعي.
- **No unverifiable claims** or fake social proof ("Trusted by 10,000+"). Show zero social proof until real data exists. Numbers on the impact page come live from the database.
- A change says what it compares to (`+12% vs last month`).
- Mock data looks real (plausible names, rooms, times), never `[X]` or `123,456`.

### 12.2 No leaking and no fake telemetry
- Never show build stacks, backend names, database fields, queue states or prompt wording to users ("Connect Supabase to go live (see SETUP.md)" was removed). Debug notes only in debug builds.
- Never claim a feature as a status (the "Works offline" chip).

### 12.3 Specific copy decisions
- **Sign-up:** friendly, low pressure, says that an account isn't membership and isn't a commitment from either side.
- **Errors:** say what happened and what to do, in full, next to the cause. Map each server error code to its own message. Never blame the connection unless it is the connection. Never "Something went wrong" alone.
- **Destructive actions:** undo instead of "are you sure" for reversible things; confirmation only for what can't be undone (for example declining an application).
- **Meta lines:** never joined with a middle dot (`·`). Join with the language's own comma (`، ` in Arabic) through `context.join`, or write it as a sentence: "Tuesday 1 December, 13:00, Lab B12".
- No `//` prefixes, decorative `01 02` numbering, `WORD —` labels or trailing `→` on every link.

### 12.4 Arabic copy
- Arabic punctuation: `،` `؛` `؟`. No space before punctuation, one after. Quotes chosen once (`«»` or `""`).
- One register, Modern Standard Arabic unless the brand really speaks a dialect. Rewrite anything that reads translated (English word order, `ال` stuck to English words).
- Short labels: `بحث`, not `ابحث عن أي شيء...`.
- Every user-facing string exists in English, French and Arabic (via `tool/translations.py`, then `flutter gen-l10n`). Native speakers review French and Arabic before release.

---

## 13. Numbers, dates and time
- **Western digits (0 to 9) in every language**, Arabic included; never mix with Arabic-Indic digits on one screen.
- Dates and times go through the app's helpers (`context.day`, `context.time`, `context.dayTime`, `context.range`) with the `latn` numbering system and the Africa/Algiers time zone.
- Tabular figures; one format per screen; numbers end-aligned in columns.
- Signed numbers and changes isolated as left-to-right (`<bdi dir="ltr">` on the web, a left-to-right isolate in Flutter) so `+12%` never becomes `12%+`.
- Plurals through ICU MessageFormat (Arabic has six forms). Never build sentences by joining strings.

---

## 14. Motion

### 14.1 Tokens **[Identity]**
| Token | Duration | Use |
|---|---|---|
| micro | 150 ms | Press, toggle, selection |
| ui | 180 ms | Fades, chips, inline changes, menus |
| reveal | 360 ms | Sheets, the workshop card opening into its page |
| close | 120 ms, `cubic-bezier(.2,.8,.2,1)` | Dismissing anything (was ease-in until 7 Dec) |
| flash | 1000 ms | The logo flash only |

- Curve: `cubic-bezier(.2,.8,.2,1)` (or `(.2,.7,.2,1)`), one per platform.
- Springs only where a finger drives the motion (sheets, swipe back), with no overshoot, interruptible and reversible mid-way.
- **The flash:** the one time the bulb lights up. Only at app launch, a video end card or an achievement or certificate reveal. 1000 ms, once, from the filament (abdallah, 11 Dec, made deeper the same day): the mark starts at Raised; the spark swells on the via (80 to 240 ms); the light spreads through the glass to Ink (240 to 880 ms) while the spark fades. No round halo. At app launch only, the bulb then rises and settles to 0.75 while the bilingual name arrives under it (stacked lockup, about 1.5 s; a tap skips it; once per cold start). Reduce Motion: the end state at once (Ink, and the stacked lockup at launch), no spark. Delivered as Lottie or Rive with a static last frame. Never a static glow, never on loading loops.

### 14.2 Rules
- **Weight-matched:** ordinary UI under 300 ms. Press 100 to 160 ms at scale 0.97. Menus and popovers enter from scale 0.93 or more (never from 0), from their trigger (transform origin at the trigger). Drawers 200 to 500 ms. Tooltips after the first one appear instantly.
- **Frequency-gated:** anything done 100+ times a day, and keyboard actions on PC, happen in 0 ms. Tab switches are instant.
- **No ease-in, ever (7 Dec).** Ease-in starts slow, so the interface feels late to answer the touch, and ease-in on UI entrances is a known tell of AI-generated motion. Sources to go back to for alternatives: Emil Kowalski's easing guidance ("The Easing Blueprint", animations.dev, "Great animations"), and the anti-slop research in Appendix B. What to use instead: ease-out `cubic-bezier(.2,.8,.2,1)` for anything entering or leaving (closing included, just shorter); ease-in-out `cubic-bezier(.65,0,.35,1)` for something already on screen moving to a new place; a spring with no overshoot only when a finger drives it; linear only for progress that tracks real time.
- **Never:** ease-in curves, bouncy springs on standard UI, loops or pulses on things that aren't live, shimmer on headings, breathing glows, floating elements, parallax, hover scale on cards, anything moving more than a few pixels on hover, `transition: all`.
- **Only transform and opacity animate** (and colour). Never width, height, position in layout, or large blurs.
- At most one entrance on load: a short fade and rise (6 to 12 px) with a small stagger (40 to 60 ms, at most six items).
- Gestures track from the first millimetre.
- **Platform transitions:** each platform keeps its own page transition and back gesture (Cupertino on iOS, predictive back on Android).
- **Reduce Motion:** all durations go through `context.motion(...)`; with Reduce Motion on, movement becomes a 150 ms cross-fade or nothing. On the web, honour `prefers-reduced-motion`.
- The scanner's live camera is the only thing allowed to move continuously.

---

## 15. Haptics
Selection tick on segmented controls, toggles and pickers. Success on registration and check-in. Error on a failed scan. Nothing on scroll or ordinary taps.

---

## 16. States
Every data screen designs all its states, not only the happy path:
1. **Full** (populated).
2. **Loading:** skeletons shaped like the real content (`SkeletonBox`), shown after 150 to 300 ms and kept at least 300 to 500 ms; never a spinner on a blank screen.
3. **Empty:** one plain line saying what will appear and when, and a button only when there's a real next step on that screen. No count of zero, no progress bar, no grey placeholder picture, no encouraging copy (8 Dec, R50).
4. **Error:** what failed and what to do, with Retry. Never vague.
5. **Long text / overflow:** names, titles and user text of any length wrap or truncate cleanly; nothing breaks the layout.
6. **Offline:** shown only when true, with what still works.
7. **Blocked / no permission:** a section or tool the person has no power for is hidden. The blocked screen is drawn only for a link that leads into such a section, with error A-403 (R15, R50).

**Show or hide, how to decide (8 Dec, R50):**
- Ask "can this person get it just by taking part in the club (progression)?"
- **No**, it only comes from a power the app admin grants: hide it completely, no locked tool, no reason shown. A member doesn't see the logistics section until the app admin gives them a logistics power.
- **Yes, they earn it by taking part** (certificates, and later levels and achievements in P8): show it, with the empty line. Me keeps Certificates with "None yet. You get one when a workshop you took part in ends." It tells a new member the reward exists.
- A visitor without an account sees what's public, and gets the sign-in sheet (P0.15) when they try to act.
8. **Partial:** some data loaded, some not.
9. **Reflow:** phone and PC layouts both checked (section 18).
Also: every tap answers within 100 ms (press state, then progress if slower). Optimistic updates where undo is possible. No silent failures (empty dropdown with a dead button). No drift between screens: the same action behaves the same everywhere (save, delete, undo).

---

## 17. Right to left (Arabic)
- The whole layout mirrors: navigation, back arrows pointing right, the primary action of a pair first from the right, the sidebar on the right on PC.
- Progress bars, sliders and steppers fill from the right.
- Use start and end (logical) properties everywhere; never hard left and right. On the web: `dir="rtl"` and `lang="ar"` on the root, `ms-*`/`me-*`/`text-start`. Never flip whole containers with a mirror transform.
- Latin words, numbers, code, emails and links inside Arabic text are isolated (`<bdi>` or `unicode-bidi: isolate` on the web). User-typed content (names, titles, searches) is isolated and takes its own direction. Email, URL, phone and code fields stay left to right, aligned to the end.
- Arabic type rules in 5.4, copy rules in 12.4, digits in 13, icons in 11.
- Scripture or quoted text (if ever shown): exact from a verified source, in a reading face, no effects.

---

## 18. Phone and PC

### 18.1 Phone (Android; iOS skipped for now, 7 Dec)
- Native bottom tab bar (at most 5), never a hamburger menu or a website-style hero header.
- Phone-first features: QR scanner, digital member ID, RSVP half sheet.
- Safe areas respected; keyboards never cover the field being typed in; touch targets 48+; inputs 16 pt+.
- Android: Material 3 conventions, predictive back, edge to edge, notification permission asked in context (Android 13+). iOS: HIG, Dynamic Type, VoiceOver labels, continuous corners, purpose strings for camera and photos.
- Ask for permissions at the moment they make sense, with the reason (notifications after the first registration; camera when an organizer opens the scanner).

### 18.2 PC (Windows and Linux)
- Fixed or collapsible left sidebar (240 to 280 wide; navigation rows 32 to 36 tall, 2 to 4 apart, icons in one column), content fluid and capped around 1440 to 1600.
- Back arrow on PC too (abdallah, 16 Dec: "many places lack arrow to go back"): every page reached from another page (Profile questions, Fonts, a person, Titles, the workshop editor…) has the back arrow above its title, as on a phone. Places the sidebar opens (Workshops, People, Settings…) have none. Figma: 548 PC frames got it. **Said again on 25 Dec, after a borrower’s loans had none, and wider:** wherever someone went one step in, there is a visible way one step back, on phone and PC: a page, a pane that takes the list’s place, a second step of a dialog (Back), a menu inside a menu. It goes back to where they were, with the list, its search and its place as they left it.
- Split view: a list with a detail inspector beside it. A click on empty space (not on a row, button, field or link, and not inside the inspector) closes the inspector, and the list stands alone (abdallah, 16 Dec). `shell::on_empty` decides; `ListPane` takes `on_empty_click`. The panel also has a visible close button (X) in its top corner at the end, on the title's line, and Esc closes it unless a menu or dialog is open or someone is typing (abdallah, 24 Dec): `shell::PanelClose`. A form in the panel has its own Cancel instead.
- Dense tables for operational screens.
- `Ctrl+K` command palette; full keyboard navigation and visible focus; shortcuts shown as keycaps.
- The system's own window frame and title bar. Never fake macOS traffic-light buttons.
- Dialog button order follows the OS: Windows puts the confirming action first (`OK` `Cancel`); GNOME and macOS put it last (`Cancel` `OK`). On Android, Material 3 puts the confirming action on the trailing side (`Cancel` then `Confirm`), which the app already does; the research's claim that Android puts OK first was checked and not followed.
- Default cursor on non-link UI; pointer only on links and clickable things.
- The QR scanner is hidden or moved out of the way on PC.
- Never stretch the phone layout onto a monitor or squeeze the PC layout into a phone.

### 18.3 Website (wameedh.tech)
Shares the same tokens and these rules. Its own stack is open. Filters and tabs kept in the URL. Images exported at twice their display size as WebP or AVIF with real alt text and fixed dimensions.

---

## 19. Visuals, imagery, warmth, mascot and 3D **[Identity]**
- **Real photography first:** real members and real work (hands on boards, instruments lit on the bench, a team at the moment of a result). Natural grading that keeps the warm light in the room. One photo leads. Every photo has a credit. Crops 2 : 3 portrait or 3 : 2 landscape; avatars use the circle.
- **Leave out:** stock photos, generated people, robots, glowing brains, holograms, circuit-line wallpaper, collages, background patterns. No photo slot when there's nothing real for it.
- Buttons and tags over photos sit on a solid dark plate.
- **One treatment allowed:** a blue duotone, only for the single main visual of a poster or cover.
- **Mascot and 3D:** only in onboarding, empty states, achievements and celebrations (certificate unlock), only when a member draws it. Never in schedules, forms, the scanner, tickets, inventory, review queues or admin screens. Matte and satin, real copper and PCB green, soft mineral blue rim. No chrome, neon bloom, magenta or cyan. Generated images only after abdallah sees the prompt, model and cost.
- An image without a place to go is not added.

### 19.1 Warmth and the club's friendly vibe in the app
The type and geometry are exact; people carry the warmth. Every screen group needs at least one of: a real named person, something made by hand (members' sketches, whiteboard schematics), the senior-member voice ("we", first names, patient, like a second-year helping a first-year), the drawn name, the flash at a result someone earned.

The app runs at **low volume**: friendly microcopy, first names, a warm line on empty screens, a real celebration when someone finishes a workshop or gets a certificate, the member card, real photos on workshop pages. **Calm screens:** forms, tickets, the scanner, schedules, admin and review screens, and anything where someone loses something (a declined application, a lost seat). Never confetti, emoji, "Oops!" or generated mascots. If a screen feels cold, add a real person or a warmer sentence, not an effect.

**Easter eggs** (hidden, never needed, never touch anyone's data, never in forms, tickets, the scanner or admin screens, accessible with screen readers and Reduce Motion, written or approved by members, listed in the app's `DESIGN.md` so nobody deletes them by accident):
- **The light switch:** tap the bulb on the About screen and the app flips between Night and Frostlight, with the flash.
- **Colour-coded card:** long-press the member card to see the join year as resistor colour bands.
- On the website: a member-written 404 line ("This page has a cold solder joint") and a hello in the browser console pointing to the software team.

## 20. UX and psychology rules (1 Dec plan)
- **No dark patterns:** no streaks, fake scarcity or guilt copy. "3 seats left" only when true, from the database (and seats are private by default in the new vision).
- **Notifications only for what people asked for:** their reminders, decisions about them, seat offers, room changes, messages from organizers. Every type can be switched off, from the notification itself.
- **Sign-in only when needed,** then straight back to what they were doing.
- **Recognition over recall:** on the day, the ticket, room and time are on the home screen.
- **Defaults that fit most people:** reminders 1 day and 1 hour before, language from the phone, Night mode.
- **Endings are designed** (peak-end): the certificate moment is a real moment.
- **Progress is visible but never nags** (goal gradient, the honest half): the copper trace shows where someone is; nothing counts down or scolds.
- **Accept loose input, show one clean format** (Postel's law, added 9 Dec): a field takes what people naturally type and the app tidies it. A phone as `0550 12 34 56`, `0550123456` or `+213 550…`; a person by name, username, student ID, email or phone; codes and links pasted with spaces or extra text around them; a file whose column names differ in case. It is shown back in one format. Dates and times are picked, not typed. Only refuse what can't be understood, and say exactly what to change.
- **The app carries the complexity** (Tesler's law, added 9 Dec): what can't be removed is done by the app, not the person. Pre-fill from the profile, sensible defaults, suggestions (badges, stars, tags), a missing-info check instead of required fields, only the name required in editors (R78). Before adding a setting or a field, ask whether the app can decide it.
- **Answers inside 400 ms** (Doherty threshold, added 9 Dec; our numbers are stricter, see section 16): every tap reacts within 100 ms, skeletons after 150 to 300 ms, optimistic updates where undo exists, tab switches instant. When building, this is a test, not a hope: measured on a mid-range Android phone and on 3G.
- **Inclusion:** Arabic is a first-class layout, not a translation. Screen reader labels on every control in every language; focus order follows reading order and mirrors in Arabic.
- **Performance:** smooth (60 fps) on a five-year-old mid-range Android phone and usable on 3G; images small (mobile data isn't cheap in Algeria).
- Don't ask for the same information twice: forms pre-fill from the profile (WCAG 3.3.7).

---

## 21. Accessibility (WCAG 2.2 AA and platform rules)
- Contrast 4.5:1 for text, 3:1 for large text, icons and outlines; checked by a script against the tokens.
- Status never by colour alone.
- Field labels above inputs; errors say how to fix.
- Focus never hidden behind sticky bars (2.4.11); every drag has a tap alternative, for example a "Move to…" menu next to drag (2.5.7); targets well above 24 px (2.5.8); help in the same place everywhere (3.2.6); sign-in without memory puzzles, and codes can be pasted and autofilled (3.3.8); never block paste.
- Follows system text size (Dynamic Type), Reduce Motion, Reduce Transparency and high contrast.
- Semantic roles (buttons are buttons, links are links). Flutter's accessibility guideline tests run on every screen.
- The QR stays on a white plate.

---

## 22. Exports and documents
PDFs the app generates (lists, certificates, reports) follow the same tokens, type and rules: Plex, quiet chrome, one accent, real data, tables with aligned numbers, Arabic mirrored, Western digits.

---

## 23. Enforcement (so the rules hold across 30+ screens and two maintainers)
- **One source of tokens** (`tokens.json`) generating the Dart tokens and the Figma variables; same names in both.
- **Lint rules fail the build** for: raw colour, radius, font size or duration outside the tokens; `BackdropFilter` outside the glass component.
- **Unit tests** for `concentric()` and every component pairing.
- **Golden screenshots** of every screen in Night, Day and Arabic (and phone and PC); a visual change shows as an image diff in the pull request.
- **Accessibility tests** on every screen.
- **Rules files** the friend's Antigravity reads on every task: `AGENTS.md`, `.agents/rules/` (design, copy, accessibility, database, testing), `DESIGN.md`. Kept in sync with this file.
- **Verification loop:** render populated, empty and error states on phone (360 to 390 wide) and PC (1280+), compare with the references, fix in one batch, at most 2 to 3 rounds.
- `flutter analyze` and `flutter test` before finishing any task.
- **Third-party skills are untrusted code:** prefer official sources, read every skill file and script before enabling it, pin a version.
- The unslop skill is credited (CC BY 4.0, Damir Sokolovsky, @heydamir) wherever it's copied.

---

## 24. The unslop passes (order of work on any screen)
Look at the screen (render it), audit against the signs, decide how much to change (heavy slop: full process; light slop: fix only what the audit found; no slop: two or three small refinements at most), write or reread the direction and stop for agreement, then fix in nine passes across the whole screen, in order: **spacing, colour, icons, copy, type, layout, details, visuals, motion**. Then check, report, and record if wanted. Full text in Appendix A.

---

## 25. Checklist before any screen is done
- [ ] Direction reread; screen mode (Discovery or Operational) declared
- [ ] Passes the one-sentence reason test and the logo test
- [ ] Every spacing value on the 4 pt grid; equal things equal
- [ ] Icons, labels and numbers each in one aligned column
- [ ] One neutral ramp, three text roles, one accent with enough contrast
- [ ] Copper (colour or texture) only on the trace and its vias, no frames or borders; status colours only for exceptions, with icon and word
- [ ] No hue gradients, gradient text, glows, coloured shadows, orbs; no pure black or white; none of the banned colours
- [ ] Logo from the master files with clear space; the flash only at launch or a real result
- [ ] At least one source of warmth on the screen group; easter eggs never in working flows
- [ ] No emoji; Lucide for common actions plus the drawn club icons, two line weights (2 contour, 1.5 detail), one size per mode (settled 7 Dec, C2)
- [ ] IBM Plex only; weights 400 to 600; sentence case; no italic; no negative tracking under 16 pt; no tracking at all on Arabic
- [ ] No exclamation marks, trailing periods on short strings, greetings, hype words, unverified claims, middle dots, `//`, `01`, trailing arrows
- [ ] No leaked developer context; no fake status chips
- [ ] Numbers in one format, tabular, Western digits, signed numbers isolated
- [ ] Nested radii computed with `concentric()`; continuous corners on iOS
- [ ] Chips: at most one, only for an exception; cards only where they open something
- [ ] Glass only on floating controls, at most 2 blurs, solid fallback
- [ ] All states designed: full, loading, empty, error, long text, offline, blocked, partial, reflow
- [ ] Nothing jumps while loading (layout shift, added 11 Dec, abdallah): skeletons take the size of what replaces them, every picture and logo has its size before it arrives, fonts are preloaded, and the web shows the launch frame before the app's code has downloaded
- [ ] Arabic mirrored, start/end everywhere, directional icons flipped, line heights and sizes right
- [ ] Phone and PC layouts each native (tab bar vs sidebar, dialogs in OS order, real window frame)
- [ ] Motion: ease-out (ease-in-out only for moving in place), never ease-in, under 300 ms, 0 ms for frequent actions, transform and opacity only, Reduce Motion honoured
- [ ] Touch targets 48+, inputs 16 pt+, accessible labels, focus visible
- [ ] Mascot or 3D only in onboarding, empty states, achievements and the certificate unlock
- [ ] Real content and real photos; empty fields render nothing (no placeholders)
- [ ] Editors: only the name required; optional rows removable; Add for your own rows (R78)
- [ ] One main action per view (Hick); fields accept loose input and show it back clean (Postel); the app does what it can decide itself (Tesler); every tap answers within 100 ms (Doherty)

---

## 26. Open design items

Resolved by the identity on 6 Dec: Night tokens (`#080C12` / `#121A26`; the review's `#0d141f` isn't used), the Frostlight ramp, pure white (gone), the muted text role (added), the warning colour (retired), the member card (kept), website vs app (one guide for both; glass only on floating controls), the mascot (only if a member draws it).

Still open:
1. **Icon sizes:** 20/24 on phone and 16/18 on dense PC screens, as recommended. Confirm when designing.
2. **Achievements design:** explore 3 to 5 directions.
3. **Tab bar:** plain bar with a thin indicator (recommended) vs the current floating pill.
4. ~~The drawn wordmarks~~: answered 6 Dec, the serif wordmark and lockups in `identity/wordmark/`.
5. ~~Official names~~: answered 6 Dec, **Wameedh** in English and French, **وميض** in Arabic.
6. **Shape rules:** confirm after review, then draw the full club icon set.
7. **The app's code still uses the old tokens:** swap `lib/theme/tokens.dart` for `wameedh_tokens.dart`, retire warning, add muted, remove Chinese, and point `DESIGN.md` and `.agents/rules/` to the identity guide. That's build work, after sign-off.

## Appendix A: the unslop skill and the concentric radius system, word for word

(Copied unchanged from `design-rules/unslop-and-concentric-radius.md`. Unslop is by Damir Sokolovsky, @heydamir, CC BY 4.0; keep this credit.)

````text
# Design rules for any AI: unslop + concentric border radius

Paste this whole file into another AI (or save it as a skill) so its UI work follows both rule sets. Part 1 is the complete unslop skill by Damir Sokolovsky, copied unchanged with all its reference files (CC BY 4.0, keep the credit). Part 2 is the concentric border radius system.

Source of part 1: https://github.com/heydamir/unslop

---

# Part 1: unslop (full skill)

## SKILL.md

---
name: unslop
description: Turns vibecoded, AI-looking UI into a designed interface with its own character. Finds a direction from the product itself, then fixes spacing, color, icons, copy, type, layout, details, visuals and motion in that order, and can generate a real hero visual with an image tool when one is available. Use when the user asks to unslop, polish, clean up or redesign a screen so it stops looking AI-generated, or when a UI shows the usual tells like purple gradients, glows, gradient text, emoji labels, "New ✨" badges, glossy blobs, uppercase tracked labels, pulsing elements or uneven spacing. Works on React, Tailwind, HTML and CSS, for dashboards, apps and landing pages.
license: CC-BY-4.0
metadata:
  author: Damir Sokolovsky
  x: https://x.com/heydamir
  site: https://heydamir.design/unslop
---

# Unslop

unslop was created by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), who started the Unslopping series on X. It is licensed under CC BY 4.0, so keep this credit in any copy or adaptation.

Vibecoded UI fails in the same predictable ways. Every surface glows, every label has an emoji, spacing is whatever the model typed that day, and the copy shouts. Unslopping fixes the craft and keeps the product. The features, content and order of sections stay. What changes is that every size, color, word and image becomes deliberate.

Removing slop is only half the job. A screen that is clean but could belong to any product is the next template. Every run ends with a screen that only this product could have.

The difference between slop and craft is where the richness goes. Slop spreads color and effects over the chrome, the backgrounds, buttons, borders and labels. Craft keeps the chrome quiet and puts the richness into one or two moments of content that people remember, like a rendered object, a beautiful chart or an image from the product's world.

Work like a designer doing a redline pass, one layer at a time, across the whole screen.

## What good looks like

- **One bright element.** Each screen has one polished thing that carries the color and the craft, a rendered object, a painted scene or a rich chart. Everything around it is quiet, so it reads instantly.
- **Quiet chrome.** Navigation, buttons and text use the tinted neutrals and one accent. Nothing glows, nothing competes with the bright element.
- **A clear idea.** You can say in one sentence what the visual shows and why it belongs to this product.
- **Text on calm space.** The headline sits on a part of the image or layout that was left empty for it, short and specific, with one primary and one secondary action and nothing stacked under them.
- **Real product, real material.** Previews look like the real app with plausible data, and objects look like real things with weight, light and shadow.

Which visual styles tend to work, and which fail, is in [references/visuals.md](references/visuals.md). Finished examples to learn from are in [references/refs.md](references/refs.md), and code treatments like drawing an image in glyphs are in [references/effects.md](references/effects.md).

## Run it

1. **Look at the screen.** Find the files that render it. If you can run the app or open the file in a browser and take a screenshot, do it, so you judge what people see and not only the code.
   - Only a link to a live site, no code? Save the page with `node <skill folder>/scripts/snapshot.mjs <url> unslop/original.html` and work on a copy of that file. A local HTML file works in place of the URL. Add `--dark` or `--light` to match the theme the user sees. It also saves `original.live.png`, a screenshot of the live page, so render the saved copy and compare the two before you start. The script scrolls through the page first, so lazy-loaded sections and images are captured. Animated backgrounds drawn by scripts do not survive, so describe them in the audit from the live page.
   - Only a screenshot? Rebuild the screen as one static HTML file first, matching it closely, and treat that as the original.
   - In both cases the result is a redesigned page in code that the user can hand to whoever owns the real site, so say that in the report.
2. **Audit.** Go through [references/signs.md](references/signs.md) and list every sign you find, one line each with where it lives. If the screen is in Arabic, Persian, Urdu or Hebrew, or should be, read [references/rtl.md](references/rtl.md) first. Its rules win where they differ from the passes.
3. **Decide how much to change.** Read the audit honestly before planning anything.
   - **Heavy slop**, many signs across color, type, icons and copy. Run the full process below.
   - **Light slop**, a screen that is mostly designed with a few signs left. Polish mode. Fix only what the audit found, take the direction from the existing brand instead of inventing a new one, and keep the palette, type, layout and visual. Bigger ideas, like a moment that is missing or a scene for the hero, go into the report as suggestions, not changes.
   - **No slop.** Say so plainly and suggest two or three small refinements at most, with exact values. Apply them only if the user agrees, and stop there. Never change a good screen just to make it different.
4. **Set the direction and stop.** Write the five lines described below. Show the audit and the direction to the user and wait for their answer before editing, since changing the direction later means redoing everything. If you have a tool for asking the user questions, ask through it, otherwise ask in plain text and stop. Skip the wait only when the user already said to just do it.
5. **Fix in nine passes, in order.** Finish a pass across the whole screen before starting the next. When nearly every line changes, plan the passes in order and then write the new screen in one go, as long as every pass is applied. Spacing comes first because everything else reads differently once the rhythm is right. Copy comes before type and layout because the length of the headline decides its size and where it sits. Visuals and motion come last because they should fit a screen that already works without them.
6. **Check.** Run the checklist at the end of this file, render again and compare with the audit list. Anything still on the list gets fixed.
7. **Report** the direction, a few lines per pass about what changed, and any image prompt you wrote.
8. **Record, when asked or when the user wants something to share.** Build the story file and render the video described in [Story video](#story-video). If the user asks for it at the start, write each pass into the story file as you go.

Keep a run quick. Render the screen to check it at most three times. When you generate an image, start it right after the direction is confirmed and keep doing the first passes while it runs, instead of waiting for it.

Exact values for every pass live in [references/tokens.md](references/tokens.md).

## Direction

Before touching anything, write five short lines. Derive them from what the page says the product does and who it is for. Never from what is trending.

- **Product.** What it does and for whom, in one plain sentence.
- **Character.** Two or three concrete words, like `calm, exact, a little warm` or `fast, technical, playful`. Words like clean, modern, sleek, minimal and premium are not allowed, because they describe every template.
- **World.** The place or material the product naturally belongs to. A note app lives near paper and ink, a monitoring tool near instruments and night shifts, a travel app near maps and window light. This world sets the tint of the neutrals, the accent and the visual.
- **Moments.** One or two places where the screen gets rich color, material and detail, chosen from what the product shows. A rendered card or device inside the preview, a chart whose colors each mean a series, an object from the world placed next to the content. Write what they are.
- **Signature.** One small detail only this product would have, used consistently. A live status dot for a monitoring tool, keycaps for a developer tool, hand drawn underlines for a teaching app, a route line for a delivery app. One detail, not five.

The examples here only show the shape of an answer. Derive yours from the product in front of you, even when an example happens to fit.

If the product already has a real brand, like a logo file, a color or a typeface that is not slop, keep it and build the direction around it. A violet to blue gradient, sparkles and glow are slop even when they sit in the logo, so they do not count as brand unless the user says they do.

## 1. Spacing

- Everything sits on a 4px grid. Margins, paddings, gaps and fixed heights are multiples of 4, so 28 or 104 are fine even though they are not in the token list. A 2px step is fine for nudges inside small controls, and an odd value that exactly centers something stays.
- Same thing, same size. All rows in a list share one height and one gap, all cards in a row share one padding.
- Space shows grouping. Space inside a group is smaller than space between groups, so a list reads as one block and sections read as separate ones.
- Things line up. Icons sit in one column, labels start on one line, numbers align right in one column. Nothing is nudged off the line with a stray translate or odd margin.
- Padding follows density. Compact panels and sidebars around 16, cards 20 to 24, page edges 24 to 32.
- Navigation is the densest part of an app. Rows are 32 to 36 tall with 2 to 4 between them, icons in one column, labels on one line. A section label sits closer to its own items than to the section above it, like 24 above and 8 below. Measure the sidebar after the pass, it is where spacing breaks most often.
- Remove one-off values that break the rhythm, like `mt-[13px]` or `py-[11px]`, and replace them with steps from the scale.

## 2. Color

- Build from one neutral ramp, tinted toward the world from the direction. Pick graphite, warm or ink from the tokens, or tint your own the same way. Background, raised surfaces, borders and text all come from that ramp.
- In apps and dashboards the backgrounds, surfaces, borders and text stay neutral, the graphite ramp or something just as grey. People look at them for hours and the content has to carry the color. A screen whose background reads as orange, brown, blue or green has gone too far. The world shows in the accent, the charts and the moments, not in the surfaces. Landing pages can tint their surfaces further toward the world.
- Three text roles, primary, secondary and muted. Not ten slightly different lavenders.
- In the chrome, one accent, used rarely. It marks the primary action, the selection or the one number that matters.
- The moments from the direction are the exception. Inside them color can be rich, several hues in a chart, a rendered object with real materials, an image with its own light, as long as it stays inside the world and each color means something.
- If the brand has a real color, it becomes the accent and leaves the surfaces. If there is no real brand color, take the accent from the world.
- Accent with text on it reaches 4.5 to 1 contrast. If it does not, darken it or put dark text on it. Accent used as text or ink on a light surface needs the same contrast, so use a darker shade of it there.
- On dark themes the primary button can be an off white from the ramp with dark text, and the accent can live in a smaller place like the selection or a key figure. This often looks more deliberate than a colored button.
- Semantic colors only carry meaning, like green for a good change and red for an error, and they are toned down to sit inside the palette.
- Remove hue gradients on surfaces, gradient text, colored glows and colored shadows, radial color washes and blobs behind content, and neon borders.
- Borders are quiet hairlines, the text color of the ramp at 6 to 10% opacity.
- On dark themes depth comes from surface steps and hairlines, not from shadows. A window or object floating over an image may keep a soft neutral shadow. On light themes shadows are neutral, soft and small.
- A gradient is allowed only as a small tone shift inside one neutral, like an active row going from #2b2b2b to #1f1f1f. Never from one hue to another.

## 3. Icons

- Every emoji used as an icon or as decoration in a label becomes a line icon from one set. Use the set the project already has, otherwise lucide.
- One size and one stroke everywhere, 16 or 18px with a 1.5 stroke.
- Icons take the color of their text role, usually secondary or muted. They never get their own colors.
- The icon box has the same width in every row and the gap to the label is fixed, 8 or 10, so labels align.
- Drop icons that add nothing, like an emoji in every card title or before every section label. Categories that need color get a small status dot.

## 4. Copy

- Headlines say what the product does for whom, in plain words, so they could not fit another product. Use the facts already on the page and do not invent new ones.
- No exclamation marks in interface text, and never `!!`.
- No greeting headlines like `Welcome back, Damir! 👋`. The title names the context, like the page name or the period, for example `October 2026`.
- Short labels. `Search`, not `Search anything...`.
- A change says what it compares to, like `+12% vs last month` or `3 fewer vs last month`.
- Headlines, subheads, labels, buttons and captions end without a period. Only paragraphs of several sentences keep their periods.
- No hype words like supercharge, seamless, unlock, magic, revolutionize or game-changing, and no `AI-powered` on everything.
- Claims that cannot be checked, like `Loved by 10,000+ teams` or `10x faster`, become quiet and specific if the user confirms they are real, and are removed otherwise. Ask, and list them in the report.
- Mock data looks real, with plausible numbers and names, never `[X]` or `123,456`.
- Badges like `PRO`, `New ✨` or `Beta 🚀` go away unless the product really needs them, and then they are quiet text.

## 5. Type

- Choose type for the character in the direction, from the families in the tokens. Keep the project's font when it is part of a real brand. A default like Inter that nobody chose may be swapped when another family fits the character better. One family for the interface, plus at most one partner from any row of the tokens, a mono for figures and meta or a display face for large headlines.
- A few sizes from a scale and two weights, 400 and 500, with 600 at most for rare emphasis. No 700 to 900 headings, no gradient text.
- Hierarchy comes from size and color, not from weight.
- Sentence case everywhere. Labels like `NAVIGATION` or `PAID THIS MONTH` with wide tracking become `Navigation` and `Paid this month`.
- Small text never gets negative letter spacing. Readability on small text means bigger, a bit bolder or slightly looser. Tight tracking is only for large display text.
- Numbers use `tabular-nums` and one format across the screen. If one figure is `$48,210`, the next is not `$124,860.40`.
- No italic for emphasis.

## 6. Layout

- Keep the sections and their order. Inside a section, alignment and proportions may change when that makes the screen clearer.
- Apps and dashboards keep real app proportions. The shell fills the viewport, a sidebar of 240 to 280 and fluid content, usually capped around 1440 to 1600 wide, and the page is as long as its content, with more sections below the first screen. Never shrink an app into a narrow centered column. If the original was drawn as a small window on a backdrop, keep it visibly a window, with its frame and backdrop, and still give it desktop proportions inside.
- The strongest landing hero is a scene. One generated image fills the hero from edge to edge, its subject sits on one side, and the headline sits on the calm empty part of the same image, with the product view rising from the bottom edge. Look at the hero in the references to see it.
- Without a scene, use an asymmetric split, text on one side and the visual given at least half the width, or text over a large product view below it. Everything stacked and centered is the template default, keep it only for a short hero with no visual.
- In a scene hero, the text block sits in the upper part, in the space between the navigation and the top of the product view, at its optical center, a little above the true middle.
- In a split, center the text block vertically against the visual, so neither side leaves a big empty corner. If the visual is much taller, shorten it instead of pushing the text down. Floating cards and devices next to the text are hard to balance, prefer one solid visual. The spacing token from the navigation to the headline applies to stacked heroes, a split hero is centered instead.
- Long headlines align left. Centered text works for one or two short lines.
- One primary action and at most one secondary action next to it. Anything else moves out of the hero.
- Navigation stays quiet. Logo, the existing links, one button. Log in is a quiet text link next to it, not a second button. A floating pill header is not required. On small screens the links collapse into one menu button.
- Compose the first screen as a whole. The hero fills the viewport height without a dead empty band. If the content is shorter, center it or let the product view start low and run past the bottom edge, so the page invites a scroll.
- On small screens everything stacks in reading order, the headline drops to the mobile size from the tokens and the visual comes after the actions. A dense preview gets simpler on mobile, with fewer rows and columns, instead of being zoomed down. No text in it goes below 11px.

## 7. Details

- Nested radius. An inner radius equals the outer radius minus the padding between them, never less than 4. Controls 8 to 10, cards 12 to 16, panels 14 to 20. Not everything is a pill.
- Counts and meta become quiet text, often mono and muted, instead of glowing pills.
- Keyboard shortcuts become small keycaps.
- Charts sit on a muted grid with muted mono labels. No rainbow bars inside one series, no glowing bars, no uppercase day labels. If the chart is placeholder noise, replace it with data that tells something real.
- Charts have a hierarchy, like text. One main chart is clearly the biggest thing on the screen, drawn with care, like smooth lines or a mirrored comparison. Anything else that shows data is smaller and different in kind, like a ranked list with thin bars or a short table, never a second chart of the same size.
- One accent per chart. The thing that matters, like the current month, the line you are tracking or the plan that grew, gets the accent, and everything else sits in neutral steps of the ramp. Several hues only when the chart really has to tell series apart, and even then one leads and the rest are quiet.
- Stat cards are numbers. A label, a big figure and a change with what it compares to. No sparklines, tallies, mini bars or icons added to fill them, they read as decoration. A card can hold a real looking object when it is the very thing its number counts, like a paid receipt next to paid revenue or bank cards next to spend. Use as many as make sense for that dashboard, as long as each one reads on its own and none of them is a mini chart.
- Vary the sizes. Cards of equal width side by side, each with the same kind of content, read as a template. Give the grid a rhythm, like three or four compact stats in a row above one wide chart, or a wide chart next to a narrow list.
- Pick the chart type for the data. A trend is a line, a comparison is bars, a share is one stacked bar or a list with bars, a single goal is a progress bar.
- The active state is a small surface step with a hairline highlight, not a gradient with a glow.
- Hover and focus states exist and stay inside the palette. A visible focus ring for keyboard users.
- The logo is the product name in the main family, plus a simple mark if there is one. No gradient wordmark and no sparkle tile.
- The signature detail from the direction appears where it belongs and nowhere else.

## 8. Visuals

- Decorative filler goes. Glossy blobs, orbs, nebulas, floating cubes, glowing grids, holographic brains and robots say nothing about the product.
- A landing hero gets a visual that shows something true.
- Dashboards and app screens almost never need generated images. Their moments come from the product itself: a chart drawn with care, figures set beautifully, real content like product photos or avatars, a status that feels alive. A physical thing the product deals with, like a payment card in a finance app, is usually better built in code with real materials, a soft gradient, a chip, a number.
- Generate images for an app only for empty states, onboarding and marketing moments, or when the user asks for it.
- With an image generation tool, the first choice for a landing hero is a scene from the world in the direction, generated wide enough to sit behind the whole hero, with calm empty space where the text goes. It carries the color and the mood, and the chrome stays quiet over it.
- Under the scene, or as the visual when there is no tool, show the product. Build a preview in code of what the page already promises, with the project's components or careful HTML and plausible data, like the main screen, one key card or the result the product produces. Showing what the copy already claims is not inventing a feature. In a scene hero it rises from the bottom edge and runs past it.
- The product view carries a moment, not just a plain card. A rendered object inside it, like a payment card on a figure, a rich chart or a small object from the world. These are kinds of objects, so using one that fits is fine.
- Before this pass, look at the references in [references/refs.md](references/refs.md). Take qualities from them, like composition, light, restraint and how the moment is placed, never their subject or layout.
- Rendered objects and scenes come from an image generation tool when you have one. If you do not, build what you can in code, write the prompts for the rest and leave empty slots of the right size.
- How to pick the subject, the prompt recipe and how to place the image are in [references/visuals.md](references/visuals.md). Read it before this pass.

## 9. Motion

- Remove motion that loops for no reason, like `animate-pulse` or `animate-ping` on things that are not live, shimmer on headings, breathing glows, floating elements and parallax.
- Remove `transition-all`, bouncy springs, `hover:scale` on cards and anything that moves more than a few pixels on hover.
- Keep motion that explains something. A hover is a quick color or surface change, a press is a tiny scale down, a menu fades and rises a few pixels from where it opens, a changed number tweens.
- Transition color, background, border, opacity and transform, and name them, like `transition-colors` or `transition-[transform,opacity]` in Tailwind, instead of a catch all. Never animate width, height, top, left, margins or large blurs, they stutter on weak devices.
- One easing curve and a few durations across the screen, from the tokens. Short for feedback, a little longer for things that enter.
- At most one entrance on load, a short fade and rise for the main content with a small stagger. Not every card flying in from a different side.

## Story video

A short video where the screen unslops itself step by step, with red redlines on the slop. Look at [refs/story-dashboard-frames.webp](references/refs/story-dashboard-frames.webp) before you build it, eight frames from it in order. That video went viral, and this is how it works:

- **Nothing is swapped, everything morphs.** One page, and each step only changes CSS, so padding, gaps, sizes, colors, radii and shadows tween from the old value to the new one in place. You see the spacing open up, the purple drain out, the corners soften.
- **A wave.** Elements start a few dozen milliseconds apart from the top left down, so a change runs across the screen instead of everything flipping at once.
- **Text rolls.** Copy that changes blurs out, and the new words rise in letter by letter.
- **Redlines first.** The slop gets red selection boxes with tags, a spacing step shows red measurements that turn white once fixed, a details step outlines corners with their radius.
- **Close and short.** Square, cropped close on the part that changes most, so it reads on a phone, and about 10 seconds.

It adds a few minutes, so make it only when the user wants it.

1. **One story file.** Build `unslop-story/story.html`, a standalone copy of the original screen with its styles in the file. Keep the original rules as they are, they are step 0.
2. **Steps.** Three to five, merging passes so each one changes something you can see, like `Spacing`, `Color and icons`, `Type and copy`, `Details`. A new chart or visual goes into the last step. List them in the head as `<meta name="unslop-steps" content="Spacing, Color and icons, Type and copy, Details">`. A name containing Spacing shows spacing measurements, one containing Details shows corner outlines.
3. **Each step is CSS on top.** Write the changes of step 1 under `.s1`, step 2 under `.s2` and so on, like `.s1 .card { padding: 24px }` or `.s2 body { background-color: #141415 }`. The classes add up, so step 3 still has the rules of steps 1 and 2. Change values, never structure, so the browser can tween them.
4. **What cannot tween, and how to handle it.**
   - Gradients, glows and washes: put them on their own layer and fade its `opacity` to 0, with the solid color underneath changing. Gradient text goes on the `.from` span only, never on the swap or its parent, because a text clip also catches the hidden new text.
   - Pills: write their radius as half the height, like `23px`, not `9999px`, or the corner only changes in the last frame.
   - Use swaps sparingly, only where the words change, at most eight in a story. Twenty swaps blurring at once read as a cut between two pictures, which is exactly what the video must not look like. Weight, size, tracking and color changes tween on their own, so they never need a swap. A new font family switches directly in its step, without swaps.
   - Text that changes, a new font family, an emoji that becomes an icon: `<span class="swap" data-at="3"><span class="from">Welcome back, Damir! 👋</span><span class="to">October 2026</span></span>`. At step 3 the old part blurs out and the new one rolls in.
   - Emoji that become icons: put the new icon next to the emoji inside the same box, both absolutely stacked, and crossfade their `opacity` in the step. That is not a swap and does not count toward the limit.
   - Things that disappear, like a `New ✨` badge: `data-out="2"` collapses them at step 2.
   - Things that appear, like a legend: `data-in="4"` fades them in at step 4. Reserve their space so nothing jumps.
5. **Redlines.** The measurements follow the elements live, so their numbers count from the old value to the new one while things move. That is the moment people watch, so choose them well.
   - `data-gap` goes on the blocks of a vertical stack, like the brand row, the search, the navigation group and the plans group in a sidebar, or the headline, the stat row and the chart in the main column. Not on every row, or the screen fills with tiny 2px tags. Aim for four to six measured gaps per stack, and give each stack its own name if there is more than one, like `data-gap="sidebar"` and `data-gap="main"`.
   - `data-radius` goes on two to four buttons and cards whose corners change.
   - `data-slop="Gradient text"` and so on marks the slop for a short first beat, at most five, on the clearest examples that sit apart from each other, with short tags. It is optional, the reference video has none.
6. **Only the screen and its background.** The video shows the story page as it is, with no extra window, border or shadow around it, so the page's own background fills the frame and the screen is the only box. If the screen sits in a window that grows to desktop proportions, anchor it to the left in the story so it widens to the right instead of gliding sideways. The story page renders 1440 wide and at least 900 tall, so do not size things from `100vh`, and keep `position: fixed` for background layers only.
7. **Camera.** `<meta name="unslop-frame" content="0 0 960">` sets which part of the page fills the frame, as x, y and width in page pixels. Point x and y at the screen's own top left corner, so the frame starts with the page background around it, and crop close on where the most visible change happens, usually the sidebar or headline and the first cards.
8. **Render.** `node <skill folder>/scripts/story.mjs unslop-story/story.html unslop-story.mp4`, square by default, `--wide` for 16:9. It needs Playwright and ffmpeg, so if either is missing, tell the user the one command that installs it. To watch it live first, run it with `--play` instead of the output path, and it loops in a browser window until closed. Pull a few frames with ffmpeg and look at them before you hand it over. Checking the story file and the video does not count toward the render limit of a run.
9. **The story file is a presentation piece.** The clean result still ships as normal code in the project's own stack, without `.s` classes or story attributes. Every video carries a small `unslop by @heydamir` credit, as the license asks.

## Do not

- Do not rename the product, even when the name has AI in it. Keep a real logo as it is. When the logo itself is slop, like an emoji or a sparkle in a gradient tile, redraw it flat: the wordmark alone in the new type, or a simple glyph from the product's idea in one solid color. Never a glossy or gradient ball, a glow or a gradient tile, those read as AI at first sight.
- Do not change what the product is. Keep its features, content and the order of sections unless the user asks for more. Placeholder content that means nothing may be replaced with content that does.
- Do not replace removed decoration with new decoration, and do not swap one trend for another like glass, grain, noise, neon or bento grids.
- Do not invent features, claims or data.
- Do not fall back to the same look for every product. The direction decides the palette tint, type and visual, not habit.

## Checklist

- [ ] The direction is written and every pass follows it
- [ ] Every spacing value is on the 4px scale and equal things have equal sizes
- [ ] Icons, labels and numbers each sit in one aligned column
- [ ] One tinted neutral ramp, three text roles, one accent with enough contrast
- [ ] No hue gradients, gradient text, glows, colored shadows or color blobs
- [ ] No emoji left in the interface
- [ ] One icon set at one size and stroke
- [ ] Type chosen for the character, weights 400 to 600, no uppercase tracked labels, no italic, no negative tracking on small text
- [ ] Right to left screens follow [references/rtl.md](references/rtl.md): `dir` and `lang` set, logical properties, the layout mirrored, directional icons flipped, mixed text isolated, one digit system, zero letter spacing on Arabic
- [ ] No exclamation marks, no trailing periods on short strings, no greeting headline, no unverified claims
- [ ] Numbers in one format with tabular figures
- [ ] Nested radii add up
- [ ] Table row states read apart: header, value in use, selection and keyboard focus are each recognizable
- [ ] Buttons share the control radius, no square corners against the component style
- [ ] A hero has a real visual or a product preview with at least one moment, never filler and never a labeled placeholder
- [ ] The first screen is composed as a whole with no dead empty band
- [ ] No looping or bouncy motion, one easing curve, no animated layout properties
- [ ] Template check. If you swapped the product name for another product's, would the screen still fit? If yes, push the direction harder in the copy, the visual and the signature detail

---

## references/signs.md

# Signs of slop

Go through every group and note each sign you find with where it lives. Each line pairs the sign with its fix.

## Surfaces and color

- Purple to blue or violet to pink gradients on backgrounds, cards, buttons or the active nav item → one neutral surface, accent only where it means something
- Gradient text in headings, numbers or the logo → solid primary text color
- Colored glows, like `shadow-[0_0_20px_rgba(139,92,246,0.5)]`, `drop-shadow` on emoji or glowing pills → remove, depth from surface steps and hairlines
- Radial color washes or blurred blobs behind content → remove
- Neon or high contrast colored borders → hairline at 6 to 10% opacity
- Many near identical tints of the same hue for text, like five lavenders → three text roles from one neutral ramp
- Every element highlighted, so nothing stands out → one accent used once or twice per screen
- Glass cards with a white inner highlight and a colored shadow → plain raised surface with a hairline

## Type

- Headings at weight 800 or 900 → 400 to 500 and size for hierarchy
- Uppercase labels with wide tracking, like `NAVIGATION` or `PAID THIS MONTH` → sentence case at normal or slightly open tracking
- Too many sizes and weights on one screen → a few sizes from the scale, weights 400 and 500
- Numbers in mixed formats, like `$48,210` next to `$124,860.40`, or `07` → one format, tabular figures
- Negative letter spacing on small text → zero or slightly positive
- Italic used for emphasis → color or weight instead

## Icons

- Emoji as nav icons, label decoration or status, like 🏠 📥 🚀 💰 ⚠️ 📈 🔥 😬 → one line icon set or nothing
- Emoji inside pills and counts, like `18 👤` → plain number
- Icons in many sizes and colors → one size, one stroke, text role color
- Icons nudged off the column → same icon box width in every row
- A sparkle ✨ for anything AI → remove or use a plain icon only where it explains something

## Spacing

- Arbitrary values, like `mt-[13px]`, `ml-[7px]`, `h-[31px]` → steps on the 4px scale
- Rows in one list with different heights or gaps → one height, one gap
- Groups that sit closer to their neighbours than to their own items → smaller gaps inside groups, bigger between them
- Uneven padding inside sibling cards → one padding
- Big empty gaps above a section and cramped space below it → balanced rhythm

## Copy

- Greeting headlines, like `Welcome back, Damir! 👋` → the page or period as the title
- Exclamation marks and `!!` → plain statement
- Changes without a reference, like `+12%!!` or `3 less!!` → `+12% vs last month`, `3 fewer vs last month`
- Wordy placeholders, like `Search anything...` → `Search`
- Hype words, like supercharge, seamless, unlock, magic, revolutionize → what the thing actually does
- Trailing periods on labels and buttons → none
- Fake looking data, like `$123,456` or `[X]` → plausible numbers

## Components

- Glowing pills for counts, plans, shortcuts or status → quiet mono text or a keycap
- `PRO`, `New ✨`, `Beta 🚀` badges everywhere → remove or one quiet text badge
- Every element a full pill, from search to buttons to cards → radius by size, nested radius math
- Charts with rainbow bars, glowing bars, pill shaped bars or uppercase day labels → one or two series, muted grid and mono labels, one highlight color
- Every chart or stack in several shades of the accent, so nothing leads → neutral steps with the accent only on the one thing that matters
- Sparklines, tallies or mini bars added to every stat card → the number, its label and its change
- Equal cards side by side, each with the same chart or layout → one main chart, compact stats, varied widths
- Logo as a gradient tile with a sparkle and a gradient wordmark → product name as text plus a simple flat mark
- Logo mark as a glossy orb, a gradient ball or a glowing dot → a flat glyph in one solid color, or the wordmark alone

## Landing pages and heroes

- A pill badge above the headline, like `✨ Introducing X 2.0` → remove, or a quiet text link if it is real news
- A headline that could fit any product, like `Supercharge your workflow with AI` → say what the product does for whom
- Gradient or shimmer on the headline → solid text
- Floating blobs, orbs, grids and glowing lines behind the hero → plain background or one real product visual
- Everything stacked and centered, headline, text, buttons and a picture below → an asymmetric split or text over a large product view, see the Layout pass
- Three or more buttons, or chips and avatars stacked under the buttons → one primary and at most one secondary action
- `Trusted by 10,000+ teams`, `Loved by 10,000+`, rows of avatar dots or five stars without a source → ask if it is real, then make it quiet and specific or remove it
- Parallax and elements floating on scroll → static layout, motion only with a purpose
- Feature cards with an emoji, a bold title and a vague line each → fewer features, concrete copy, line icons or none

## Visuals

- Glossy 3D blobs, orbs, liquid chrome shapes or a purple nebula as the hero visual → the product itself or one concrete metaphor for what it does
- Stock robots, glowing brains, circuit lines or holograms for anything AI → remove, or show what the AI actually produces
- Text, fake buttons or a fake logo baked into an image → real text in the page, a clean image without text
- An image that does not blend into the page, with a hard edge and a different black → background matched to the page and a soft mask at the edges
- A visual on every section → one visual where it helps, usually only the hero

## Motion

- `animate-pulse`, `animate-ping` or breathing glows on things that are not live → static
- `transition-all` and `hover:scale` on cards and buttons → color or surface step on hover, a tiny scale down on press
- Bouncy springs and overshoot on simple UI → one ease-out curve
- Everything flying in on load from different directions → one short fade and rise with a small stagger
- Parallax, floating loops and elements that move on scroll → static layout
- Animating width, height, top or left → transform and opacity

## Right to left

The fixes are explained in [rtl.md](rtl.md).

- Arabic or Hebrew text aligned left, or a page without `dir="rtl"` and `lang` → set both on the root and align to the start
- The sidebar, logo and back arrow still on the left of an Arabic screen → mirror the layout with logical properties
- `ml-*`, `mr-*`, `left-*` and `text-left` in an RTL screen → `ms-*`, `me-*`, `start-*` and `text-start`
- Next and back arrows or chevrons pointing the left to right way → mirror directional icons only, keep media controls and objects as they are
- Progress bars filling from the left → fill from the right
- Letter spacing or `tracking-*` on Arabic, often from uppercase label styles → 0
- Fake italic or fake bold on Arabic, or a Latin font falling back to a system Arabic font → a family drawn for Arabic with real weights
- Cairo or Tajawal on everything with nobody choosing it → a family picked for the character
- Western and Arabic-Indic digits mixed on one screen, like `٣` next to `3` → one digit system
- Latin words or numbers pushing punctuation to the wrong side, or a sign jumping to the end, like `12%+` → `<bdi>` or `unicode-bidi: isolate`, `<bdi dir="ltr">` for signed numbers
- Tight Latin line height clipping dots and vowel marks → 1.6 to 1.8 for body, 1.3 to 1.4 for headings
- Latin punctuation in Arabic, like `,` and `?` → `،` and `؟`
- Arabic hype and greetings, like `تجربة ثورية!` or `أهلاً بعودتك! 👋` → what the product does, the page name as the title
- Gradient text, glow or animation on Quranic or other quoted text → plain text in a reading face, exact from a verified source

## Template look

These are not slop, but they are what a cleaned up screen falls back to when nobody made a decision. Watch for them after the passes.

- Pure grey #161616 page, Inter, white text and the old brand color on one button, on a product whose world is warm or bright → a ramp tinted toward the world and an accent from it
- A headline that would fit another product if you swapped the name → say what this product does, with its own nouns
- A hero visual that is an empty box or a generic picture → a product preview in code or an image from the world
- Every product getting the same layout, type and palette → let the direction choose

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

## references/tokens.md

# Tokens

Starting values for each pass. When the project already has a good system, keep its values and only fix how they are used. These are starting points, not a house style, so let the direction move them.

## Spacing scale

4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96, 128

- Inside a control: 4 to 12
- Between related items, like rows in a list: 2 to 8
- Between groups, like a label and its list or two cards: 12 to 24
- Between sections: 32 to 64, landing sections 80 to 128
- Row heights: 32 compact, 36 default, 40 to 44 touch
- Hero: 96 to 128 from the navigation to the headline on desktop, 48 to 64 on mobile

## App layout

- Sidebar 240 to 280 wide, content fluid with page padding 24 to 32, capped around 1440 to 1600.
- Top bar or page header 56 to 64 tall.
- Navigation rows 32 to 36, gap 2 to 4, section labels 24 above and 8 below.
- Stat cards in a row share one height, usually 3 or 4 compact cards per row on desktop, numbers only.
- The main chart spans at least two thirds of the content width and is 280 to 360 tall. A second data block next to it is a list or table, narrower, not another chart.

## Neutral ramps

For apps and dashboards use graphite, or a ramp just as grey, for every surface. For landing pages pick the ramp whose tint matches the world in the direction. Warm suits paper, wood, food, craft and anything human. Ink suits night, sky, water and anything technical. You can tint your own ramp the same way, keeping saturation very low, so a surface never reads as a color on its own.

### Dark

| Role | Graphite | Warm | Ink |
| --- | --- | --- | --- |
| Deepest surface, like a sidebar | #0f0f10 | #12110f | #07080d |
| Page background | #141415 | #161513 | #0b0d14 |
| Card | #19191b | #1c1a18 | #11141c |
| Raised, like an active row or input | #232325 | #262421 | #1a1e28 |
| Hairline | primary text at 8% | primary text at 8% | primary text at 8% |
| Primary text | #ededed | #efe9de | #eef0f5 |
| Secondary text | #a1a1a6 | #aaa398 | #a3a9b8 |
| Muted text and icons | #85858b | #8a847a | #7a8296 |

### Light

| Role | Graphite | Warm | Ink |
| --- | --- | --- | --- |
| Page background | #fafafa | #f7f4ee | #f5f7fa |
| Card | #ffffff | #fdfbf7 | #ffffff |
| Raised, like an active row or input | #f4f4f5 | #efe9df | #eceff4 |
| Hairline | primary text at 8% | primary text at 8% | primary text at 8% |
| Primary text | #171717 | #1f1b16 | #111827 |
| Secondary text | #525252 | #5e554a | #4b5565 |
| Muted text and icons | #737373 | #7b7266 | #6b7487 |

Muted text is for meta and captions only and stays near 4.5 to 1 on its surface. Body text uses primary or secondary.

Semantic colors, toned to sit inside any ramp: positive #4cc38a on dark and #16a34a on light, negative #e5484d on dark and #dc2626 on light.

## Accent

- Keep a real brand color. A violet to blue or any other hue to hue glow gradient is slop, not a brand color, unless the user says otherwise.
- Without a brand color, take it from the world. Warm worlds suit amber, coral or ember orange. Cool worlds suit cobalt, teal or a clear sky blue. Natural worlds suit moss or sage. Avoid the purple to blue family unless the brand really is purple.
- Text on the accent reaches 4.5 to 1 contrast. Darken the accent or use dark text when it does not.
- The accent covers a few percent of the screen, like the primary action, the selection and one key figure.

## Buttons

- Hero buttons 44 to 48 tall, navigation buttons 32 to 36, padding 16 to 20 on the sides.
- Primary on dark: an off white from the ramp with dark text, or the accent. Primary on light: the primary text color as a fill with white text, or the accent.
- Secondary: the raised surface with a hairline, primary text.
- A soft top highlight like `inset 0 1px 0 rgba(255,255,255,0.12)` on dark buttons gives depth without a glow.

## Type families

Pick by the character in the direction. All of these are free, and a partner can come from any row.

| Character | Interface family | Optional partner |
| --- | --- | --- |
| Precise, technical, calm | Geist, Inter, IBM Plex Sans | Geist Mono, IBM Plex Mono, JetBrains Mono for figures and meta |
| Warm, friendly, human | Instrument Sans, DM Sans, Figtree | Instrument Serif or Newsreader for the hero headline only |
| Editorial, literary, crafted | Inter or Instrument Sans for the interface | Newsreader, Instrument Serif or Fraunces for headlines |
| Playful, bold | Space Grotesk, Bricolage Grotesque | a mono for small labels |

A display serif belongs to large headlines only, never to labels or buttons.

For Arabic, Persian, Urdu and Hebrew, the families and sizes are in [rtl.md](rtl.md). The letter spacing values below are for Latin only.

## Type scale

| Use | Size | Line height | Weight |
| --- | --- | --- | --- |
| Small labels, meta, counts | 12 | 16 | 400, mono welcome |
| Secondary text, captions | 13 to 14 | 20 | 400 |
| Body, nav items | 14 to 15 | 20 to 22 | 400 to 500 |
| Logo wordmark | 16 to 18 | 1 | 500 to 600 |
| Hero subhead | 18 to 20 | 28 to 30 | 400, secondary color, at most 36rem wide |
| Card figures | 28 to 32 | 1 | 500, tabular |
| Page title | 28 to 36 | 1.15 | 400 to 500 |
| Hero headline | 56 to 72 desktop, 36 to 44 mobile | 1.02 to 1.08 | 400 to 500 |

Letter spacing is 0 for anything under 16px, slightly positive like 0.01em is fine for small muted text. Display text from 40px can go to -0.02em, and from 56px to -0.03em.

## Radius

| Element | Radius |
| --- | --- |
| Keycap, tag, small button | 4 to 6 |
| Row, input, button | 8 to 10 |
| Card | 12 to 16 |
| Panel or window | 14 to 20 |

Nested radius: inner = outer − padding, never below 4. A 16px card with 8px padding holds items with an 8px radius.

## Icons

lucide, 16 or 18px, stroke 1.5, color of the muted or secondary text role, 8 to 10px gap to the label.

## Depth

- Dark: surface steps plus a hairline. An active row can carry `inset 0 1px 0 rgba(255,255,255,0.12)` as a top highlight.
- Light: `0 1px 2px rgba(0,0,0,0.05)` for small things, `0 8px 24px rgba(0,0,0,0.06)` for floating ones.

## Motion

One easing curve for everything, `cubic-bezier(0.22, 1, 0.36, 1)`.

| Use | Duration |
| --- | --- |
| Hover, press, toggles | 120 to 180ms |
| Menus, popovers, tooltips | 160 to 220ms |
| Entrances, sheets, layout changes | 300 to 500ms |
| Stagger between items | 40 to 60ms, at most six items |

- Rise distance on enter: 6 to 12px. Press scale: 0.97 to 0.98.
- Transition color, background, border, opacity and transform only.

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

## references/rtl.md

# Right to left

Rules for screens in Arabic, Persian, Urdu or Hebrew, or any screen with `dir="rtl"`. Read this before the passes when the screen is right to left, or when the user asks for an Arabic or Hebrew version. Where a rule here differs from the passes in the skill, this one wins.

Most RTL slop is not decoration. It is a left to right screen with the words swapped, so the text runs one way and everything around it runs the other. Fix the direction first, then run the passes as usual.

## Direction

- The root carries `dir="rtl"` and the right `lang`, like `<html lang="ar" dir="rtl">`. Without them the browser aligns text left, picks the wrong fallback fonts and breaks punctuation at the ends of lines.
- Use logical properties everywhere, so the layout flips by itself. `margin-inline-start`, `padding-inline-end`, `inset-inline-start`, `text-align: start`, `border-start-start-radius`. In Tailwind that is `ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`, `end-*`, `text-start` and `rounded-s-*`. A hard `left` or `right`, `ml-*`, `mr-*` or `text-left` is a bug waiting for the other direction.
- The whole screen mirrors. The sidebar moves to the right, the logo sits at the top right, the primary action of a pair comes first from the right, and a back arrow points right.
- Progress bars, sliders and steppers fill from the right.
- Do not flip with `transform: scaleX(-1)` on whole containers. It mirrors the text inside too.

## Icons

- Mirror icons that show direction or order: back and forward arrows, chevrons in breadcrumbs and next buttons, undo and redo, a list indent, a reply arrow, a send icon, a sidebar toggle.
- Do not mirror icons that show a real object or a universal sign: play, pause and the media controls, a clock, a checkmark, a search glass, a phone, a download arrow pointing down, logos, and anything with Latin letters in it.
- Mirror with `[dir="rtl"] .icon-directional { transform: scaleX(-1) }` on the icon only, or pick the opposite icon from the set.

## Mixed text

- Latin words, numbers, code, emails and links inside an Arabic sentence go in `<bdi>` or get `unicode-bidi: isolate`, so `Al-Fatiha` or `v2.1` does not drag the punctuation around it to the wrong side.
- Signed numbers and changes, like `+12%` or `-3`, go in `<bdi dir="ltr">`. Otherwise the sign jumps to the far side and reads `12%+`.
- Content the user typed, like names, titles and search queries, goes in `<bdi>`, which picks its direction from its own first strong letter. Put `dir="auto"` on an inline element, not on a table cell or a block, or the whole cell flips its alignment and runs into the next column.
- Inputs for email, URLs, phone numbers and codes stay `dir="ltr"`, so they read left to right. They sit on the left in English and French, and on the right in Arabic, where the other fields' text sits (P0.11 frames, 11 Dec).

## Numbers

- Choose Western digits (0 to 9) or Arabic-Indic digits (٠ to ٩) for the whole screen and never mix them. Western digits are common in North Africa and in technical products. Arabic-Indic digits suit the Gulf, Egypt and anything traditional or religious. Persian uses its own forms (۰ to ۹).
- Format with `Intl.NumberFormat("ar-EG")`, `"ar-SA"` or `"ar"` with `numberingSystem: "latn"`, instead of building strings by hand.
- Numbers still use `tabular-nums`, and figures in a column align to the end of the column, which is the left edge in RTL.

## Type

- Choose a family that was drawn for the script, with real weights, not a Latin family that falls back to a system Arabic font. Pair it with a Latin family from the same design, so mixed lines keep one texture.

| Character | Arabic interface family | Latin partner | Optional display |
| --- | --- | --- | --- |
| Precise, technical, calm | IBM Plex Sans Arabic | IBM Plex Sans | IBM Plex Mono for figures |
| Neutral, everyday | Noto Sans Arabic | Noto Sans | Noto Kufi Arabic for large headlines |
| Warm, friendly, modern | Readex Pro | Readex Pro | Reem Kufi for the hero headline only |
| Persian first | Vazirmatn | Vazirmatn | |
| Literary, traditional, religious | Noto Sans Arabic or IBM Plex Sans Arabic for the interface | the matching Latin | Noto Naskh Arabic or Amiri for headlines and reading text |

- Hebrew screens use Noto Sans Hebrew, Heebo or Rubik with the same rules, and Urdu reading text uses Noto Nastaliq Urdu.
- Cairo and Tajawal on every element, at every weight, are the Arabic equivalent of Inter that nobody chose. Keep them when they are part of a real brand, otherwise pick for the character.
- Letter spacing on Arabic is always 0. Any tracking, positive or negative, pulls the joined letters apart and breaks the word. This includes large display text.
- Arabic has no capitals, so there is no uppercase or sentence case to fix. Labels get hierarchy from size, weight and color only.
- Arabic has no italic. A browser fakes it by slanting the glyphs, which reads as broken. Use weight or color.
- Arabic looks smaller than Latin at the same size. Body text is 15 to 17, captions no smaller than 13.
- Arabic needs more line height, because dots and vowel marks sit above and below the line. Body 1.6 to 1.8, headings 1.3 to 1.4. The tight 1.02 to 1.08 for Latin heroes clips marks on Arabic.
- Do not justify short interface text and do not stretch words with tatweel (ـ) to fill a line. Align to the start.

## Copy

- Arabic punctuation: the comma `،`, the semicolon `؛` and the question mark `؟`. No space before punctuation and one after it. Quotes are `«»` or `""`, chosen once.
- The rules from the Copy pass hold. No exclamation marks, no greeting headline like `أهلاً بعودتك يا أحمد! 👋`, no trailing period on labels and buttons.
- Arabic hype words count as hype: ثوري، سحري، مذهل، بلا حدود، الأفضل على الإطلاق، بضغطة زر، مدعوم بالذكاء الاصطناعي. Say what the thing does.
- Copy that reads translated, with English word order, `ال` stuck onto English words, or a different register in every label, gets rewritten in one register. Modern Standard Arabic for most products, a dialect only when the brand really speaks it.
- Short labels: `بحث`, not `ابحث عن أي شيء...`.

## Scripture and quoted text

- Quranic verses, hadith, poetry and other quoted text are copied exactly from a verified source, with their marks, and never rewritten, shortened mid verse or invented. If the screen has placeholder scripture, replace it with real text from a source the user names, or leave the exact slot and say so in the report.
- Set it in a face made for reading it, like Amiri Quran or a mushaf font for Quranic text, separate from the interface family.
- No gradient, glow, outline or animation on scripture. It carries the screen through the type, the space around it and the paper it sits on.
- The end of a verse is marked with ۝ (U+06DD) and its number in the digits of the screen, not with a glowing pill.

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

## references/visuals.md

# Visuals

How to replace decorative filler with a visual that belongs to this product, and how to generate one when an image tool is available.

## Decide what the visual is

1. **Does the screen need one?** Dashboards, settings and most app screens do not. Landing heroes and empty states usually do.
2. **Is there an image tool?** For a landing hero, generate a scene from the world as the background of the whole hero, with the subject on one side and calm space for the headline on the other. Then show the product rising from the bottom edge. This is the strongest hero.
3. **Show the product.** Below the scene, or as the visual when there is no tool, build a preview in code of what the page already promises. Pick the one moment that proves the headline, not the whole app. A scheduling tool shows one week with a booked slot, a code review tool shows one diff with a comment, a habit app shows a streak on one card. Use the project's own components when they exist, otherwise careful HTML in the new palette, with plausible data and real looking names. Frame it like a window or a device only if that helps it read.
4. **Write the scene as one sentence.** Use the world and character from the direction and write the subject as one plain sentence before generating anything. If you cannot say it in one sentence, it is not clear yet.

These examples only show the shape of a good sentence. Do not reuse them, derive yours from the product in front of you.

- A tool that protects backups → a small lighthouse on a dark rocky coast with its beam reaching into fog
- A meditation app → a single cup of tea steaming on a windowsill at first light
- A logistics API → one container ship seen from straight above on a calm grey sea
- A language learning app → a stack of handwritten flashcards on a café table in afternoon sun

Avoid the AI defaults, unless the product is literally about them. No glossy blobs, orbs, nebulas, chrome liquid, floating cubes, neon circuits, holograms, glowing brains, robots, rockets or crystal shapes.

## Styles that work

Pick one that fits the character, and keep it for the whole page.

- **Painted background art.** A calm sky or landscape with one subject, painted like the backgrounds of modern Japanese animated films, crisp clouds and soft light, with open sky left for the text. Good for warm, hopeful, human products.
- **Cinematic photo of one object.** A single real thing in simple dramatic light on a plain field, like a lighthouse in fog or a paper object in mid air. Good for calm, serious, trustworthy products.
- **Soft stylized 3D.** One small scene or object with matte materials and gentle light, like a doorway standing in a meadow. Good for playful or friendly products.
- **Product object render.** A real looking object from the product, like a payment card, a phone or a package, studio lit with true materials, used as a moment inside the interface. Good for anything that touches the physical world.
- **Light and optics.** One physical phenomenon on a dark field, like light splitting through a prism. Good for technical or data products.
- **Engraving or print.** A monochrome engraving or woodcut in one ink on a soft tinted page, with type and palette that belong to the same world. Good for products with heritage, craft or an editorial voice.
- **A code treatment over an image.** Rendering a generated image as glyphs, dots or a duotone in the page palette, so it feels made for the page. See [effects.md](effects.md).

What tends to fail:

- Prompts that ask for film grain, paper grain or a mottled texture. Models bake a fine checker pattern into the image. Add texture in code if you need it.
- A print style, like engraving, woodcut or risograph, on one image while the rest of the page is a plain modern interface. It reads as a filter. The same styles work well when the whole brand lives in them, with matching type and a paper palette, like a monochrome engraving on a soft tinted page.
- Several subjects or a busy collage. The idea stops reading in a second.
- Purple and blue glossy abstractions of any kind.

## Objects for moments

Besides whole scenes, generate single objects to place into the interface, like a payment card, a phone, a parcel, a coffee cup or a notebook from the product's world. They make a coded preview feel real.

- Ask for one object, studio lit, on a plain background in the exact page color, with soft contact shadow and nothing else in frame.
- Ask for the angle you need in the layout, like "tilted 20 degrees, seen slightly from above".
- If the tool can remove backgrounds, cut the object out. Otherwise blend it with a mask into the page color.
- Place it overlapping the edge of a card or window, a little rotated, with a soft shadow in the ramp's darkest color, so it sits in the same space as the UI.
- Background removal deletes dark areas that are close to the background color, like a switched off black screen. Ask for the screen in a contrasting flat color, or rebuild the alpha from the outer edge of the cutout.
- To show real UI on a generated device, generate it straight on with no perspective, measure the screen rectangle, lay HTML over it and rotate both together. The text stays sharp and real.
- Everything inside one visual tells the same story. If the list shows invoice INV-0142 for a client, the phone shows the same client, number and amount.

## Generate it

Look for an image generation tool among the tools you have, for example an MCP server for fal, Replicate, OpenAI images, Higgsfield or a design tool. If there is one:

- Show the user the prompt, the model and the size, and ask before running, since generation can cost money.
- Run once. Judge the result against the one sentence and the palette before trying again, and change the prompt rather than rerolling the same one.
- Save the result into the project's assets, not a temporary URL.

If there is no tool and the screen needs a scene or an object, say so before the Visuals pass and offer to connect one, like an MCP server for fal, Replicate, OpenAI images or Higgsfield, then go on once it is connected. If the user skips it, leave the slot empty and put the prompt in your report, not on the page. The empty slot is a plain surface step of the exact size with the radius of the layout and no text inside, so nothing unfinished can ship by accident. Tell the user which kind of service can generate it and the file name to save it under.

## Prompt recipe

Build the prompt from these parts, in this order:

- **Subject.** The one sentence, concrete and physical.
- **Setting.** Where it is, kept simple.
- **Light and palette.** Matched to the page. Name the page background color so the edges can blend into it, and the direction of the light.
- **Style.** One clear direction that fits the character, like cinematic photo, soft 3D render, editorial illustration, risograph print or painted background. Pick what fits the product, not what is trending.
- **Composition.** Where the subject sits so the text has room, like "subject on the right half, calm empty space on the left". For a scene behind the whole hero, ask for 16:9 or wider, keep the lower fifth calm too, since the product view rises over it, and fade the edges into the page color in code.
- **Exclusions.** No text, no letters, no logos, no UI, no watermark.
- **Format.** The aspect ratio of the slot at twice the display size.

## Put it on the page

- Export as WebP or AVIF at twice the display size, with a real `alt` that says what is shown.
- Match the image edges to the page background. If they do not match, fade them with a mask, like `mask-image: radial-gradient(closest-side, #000 70%, transparent)`, or a gradient overlay in the page color. A hard rectangle on a page of a different color is a sign of slop.
- Keep it static or give it one slow, subtle motion that fits the subject. No parallax.
- A treatment in code, like a duotone into the page palette, can make a generated image feel native. Use one only when it fits the character, and never as new decoration.
- Load the hero image with high priority and give it fixed dimensions so the layout does not jump.

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

## references/effects.md

# Effects

Code treatments that turn an image into something made for this page. They are optional. Use one only when it fits the character in the direction, on the main visual only, and never as decoration on other elements.

## Glyphs

Draw the image as a grid of characters, brightness picking the character. It works best when the characters come from the product's own material, so the image is literally made of what the product deals with.

- Money, invoices, finance: `. : 1 7 4 0 8 $ %`
- Code, developer tools: `. : / { } < > = #`
- Music: note names like `c d e g a` and `♭ ♯`
- Writing, reading: lowercase letters of a word from the product
- Data, monitoring: `. · : | + ▪`

Keep the cell between 6 and 10px, use the mono from the type choice, and color the glyphs from the image or from the ramp. Let a few cells change slowly over time so the picture feels alive.

### Implementation

```js
function glyphs(canvas, image, { cell = 8, chars = ". :1740$%", font = "Geist Mono", fps = 8 } = {}) {
  const ctx = canvas.getContext("2d");
  const columns = Math.floor(canvas.width / cell);
  const rows = Math.floor(canvas.height / cell);

  const sample = document.createElement("canvas");
  sample.width = columns;
  sample.height = rows;
  const sampler = sample.getContext("2d", { willReadFrequently: true });
  sampler.drawImage(image, 0, 0, columns, rows);
  const pixels = sampler.getImageData(0, 0, columns, rows).data;

  const atlas = document.createElement("canvas");
  atlas.width = cell * chars.length;
  atlas.height = cell;
  const pen = atlas.getContext("2d");
  pen.font = `500 ${cell + 1}px ${font}`;
  pen.textAlign = "center";
  pen.textBaseline = "middle";
  pen.fillStyle = "#fff";
  [...chars].forEach((char, index) => pen.fillText(char, index * cell + cell / 2, cell / 2));

  const cells = [];
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < columns; x++) {
      const i = (y * columns + x) * 4;
      const light = (0.2126 * pixels[i] + 0.7152 * pixels[i + 1] + 0.0722 * pixels[i + 2]) / 255;
      cells.push({ x, y, light, color: `rgb(${pixels[i]},${pixels[i + 1]},${pixels[i + 2]})`, seed: Math.random() });
    }
  }

  const tinted = document.createElement("canvas");
  tinted.width = cell;
  tinted.height = cell;
  const tint = tinted.getContext("2d");

  const draw = (step) => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    for (const c of cells) {
      if (c.light < 0.06) continue;
      const jitter = Math.sin(c.seed * 999 + step) > 0.92 ? 1 : 0;
      const pick = Math.min(chars.length - 1, Math.floor(c.light * chars.length) + jitter);
      tint.globalCompositeOperation = "copy";
      tint.drawImage(atlas, pick * cell, 0, cell, cell, 0, 0, cell, cell);
      tint.globalCompositeOperation = "source-in";
      tint.fillStyle = c.color;
      tint.fillRect(0, 0, cell, cell);
      ctx.drawImage(tinted, c.x * cell, c.y * cell);
    }
  };

  let frame = 0;
  let last = 0;
  let step = 0;
  let visible = true;
  new IntersectionObserver(([entry]) => (visible = entry.isIntersecting)).observe(canvas);
  const loop = (now) => {
    frame = requestAnimationFrame(loop);
    if (!visible || now - last < 1000 / fps) return;
    last = now;
    draw(step++);
  };
  frame = requestAnimationFrame(loop);
  return () => cancelAnimationFrame(frame);
}
```

For a large canvas, bake the tinted glyphs for each cell once into an offscreen canvas and only redraw the cells that change on a step.

## Halftone dots

Dots on a grid whose size follows brightness. Suits editorial, print and crafted characters. Same sampling as glyphs, but draw `arc` circles with a radius of `light * cell / 2` in one ink color on the page color.

## Dithering

An ordered or error diffusion dither into two or three colors from the ramp. Suits retro, technical and playful characters. Do it once when the image loads, not on every frame.

## Duotone

Map the image's brightness onto two colors, the darkest surface of the ramp and the accent or the primary text color. The simplest way to make any generated image belong to the palette. In CSS, a grayscale image under a `mix-blend-mode: color` layer of the accent, or an SVG `feColorMatrix` filter.

## Performance

These effects broke on weak laptops before, so keep to these rules.

- Read pixels once when the image loads. Never call `getImageData` inside the animation loop, it stalls the GPU and drops frames to single digits.
- Prepare glyph atlases and tinted cells ahead of time and draw them with `drawImage`.
- Animate at 8 to 12 steps per second, not 60, and change only a small share of cells per step.
- Pause when the canvas is off screen.
- Size the canvas for the device pixel ratio, but cap it at 2.

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

## references/refs.md

# References

Finished screens by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)). Look at them before the Visuals pass. Take their qualities, never their subject, palette or layout, so every product still gets its own screen. `unslop-dashboard-after` is the finished version of `examples/dashboard.html`, so when you unslop that example, find your own answer instead of rebuilding it.

| File | What it shows | Why it works |
| --- | --- | --- |
| [unslop-hero-after.webp](refs/unslop-hero-after.webp) | An invoicing hero with a paper plane drawn in digits and currency signs, small notes pinned to it, and the product rising from below | The visual is made of the product's own material, money, so it is the moment and the signature at once. Text sits on calm sky, the chrome is quiet, and the product view invites a scroll |
| [unslop-dashboard-after.webp](refs/unslop-dashboard-after.webp) | A finance dashboard with two rendered payment cards and a revenue chart drawn as soft colored curves over a mirrored grey comparison | Quiet graphite chrome, and all the color lives in two moments, a real looking object and a chart where every color means a series |
| [beacon-engraving.webp](refs/beacon-engraving.webp) | An incident monitoring hero drawn as one blue engraving of a lighthouse on a rocky coast, with a serif headline in the same ink | A print style working because the whole page is in it. One ink, one paper tone, and the headline sits in the calm sky the drawing leaves for it |
| [meadow-3d.webp](refs/meadow-3d.webp) | A footer as a soft 3D meadow with a few matte crystal shapes and a huge wordmark standing behind the hills | Friendly stylized 3D with a restrained palette, type that becomes part of the scene, and quiet links on the open sky |
| [story-dashboard-frames.webp](refs/story-dashboard-frames.webp) | Eight frames from the viral story video, a vibecoded dashboard unslopping itself in about 10 seconds | Everything morphs in place in a wave, red redlines measure the slop and turn white when fixed, copy rolls letter by letter, and the frame is square and cropped close on the sidebar and first cards |

What they share: one bright element per screen, quiet chrome around it, a visual that can be explained in one sentence, and headlines placed on space that was left empty for them.

---

Part of unslop by Damir Sokolovsky ([@heydamir](https://x.com/heydamir)), CC BY 4.0. Keep this credit in copies and adaptations.

---

# Part 2

## Concentric Border Radius System

Enforce optically balanced, concentric border radii across all nested UI containers, cards, modals, inputs, badges and buttons. Use whenever designing or coding UI components with nested rounded corners.

Never reuse the same border-radius on a parent container and a nested child element (for example a 12px button inside a 12px card). Matching radii create uneven corner gaps, wider diagonally at the corner than along the straight edges, which makes interfaces look unpolished.

Whenever you create nested rounded elements (cards with buttons, modals with inputs, containers with images or tags), compute the inner radius with the three rules below.

### Core variables

- `R_outer`: the outer container's border-radius, measured from its outside edge.
- `B_outer`: the outer container's border width (0 if borderless).
- `P`: distance from the outer container's inner border edge to the child's outer edge (padding plus any wrapper margin or gap).
- `d`: total edge-to-edge distance from the parent's outer edge to the child's outer edge: `d = B_outer + P`
- `R_own`: the child's default standalone radius when it is not tightly nested.

### The 3-step calculation rule

#### Step 1: Share the centre (concentric subtraction)

Every rounded corner is an arc of a circle. For nested corners to share the same centre and keep a uniform gap all the way around the curve, subtract the padding from the outer radius:

    R_inner = R_outer - P

#### Step 2: Account for borders

Border-radius is measured from the outside edge of an element's border, while padding is measured from the inside edge. Even a 1px border shifts the centre if ignored. Always include `B_outer` in `d`:

    R_inner = R_outer - B_outer - P = R_outer - d

Example: a card with a 12px radius, 1px border and 4px padding needs an inner button radius of 12 - 1 - 4 = 7px.

#### Step 3: Clamp and ease at large paddings (the exception)

Pure subtraction breaks down as padding grows: `R_inner` shrinks toward 0 (overly sharp inner corners), and eventually the two edges sit too far apart to read as a paired corner. Apply this piecewise rule based on `d`:

1. Tightly nested, `d <= 0.5 * R_outer`: stay strictly concentric.

       R_inner = R_outer - d

2. Minimum floor, `0.5 * R_outer < d <= 1.25 * R_outer`: never drop below half of the outer radius.

       R_inner = 0.5 * R_outer

3. Transition zone, `1.25 * R_outer < d < 2 * R_outer`: ease linearly from the floor back to the child's standalone radius.

       R_inner = 0.5 * R_outer + ((d - 1.25 * R_outer) / (0.75 * R_outer)) * (R_own - 0.5 * R_outer)

4. Independent corners, `d >= 2 * R_outer`: the elements are far enough apart that they no longer read as a pair. Use the child's normal standalone radius.

       R_inner = R_own

### Worked examples

| Parent radius | Border + padding (d) | Child standalone | Child radius | Why |
| --- | --- | --- | --- | --- |
| 12 | 1 + 4 = 5 | 8 | 7 | d <= 6, strictly concentric |
| 33 (pill tab bar) | 1 + 6 = 7 | 12 | 26 | tab item inside a pill bar |
| 24 | 1 + 8 = 9 | 12 | 15 | button inside a floating action bar |
| 16 | 1 + 12 = 13 | 12 | 8 | floor at half the card radius |
| 16 | 26 | 12 | 10 | halfway through the transition zone |
| 16 | 32 or more | 12 | 12 | independent corners |

### Details that also follow from the rule

- **Strokes drawn inside a shape** (inner borders, focus rings drawn inset, highlight rims) use `radius - strokeWidth / 2` for their own path, or the stroke stops being concentric.
- **Focus rings drawn outside** a control use `radius + offset`, for the same reason in the other direction.
- **Pills nest automatically.** A pill inside a pill with equal padding all round stays concentric, because both radii are half their heights.
- **The outermost shape is the screen.** On phones with rounded displays, a floating bar or card inset from the screen edge uses `deviceCornerRadius - inset` (Android 12+ reports the display corner radius; on iOS use a per-model table, fallback about 44pt).
- **Images and thumbnails clipped inside a card** follow the rule like any other child.
- **Never hard-code an inner radius.** Every component that holds another rounded component computes it from its own radius, border and padding.

### CSS implementation

```css
.card {
  --r-outer: 12px;
  --b-outer: 1px;
  --pad: 4px;
  --d: calc(var(--b-outer) + var(--pad));

  border-radius: var(--r-outer);
  border: var(--b-outer) solid var(--border-color);
  padding: var(--pad);
}

.card-child {
  /* Concentric when tight, floored at 50% of --r-outer */
  border-radius: max(calc(var(--r-outer) * 0.5), calc(var(--r-outer) - var(--d)));
}
```

The CSS version covers rules 1 and 2. Use the function below when padding can be large enough to reach the transition zone.

### Function (any language)

```js
function concentric(outer, d, own = outer * 0.5) {
  if (d <= 0.5 * outer) return outer - d;          // tightly nested
  if (d <= 1.25 * outer) return 0.5 * outer;       // floor
  if (d < 2 * outer) {                              // ease back to own
    return 0.5 * outer + ((d - 1.25 * outer) / (0.75 * outer)) * (own - 0.5 * outer);
  }
  return own;                                       // independent
}
```

```dart
double concentric(double outer, double d, {double? own}) {
  final o = own ?? outer * 0.5;
  if (d <= 0.5 * outer) return outer - d;
  if (d <= 1.25 * outer) return 0.5 * outer;
  if (d < 2 * outer) {
    return 0.5 * outer + ((d - 1.25 * outer) / (0.75 * outer)) * (o - 0.5 * outer);
  }
  return o;
}
```

### Checklist

- [ ] No child shares its parent's radius
- [ ] Every inner radius is computed from parent radius, border width and padding
- [ ] Inset strokes use radius minus half the stroke width
- [ ] Floating elements inset from the screen are concentric with the display corners
- [ ] Large paddings use the floor, transition or standalone radius instead of going sharp
````

## Appendix B: the anti-slop research abdallah shared on 4 Dec, word for word

````text
i am working on disagning an app for my club that does not look like ai slope, thing with it is each element individually is not a big deal but the combinaison is 
so here what we found so farWhy Apps Look AI-Generated (Even When They Try Not To) — And How to Fix Every Tell Before GenerationAn app looks AI-generated not because language models lack access to tasteful visual primitives, but because unconstrained generation collapses toward the statistical median of public frontend code. That statistical median now operates across three layers of giveaway. First-order AI slop is the loud 2023–2025 Tailwind reflex: indigo-to-purple gradients, glowing orbs, unchosen Inter typography, three identical rounded feature cards in a row, emoji icons, and sparkle buttons. Second-order AI slop is what happens when an AI tries not to look AI-generated—overcorrecting into a 2026 "tasteful default" of white cards with thin gray borders and colored dots, or a clichéd indie-editorial uniform of warm cream backgrounds, high-contrast serifs, terracotta accents, and // 01 developer prefixes. Third-order tells are the structural, optical, and functional cracks beneath the styling: leaked prompt instructions in UI copy, happy-path screens missing loading and error states, mathematically broken nested corner radii, sluggish animations, and web layouts crammed into mobile shells.Fixing these tells before generation requires abandoning vague style adjectives ("clean, modern, minimal, sleek")—which push models directly back toward the statistical center—and replacing them with a four-layer pre-generation control stack. In practice, you prevent AI-looking design by establishing identity outside the model through concrete design tokens and reference artifacts, enforcing explicit banlists against both first- and second-order defaults, encoding mathematical craft laws (such as concentric border radii, OKLCH neutral ramps, and frequency-gated motion budgets) into machine-readable rules, and gating output through deterministic linters and bounded browser screenshot loops.One empirical caveat belongs upfront: visual aesthetics are only half the problem. An independent analysis published with the open-source unslop-anything project examined 5,008,684 App Store and Google Play reviews across 7,786 apps and found that users almost never complain about purple gradients (appearing once across five million reviews), whereas roughly a quarter of low-rated reviews (26% on the App Store and 24% on Google Play, based on a manually labeled sample of 1,200 reviews) stem from fixable design and front-end failures such as broken layouts, hidden controls, moved buttons, and intrusive AI overlays. Effective pre-generation rules must therefore govern functional craft, platform conventions, and failure states with the same rigor they apply to palettes and typefaces.1. The Root Mechanism: Why AI Interfaces Converge on the Same LookWhen you prompt a frontier model to "build a modern SaaS dashboard" or "design a clean mobile app," the homogeneity of the result is a predictable byproduct of how large language models are trained, aligned, and prompted. Anthropic's frontend team terms this phenomenon distributional convergence: without tight constraints, an autoregressive model samples from the densest probability region of its training corpus, reproducing the average of millions of scraped Tailwind templates, component libraries, and tutorial pages.Five compounding forces reinforce that convergence. First, web interfaces were already narrowing before generative AI arrived: a CHI 2021 study by Goree et al., analyzing over 227,000 screenshots of roughly 10,000 websites from 2003 to 2019, measured a 44% decline in layout diversity between 2010 and 2019 as responsive grid frameworks and CMS templates standardized the web. Popular component-library defaults then turned into high-probability token sequences; Tailwind CSS creator Adam Wathan publicly noted in August 2025 that setting bg-indigo-500 as a default button style seeded a feedback loop that made indigo-purple the default color of AI-generated UI.Second, alignment trades variety for reliability. Research by Kirk et al. (ICLR 2024) demonstrated across models and metrics that Reinforcement Learning from Human Feedback (RLHF) substantially reduces output diversity relative to supervised fine-tuning. A 2025 study by Zhang et al. (Verbalized Sampling) linked this mode collapse to typicality bias in human preference data: annotators naturally exhibit processing fluency—rating familiar, prototypical patterns as more attractive—which sharpens reward models toward modal outputs. Third, rapid human rating also creates an RLHF flamboyance trap, where evaluators judging static outputs quickly reward visually loud gradients, decorative badges, glowing pills, and hyperbolic copy over quiet functional restraint.Fourth, shared models and overlapping training corpora produce algorithmic monoculture across the entire software ecosystem. The NeurIPS 2025 Best Paper study Artificial Hivemind (Jiang et al.), which evaluated more than 70 models across 26,000 open-ended queries in the Infinity-Chat dataset, documented severe homogenization with independent models clustering in 0.8 to 1.0 similarity bands. Over time, Shumailov et al. (Nature, 2024) showed that indiscriminate recursive training on model-generated data irreversibly erodes the tails of the probability distribution—precisely where distinctive brand identity lives. Fifth, inside any single coding session, autoregressive generation locks the model into its first pattern while failing to separate build instructions from user-facing text, causing backend implementation details and prompt phrasing to bleed straight onto the rendered screen.2. First-Order AI Slop: The Obvious "AI-Generated" TellsFirst-order AI slop is the immediately recognizable signature of an unguided LLM build. Crucially, none of these elements is inherently invalid in isolation; they read as slop because they appear as unexamined statistical defaults rather than product-driven choices, and because they spread color, effects, and noise across the interface chrome (backgrounds, borders, buttons, and labels) instead of keeping chrome quiet and placing richness inside actual product content.Across audited web apps, dashboards, and landing pages, first-order slop clusters reliably into six surface domains.Design LayerClassic First-Order AI Slop TellsWhy It Reads as AI-GeneratedColor & SurfacesDark backgrounds with indigo-to-purple or violet-to-pink gradients; blurred radial glows and floating blobs behind headlines; gradient text (background-clip: text); neon borders; glassmorphism cards with white inner highlights and colored drop shadows; ten slightly different shades of lavender for text.Mirrors Tailwind's historical indigo-500 defaults and RLHF preference for flashy screenshots. Spreading saturation across chrome leaves no quiet ground for actual content.TypographyUnchosen Inter or Roboto everywhere; extreme display weight contrasts (ultra-thin huge headlines at 30% opacity that fall below WCAG 2.2 contrast minimums of 4.5:1 for body and 3:1 for large text, or heavy 800–900 headings); tracked-out ALL-CAPS eyebrows (NAVIGATION, PAID THIS MONTH); negative letter-spacing on small text; mixed number formats ($48,210 beside $124,860.40).Signals that nobody made an intentional typographic decision. Hierarchy is forced through extreme weight or decorative caps instead of deliberate scale, color, and alignment.Layout & ContainersThree identical rounded feature cards in a row (icon + bold title + two vague lines); symmetrical sections repeating the same weight down the page; cards nested inside cards inside cards; borders around every block; thick colored alert stripes on ordinary cards; pill-shaped everything; centered hero with pill badge + headline + gray subhead + two buttons + bento grid.Reproduces the exact grid demonstrated in CSS framework tutorials. Wrapping every element in a box destroys visual grouping and flattens content hierarchy.Icons, Badges & CopyEmojis pretending to be UI icons (🏠, 🚀, 🔥, 📈); sparkle (✨) icons on every button; PRO, New ✨, and Beta 🚀 glowing pills; greeting headlines (Welcome back, Damir! 👋); exclamation marks (+12%!!); hype words (supercharge, seamless, unlock, revolutionize); numbers spelled as words (three); fake metrics (Trusted by 10,000+ teams, 99.9% satisfaction).Borrows promotional SaaS noise instead of product utility. Publishing invented statistics or fake reviews also creates legal risk—as web agency Noqode notes regarding French consumer law, fake reviews qualify as a misleading commercial practice carrying penalties up to two years in prison and a €300,000 fine (up to 10% of average annual turnover).Visuals & ImageryGlossy 3D blobs, liquid chrome, purple nebulas, floating cubes, glowing grids, stock robots, holographic brains, and overly perfect stock or AI-generated portraits with zero real photos of the product or team.Decorative filler communicates nothing about the product. Eye-tracking studies from Nielsen Norman Group, cited in design audits, indicate that users ignore generic stock portraits while focusing on photographs of real company employees.MotionInfinite loops (animate-pulse, animate-ping) on non-live elements; transition-all catch-alls; cards growing on hover (hover:scale); bouncy elastic springs; scroll-triggered parallax and every card flying in from different edges; animating width, height, top, or left.Wastes user time, causes layout thrash on weaker devices, and triggers vestibular discomfort (addressed by WCAG 2.2 criterion 2.3.3 on motion from interactions).3. Second-Order AI Slop: When an App Tries to Look Like It Is Not AI-GeneratedAs designers and developers began openly mocking purple gradients and sparkle icons in 2025–2026, both frontier models and community "anti-slop" prompts reacted—and inadvertently created second-order AI slop. When you instruct an AI "do not look AI-generated" without giving it a product-grounded visual world, the model simply jumps from the loud statistical peak to the nearest counter-trend peak, producing camouflaged templates that still feel synthetic compared with genuine product-led craft.Practitioners now identify four recurring forms of this second-order camouflage.The Corporate "Tasteful Default" (Sterile Homogenization)Today's models routinely skip neon purple and settle into a calm, clean corporate uniform: pure white cards, thin 1px gray borders, one muted blue accent, a row of four stat tiles above a chart, a colored dot beside every label, and an "AI insights" banner—or its dark-mode twin of flat #161616 gray, Inter, white text, and one accent button. As product designer Tanya Donska observed in Built In in November 2026, these interfaces are technically correct, pass design reviews, and ship fast, yet "argue for nothing". They fail the logo test: cover the brand mark or swap in a competitor's name, and the screen still fits without friction. Removing loud slop without establishing product character simply drops the interface into the next generic template.The 2026 Indie-Editorial Overcorrection ("Warm Cream and Serif")The sharpest anti-slop boomerang of 2026 is an aesthetic originally adopted to signal human craft, which quickly solidified into a new machine average. Its telltale formula pairs a warm oatmeal or cream paper background (such as #FBF9F5) with a high-contrast editorial serif display face—usually Instrument Serif, Fraunces, Playfair Display, or Cormorant—alongside JetBrains Mono for technical metadata and muted terracotta, clay, or sage-green accents. Compounding this trope, models frequently flip a single word inside every bold sans-serif heading into a colored italic serif as a shortcut for "premium" polish, often emphasizing a grammatically minor word. When pasted indiscriminately onto domains that have nothing to do with print or paper, an enterprise inventory tracker ends up looking like a 19th-century apothecary catalogue.The "Fake Linear" and Neo-Terminal OvercorrectionA parallel overcorrection targets productivity and technical products by copying surface mannerisms from Linear, Vercel, or industrial telemetry UI without understanding why those tools make those choices. Instead of purple glows, the model injects tinted near-black backgrounds (#08090b, #0B0B0B, #111) paired with a single acid-green (#3bff9e) or vermilion accent, forces monospace typography onto ordinary form inputs, tags, and buttons (often in ALL CAPS with underscores) even for non-developer audiences, and sprinkles micro-decorative chrome across every surface: double-slash (//) code-comment prefixes before ordinary headings, redundant sequential numbers (01, 02) on lists whose order is already clear, middle-dot metadata strings (A · B · C), WORD — fragment em-dash labels, and trailing arrows (→) appended to every button and link.Over-Corrected Copy and Forced "Boldness"Second-order overcorrection also surfaces in UX writing and in overly aggressive anti-slop plugins. In prose, models instructed to suppress obvious AI tells (such as em dashes and buzzwords) often swing too far into uniform 8–20 word plain sentences, forced staccato fragments, or artificial "casual" typos. Similarly, several community design skills attempt to escape Inter and safe grays by hard-banning standard weights (400–600) or forcing brutalist, cyberpunk, or editorial drama onto every build. Letting a marketing-style "be bold" directive bleed onto an operational dashboard or settings panel damages scanability and reveals that a blanket anti-slop rule overrode the surface's actual purpose.The Diagnostic Rule: The One-Sentence Reason TestBecause lists of visual tells expand every time designers migrate to a new counter-trend, chasing banlists alone is a losing game. Design engineer Tim Schipper condenses the difference between legitimate design and slop into one principle: a tell is a choice nobody made. Dark themes, serifs, Inter, and monospace tags are all valid when motivated by a brief; they turn into slop when the model inserts them to fill an unspecified gap—and harden into "a default with a test around it" when developers lock those unexamined details into automated checks. To separate craft from both first- and second-order slop, apply the One-Sentence Reason Test: ask every color, typeface, badge, prefix, and container why it exists. If you can state a concrete product or user reason in one sentence (and record it in your brief or token comments), keep it; if you cannot, cut it.4. Third-Order Tells ("And So On"): Functional, Optical, and Platform GiveawaysEven when an app avoids both purple gradients and oatmeal-serif camouflage, experienced users and engineers still detect AI generation within seconds of interacting with it. These third-order tells live in copy leakage, missing edge states, platform ergonomics, optical geometry, and motion physics.Context Leakage and Fake TelemetryBecause LLMs struggle to separate developer instructions from end-user intent, they leak internal prompt context directly onto the screen. Common giveaways include footers reading "Built with Hugo. Written from Neovim" simply because the developer mentioned Neovim in a prompt, utility headers advertising "100% Client-Side WebAssembly Processing" to internal staff who never asked about architecture, splash taglines echoing a management brief ("One campus. One app."), or labels exposing raw database fields and backend queue states ("Save 3 contacts as known people"). Closely related is fake telemetry: pulsing ACTIVE badges on student ID cards that can never be inactive (since logging out removes the screen), green LIVE dots on static pages, or VERIFIED checkmarks backed by no actual verification API.Happy-Path Bias and Multi-Screen DriftA landing page is one screen designed to impress; an application is fifty states that must agree. Unguided AI optimizes for the screenshot-friendly "happy path"—the neatly populated table, the valid form submission, the instant network response—while omitting the states real users hit on their second click. Audits of AI-built apps consistently uncover blank empty states with no call to action, raw backend error dumps, missing loading skeletons, layouts that break under long user-generated text, silent data-load failures (an empty dropdown and dead button with no retry), and missing permission states. Prompt-by-prompt generation also breeds multi-screen drift: one screen auto-saves while the next requires a Save button, Delete appears as a red trash icon in one view and a menu link in another, and different screens introduce conflicting data-fetching and caching layers.Empirical Reality Check: What Real Users Actually PenalizeWhile design discourse concentrates on palettes and typography, empirical user-review data highlights a sharper priority order. The unslop-anything open-source project scanned 5,008,684 reviews across 7,786 App Store and Google Play apps and manually labeled a random sample of 1,200 low-rated reviews (3 stars or below; 95% confidence intervals roughly ±3 to 4 percentage points) plus 300 4-star reviews. Across all five million reviews, "gradient" appeared just 163 times (mostly from users asking for one), and "purple gradient" appeared once. Yet design and front-end engineering still drive substantial user friction: roughly 26% of low-rated App Store complaints and 24% of Google Play complaints (along with 20% and 12% of 4-star review complaints, respectively) stem from issues a targeted UI/UX pass directly fixes.Because these percentages originate from an open-source repository's self-published study rather than a peer-reviewed journal, treat them as directional benchmarks within their reported sampling margins. Even with that caveat, the behavioral pattern is clear: AI-built apps lose trust when they ship "website in a phone" anti-patterns (hamburger menus, marketing hero sections, fake tab bars, keyboards covering input fields, and <input> fonts under 16px that trigger iOS Safari auto-zoom), break native desktop conventions (mismatched Electron titlebars or inverted dialog button order—Windows and Android expect [OK] [Cancel], whereas macOS, iOS, and GNOME expect [Cancel] [OK]), or replace structured product controls with an empty chat box asking "How can I help you today?".Invisible Optical, Geometric, and Physics Craft GapsBeneath layouts and user flows sit mathematical and perceptual details that human design engineers treat as table stakes and LLMs routinely miss.Non-Concentric Nested Border Radii: LLMs routinely assign the same border-radius (for example, 12px) to both a parent card and a child button or thumbnail nested inside it. Geometrically, matching radii create an uneven gap that flares wider diagonally at the corner than along the straight edges. Optically balanced nesting shares the corner's circle center by subtracting the parent's border width B_outer and padding P (d = B_outer + P), then clamping at half the outer radius and easing linearly back to the child's standalone radius R_own once padding becomes wide enough that the corners stop reading as paired:$$R_{\text{inner}} = \begin{cases} R_{\text{outer}} - d & \text{if } d \le 0.5\,R_{\text{outer}} \\ 0.5\,R_{\text{outer}} & \text{if } 0.5\,R_{\text{outer}} < d \le 1.25\,R_{\text{outer}} \\ 0.5\,R_{\text{outer}} + \dfrac{d - 1.25\,R_{\text{outer}}}{0.75\,R_{\text{outer}}}\bigl(R_{\text{own}} - 0.5\,R_{\text{outer}}\bigr) & \text{if } 1.25\,R_{\text{outer}} < d < 2\,R_{\text{outer}} \\ R_{\text{own}} & \text{if } d \ge 2\,R_{\text{outer}} \end{cases}$$The same geometry governs inset strokes (radius - strokeWidth / 2), external focus rings (radius + offset), and floating mobile bars inset from rounded phone displays (deviceCornerRadius - inset, using ~44pt as an iOS fallback).G1 Circular Corners, Optical Alignment, and Flat Lighting: Standard CSS border-radius joins a straight line directly to a circular arc (G1 continuity), creating a faint seam where curvature jumps abruptly. On iOS, Apple uses G2 continuous squircles (superellipses with roughly 22.37% icon radius and ~60% Figma corner smoothing) whose curvature eases smoothly from the straight edge. Shipping plain circular corners on iOS—or pre-rounding app icons instead of uploading opaque full-bleed squares for the OS mask—immediately signals an unpolished or AI-assembled build. Similarly, geometric centering makes asymmetric icons look off-center: a triangular play icon centered mathematically inside a circular button looks shifted toward its flat edge and must be nudged slightly toward its point inside a fixed wrapper, while circles and diamonds require slightly larger dimensions than squares to match perceived visual weight. On surfaces, LLMs default to single-layer semi-transparent black box-shadow declarations that wash out colored backgrounds into muddy gray. Realistic elevation uses one global light source (preserving the same horizontal-to-vertical offset ratio across the page), layered shadows combining umbra and penumbra, coordinated increases in offset and blur with lower opacity at higher elevation, and shadow colors matched to the surface hue with lowered saturation and lightness. Likewise, sRGB gradients traversing between saturated colors pass through a desaturated "gray dead zone," whereas perceptually uniform OKLCH (oklch(L% C H)) keeps chroma and contrast predictable across hues.Broken Interaction Physics and Over-Animated Chrome: Design engineers Emil Kowalski and Rauno Freiberg note that AI regularly gets interface physics backward. Models output sluggish ease-in transitions (which accelerate late and feel laggy), animate popovers from scale(0) instead of scale(0.9+) (breaking object permanence), leave transform-origin at center so dropdowns detach from their trigger, fail to track gestures from the first millimeter or make in-flight motion interruptible, and animate keyboard-triggered or 100+/day actions that should execute in 0ms.Right-to-Left (RTL) Script Slop: On Arabic, Persian, Urdu, and Hebrew interfaces, AI slop is rarely decorative—it is a left-to-right screen with translated words dropped in. Tell-tale defects include missing dir="rtl" and lang attributes; physical CSS (ml-*, mr-*, text-left) instead of logical properties (ms-*, me-*, text-start); positive or negative letter-spacing on Arabic (which tears joined letters apart); tight Latin hero line-heights (1.02–1.08) that clip Arabic dots and vowel marks (Arabic requires 1.6–1.8 for body and 1.3–1.4 for headings); mixed Western (3) and Arabic-Indic (٣) digits; unisolated signed numbers (+12% flipping to 12%+ without <bdi dir="ltr">); flipping non-directional icons like clocks or play buttons; and unchosen Cairo or Tajawal across every weight.5. How to Fix Every Tell Through Pre-Generation AI RulesWriting a DESIGN.md packed with abstract adjectives ("clean, refined, modern, bold") rarely improves output; those words sit at the exact center of the model's statistical vocabulary cloud, leaving its prior to fill thousands of micro-decisions with modal defaults. Preventing AI-looking interfaces before generation requires shifting from prose wishes to structural constraints, following an ordered leverage hierarchy distilled from design-engineering workflows and LLM diversity research:Make the identity outside the model: Decide your color tokens, typefaces, spacing scale, border radii, and motion rules before opening the agent, and hand-build one seed screen yourself whenever feasible. Models mirror the repository they are dropped into far more faithfully than they follow abstract prose; your codebase becomes the model's local distribution.Replace adjectives with concrete artifacts: Give the agent real reference screenshots from live-app libraries such as Mobbin, structured UX briefs, or a live Figma MCP + Code Connect pipeline. Align Figma tokens and frontend CSS custom properties 1:1 across a strict three-tier hierarchy (Primitives → Semantic Tokens → Component Tokens) with zero duplicate semantic aliases; Figma MCP resolves variables by name, and ambiguous aliases push the agent back to hardcoded raw values.Constrain by exclusion: Carve away high-probability defaults using explicit negative constraints that ban both first-order slop (purple gradients, unchosen Inter, three-card rows) and second-order overcorrections (cream/serif clichés, // prefixes, sterile white card grids).Generate wide, choose narrow: Break autoregressive mode collapse by asking the model for 3 to 5 genuinely distinct directions forbidden from sharing palettes, grids, or typefaces—explicitly instructing it to flag the most conventional option so you discard it first. Zhang et al.'s 2025 verbalized-sampling experiments indicate that eliciting a distribution of options recovers 1.6× to 2.1× more diversity without retraining.Keep one hand-made focal moment per screen: Keep interface chrome quiet and concentrate visual richness in one product-specific artifact—a carefully rendered domain object (like a physical payment card in a finance app), a meaningful multi-series chart, real photography, or a bespoke interaction—anchoring the screen outside the statistical average.Symptom-to-Rule Mapping: Fixing Every Failure Tier Before GenerationUse the matrix below to turn every first-, second-, and third-order tell into a concrete, enforceable pre-generation rule.Failure Category & Specific TellPre-Generation AI Rule (Write Into Your Rules File)1st-Order: Indigo/purple glows, gradient text, pure #000/#fff, muddy sRGB blendsDeclare all colors in oklch(L% C H). Ban pure #000 and #fff; build one neutral ramp tinted slightly toward the product's world (chroma 0.005–0.01; stay near-neutral graphite for operational apps/dashboards). Allow one accent covering ≤10% of chrome (≥4.5:1 text contrast, or APCA verified). Ban hue-to-hue surface gradients, background-clip: text, colored drop glows, radial background blobs, and glassmorphism defaults.1st-Order: Three rounded cards, cards-in-cards, uniform section weight, side-stripe bordersGroup content with spacing and headings first; cards are banned unless content requires an enclosure affordance. Never nest cards inside cards. Ban colored side-stripe borders on non-alert blocks. Vary section rhythm and column widths (e.g., 3–4 compact number-only stat tiles above one wide primary chart paired with a narrower ranked list—never two equal-sized charts or repetitive 3-card feature rows).1st-Order: Unchosen Inter, extreme thin/heavy headings, tracked ALL-CAPS eyebrows, mixed numbersCommit to ≤2 type families chosen for the product's character (one UI face + optional mono for figures/code or display serif for hero headlines only). Cap UI weights at 400 and 500 (600 rare; ban 800–900 headings and ultra-thin low-opacity headlines). Enforce sentence case on labels and headings (unless platform HIG dictates Title Case); ban ALL-CAPS tracked eyebrows, italic emphasis, and negative tracking below 16px. Enforce font-variant-numeric: tabular-nums, uniform currency precision (0 or 2 decimals, never mixed), numerals over spelled-out counts (3, not three), and 65–75ch max prose width.1st-Order: Emojis as icons, sparkle buttons, hype copy, fake stats, greeting headlinesBan emojis anywhere in UI chrome; use one line icon set (e.g., Lucide) at uniform size (16–18px) and stroke (1.5px), colored by text role, in fixed-width boxes. Ban sparkle (✨) icons on AI controls—use the product's own visual language and quiet text labels. Ban exclamation marks, greeting headlines (Welcome back!), hype words (supercharge, seamless, unlock, magic), trailing periods on labels/buttons, and unverified stats or testimonials (render zero social proof until genuine data is provided).2nd-Order: Corporate "tasteful default" & 2026 cream/serif/terracotta or "fake Linear" overcorrectionsBan unmotivated second-order templates: no cream #FBF9F5 + Instrument Serif/Fraunces + terracotta/sage unless the brief genuinely lives in print/paper; no #0B0B0B + acid green, // prefixes, decorative 01/02 numbering, middle-dot (·) meta chrome, trailing → arrows, or single-word colored italic serif accents. Require a written One-Sentence Reason for any decorative motif; require passing the Logo Test.2nd-Order: Marketing drama leaking into dashboards / over-corrected proseDeclare the surface Mode before coding: Persuade (landing/marketing—expressive), Operate (apps/dashboards/settings—restrained, scannable, native), Read (docs/articles—comprehension-first), or Experience (portfolios—artifact-led). Match voice to natural user prose without artificial staccato fragments or fake typos.3rd-Order: Context leakage & fake telemetryAudit every UI string through the end user's eyes: ban references to build stacks, local processing, database keys, or prompt instructions. Render status badges only for exceptional or in-flight states (ERROR, DISCONNECTED, SYNCING); never show ACTIVE, LIVE, or VERIFIED unless backed by live state or API verification.3rd-Order: Happy-path bias & multi-screen driftTreat every missing screen state as a defect. Every view must ship 6 explicit states: (1) Populated, (2) Loading (layout-matched skeletons with 150–300ms show delay and 300–500ms minimum duration), (3) Empty (clear next action + breadth examples), (4) Error (actionable recovery + retry, never vague apologies), (5) Overflow (long text handled via truncate/min-w-0), and (6) Mobile reflow. For AI features, explicitly design uncertainty cues, source citations, streaming progress, and mistake recovery.3rd-Order: Non-concentric radii, G1 seams, flat black shadows, optical misalignmentNever hardcode inner radii equal to parent radii; compute via CSS max(calc(var(--r-outer) * 0.5), calc(var(--r-outer) - var(--d))) or the 4-zone piecewise function. Use continuous squircles (borderCurve: 'continuous' / .continuous) on iOS native surfaces and full-bleed unrounded square app icons. Use layered shadows from one global light source, hue-matched to the surface with lowered saturation/lightness (on dark themes, prefer surface steps + 6–10% opacity hairlines). Optically adjust asymmetric icons (e.g., play triangles) inside fixed wrappers.3rd-Order: Sluggish or gimmicky motionAnimate transform and opacity only; ban transition: all and layout-property animations. Use custom ease-out (cubic-bezier(0.22, 1, 0.36, 1) or (0.16, 1, 0.3, 1)); ban ease-in and bouncy springs on standard UI. Keep UI transitions <300ms (press 100–160ms at scale(0.97), enter from scale(0.93+) never scale(0), drawers 200–500ms, subsequent tooltips 0ms). Set 0ms on keyboard actions and 100+/day interactions; make gestures interruptible and origin-aware; honor prefers-reduced-motion.3rd-Order: Platform, accessibility & RTL failuresMobile: ban web-in-a-phone hamburger menus and hero headers; enforce native tab bars (adapting to ~80dp navigation rails/sidebars on wide screens), ≥44px touch targets, ≥16px mobile input font size, touch-action: manipulation, and env(safe-area-inset-*). Desktop: match OS dialog button order ([OK][Cancel] Windows/Android; [Cancel][OK] macOS/iOS/GNOME), native window chrome, and cursor: default on non-link UI. Accessibility: :focus-visible rings, semantic <button> vs <a>, URL-synced state, never block paste. RTL: dir="rtl" + lang, logical properties (ms-*/text-start), 0 letter-spacing on Arabic, 1.6–1.8 body line-height, single digit system, <bdi dir="ltr"> for signed numbers.How to Structure Your Pre-Generation AI Ruleset (The 4-Layer Blueprint)Rather than stuffing one long contradictory prompt into chat, production teams separate pre-generation rules into four modular layers so the agent cannot trade away product direction for sterile cleanup—or ship direction wrapped in slop. As the antislop project highlights, an anti-slop filter alone strips out direction, while a DESIGN.md alone still lets slop slip through; both halves must run together.Layer 1: PRODUCT.md (Direction Before Pixels)Require the agent to read—or draft and pause for your approval on—a compact five-line direction before writing UI code:Product: What it does and for whom in one plain sentence (no category jargon).Surface Mode: Persuade, Operate, Read, or Experience.Character: Two or three concrete adjectives (e.g., calm, exact, slightly warm). Explicitly ban empty template words: clean, modern, sleek, minimal, premium.World: The physical material or environment the product belongs to (e.g., paper and ink for notes; instruments and night shifts for monitoring; maps and window light for travel), which dictates neutral tint and imagery.Focal Moment & Single Signature: The one place on screen where rich color or craft lives (chart, rendered domain object, real photo) and one small product-specific detail (live status dot, keycaps, route line) used nowhere else.Layer 2: tokens.css / DESIGN.md (Deterministic Constraints)Encode your 4px spacing scale (4, 8, 12, 16, 20, 24, 32, 40, 48, 64), three-tier color tokens (primitives → semantic roles → component tokens) in OKLCH, strict type scale (adjacent step ratio ≥1.25), and computed concentric border-radius variables directly in repository code. Ban magic numbers (mt-[13px], hardcoded hex codes) so every generated component consumes the local token vocabulary. The illustrative starter block below combines the OKLCH neutral chroma rule (0.005–0.01), concentric radius CSS calculation, and custom ease-out timing from those systems:CSS/* Illustrative deterministic token core to drop into your repo before AI generation */
:root {
  /* 1. Tinted neutral ramp (Graphite example for Operate mode; zero pure #000/#fff) */
  --surface-sunken:  oklch(17% 0.006 260);
  --surface-canvas:  oklch(19.5% 0.006 260);
  --surface-card:    oklch(22% 0.007 260);
  --surface-raised:  oklch(26% 0.007 260);
  --border-hairline: oklch(93% 0.006 260 / 0.08);

  /* 2. Exactly three text roles + one restrained accent */
  --text-primary:    oklch(94% 0.006 260);
  --text-secondary:  oklch(72% 0.007 260);
  --text-muted:      oklch(60% 0.007 260);
  --accent-primary:  oklch(62% 0.16 250);

  /* 3. Concentric radius base tokens (parent sets --r-outer, --b-outer, --pad) */
  --radius-control: 8px;
  --radius-card:    16px;

  /* 4. Motion physics */
  --ease-ui:      cubic-bezier(0.22, 1, 0.36, 1);
  --dur-feedback: 140ms;
  --dur-overlay:  200ms;
}

.card-child {
  /* Strictly concentric when tight; floored at 50% of --r-outer */
  border-radius: max(calc(var(--r-outer) * 0.5), calc(var(--r-outer) - (var(--b-outer, 0px) + var(--pad, 0px))));
}
Layer 3: UI-RULES.md (The Dual-Order Filter & 6-State Gate)Attach a concise rule file (inside CLAUDE.md, AGENTS.md, or .cursor/rules/) enforcing four non-negotiables:Dual-Order Banlist: Explicitly prohibit both first-order tells (indigo/purple defaults, gradient text, emojis, sparkle AI buttons, 3-card feature rows) and second-order overcorrections (cream/serif/terracotta unless briefed, // or 01 fake-terminal chrome, unverified stats).Mandatory 6-State Delivery Contract: Require Populated, Loading, Empty, Error, Long-Text Overflow, and Mobile Reflow states for every view before a task can close.Interactive, Accessibility & Platform Floor: Enforce keyboard operability, :focus-visible rings, 44×44px mobile hit targets, 16px+ mobile inputs, prefers-reduced-motion, URL-persisted filters/tabs, OS-accurate dialog button order, and RTL logical properties where relevant.The One-Sentence Reason Check: Require the agent to state a one-sentence product reason for any badge, divider, animation, or accent color—or delete it.Layer 4: Automated Post-Edit Hooks & Bounded Visual VerificationPrompt rules alone drift across long agent sessions because LLMs edit code effectively "blind". Both OpenAI's frontend guidance and practitioner design-skill evaluations converge on pairing pre-generation rules with two automated gates. First, run deterministic zero-LLM detectors on every edit hook or CI pass—such as impeccable's Rust engine (62 deterministic checks) or devibe_scan.py—to mechanically flag contrast failures, cramped padding, skipped headings, transition: all, gradient text, and second-order clichés before the agent finishes. Second, run a bounded Playwright screenshot loop across desktop (1280px+) and mobile (360–390px) breakpoints covering populated, empty, and error states; compare against your reference artifacts, batch all fixes into one pass, and confirm once—capping renders at 2–3 rounds so visual loops do not burn tokens endlessly.Choosing Ready-Made Agent Skills (And Avoiding Supply-Chain Risks)Instead of authoring every rule from scratch, you can adopt open-standard Agent Skills (SKILL.md bundles supported across Claude Code, Codex, Cursor, Windsurf, and Gemini CLI). Because each skill targets a different part of the design workflow, pairing one direction and craft driver with one deterministic quality gate works best.Agent Skill / FrameworkPrimary StrengthBest Surface / RoleKey Caveat or LimitationAnthropic frontend-designLightweight (~400 tokens) official baseline breaking distributional convergence.Fast greenfield landing pages & prototypes.Biased toward bold visuals; can fight restrained enterprise dashboards; relies partly on font blocklists.Paul Bakaus impeccableFour surface modes (Persuade, Operate, Read, Experience), 7 craft playbooks (OKLCH, type, layout, motion), named steering commands (polish, quieter, bolder), and 62 deterministic slop checks.Full-lifecycle production web apps, dashboards, and marketing sites.Higher context token overhead; requires reviewing hook approvals and scanner settings.Damir Sokolovsky unslopStructured 9-pass redline sequence (Spacing → Color → Icons → Copy → Type → Layout → Details → Visuals → Motion), 5-line Direction, tinted ramps, and thorough RTL/Arabic rules.Redesigning vibecoded screens and multilingual/RTL apps.Oriented toward web apps and landing pages; needs separate native mobile HIG rules for iOS/Android.unslop-anythingTargets native mobile UX ("web-in-a-phone" fixes, Apple HIG, Material 3) and daily-use web workflows, grounded in app-store complaint patterns.Mobile apps (React Native / iOS / Android) and operational app screens.Static code scanning cannot catch runtime crashes or frame drops; requires running the app.OpenAI Codex frontend-skillEnforces full-bleed heroes, cardless layouts, ≤2 typefaces, one accent, and brand-first hierarchy.Codex / GPT-5.4 web builds.Operates blind unless paired with Playwright visual verification; strict rules can clash with dense internal tools.Vercel web-design-guidelines100-rule accessibility, keyboard, form, performance, and interaction quality gate (AGENTS.md + review command).Pre-ship QA gate stacked on top of any visual generation skill.Not an aesthetic generator; will not invent visual direction on its own.Emil Kowalski emil-design-engFrequency-gated animation rules, exact easing curves, duration ranges, and Before/After/Why code audits.Micro-interactions, drawers, menus, toasts, and tactile feel.Specialized for motion and component polish; pair with a broader layout/palette skill.taste-skill / antisloptaste-skill provides tunable numeric dials (DESIGN_VARIANCE, MOTION_INTENSITY, VISUAL_DENSITY); antislop enforces a strict 40-rule filter paired with DESIGN.md.Art-directed visual experiments (taste-skill) or strict rule filtering (antislop).taste-skill lacks automated regression checks and favors visual personality over UX rigor.Security Caveat Before Installing Third-Party Skills: Treat community SKILL.md bundles as untrusted executable code, because skill files can instruct an agent to execute shell commands with full developer permissions. According to a June 2026 technical survey summarizing February 2026 security audits, Snyk's ToxicSkills scan of 3,984 public skills found security flaws in 36.82% and critical issues (malware, prompt injection, or exposed secrets) in 13.4% (534 skills, including 76 confirmed malicious payloads), while a separate February 2026 Koi Security audit of 2,857 ClawHub skills identified 341 malicious packages (11.9%), primarily tied to a macOS credential-stealer campaign. Prefer official repositories (Anthropic, Vercel, OpenAI) or well-vetted authors, inspect every SKILL.md and bundled script before enabling it, and pin specific commit hashes instead of auto-updating blindly.When these layers work together—product direction defined outside the model, 1:1 deterministic tokens, explicit first- and second-order banlists, exact corner and motion math, six mandatory UI states, and automated post-edit verification—AI stops averaging your interface into the internet's median and instead operates as a disciplined build engine extending a design system only your product could own.Also the yellow and red of status that when u see know its probably if not certainly ai
 --warning: #f59e0b (raw Tailwind amber-500) and --success: #34d399 (raw emerald-400 ). i think those makes it look ai
````

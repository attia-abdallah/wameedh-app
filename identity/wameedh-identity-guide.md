# Wameedh visual identity guide

Version 1.1, 7 December 2026 (1.0 approved by abdallah on 6 December; changes in section 13). This guide replaces `wameedh-design-system.md` (website guide v1.0) and the "Visual Identity & Media Guidelines" draft. The website, the app, posters, social posts, slides, certificates and video all follow it.

- Visual sheet: https://claude.ai/artifact/1HBA7pFwwzP45GHR9MyKh2
- Tokens: one source, the values at the top of `tokens/gen_tokens.py`. Running it (`python3 gen_tokens.py`) writes `tokens.json`, `wameedh-tokens.css`, `wameedh_tokens.dart` and `figma/theme.{night,day}.tokens.json`. The Dart file was for Flutter; since 7 Dec the app is Rust (Android, Windows and Linux), so the generator gets a Rust or CSS output once the framework is chosen
- Logo files: `logo/`

How the rules hold: every colour, typeface, label, line and animation needs a reason you can say in one sentence. Then cover the logo: if the piece could belong to another club, push the copy, the photo or the trace harder.

## 1. Character

- **Exact, curious, generous.** Exact because it's an engineering club, curious because it teaches, generous because first-years should never feel lost.
- **World:** an electronics lab bench at night. وميض (Wameedh) means a flash of light, so light is used rarely and on purpose.
- **Official name:** Wameedh in English and French, وميض in Arabic. No other form, translation or "Club" prefix. In running text write Wameedh (sentence case); the all-caps WAMEEDH exists only as the wordmark.
- **Two levels of expression, one rule set.** Media and showcase pieces (posters, social, reels, achievements, About, the welcome screen) may use larger type, a full photo and the flash. Working screens and documents (app, schedules, forms, badges, slides with data) stay calm and scannable.

## 2. Logo

The bulb with circuit traces: ideas turning into engineering. Use the master files; never redraw, trace or recolour it.

| File | Use | Minimum |
| --- | --- | --- |
| `circle/wameedh-circle-night` | Profile pictures, dark posters, video end cards | 32 px screen, 15 mm print |
| `circle/wameedh-circle-day` | Light documents, certificates, printed flyers | 32 px screen, 15 mm print |
| `circle/wameedh-circle-*-small` | Favicons and avatars below 32 px | 16 px |
| `mark/wameedh-mark-ondark` (`#E5ECF5`) | On the night background | 24 px, 10 mm |
| `mark/wameedh-mark-onlight` (`#0B1422`) | On Frostlight and paper | 24 px, 10 mm |
| `mark/wameedh-mark-white`, `-black` | On photos and one-colour print, whichever contrasts more | 24 px, 10 mm |
| `small-mark/*` | 24 px and below: the bulb, the centre trace and its via | 12 px |
| `app-icon/*` | iOS 1024, Android adaptive (foreground, background, monochrome), legacy mipmaps, notification icon | |
| `favicon/*` | `favicon.svg`, 16, 32, 48, 192, 512, Apple touch 180 | |

**Clear space:** a quarter of the mark's width on every side. No text, border or other logo enters it.

**Never:** stretch, rotate, recolour, add a drop shadow, or add a static glow (in print, on avatars or as a filter).

**The flash, the one time the bulb lights up.** Only in motion, only at app launch, the end card of a video or an achievement reveal. 1000 ms, once, from the filament (abdallah, 11 Dec; made slower and deeper the same day, because 600 ms from Muted felt too fast and too weak): the mark starts almost dark, at Raised; from 80 ms a small mineral blue spark swells on the via of the centre trace, peaking at 240 ms; from there the light spreads out through the glass until the whole mark is Ink at 880 ms, while the spark fades. No round halo. It ends as the plain mark. **At app launch only**, the lit bulb then rises and settles to three quarters of its size while the bilingual name arrives under it, ending on the stacked lockup (about 1.5 s in all; a tap skips it; once per cold start, never when returning to the app). With Reduce Motion on, the mark shows its final colour at once (Ink `#E5ECF5` at night, `#0B1422` by day), never the dim start colour, and no spark. Deliver as Lottie or Rive with a static last frame; never GIF. Never on posters, print, profile pictures, merch or loading loops.

**Wordmark and lockups (chosen 6 Dec 2026).** WAMEEDH in a classic high-contrast serif in capitals, set tight so the serifs of M, E, E and D touch, like joints on a board. It is the look the club's website already had. وميض is set in a matching classic Naskh at the same weight. Both are outlined artwork in `wordmark/`: never retype the name in a font. Lockups: mark with WAMEEDH (`lockup-horizontal`); mark with WAMEEDH over وميض (`lockup-bilingual`); وميض with the mark on the right for Arabic layouts (`lockup-arabic`); and stacked (11 Dec, for the launch only): the mark above the name part of `lockup-bilingual`, the mark at 0.29 of the name block's width, the name exactly as drawn (وميض flush right under WAMEEDH), the two centred on each other as blocks. Each comes on dark, on light, white and black, as SVG and PNG. Below 20 px cap height, use the mark alone. The name never glows and never takes a gradient; only the bulb gets the flash. Built from Tinos (Apache 2.0, tracked −80, emboldened 1.6%) and Amiri (OFL); the build script is in `wordmark/`. The app admin can replace these files later without changing code.

## 3. Colour

Neutrals carry almost everything. **Light** (mineral blue) is one action or one key fact per piece. **Copper** is a muted rose-brown metal, never orange: used only for the trace and its vias: a flat line, or brushed copper inside a trace wide enough to show it. Values below are in `tokens.json`.

| Role | Night | Frostlight (day) | Use |
| --- | --- | --- | --- |
| Page | `#080C12` | `#EEF2F8` | Background |
| Surface | `#121A26` | `#FBFCFE` | Cards, sheets, panels |
| Raised | `#1A2434` | `#E3E9F2` | Active rows, inputs |
| Ink | `#E5ECF5` | `#0B1422` | Headings, key text, the mark |
| Copy | `#A7B5C7` | `#3E4C5E` | Body text |
| Muted | `#7F8DA0` | `#566578` | Captions, meta |
| Light (accent) | `#B7D4FA` | `#1D4ED8` | One action or key fact |
| Copper | `#BF8C6E` | `#85533F` | Thin trace lines only, flat |
| Copper metal (texture) | `#94604A` / `#B07A5C` / `#C99880` | `#6E412E` / `#85533F` / `#9C6650` | Deep / base / lit streaks of brushed copper, only on a trace 32 px or wider (section 6) |
| Success | `#8BD19A` | `#296A3B` | Real exception only |
| Error | `#E99390` | `#A83630` | Real exception only |

Print values (CMYK, starting points; proof on the real paper): Page 56 33 0 93, Ink 7 4 0 4, Light 27 15 0 2, Day light 87 64 0 15, Copper 0 27 42 25, Day copper 0 38 53 48. In print, copper appears only as the trace, in the copper ink or as real copper on a board (section 6).

Contrast (WCAG 2.2 AA needs 4.5:1): every text colour passes on its page. Night: ink 16.5, copy 9.4, muted 5.8, light 12.9, copper 6.7. Day: ink 16.4, copy 7.8, muted 5.3, light 6.0, copper 5.7.

**Rules**
- Status is neutral by default ("3 seats left" and deadlines are plain text with an icon). Colour only for a real exception, always with an icon and a word.
- **Not Wameedh colours:** orange `#F97316`, amber `#F59E0B` / `#FBBF24`, emerald `#34D399`, Tailwind reds `#EF4444` / `#DC2626`, violet, cyan. Never for status, sparks, rim light or anything else.
- Copper, flat or brushed, is used **only for the trace and its vias**. Never on borders, frames, badges, cards, tags, backgrounds, eyebrows, icons, labels or as a glow. No exceptions (decided 7 Dec 2026, section 6).
- No hue gradients, gradient text, glows, neon rims, coloured shadows, orbs, blobs or radial washes. The logo circle's step from `#121923` to `#1B2736` is the only gradient: a tone step inside one neutral.
- No pure black or white on screen. Paper white is fine in print.
- Glass only on controls that float over scrolling content (tab bar, action bar, sheets), at most 2 live blurs on screen.

## 4. Type

**IBM Plex** for everything: Plex Sans (Latin), Plex Sans Arabic, Plex Mono (only for codes people copy or compare: tickets, certificate IDs, member numbers). Free (OFL) and bundled in the app as the default. The app admin can change the app's font families from the app's settings without new code (decided 7 Dec 2026); every rule in this section still applies to whatever font is chosen.

| Role | Latin size / line | Arabic size / line | Weight |
| --- | --- | --- | --- |
| Display (showcase only) | 48 / 52 | 50 / 64 | 500 |
| Large title | 32 / 40 | 33 / 44 | 500 |
| Title | 24 / 32 | 25 / 34 | 500 |
| Headline | 18 / 24 | 19 / 26 | 500 |
| Body | 16 / 24 | 17 / 29 | 400 |
| Label | 14 / 20 | 15 / 22 | 500 |
| Caption | 12 / 16 | 13 / 20 | 400 |

Posters may go to 56 to 72 for one headline.

- Weights 400, 500, 600 only. Hierarchy from size and colour, not weight.
- Sentence case everywhere. No tracked uppercase labels.
- Tight tracking only from 28 pt in Latin (−1%, −2% from 40, −3% from 56). Never on Arabic.
- No italic for emphasis, no coloured word inside a headline.
- Arabic: one step larger, line height 1.7 body and 1.35 headings, Arabic punctuation (، ؛ ؟), Western digits, Latin words isolated (`<bdi>`, `unicode-bidi: isolate`). Never Cairo or Tajawal.
- French: accented capitals (É, not E), « » quotes with thin no-break spaces.
- The serif lives only inside the wordmark artwork. Headings and body never use a serif.
- Retired: WameedhSerif as a text font, Arial, JetBrains Mono, Bricolage Grotesque, Geist, Readex Pro.

## 5. Shape

Every shape rule is measured from the mark. The trace width t = 0.087 × mark width. Bulb outline 1.33 t (3 : 4), via Ø 1.5 t, gap between parallel lines 0.75 t, top a true half circle, whole mark 2 : 3.

- **Two line weights, 3 : 4.** 1.5 (detail) and 2 (contour) on a 24 grid. Never a third weight.
- **Lines end in a via or a round cap.** A via is a dot 1.5 times the line width. Square ends only where a line meets another shape. No arrowheads as decoration.
- **Ruler and compass only.** Straight lines and true circular arcs. Diagram and trace lines turn at 45° or 90°. No blobs, waves or squiggles.
- **Round means a stack or a point.** Full round ends only on dots and on bars in a set (progress bars, segmented controls, tab indicators). Buttons, fields and cards use the radius scale: tag 6, chip 8, control 12, card 16, hero 24, sheet 28.
- **Concentric corners.** Nested corners follow the concentric radius rule (`design-rules/concentric-border-radius.md`): inner radius = outer radius − border − padding, floored at half the outer radius, easing back to the child's own radius at large paddings.
- **Equal gaps between parallel things.** Side-by-side lines, bars and rows share one gap.
- **Crops 2 : 3 portrait, 3 : 2 landscape.** Paper keeps A sizes; avatars use the circle.
- **The via is the smallest brand element:** step markers, poster list markers and points on a plan. Filled for "here" or the start, open ring for "next".
- **No background pattern.** The night ground stays clean.
- **Spacing:** 4 pt grid (4, 8, 12, 16, 20, 24, 32, 40, 48, 64; 80, 96, 128 for showcase).

**Icons:** Lucide for common actions (search, back, share), set to the two weights. Club-specific icons (workshop, project, certificate, member, achievement, lab, component) are drawn new by the rules above, with vias where something connects. Icons take their text colour. No emoji in any interface.

## 6. The trace

A copper line routed like a real PCB track, the one graphic element besides the mark. It only connects things that happen in order: sessions of a workshop, steps of an application, years on an achievement timeline. Line 2 units, vias 12 units across with a 2-unit ring, turns of 45° or 90° only, starts at a filled via, each step an open via. Never a background pattern or decoration.

### Copper as a metal

Copper is a real metal, not an orange: a muted rose-brown (OKLCH hue around 50, low chroma) with the fine streaks of a brushed copper board. It is never bright and never shiny. How it appears depends on size and medium:

| Where | How | Values |
|---|---|---|
| On screen, thinner than 32 px (traces, vias) | One flat colour. Texture can't show at this size, so it isn't faked | `copper` `#BF8C6E` Night, `#85533F` Frostlight |
| On screen, a trace 32 px wide or more (a large trace on a showcase visual or poster) | Brushed texture inside the trace: streaks along the line only | `copperDeep` / `copperMetal` / `copperLit`; files `texture/copper-brushed-night.png`, `copper-brushed-day.png`, `copper-brushed.svg` |
| Print | The trace in copper ink (Pantone 876 C), or real copper only where the trace is itself a real circuit board | Proof on the real paper |

Rules for the metal:
- Streaks only. No shine, no sweeping highlight, no bevel and no glossy gradient.
- Static. Copper never animates or shimmers; the flash belongs to the bulb.
- The texture stays within its three tones, so it reads as matte brushed copper from any distance.
- Never as a page or card background, behind text, on buttons, badges, cards or as a status.
- One trace per piece. No copper frames or borders anywhere: certificates, achievement badges and the member card use surfaces, type and the mark, and may carry a drawn trace. A certificate's moment is the flash when it is earned.

## 7. Where the warmth lives

The type and the geometry are exact on purpose; people carry the human side. Every piece needs at least one of these. When a piece feels cold, add one of them; an effect won't fix it.

- **Real people, named.** Faces and hands from the club. Every photo credited; every project, certificate and achievement names its members.
- **Things made by hand.** Members' sketches, whiteboard schematics and notebook pages, photographed as they are.
- **A senior member's voice.** Like a second-year explaining to a first-year: "we", first names, plain words, patient. Same warmth in French and Arabic.
- **The name, set with care.** A classic serif with touching serifs, the one formal touch the club allows itself.
- **Light at real moments.** The flash for a result someone earned.
- **The mascot, when a member draws it.** Only in welcome, empty and celebration moments.

### Friendly and playful, everywhere, at the right volume

The club is friendly and keeps the kid inside alive. That vibe shows on every channel: louder where people come to meet the club, quieter where they come to get something done. It always comes from the people and the voice, never from added effects.

| Channel | Volume | How the vibe shows | Stays calm |
| --- | --- | --- | --- |
| Social media | Full | Behind-the-scenes photos, members' faces and in-jokes, sketches from the bench, the moment something finally works, celebrations after a competition | Announcements still carry clear dates, places and how to register |
| Website | High | About, team and achievement pages full of real people with names and roles, candid photos, captions written like a member talking; projects show the messy middle | Registration, verification and sponsor pages |
| App | Low | Friendly microcopy, first names, a warm line on empty screens, a real celebration when someone finishes a workshop or gets a certificate, the member card, real photos on workshop pages | Forms, tickets, the scanner, schedules, admin and review screens, anything where someone loses something |
| Print and official | Minimal | Certificates carry the person's name, the workshop and the president's signature, never the instructors or mentors (7 Dec); posters use a real photo of members | Letters, the sponsorship deck, anything signed |

Never confetti, emoji, "Oops!" or generated mascots to fake the vibe. If a screen feels cold, add a real person or a warmer sentence.

### Easter eggs

Small hidden surprises for curious people, from Wameedh's own world. Nobody ever needs one to use the app.

- **The light switch:** tap the bulb on the About screen or in the website footer and the page flips between Night and Frostlight, with the flash.
- **Cold solder joint:** the 404 page gets one member-written line, such as "This page has a cold solder joint. Go back to the workshops".
- **Colour-coded card:** long-press the member card and it flips to show the join year as resistor colour bands.
- **For developers:** the website's browser console says hello and points to the club's software team.

Rules: hidden, never needed, never changes or blocks anyone's data, never inside forms, tickets, the scanner or admin screens. Each one works with screen readers and Reduce Motion, is written or approved by members, and is listed in the app's `DESIGN.md` so maintainers don't remove it by accident.

## 8. Imagery

- **Photograph** real members and real work: hands on boards, instruments lit on the bench, a team at the moment of a result. Natural grading that keeps the warm light already in the room (soldering irons, lamps, skin tones). One photo leads a piece. Every photo has a credit.
- **Leave out:** stock photos, generated people, robots, glowing brains, holograms, circuit-line wallpaper, collages. No photo slot when there's nothing real to put in it.
- **Text over photos:** on posters, a neutral dark scrim; in the app, buttons and tags over photos sit on a solid dark plate.
- **One treatment allowed:** a blue duotone, only for the single main visual of a poster or cover.
- **Mascot and 3D:** only for onboarding, empty states, achievements and celebrations, never in schedules, forms, scanners or admin screens. Matte and satin materials, real copper and PCB green, a soft mineral blue rim light. No chrome, neon bloom, magenta or cyan lighting. Generated images only after abdallah sees the prompt, model and cost.

## 9. Voice

- Plain, specific, in Wameedh's own nouns: say what students will build, learn or get.
- No exclamation marks, no hype words (supercharge, seamless, unlock, magic, revolutionary; ثوري، سحري، مذهل، بلا حدود), no greeting headlines, no "X, not Y" slogans.
- No claims that can't be checked; numbers on sponsor pages come from the database.
- Meta lines are sentences or use the language's comma, never middle dots. No `01 02` numbering, `//` prefixes or `→` on every link.
- No trailing period on headlines, labels, buttons and captions.
- Every piece exists in English, French and Arabic (Modern Standard Arabic). Native speakers review French and Arabic.
- Retired taglines: "Precise, not flashy", "Deep, not flat", "Human inside the machine", "Preparing the spark…".

## 10. Motion

- Every animation has a reason: confirm navigation, guide attention to new content, or the flash.
- Tokens: micro 150 ms, UI 180 ms, reveal 360 ms (all `cubic-bezier(.2,.8,.2,1)` or `(.2,.7,.2,1)`), close 120 ms on `cubic-bezier(.2,.8,.2,1)`, flash 1000 ms.
- **No ease-in curve, ever.** Ease-in starts slow, so the interface feels late to respond, and ease-in on UI is a known mark of AI-generated motion. Use ease-out for anything entering or leaving, ease-in-out for something already on screen moving to a new place, and a spring only when it follows a finger. Sources: Emil Kowalski's easing guidance ("The Easing Blueprint", animations.dev) and the anti-slop research in `docs/design-rules.md` Appendix B.
- No looping glows, pulsing, bounces, parallax, floating elements or zoom-and-fade presets. Animate transform and opacity only.
- Reduce Motion is always respected, in the app, on the web and in exported video (with a static frame).

## 11. Checklist before anything ships

- [ ] One-sentence reason for every colour, font, line and animation
- [ ] Logo test: it couldn't belong to another club
- [ ] Logo from the master files, clear space kept, right version for the background
- [ ] Light used once; copper only on the trace and its vias (no borders, frames, badges or cards), never orange or shiny; no banned colours
- [ ] IBM Plex, weights 400 to 600, sentence case, no coloured headline words
- [ ] Arabic mirrored, zero letter spacing, Arabic punctuation, Latin isolated
- [ ] French accents on capitals, « » quotes
- [ ] Two line weights, round caps or vias, concentric corners
- [ ] At least one source of warmth: a real named person, something made by hand, the club's voice
- [ ] Real photo with credit, or no photo
- [ ] Text contrast at least 4.5 : 1
- [ ] No exclamation marks, hype words or unverified claims
- [ ] Motion has a reason, uses no ease-in curve and respects Reduce Motion

## 12. Open items

- Shape section: confirm each rule after abdallah's review, then draw the full club icon set.
- Proof the CMYK values with the printer.
- Update the app: replace `lib/theme/tokens.dart` with the generated `wameedh_tokens.dart`, retire the warning colour, add `muted`, and update `DESIGN.md` and `.agents/rules/` to point here.
- Update `wameedh-spec/design-rules.md`, `wameedh-design/design-rationale.md` and `workshops-mvp.md`: point to this guide and remove Chinese.

## 13. Changes

- **7 Dec 2026, abdallah.** Copper colour and texture are used only for the trace and its vias. Removed: the foil border on certificates, brushed copper on achievement badges and the member card strip, copper foil on cards. Reason: copper reads as a frame or a decoration everywhere else, and the trace is the one thing it means.
- **7 Dec 2026, abdallah.** The close animation uses `cubic-bezier(.2,.8,.2,1)` instead of an ease-in curve. No ease-in anywhere (section 10).
- **7 Dec 2026, abdallah.** The app admin can change the app's fonts without new code; IBM Plex stays the default.

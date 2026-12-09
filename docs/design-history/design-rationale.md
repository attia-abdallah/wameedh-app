# Wameedh app: design rationale (v0.1)

**Platforms:** iOS and Android · **Languages:** English, Arabic (right-to-left), French, Chinese · **Modes:** Night (default), Day
**Files:** [Figma file](https://www.figma.com/design/riTLZ4Xye3FgceF3mAW3UF) (foundations, components, navigation map, first 3 screens) · `wameedh-prototype.html` (all screens, clickable)

## 1. Who it's for
| Level | Who | What they get |
|---|---|---|
| Visitor (no account) | First-year IGEE students, other clubs, sponsors, alumni | Discover, first-year guide, glossary, workshops calendar, learning tracks, project showcase, partner form |
| Participant (free account) | Anyone who registers for a workshop | Tickets, reminders, saved resources, application to join |
| Member | Accepted club members | Home with next workshop, track progress, members-only workshops, projects, lab booking, member card |
| Board (role-based) | President, Membership, Events, Comms, Partnerships | Manage tab: applications, members, workshops, attendance scanner, announcements, partner requests. Same database as wameedh.tech |

There's no split between new and senior members, as you asked.

## 2. Key decisions and why
- **The app works well without an account.** An account is asked for only when it's needed, at the moment someone registers for a workshop. This follows Apple's App Review guideline 5.1.1 (don't force sign-in for features that don't need it) and reduces drop-off.
- **Passwordless sign-in** with Google or a 6-digit email code. There's nothing to forget, and support load is lower.
- **First-years come first.** Discover opens with a "first semester explained" guide, a glossary of terms courses assume you know, and tracks with a clear order. This gives the structure fresh students need (Nielsen: match with the real world, recognition rather than recall).
- **Reminders arrive 1 day and 1 hour before** each workshop. You can change this in Settings.
- **Board tools are shown by role.** Tools for other roles are visible but locked, with the reason shown, so the structure is learnable. Destructive actions (declining an application, cancelling a registration) ask for confirmation and allow undo (Nielsen: error prevention, recovery).
- **5 bottom tabs at most** (Apple HIG and Material 3). The middle tab becomes Manage for board members.

## 3. Brand system, adapted for mobile
- Your tokens are used unchanged: page, panel, ink, copy, one accent, stroke, wash, Night and Day.
- **Added:** `error` (#f28b82 Night, #b91c1c Day) because the brand guide had none. In Day mode, `success` is darkened to #047857, because #34d399 on white is only 1.9:1.
- **Contrast (on panel):** copy 8.9:1 Night and 10.4:1 Day. Accent 12.2:1 Night and 6.7:1 Day. Every text pair passes WCAG 2.2 AA.
- **Type:** headings use WameedhSerif (Georgia or Noto Serif until the font file is added), body uses Arial. Arabic uses Amiri for headings and Noto Sans Arabic for body. Chinese uses Noto Serif SC and Noto Sans SC. Arabic and Chinese get taller line height and no letter-spacing or all-caps, because those scripts break with tracking.
- **Mobile type scale:** 34 / 28 / 22 headings, 16 body, 14 label, 13 caption, 11 eyebrow. The 46px website H2 is too large for phones.

## 4. Accessibility checklist applied
- Touch targets are at least 44pt (buttons are 48, tabs 52).
- Status is never shown by colour alone: icon plus word (Registered ✓, 3 seats left, PRESENT).
- Field labels sit above inputs. Errors explain how to fix the problem.
- Arabic mirrors the whole layout, including back arrows and progress bars. Latin names inside Arabic text are isolated so they display correctly.
- The app follows the system text size and reduced-motion settings, and focus rings are always visible.
- QR codes sit on a white plate in both modes so scanners can read them.

## 5. Figma file structure (updated 26 Nov 2026, Education plan)
- **Variables:** a `Theme` collection with **Night** and **Day** modes. It points to the `night/…` and `day/…` brand tokens. Every screen and component uses `Theme`, so switching a frame's mode flips the whole design.
- **Pages:** Foundations & Components · Flows & Wireframes (navigation map) · Screens & Prototype.
- **Screens & Prototype:** 21 Night screens, 5 state screens, 6 Day screens and 4 Arabic right-to-left screens. Prototype flows start at: 1 Visitor first launch, 2 Member, 3 Board.
- The Arabic frames use detached copies so their layout can be mirrored. Update them after the English screens are final.

## 5b. Visual style v2: glass (26 Nov 2026, at abdallah's request)
- **This deliberately departs from the brand guide's "no glassmorphism" rule.** Update section 6.4 of the brand guide so the website and the app stay consistent.
- **Backdrop:** each screen sits on the deep page colour with three heavily blurred light orbs (`orb-1` selection blue, `orb-2` teal reveal tint, `orb-3` saturated blue). All three come from existing brand colours.
- **Glass surfaces:** `glass` (7% tint in Night, 62% white in Day) and `glass-strong` for bars and sheets, with 20 to 40px background blur, a hairline `glass-stroke` and a soft drop shadow.
- **Shape:** cards 22 to 28px radius, fields 14px, buttons, chips and segmented controls fully rounded (pill). The primary button has a soft accent glow.
- **Navigation:** a floating glass tab bar. On the detail screen, the main action sits in a glass bar at the bottom. Bottom sheets use 32px corners.
- **Motion:** every screen transition uses Smart Animate with a gentle spring (0.35 to 0.45 s). Buttons and workshop cards animate on press. Loading screens move on automatically after 1.2 s. The coded app should turn all of this off when the system's Reduce Motion setting is on.
- **Accessibility kept:** text sits on glass over a dark backdrop, so contrast stays at AA or better. The QR code keeps a solid white plate. Touch targets are unchanged.

## 5c. Visual style v4: the current direction (26 Nov 2026)

v1 felt boxy, v2 (heavy glass) read as AI-generated, and v3 (plain iOS) felt old. v4 sits between them, and it takes its character from electronics rather than from generic app trends.

**Tokens** (Figma variables, Theme collection, Night and Day modes)
- Base: page #080c12, surface #121a26, surface-2 #1a2434, ink #e5ecf5, copy #a7b5c7.
- One accent, mineral blue #b7d4fa (Day #1d4ed8), used for actions and selection.
- One brand colour, copper `trace` #e2a56f (Day #9a5a1f). It is only used for the electronics motifs and for the single bold card on a screen.
- Status colours (success, warning, error) each have a tint variable, and they always come with an icon and a label, never colour alone.

**Type**
- Bricolage Grotesque (ExtraBold or Bold, tight tracking) for display text and Geist for body text.
- Arabic uses Readex Pro, with no letter spacing and a taller line height. Chinese uses Noto Sans SC.
- Sentence case everywhere. No all-caps labels, and no "A · B · C" text joined with middle dots.

**Brand moments, used sparingly**
- Header pins show progress through a sequence (sessions, track steps, milestones).
- A copper PCB trace with vias shows ordered steps (sessions, application status, track modules).
- A chip-and-traces illustration appears on the welcome screen and in empty states.

**Depth only where it helps**
- A floating glass tab bar, a blurred action bar, and glass controls over photos.
- Everything else is flat, with a radius hierarchy: hero 28, cards 20 to 22, inputs 14, chips are pills.

**Motion**
- One orchestrated moment: the workshop card expands into the workshop page with Smart Animate. Matching layer names: Hero/Embedded, Hero photo, Hero title.
- Everything else is a plain push or sheet.

**Figma pages**
- App v4 · Screens:
  - Member core (3 screens)
  - Visitor and onboarding (8)
  - Participant (8)
  - Member (10)
  - Board, Events (10)
  - Department tools (9)
  - States (8)
  - Day mode (8)
  - Arabic, right to left (6)
  - French and Chinese (4)

  The page has 5 prototype flows: visitor first launch, member, board, waitlist push, and Arabic.
- App v4 · Kit: tokens in Night and Day, the type scale, the Arabic and Chinese type stacks, and component sets (Button, Chip, Tag, Toggle, Icon button, Header pins, Banner, Tab bar by role, Trace list, Hero card, Field).
- The older v1 to v3 screens are kept on the archive page for reference.

## 6. Open items
- Real logo and sigil, and the WameedhSerif font file
- Board role list and permissions (draft: President, Membership, Events, Comms, Partnerships)
- Database fields shared with wameedh.tech, so the application form matches it
- Final French and Chinese copy review by native speakers

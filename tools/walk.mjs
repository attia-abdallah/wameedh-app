// walk.mjs <site folder> <walk.json> [--like other.json] [--deep N] [--most N] [--only place,place] [--browsers N] [--part 1/12]
// Walks through a debug build signed in as the app admin: opens every address and presses every
// button it finds, page by page, on PC and on a phone, with sample answers in place of the
// server (nothing leaves this PC). For each step it keeps the page as it is and what the app
// asked the server. With --like it takes the steps of an earlier walk and says what differs:
//   node tools/walk.mjs before before.json
//   node tools/walk.mjs after after.json --like before.json
// The clock and the ids stand still, so the same code gives the same walk. A busy PC can still
// press before a page is ready: with --like, a step that differs is taken again, up to three
// times, and counts only if it differs each time. When over a third differ, something changed
// everywhere: they aren't taken again.
// It fails (exit code 1) when a page has an error in the console, doesn't settle, still loads
// once every answer came, loses a button
// it had, or asks the server something ANSWERS has no sample for; each is listed. Pages that
// don't settle or lose a button are taken again on a quiet machine first; an error counts even
// if it comes once.
// --android stands in for the Android app around the page (src-tauri/android): the page has to give
// the server the phone's address, and open the note that was pressed with its answer (P2.15).
// --part takes one share of the buttons: the full test runs as many parts at the same time
// (.github/workflows/clicks.yml). Every part opens every address, so all share them alike.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync } from 'node:fs';
import { cpus, tmpdir } from 'node:os';
import { join, extname, resolve } from 'node:path';

const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i < 0 ? d : args.splice(i, 2)[1]; };
const like = opt('--like'), deep = +opt('--deep', 3), most = +opt('--most', 1500);
const only = opt('--only')?.split(','), few = +opt('--browsers', 0);
const android = args.includes('--android') && !!args.splice(args.indexOf('--android'), 1);
const [share, shares] = (opt('--part') ?? '1/1').split('/').map(Number);
const [site, out] = args;

const w = { id: 'w1', name: 'Embedded Systems', slug: 'embedded-systems', summary: 'Program an STM32', description: 'Four evenings on one board.',
  room: 'A103', instructors: ['Rayan Haddad', 'Amina Belkacem'], seats: 24, left: 6, closes: 'date', closes_at: '2026-12-09T23:59', first_day: '2026-12-08', last_day: '2026-12-15', today: '2026-12-07',
  sessions: [{ day: '2026-12-08', starts: '14:00', title: 'First steps' }, { day: '2026-12-15', starts: '14:00', room: 'B201' }], status: 'open' };
const tiles = [{ id: 'p1', kind: 'picture', session: 's1', album: 'a1', by: 'Amina Belkacem', size: 2400000, rating: 'love' },
  { id: 'p2', kind: 'video', seconds: 75, session: 's1', album: 'a1' }, { id: 'p3', kind: 'picture', album: 'a1', hidden: true }];
const loan = { id: 'l1', borrower: 'b1', name: 'Team Volt', purpose: 'Hack It 2027', since: '2026-11-07', back_by: '2026-12-01', lent_by: 'Test Admin',
  items: [{ item: 'i1', code: 'MCU-001', name: 'Arduino Uno', photo: 'f1', n: 3 }, { item: 'i2', code: 'SEN-001', name: 'Ultrasonic sensor', n: 1 }] };
const back = { kind: 'back', move: 'm1', on: '2026-12-02', items: [{ item: 'i2', name: 'Ultrasonic sensor', n: 2, now: 2, can: 2 }], borrower: 'b1', who: 'Team Volt', by: 'Test Admin', loan: 'l0' };
const album = { id: 'a1', kind: 'workshop', name: 'Embedded Systems', day: '2026-12-06', pictures: 2, videos: 1, sessions: 1, strip: tiles };
const card = { id: 'f1', name: 'Visits to companies', folders: 1, pictures: 2, videos: 1, strip: tiles };
const empty = { id: 'f2', name: 'Condor, Mar 2026', folders: 0, pictures: 0, videos: 0, strip: [] };
const amina = { id: 'u2', full_name: 'Amina Belkacem', username: 'amina.bk', titles: [{ name: 'Media team', builtin: 'media_team' }], level: 'L3', since: '2025-10-01', email: 'amina@example.test', photo: false };
const name = (en) => ({ en, fr: en, ar: en });
const certDesign = { id: 'cd1', name: 'Python', width: 3508, height: 2480, file: 'python.pdf', size: 2400000, mime: 'application/pdf', by: 'Rania Saidi', on: '2026-12-02',
      layout: { zones: [{ id: 'name', kind: 'name', x: 64, y: 194, w: 440, h: 106, font: 'plex_sans', weight: 600, size: 44, colour: '#0A0F1E', align: 'start', long: 'both', leading: 110, smallest: 32 },
        { id: 'line', kind: 'text', x: 64, y: 330, w: 440, h: 40, font: 'plex_sans', weight: 400, size: 18, colour: '#0A0F1E', align: 'start', runs: [{ text: 'took part in ' }, { text: '{workshop}', bold: true }] }, { id: 'qr', kind: 'qr', x: 64, y: 480, w: 60, h: 60 }] } };
const ticket = { id: 'k1', title: 'Pictures for Roboko', status: 'todo', by: { id: 'u2', name: 'Amina Belkacem' }, to: [{ title: 't1', name: 'Media team', builtin: 'media_team' }], due: '2026-12-12', day: '2026-12-06', time: '10:12', new: 1,
  last: { id: 'e1', kind: 'reply', by: { id: 'u2', name: 'Amina Belkacem' }, body: 'No rush.', day: '2026-12-06', time: '10:12' } };
const ANSWERS = {
  my_powers: { app_admin: true, asked: true, powers: {} },
  my_club_fields: [{ key: 'gender', kind: 'short_text', label: { en: 'Gender' }, value: 'Female' }, { key: 'shirt', kind: 'short_text', label: { en: 'T-shirt size' }, value: 'M', changes: true }],
  my_card: { member: true, card: 'W-0142', since: '2025-10-01', titles: [{ name: 'Media team', builtin: 'media_team' }] },
  my_tickets: [{ workshop: 'w1', name: 'Embedded Systems', place: { group: { name: 'A', room: 'A103', instructors: ['Lina Kaci'] }, team: { n: 3, mentor: 'Yacine Boudiaf' } },
    sessions: [{ n: 1, day: '2027-02-08', starts: '14:00', room: 'A103' }] }], my_application: null, my_suspension: null, font_settings: { fonts: [], choices: [] },
  profile_answers: [], contacts: [], media_mark: null, authorize: {}, user: { id: 'me', identities: [] },
  application_form: { questions: [{ id: 'q1', kind: 'choice', label: { en: 'Programmed a microcontroller before?' }, required: true, settings: { choices: [{ value: 'never', words: { en: 'Never' } }, { value: 'once', words: { en: 'Once or twice' } }] } },
    { id: 'q2', kind: 'paragraph', label: { en: 'Why this workshop?' }, required: false }] },
  people_list: [amina, { id: 'u3', full_name: 'Rayan Haddad', titles: [], since: '2026-01-04', closed: true }],
  find_people: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina.bk', title: 'Media team', builtin: 'media_team' }],
  person_card: { titles: [{ name: 'Media team', builtin: 'media_team', since: '2026-10-01' }], powers: [{ key: 'workshops', view: true, edit: false }] },
  person_page: { ...amina, account_since: '2025-10-01', phone: '+213550000000' },
  public_profile: { ...amina, contacts: [], answers: [{ key: 'cv', kind: 'file', label: name('Your CV'), value: { id: 'f1', name: 'cv.pdf', mime: 'application/pdf', size: 9 } }], admin_view: true, stars: ['2026-11-02'], badges: [{ id: 'b1', name: 'Finalist', icon: 'trophy', about: 'Reached the final.', day: '2026-05-03' }] },
  standing_of: { may: true }, account_closing: { may: true }, person_log: [], person_stars: [],
  person_attendance: { accepted: 2, came: 1, justified: 0, absent: 1, late: 0, events: [{ session: 's1', name: 'Embedded Systems', n: 2, day: '2026-12-01', status: 'absent', may: true }, { session: 's0', name: 'Embedded Systems', n: 1, day: '2026-11-24', status: 'present', at: '18:04' }] },
  inactive_members: { months: 6, may: true, inactive: [{ id: 'u3', name: 'Karim Bouzid', titles: [{ id: 't1', name: 'Member', builtin: 'member' }], checked: '2026-05-12', may: true }], again: [{ id: 'u4', name: 'Selma Hamdi', titles: [{ id: 't1', name: 'Member', builtin: 'member' }], taken: '2026-11-01', did: 'check_in', day: '2026-12-08', place: 'Embedded Systems', may: true }] },
  my_recaps: [{ year: 2025, since: '2026-06-28' }], my_recap: { year: 2026, person: 'u2', name: 'Amina Belkacem', screens: [{ id: 'opening', kind: 'opening', back: 'trace', layers: [{ id: 'title', kind: 'text', say: 'opening', style: 'display', colour: 'ink', anim: 'rise', starts: 'trace', delay: 0 }] }, { id: 'numbers', kind: 'numbers', back: 'trace', layers: [{ id: 'evenings', kind: 'number', stat: 'evenings', as: 'number', anim: 'count', starts: 'trace', delay: 0 }] }, { id: 'pictures', kind: 'pictures', back: 'trace', layers: [{ id: 'sheet', kind: 'pictures', what: 'in', count: 6, anim: 'rise', starts: 'after', delay: 0 }] }, { id: 'light', kind: 'light', back: 'trace', layers: [{ id: 'thanks', kind: 'text', say: 'thanks', style: 'display', colour: 'ink', anim: 'rise', starts: 'after', delay: 0 }] }], facts: { numbers: { evenings: 3 }, moments: [], first: '2026-10-04', last: '2026-12-01' }, pictures: 1, videos: 0, in: [{ id: 'p1', kind: 'picture', album: 'Open day', day: '2026-12-01', with: [] }], took: [], chosen: [], files: {} }, recap_of: { year: 2026, person: 'u2', name: 'Amina Belkacem', screens: [{ id: 'opening', kind: 'opening', back: 'trace', layers: [{ id: 'title', kind: 'text', say: 'opening', style: 'display', colour: 'ink', anim: 'rise', starts: 'trace', delay: 0 }] }, { id: 'numbers', kind: 'numbers', back: 'trace', layers: [{ id: 'evenings', kind: 'number', stat: 'evenings', as: 'number', anim: 'count', starts: 'trace', delay: 0 }] }, { id: 'pictures', kind: 'pictures', back: 'trace', layers: [{ id: 'sheet', kind: 'pictures', what: 'in', count: 6, anim: 'rise', starts: 'after', delay: 0 }] }, { id: 'light', kind: 'light', back: 'trace', layers: [{ id: 'thanks', kind: 'text', say: 'thanks', style: 'display', colour: 'ink', anim: 'rise', starts: 'after', delay: 0 }] }], facts: { numbers: { evenings: 3 }, moments: [], first: '2026-10-04', last: '2026-12-01' }, pictures: 1, videos: 0, in: [{ id: 'p1', kind: 'picture', album: 'Open day', day: '2026-12-01', with: [] }], took: [], chosen: [], files: {} },
  recap_admin: { may: true, year: 2026, now: 2026, years: [2026, 2025], state: 'ready', total: 2, done: 2, people: 2, send_on: '2027-06-28T10:00', templates: [{ id: 'rt1', name: 'Media team', who: 'title', title: 't2', title_name: 'Media team', people: 1, screens: [{ id: 'opening', kind: 'opening', back: 'trace', layers: [{ id: 'title', kind: 'text', say: 'opening', style: 'display', colour: 'ink', anim: 'rise', starts: 'trace', delay: 0 }] }, { id: 'numbers', kind: 'numbers', back: 'trace', layers: [{ id: 'evenings', kind: 'number', stat: 'evenings', as: 'number', anim: 'count', starts: 'trace', delay: 0 }] }, { id: 'pictures', kind: 'pictures', back: 'trace', layers: [{ id: 'sheet', kind: 'pictures', what: 'in', count: 6, anim: 'rise', starts: 'after', delay: 0 }] }, { id: 'light', kind: 'light', back: 'trace', layers: [{ id: 'thanks', kind: 'text', say: 'thanks', style: 'display', colour: 'ink', anim: 'rise', starts: 'after', delay: 0 }] }], changed: '2026-12-01T10:00' }, { id: 'rt2', who: 'rest', people: 1, screens: [{ id: 'opening', kind: 'opening', back: 'trace', layers: [{ id: 'title', kind: 'text', say: 'opening', style: 'display', colour: 'ink', anim: 'rise', starts: 'trace', delay: 0 }] }, { id: 'numbers', kind: 'numbers', back: 'trace', layers: [{ id: 'evenings', kind: 'number', stat: 'evenings', as: 'number', anim: 'count', starts: 'trace', delay: 0 }] }, { id: 'pictures', kind: 'pictures', back: 'trace', layers: [{ id: 'sheet', kind: 'pictures', what: 'in', count: 6, anim: 'rise', starts: 'after', delay: 0 }] }, { id: 'light', kind: 'light', back: 'trace', layers: [{ id: 'thanks', kind: 'text', say: 'thanks', style: 'display', colour: 'ink', anim: 'rise', starts: 'after', delay: 0 }] }], changed: '2026-12-01T10:00' }], batches: [{ batch: 2026, people: 2 }], titles: [{ id: 't2', name: 'Media team', people: 1 }], folk: [{ id: 'u2', name: 'Amina Belkacem', gets: true }] },
  recap_prepare: { state: 'ready', done: 2, total: 2 }, recap_send: 2, recap_template_save: 'rt3', recap_year_save: null, recap_templates_order: null, recap_template_delete: null, recap_again: null, recap_edit: null,
  badges_admin: { may: true, badges: [{ id: 'b1', name: 'Came to a workshop', builtin: 'came', icon: 'bulb', about: 'Came to a Wameedh workshop and checked in.', early: true, silent: true, active: true, people: 2, rules: [{ when: 'scan', at: 'workshop', times: 1 }] }, { id: 'b2', name: 'Finalist', icon: 'trophy', by_hand: true, active: true, people: 0 }],
    waiting: [{ badge: 'b1', name: 'Came to a workshop', builtin: 'came', person: 'u3', who: 'Karim Bouzid', why: { kind: 'scan', n: 1, place: 'Embedded Systems' }, day: '2026-12-07' }],
    stars: { mode: 'suggest', every: 100, most: 3, check_in: 5, ticket: 15, helped: 15, more: [{ id: 'r1', rules: [{ when: 'helped', at: 'any', times: 5 }] }] },
    due: [{ person: 'u3', who: 'Karim Bouzid', titles: [], step: 'points:100', points: 104, line: 100, day: '2026-12-08' }], workshops: [{ id: 'w1', name: 'Embedded Systems' }] },
  my_badges: { stars: [{ count: 2, day: '2026-12-01', by: 'Imane Rahmani' }], badges: [{ id: 'b1', name: 'Came to a workshop', builtin: 'came', icon: 'bulb', day: '2026-12-01', people: 2 }], get: [{ id: 'b3', name: 'Regular', builtin: 'regular', icon: 'check', rules: [{ when: 'check_in', at: 'any', times: 10, year: true }] }] },
  badge_people: [{ id: 'u2', name: 'Amina Belkacem', day: '2026-05-03', by: 'Imane Rahmani' }], badge_save: 'b9', badges_decide: 'x1', badge_give: 'x2',
  badge_active: null, badge_delete: null, badges_undo: null, badge_take: null, star_rules_save: null, star_decide: null, star_undo: null,
  set_inactive_after: null, take_inactive_titles: 'b1', undo_inactive_titles: null, give_titles_back: null,
  power_groups: [{ key: 'workshops', sort: 10, name: name('Workshops') }],
  powers: [{ key: 'workshops', sort: 10, per_event: true, grp: 'workshops', name: name('Workshops') }],
  about_page: { edits: true, text: {}, year: 2026, pictures: ['p1'], board: [{ id: 'u2', name: 'Amina Belkacem', title: 'President', builtin: 'president' }] },
  club_guide: { edits: true, parts: { videos: { en: { title: 'Wameedh, in videos', body: [{ k: 'clip', at: 'youtube', id: 'dQw4w9WgXcQ', name: 'The club' }] } } } }, save_club_text: null, save_about_pictures: null,
  powers_list: [], grant_right_list: [], audit_entries: [{ id: 9, at: '2026-12-06 18:00', kind: 'certificate_confirmed', by: 'Nour Hamidi', count: 23, place: w.name }, { id: 8, at: '2026-12-05 16:12', kind: 'marked_present', by: 'Nour Hamidi', person: 'Sara Meziane', place: w.name, session: 2, was: 'absent', now: 'present' }], past_boards: [{ start_year: 2025, people: [] }], past_year: [], no_posts_list: [],
  titles: [{ name: "Robotics lead", name_fr: "Responsable robotique", name_ar: null }],
  titles_overview: [{ id: 't1', name: 'President', builtin: 'president', on_board: true, all_powers: true, protected: true, holders: 1, holder: 'Amina Belkacem' }, { id: 't2', name: 'Robotics lead', holders: 0, powers: [{ key: 'workshops', view: true, edit: true }] }],
  titles_to_give: [{ id: 't2', name: 'Robotics lead', allowed: true, powers: [] }],
  profile_questions: [{ id: 'q1', key: 'phone', kind: 'phone', label: name('Phone'), required: true, locks: false }, { id: 'q2', key: 'level', kind: 'dropdown', label: name('Level'), options: [{ value: 'L3', ...name('L3') }], required: true, locks: true },
    { id: 'q3', key: 'likes', kind: 'multi_choice', label: name('Likes'), options: [{ value: 'pcb', ...name('PCB') }, { value: 'code', ...name('Code') }], required: false, locks: false },
    { id: 'q4', key: 'cv', kind: 'file', label: name('Your CV'), required: false, locks: false }],
  profile_questions_admin: { questions: [{ key: 'level', kind: 'dropdown', label: name('Level'), options: [{ value: 'L3', ...name('L3') }], required: true, locks: true, seen_by: 'everyone', fills_applications: true, answered: 4 }], fields: [] },
  workshops_all: [w, { ...w, id: 'w2', name: 'Git and the terminal', slug: 'git', status: 'over', sessions: [] }],
  workshops_week: { first: '2026-12-05', today: '2026-12-07', items: [{ id: 'w1', workshop: 'w1', name: w.name, slug: w.slug, day: '2026-12-08', starts: '14:00', ends: '16:00', room: 'A103', status: 'open', session: 1 }] },
  workshops_month: { month: '2026-12-01', first: '2026-11-28', last: '2027-01-01', today: '2026-12-07', items: [] },
  workshop_page: w, search_workshops: [{ id: 'w1', name: w.name, slug: w.slug, first: '2026-12-08', last: '2026-12-15', room: 'A103', past: false }],
  manage_today: { today: '2026-12-07', coming: [{ workshop: 'w1', name: w.name, day: '2026-12-08', starts: '14:00', open: true, applied: 3 }], drafts: [], tickets: [] },
  workshop_management: { can_create: true, drafts: [{ id: 'd1', name: 'Python for engineers', missing: ['artwork'], can_send: true }],
    published: [{ id: 'w1', name: w.name, next: '2026-12-08', starts: '14:00', applied: 3, can_archive: true }], archive: [{ id: 'w2', name: 'Git and the terminal', done: true, last: '2026-10-02', can_archive: true }] },
  workshop_manage: { id: 'w1', name: w.name, today: '2026-12-07', last: '2026-12-10', next: { n: 1, day: '2026-12-08', starts: '14:00', room: 'A103' }, applications: { all: 3, accepted: 1, waiting: 1 }, attendance: { n: 1, present: 1 }, messages: true, answers: true, groups: 1, instructors: 1, team: 1, activity: true, edits: true, reminders: { day: true, hour: true } },
  workshop_messages: { id: 'w1', name: w.name, may_send: true, session: { id: 's1', n: 1, day: '2026-12-08', starts: '14:00' }, counts: { accepted: 3, untold: 1, present: 1, not_yet: 2 }, people: [{ id: 'u4', name: 'Amina Belkacem', status: 'accepted' }], sent: [{ id: 'm1', audience: 'accepted', body: 'Bring a laptop.', reached: 3, at: '2026-12-07T18:00', by: 'Rayan Haddad' }] },
  send_workshop_message: { sent: 2 }, message_picked: { sent: 1 },
  workshop_reminders: { id: 'w1', name: w.name, may_edit: true, day: true, hour: true, reaches: 3, next: { session: 's1', n: 1, day: '2026-12-08', starts: '14:00', day_at: '2026-12-07T14:00', hour_at: '2026-12-08T13:00' } },
  workshop_team: { id: 'w1', name: w.name, may_edit: true, may_empower: true, groups: [{ id: 'g1', name: 'A' }], sessions: [{ id: 's1' }, { id: 's2' }], powers: [{ key: 'attendance', name: { en: 'Attendance', fr: 'Présences', ar: 'الحضور' } }], people: [{ id: 'u4', name: 'Amina Belkacem', role: 'instructor', groups: ['g1'], powers: { attendance: { view: true, edit: true } }, empower: true }] },
  workshop_answers: { id: 'w1', name: w.name, today: '2026-12-07', seats: 24, may_edit: true, sessions: 2, accepted: 3, session: { id: 's1', n: 1, day: '2026-12-08', starts: '14:00', reminded: true }, coming: 1, silent: 1, cant: [{ application: 'a1', name: 'Mahdi Haddad', note: 'Exam' }], waiting: [{ application: 'a2', name: 'Sara Meziane', place: 1 }, { application: 'a3', name: 'Imane Cherif', place: 2 }] },
  free_seat: { waiting: true }, let_in: { accepted: 4, seats: 24, emails: { waiting: 0, later: 0, sent: 1, failed: 0 } },
  workshop_activity: { id: 'w1', name: w.name, today: '2026-12-07', next: null, entries: [{ id: '1', kind: 'published', at: '2026-12-07T10:00', by: 'Rayan Haddad' }] },
  people_emails_sent: [{ id: 'e1', subject: 'Groups are out', body: 'Group A is in A103.', told: 'accepted (3)', people: 3, by: 'Rayan Haddad', at: '2026-12-07 18:20', emails: { waiting: 0, later: 0, sent: 2, failed: 1 } }],
  email_people: { id: 'e2', people: 2 }, retry_people_email: null,
  save_team_member: null, remove_team_member: null,
  set_reminders: null, remind_now: { sent: 3 },
  workshop_applications_list: { id: 'w1', name: w.name, seats: 1, open: true, closes_at: '2026-12-09T23:59', may_decide: true, may_message: true,
    questions: [{ id: 'q1', kind: 'choice', label: { en: 'Programmed a microcontroller before?' }, required: true, settings: { choices: [{ value: 'never', words: { en: 'Never' } }, { value: 'once', words: { en: 'Once or twice' } }] } }, { id: 'q2', kind: 'paragraph', label: { en: 'Why do you want to join?' } }, { id: 'q3', kind: 'file', label: { en: 'Your CV' } }],
    people: [{ id: 'ap1', person: 'u2', name: 'Amina Belkacem', username: 'amina.b', level: 'L3', group: '2', status: 'sent', sent_at: '2026-12-04T21:14', before: ['Arduino'], free: [{ day: '2027-02-08', starts: '14:00' }, { day: '2027-02-10', starts: '14:00', busy: 'class', until: '15:30' }], notes: [{ by: 'Rayan Haddad', body: 'Knows C well', at: '2026-12-05' }], files: { cv1: 'Amina Belkacem - Your CV.pdf' }, answers: { q1: 'never', q2: 'I want to build a weather station.', q3: ['cv1'] } },
      { id: 'ap2', person: 'u3', name: 'Sara Meziane', level: 'L1', status: 'sent', flagged: true, sent_at: '2026-12-05T09:02', answers: { q1: 'once' } },
      { id: 'ap3', person: 'u4', name: 'Walid Amrani', level: 'L2', status: 'accepted', sent_at: '2026-12-03T18:40', added_by: 'Test Admin', without_form: true }] },
  results_to_send: { id: 'w1', name: w.name, seats: 1, hold: true, may_send: true, applied: 3, first: { day: '2026-12-08', starts: '14:00', room: 'A103' }, emails: { waiting: 0, later: 0, sent: 0, failed: 0 }, messages: {},
    people: [{ id: 'ap3', name: 'Walid Amrani', status: 'accepted', level: 'L2', told: false }, { id: 'ap4', name: 'Lina Haddad', status: 'waiting', place: 1, told: false, own: { subject: 'Hello Lina', body: 'You are first.' } }] },
  send_results: { sent: 2, emails: { waiting: 2, later: 0, sent: 0, failed: 0 } }, hold_results: null, save_result_message: null, retry_result_emails: { waiting: 0, later: 0, sent: 0, failed: 0 },
  workshop_certificates: { id: 'w1', name: w.name, may_edit: true, may_create: true, may_confirm: true, teams: 2, may_withdraw: true, ends: '2026-12-13', made: '2026-12-13', sessions: [{ id: 's1', day: '2026-12-13' }], tasks: [{ id: 'k1', title: 'Blink', number: 1 }], signs: true, certificates: [['c1', 'to_confirm', 'attendee'], ['c2', 'held', 'attendee'], ['c3', 'confirmed', 'attendee'], ['c4', 'to_confirm', 'organiser']].map(([id, state, side], i) => ({ id, code: `W-2026-014${i}`, person: `u${i + 2}`, side, role: side, state, auto: true, changed: id === 'c3', made: '2026-12-13T17:00', profile_name: 'Sara Meziane', now: { name: 'Sara Meziane', about: w.name, month: '2026-12', role: side }, attendance: { s1: { status: 'present', time: '13:58' } } })) },
  add_team_certificates: 2, open_certificate: null, send_feedback: null, save_feedback: null, save_check_page: null, save_certificate_check: null,
  check_page_setup: { may_edit: true, workshop: { id: 'w1', name: w.name }, covered: ['Blink', 'A small project'], repo: 'https://github.com/wameedh/embedded-systems',
    whole: { covered: true, repo: true, text: 'Everyone builds one thing', hand_ins: true, repos: true, files: [{ file: 'ck1', name: 'README.pdf', mime: 'application/pdf', size: 40000 }], tasks: [] },
    tasks: [{ id: 't1', n: 1, title: 'Blink' }, { id: 't2', n: 2, title: 'Final project', project: true }],
    one: { id: 'c1', name: 'Sara Meziane', side: 'attendee', about: w.name, month: '2026-12', student_id: '202331207718', files: [],
      sent: [{ file: 'h1', name: 'main.c', size: 4000, task: 't2' }, { link: 'https://github.com/sara-mz/room-thermometer', task: 't2' }, { file: 'h2', name: 'blink.c', size: 900, task: 't1' }] } },
  my_certificates: [{ id: 'c1', code: 'W-2026-0142', workshop: 'w1', on: '2026-12-14', updated: '2026-12-15', now: { name: 'Sara Meziane', about: w.name, month: '2026-12', role: 'attendee' } }, { id: 'c2', code: 'W-2026-0088', new: true, workshop: 'w2', questions: [{ id: 'q1', kind: 'scale', label: { en: 'How was it?' }, required: true, settings: { from: 1, to: 5 } }, { id: 'q2', kind: 'paragraph', label: { en: 'What should we change?' }, required: false, settings: {} }], on: '2026-11-20', now: { name: 'Sara Meziane', about: 'Arduino first steps', month: '2026-11', role: 'attendee' } }],
  check_certificate: { code: 'W-2026-0142', name: 'Sara Meziane', student_id: '202331207718', about: w.name, month: '2026-12', role: 'attendee', plain: true, page: { covered: ['Blink', 'A small project'], repo: 'https://github.com/wameedh/embedded-systems', project: { text: 'A thermometer', files: [{ file: 'h1', name: 'main.c', size: 4000, theirs: true }] } } },
  all_certificates: { may_create: true, may_confirm: true, may_withdraw: true, president: 'Yacine Ouali', workshops: [{ id: 'w1', name: w.name, month: '2026-12', design: certDesign.id }], designs: [certDesign], fonts: [],
    certificates: [['c5', 'confirmed', null, 'special', 'placed second at the National Arduino Challenge'], ['c1', 'to_confirm', 'w1', 'attendee'], ['c3', 'confirmed', 'w1', 'attendee']].map(([id, state, workshop, role, line], i) => ({ id, code: `W-2026-015${i}`, person: `u${i + 2}`, side: 'attendee', role, state, workshop, may_edit: true, may_confirm: true, auto: !line, changed: id === 'c3', made: '2026-12-13T17:00', profile_name: 'Sara Meziane', now: { name: 'Sara Meziane', about: workshop ? w.name : line, month: '2026-12', role, line } })) },
  certificate_one: { may_edit: true, workshop: { id: 'w1', name: w.name, month: '2026-12' }, president: 'Yacine Ouali', usual: {}, designs: [certDesign], fonts: [], certificate: { id: 'c1', code: 'W-2026-0140', state: 'to_confirm', now: { name: 'Sara Meziane', about: w.name, month: '2026-12', role: 'attendee' } } },
  create_certificate: 'c5', save_certificate: null,
  decide_certificates: 1, add_certificate: null, withdraw_certificate: null, send_certificate_again: null,
  certificate_designs: { may_edit: true, standard_uses: 3, designs: [{ ...certDesign, used_by: [w.name] }], fonts: [{ id: 'cf1', family: 'Amiri', weight: 400, italic: false, by: 'Rania Saidi' }] },
  certificate_editor: { may_edit: true, workshop: { id: 'w1', name: w.name, month: '2026-12' }, longest: 'Abderrahmane Benmohamed-Bouzid El Mokrani', president: 'Yacine Ouali',
    fonts: [{ id: 'cf1', family: 'Amiri', weight: 400, italic: false, by: 'Rania Saidi' }],
    design: certDesign },
  workshop_people: { id: 'w1', name: w.name, may_edit: true, groups: [{ id: 'ga', name: 'A', room: 'A103', seats: 2, instructors: ['Rayan Haddad'] }, { id: 'gb', name: 'B', seats: 2 }],
    teams: [{ id: 'ta', grp: 'ga', people: 2, mentor: { id: 'u2', name: 'Amina Belkacem' } }],
    people: [{ id: 'ap3', person: 'u4', name: 'Walid Amrani', level: 'L2', grp: 'ga', grp_locked: true, team: 'ta' }, { id: 'ap4', person: 'u5', name: 'Lina Haddad', level: 'L1', class: '2' }] },
  my_code: 'W-0142.s3cret', my_notify_off: ['reminders'], set_notify: null, without_push: 2, register_device: null, forget_device: null, answer_reminder: null, my_reminder: { session: 's1', n: 2, name: 'Embedded Systems', slug: 'embedded-systems', today: '2026-12-07', day: '2026-12-08', starts: '14:00', room: 'A103', over: false, coming: null, note: null },
  door_workshops: [{ id: 'w1', name: w.name, day: '2026-12-07', starts: '09:00', room: 'A103', n: 1 }],
  workshop_door: { id: 'w1', name: w.name, may_edit: true, today: '2026-12-07', groups: [{ id: 'ga', name: 'A', room: 'A103', seats: 2 }, { id: 'gb', name: 'B', seats: 2 }],
    sessions: [{ id: 's1', title: 'First steps', day: '2026-12-07', starts: '09:00', ends: '18:00', room: 'A103' }, { id: 's2', day: '2026-12-15', starts: '14:00', ends: '16:00' }],
    people: [{ id: 'u4', name: 'Walid Amrani', username: 'walid.a', number: 'W-0151', accepted: true, grp: 'ga' }, { id: 'u5', name: 'Lina Haddad', number: 'W-0160', accepted: true }],
    attendance: [{ session: 's1', person: 'u4', status: 'present', at: '09:04', how: 'scan' }] },
  door_search: [{ id: 'u5', name: 'Lina Haddad', number: 'W-0160', status: 'accepted' }, { id: 'u3', name: 'Sara Meziane', username: 'sara.m', number: 'W-0099' }],
  check_in: [{ state: 'in', person: 'u5', name: 'Lina Haddad', at: '09:10' }], mark_attendance: null,
  place_people: null, shuffle_people: 1, save_workshop_team: 'tb', make_workshop_teams: 2, remove_workshop_teams: null,
  decide_applications: null, save_application_note: null, add_applicant: 'ap4',
  workshop_editor: { id: 'd1', name: 'Python for engineers', summary: 'From zero', default_room: 'A103', seats: 24, seats_public: false, closes: 'date', closes_at: '2026-12-09T23:59', published: false, can_edit: true,
    sessions: [{ id: 's1', day: '2026-12-08', starts: '14:00', ends: '16:00',
      body: [{ k: 'p', c: [{ t: 'All registers are in ' }, { t: 'the datasheet', href: 'https://example.test/tmp102.pdf' }] }, { k: 'code', t: 'uint8_t reg = 0x00;' }, { k: 'table', rows: [[[{ t: 'Pin' }], [{ t: 'Use' }]], [[{ t: 'PB8' }], []]] }, { k: 'picture', file: 'f1', name: 'The board' }],
      files: [{ file: 'f2', pages: 31, name: 'slides.pdf', mime: 'application/pdf', size: 4200000 }, { link: 'https://github.com/wameedh/i2c', name: 'wameedh/i2c' }] }],
    limits: { pictures: 10000000, videos: 100000000 }, groups: [], questions: [], filled: { basics: true, sessions: true, seats: true, feedback: true },
    feedback: { on: true, everyone: false, people: ['u2'], may_edit: true, questions: [{ id: 'q1', kind: 'scale', label: { en: 'How was it?' }, required: true, settings: { from: 1, to: 5 } }, { id: 'q2', kind: 'paragraph', label: { en: 'What should we change?' }, required: false, settings: {} }] } },
  feedback_candidates: { sessions: 3, people: [{ id: 'u2', name: 'Amina Belkacem', came: 3 }, { id: 'u3', name: 'Karim Ait Ali', came: 1, absent: 2 }] }, save_feedback_questions: ['q1', 'q2'],
  all_feedback: { people: { u2: 'Amina Belkacem', u3: 'Karim Ait Ali' }, files: {}, workshops: [{ id: 'w1', name: w.name, everyone: true, month: '2026-12', questions: [{ id: 'q1', kind: 'scale', label: { en: 'How was it?' }, required: true, settings: { from: 1, to: 5 } }, { id: 'q2', kind: 'paragraph', label: { en: 'What should we change?' }, required: false, settings: {} }], asked: ['u2', 'u3'], answers: [{ person: 'u2', sent: '2026-12-13', answers: { q1: 4, q2: 'More time on the lab boards.' } }] }] },
  workshop_tickets: [{ part: 'artwork', people: [{ id: 'u2', name: 'Amina Belkacem', title: 'Media team' }], sent: [] }], known_rooms: ['A103', 'B201'],
  media_home: { to_review: 1, hidden: 1, tags: 0, folders: [{ id: 'f1', name: card.name }, { id: 'f2', name: empty.name, parent: 'f1' }], albums: [album] },
  media_folders: { edits: true, folders: [card] }, save_folder: 'f3',
  media_all: tiles, my_pictures: [{ album: 'a1', kind: 'workshop', name: w.name, n: 1, first: '2026-12-06', last: '2026-12-06', items: tiles.slice(0, 2) }], media_hidden: [{ album: 'a1', name: w.name, n: 1, items: tiles.slice(2) }], media_names: [], media_search: [],
  media_album: { ...album, edits: true, to_review: 1, hidden: 1, days: [{ id: 's1', n: 1, day: '2026-12-06' }], items: tiles },
  'media_album f1': { ...album, id: 'f1', kind: 'folder', name: card.name, edits: true, to_review: 1, hidden: 1, days: [], items: tiles, folder: { ...card, path: [{ id: 'f1', name: card.name }], description: 'Every company that opened its doors.', inside: [empty], people: [{ id: 'u2', name: 'Amina Belkacem', tagged: true }] } },
  'media_album f2': { ...album, id: 'f2', kind: 'folder', name: empty.name, pictures: 0, videos: 0, strip: [], edits: true, days: [], items: [], folder: { ...empty, path: [{ id: 'f1', name: card.name }, { id: 'f2', name: empty.name }], inside: [], people: [] } },
  media_places: { albums: [album], sessions: [], days: [] },
  media_review: { album: 'a1', name: w.name, kind: 'workshop', session: 's1', n: 1, items: [{ id: 'p1', kind: 'picture', name: 'IMG_1.jpg', by: 'Amina Belkacem', at: '2026-12-06 18:20', size: 2400000, shared_with: 'everyone', people: [] }] },
  media_item: { id: 'p1', kind: 'picture', name: 'IMG_1.jpg', by: 'Amina Belkacem', at: '2026-12-06 18:20', size: 2400000, shared_with: 'everyone', people: [], album: 'a1', album_kind: 'workshop', album_name: w.name, runs: true, edits: true, comments: [] },
  media_upload_form: { albums: [{ ...album, days: [], sessions: [] }], team: [{ id: 'u1', name: 'Test Admin' }], names: ['Amir T.'] },
  sees_components: true, components_who_save: null,
  public_components: { edits: true, categories: [{ id: 'c1', name: 'Microcontrollers' }, { id: 'c2', name: 'Sensors' }],
    components: [{ id: 'i1', name: 'Arduino Uno', category: 'c1', n: 15, own_name: 'Arduino Uno' }, { id: 'i2', name: 'Ultrasonic sensor', category: 'c2', n: 1, own_name: 'Ultrasonic sensor', hidden: true },
      { id: 'x1', name: 'Raspberry Pi 4', category: 'c1', note: 'For projects that need Linux' }] },
  logistics_inventory: { edits: true, out: 1, categories: [{ id: 'c1', code: 'MCU', name: 'Microcontrollers' }, { id: 'c2', code: 'SEN', name: 'Sensors' }],
    items: [{ id: 'i1', code: 'MCU-001', name: 'Arduino Uno', category: 'c1', description: 'ATmega328P board', total: 15, lent: 3, photo: 'f1', photo_name: 'uno.jpg', who: [{ loan: 'l1', borrower: 'b1', name: 'Team Volt', n: 3, purpose: 'Hack It 2027', since: '2026-12-07' }] },
      { id: 'i2', code: 'SEN-001', name: 'Ultrasonic sensor', category: 'c2', total: 1, lent: 0, who: [] }] },
  item_history: [{ kind: 'written_off', n: 1, note: 'Burnt at the open day', by: 'Test Admin', on: '2026-12-06' }, { kind: 'added', n: 16, on: '2026-10-08' }],
  logistics_loans: { edits: true, pardons: true, loans: [loan, { ...loan, id: 'l2', borrower: 'b2', name: 'Ilyes Hamdi', purpose: null, back_by: null, since: '2026-12-05', items: [{ item: 'i2', code: 'SEN-001', name: 'Ultrasonic sensor', n: 1 }] }] },
  loans_history: [{ ...back, kind: 'corrected', move: null, on: '2026-12-03', of: '2026-12-02', items: [{ item: 'i2', name: 'Ultrasonic sensor', n: 1 }] }, back, { ...back, kind: 'lent', move: null, on: '2026-11-07', loan: 'l1' }], loan_purposes: [{ id: 'w1', name: w.name }],
  borrower_page: { id: 'b1', name: 'Team Volt', account: false, grouped: true, members: [{ name: 'Samir Hadj', phone: '0555 12 34 56', lead: true }, { person: 'u2', name: 'Amina Belkacem' }], loans: [loan],
    closed: [{ id: 'l0', purpose: 'Line follower', since: '2026-11-20' }], back: [back] },
  borrowers_find: [{ person: 'u2', name: 'Amina Belkacem', username: 'amina', level: 'L3' }, { borrower: 'b1', name: 'Team Volt', members: [{ name: 'Samir Hadj', lead: true }] }, { source: 'team', id: 't9', name: 'Team Ampere', event: 'Hack It 2027', members: [] }],
  loan_lend: { loan: 'l3', borrower: 'b1' }, loan_take_back: { loan: 'l1', borrower: 'b1' }, loan_pardon: { loan: 'l1', borrower: 'b1' }, loan_correct: { loan: 'l0', borrower: 'b1' }, borrower_link: 'b1', my_loans: { held: true, loans: [{ ...loan, team: 'Team Volt' }] },
  item_remove: null, item_write_off: null, item_category_remove: null, item_category_merge: null, component_save: null, component_add: null, component_remove: null, loan_undo: null, borrower_group_save: null, loan_remind: { batch: 'b1', sent: 1 },
  item_save: { id: 'i1' }, item_add_to: { id: 'i2' }, item_category_save: { id: 'c1' },
  upload_limits: {}, audience_subjects: { questions: [], titles: [{ id: 't2', name: 'Media team', builtin: 'media_team' }], people: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina.bk' }], workshops: [{ id: 'w1', name: 'Embedded Systems' }] }, audience_count: { see: 12, apply: 12 }, handover: { year: 2027, on_day: '2027-07-01', titles: [{ title: 't1', name: 'President', builtin: 'president', all_powers: true, now: [{ id: 'u2', full_name: 'Amina Belkacem' }] }] },
  papers_book: { edit: true, limited: false, papers: [
    { id: 'k1', title: 'Let 3 guests into IGEE', followed: true, recipient: 'The head of security', day: '2026-12-04', status: 'waiting', parts: [{ kind: 'link', label: 'The form', value: 'example.test/form' }], scans: [{ id: 's1', name: 'page 1.jpg', mime: 'image/jpeg' }, { id: 's2', name: 'plan.pdf', mime: 'application/pdf' }], by: 'Amina Belkacem', title_name: 'Secretary', title_builtin: 'secretary', updates: [{ by: 'Amina Belkacem', on: '2026-12-04', at: '10:20', body: 'Handed in' }, { by: 'Amina Belkacem', on: '2026-12-06', at: '09:05', status: 'waiting' }] },
    { id: 'k2', title: 'Material we asked for', followed: false, day: '2026-10-04', by: 'Amina Belkacem' },
    { id: 'k3', title: 'Hall for the open day', followed: true, day: '2025-11-10', status: 'accepted', updates: [{ by: 'Test Admin', on: '2025-11-12', at: '10:00', status: 'accepted', body: 'Until 18:00', scans: [{ id: 's3', name: 'answer.jpg', mime: 'image/jpeg' }] }] }] },
  save_paper: 'k1', update_paper: null,
  timetables_book: { edit: true, odd_from: '2026-08-29', groups: [{ level: 'L1', edit: true, people: 40, sessions: [] },
    { level: 'L3', group: '1', edit: true, people: 23, changed: '2026-10-04', sessions: [{ id: 't1', day: 1, from: '08:00', to: '09:30', subject: 'Signals', kind: 'tutorial', room: 'A12', weeks: 'every' }, { id: 't2', day: 2, from: '09:40', to: '12:50', subject: 'Microcontrollers', kind: 'lab', room: 'Lab 2', weeks: 'odd' }] },
    { level: 'L3', group: '2', edit: true, people: 0, sessions: [] }, { level: 'M1', group: 'automation', edit: true, people: 9, changed: '2026-10-05', sessions: [{ id: 't3', day: 3, from: '13:00', to: '14:30', subject: 'Maths 3', weeks: 'every' }] }],
    periods: [{ id: 'y1', name: 'Winter holidays', from: '2026-12-18', to: '2027-01-02', kind: 'none' }, { id: 'y2', name: 'Ramadan', from: '2027-02-08', to: '2027-03-09', kind: 'mark', about: true, level: 'L3' }] },
  save_timetable_session: 't9', delete_timetable_session: null, copy_timetable: null, save_year_period: 'y9', delete_year_period: null, set_week_odd: null,
  save_level_groups: null, timetable_editors_of: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina' }, { id: 'u3', name: 'Rayan Haddad', level: true }], set_timetable_editors: null,
  group_subjects: [{ level: 'L2', group: '1', sessions: [{ id: 't8', day: 1, from: '13:00', to: '14:30', subject: 'Electromagnetism', kind: 'lecture', weeks: 'every' }] }], take_out_subject: 's9', add_subjects: null, undo_own_subject: null,
  schedule_week: { week: '2026-12-05', level: 'L3', group: '2', edit: true, known: true, periods: [],
    out: [{ id: 's1', subject: 'Circuits' }], added: [{ id: 's2', level: 'L2', group: '1', subject: 'Maths 2', kind: 'lecture' }],
    pieces: [{ day: 2, from: '08:00', to: '09:30', state: 'class', subject: 'Maths 2', kind: 'lecture', level: 'L2', group: '1' }, { day: 1, from: '08:00', to: '09:30', state: 'class', subject: 'Signals', kind: 'lecture', room: 'Amphi B' },
      { day: 3, from: '15:00', to: '17:00', state: 'away', label: 'Driving lessons', own: 'o1', every: true }],
    times: [{ id: 'o1', day: 3, from: '15:00', to: '17:00', kind: 'away', every: true, label: 'Driving lessons' }] },
  save_own_time: 'o9', delete_own_time: null,
  who_is_busy: [{ person: 'u2', state: 'free' }, { person: 'u3', state: 'class', subject: 'Signals', kind: 'tutorial', room: 'A12', until: '12:30' }, { person: 'u4', state: 'away' }, { person: 'u5', state: 'unknown' }],
  my_inbox: { unread: 2, older: true, notes: [{ id: 'n1', kind: 'result', read: false, day: '2026-12-07', time: '09:12', data: { workshop: 'w1', title: 'You are accepted to Embedded Systems', body: [{ t: 'Session 1 is Tue 8 Dec.' }], by_name: 'Lina Kaci' } },
    { id: 'n2', kind: 'message', read: false, day: '2026-12-06', time: '18:00', data: { tone: 'warning', title: 'You missed 3 sessions', body: [{ t: 'One more', b: true }], by_name: 'Nour Hamidi' } },
    { id: 'n3', kind: 'workshop_ticket', read: true, day: '2026-12-05', time: '11:00', data: { workshop: 'd1', workshop_name: 'PCB design', part: 'artwork', by_name: 'Nour Hamidi' } },
    { id: 'n4', kind: 'star_given', read: true, day: '2026-11-20', time: '11:00', data: { count: 2, by_name: 'Nour Hamidi' } }, { id: 'n6', kind: 'tagged', read: true, day: '2026-11-20', time: '10:00', data: { album: 'a1', name: 'Embedded Systems', pictures: 3, videos: 1 } }, { id: 'n5', kind: 'from_later', read: true, day: '2025-11-20', time: '11:00', data: {} }] },
  inbox_unread: 2, read_note: 1,
  tasks_list: { club: 2, parts: [{ workshop: 'd1', name: 'PCB design', part: 'artwork', by: { id: 'u2', name: 'Amina Belkacem' }, day: '2026-12-05', time: '11:00' }], mine: [ticket], opened: [{ ...ticket, id: 'k2', title: 'Room A103 on Tuesday', status: 'done', done: '2026-12-02', to: [{ id: 'u2', name: 'Amina Belkacem' }], by: { id: 'u1', name: 'Test Admin' }, new: 0 }] },
  members_page: { teams: [{ id: 'board', builtin: 'board', name: 'Board', people: [{ id: 'u1', title: 'President', builtin: 'president' }, { id: 'u2', title: 'Head of media', builtin: 'head_of_media' }, { id: 'u3', title: 'Board member', builtin: 'board_member' }, { id: 'u4', title: 'Board member', builtin: 'board_member' }] },
    { id: 'tm1', builtin: 'media', name: 'Media', people: [{ id: 'u2', title: 'Head of media', builtin: 'head_of_media' }] }, { id: 'tm2', name: 'Robots', people: [] }],
    people: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina', title: 'Head of media', builtin: 'head_of_media', level: 'L3', skills: 'Photography, KiCad' }, { id: 'u3', name: 'Karim Bouzid', title: 'Board member', builtin: 'board_member' },
      { id: 'u4', name: 'Sara Meziane', title: 'Board member', builtin: 'board_member', skills: 'KiCad' }, { id: 'u1', name: 'Test Admin', title: 'President', builtin: 'president', level: 'L3' }] },
  club_calendar: { today: '2026-12-07', last: '2027-01-31', items: [
    { kind: 'session', id: 's1', day: '2026-12-08', time: '14:00', name: w.name, workshop: 'w1', slug: 'embedded-systems', number: 1, place: 'A103', mine: true },
    { kind: 'meeting', id: 'mt1', day: '2026-12-09', time: '18:00', title: 'Board meeting', place: 'Club room', mine: true },
    { kind: 'task', id: 'k1', day: '2026-12-10', time: '23:59', title: 'Photos of session 1 to Media', to: [{ id: 'u2', name: 'Amina Belkacem' }] },
    { kind: 'period', id: 'yp1', day: '2026-12-19', ends_day: '2027-01-03', title: 'Winter holidays', mine: true }] },
  news_page: { edits: true, limits: { pictures: 52428800, videos: 2147483648 }, posts: [
    { id: 'nw1', title: 'Roboko 2026: first place', day: '2026-12-07', body: [{ k: 'p', c: [{ t: 'Nour finished in 41.2 s.' }] }], picture: 'f1', see: 'anyone' },
    { id: 'nw2', title: 'Embedded Systems opens Sunday', day: '2026-12-04', body: [{ k: 'ul', items: [[{ t: 'Day 1: GPIO' }]] }, { k: 'picture', file: 'f2' }], see: 'members' },
    { id: 'nw3', title: 'New 3D printer', day: '2026-12-01', see: 'anyone' }, { id: 'nw4', title: 'KiCad workshop', day: '2026-11-28', see: 'anyone' }, { id: 'nw5', title: 'The year’s plan', day: '2026-11-20', see: 'anyone' },
    { id: 'nw6', title: 'Welcome day', day: '2025-10-05', see: 'anyone' }] }, save_news: null,
  achievements_home: { edits: true, limits: { pictures: 52428800, videos: 2147483648 }, results: [
    { id: 'ac1', event: 'Roboko 2026', result: '1st place', day: '2026-11-21', cover: { item: 'p1', kind: 'picture' }, project: 'Line follower Nour', names: ['Amina Belkacem', 'Lina Haddad'] },
    { id: 'ac2', event: 'ART 2025', result: 'Best design award', day: '2025-05-10', names: [] }, { id: 'ac3', event: 'ART 2026', draft: true, names: [] }],
    works: [{ id: 'mw1', event: 'A 3-phase inverter', work: 'bachelor', day: '2026-01-01', cover: { item: 'p1', kind: 'picture' }, names: ['Amina Belkacem'] }, { id: 'mw2', event: 'Glucose logger', work: 'Summer school', draft: true, names: ['Amina Belkacem', 'Lina Haddad'] }] },
  achievement_page: { id: 'ac1', event: 'Roboko 2026', result: '1st place', day: '2026-11-21', location: 'ENP Algiers', strong: '38 teams from 14 universities.', about: 'Held every November.', edits: true, project: 'Line follower Nour', repository: 'https://github.com/wameedh/nour', names: ['Amina Belkacem', 'Lina Haddad'],
    covers: [{ item: 'p1', kind: 'picture', by: 'Rania Saidi' }, { item: 'p2', kind: 'video', seconds: 48, album: 'Roboko 2026' }], moments: [{ item: 'p1', kind: 'picture', caption: 'The second lap' }, { file: 'f1', kind: 'picture' }], files: [{ file: 'f2', name: 'Schematic.pdf', mime: 'application/pdf', size: 2400000 }],
    parts: [{ kind: 'text', title: 'The story', body: [{ k: 'p', c: [{ t: 'We built Nour in five weeks.' }] }] }, { kind: 'fact', label: 'Prize', value: '120 000 DA' }], team: [{ id: 'u2', name: 'Amina Belkacem', part: 'Captain' }, { name: 'Lina Haddad' }],
    others: [{ id: 'ac1', result: '1st place', year: 2026 }, { id: 'ac4', result: '3rd place', year: 2025 }], audience: null, asked: { task: 'k1', on: '2026-12-05', mine: true } },
  achievement_media_choices: { albums: [{ id: 'a1', name: 'Roboko 2026' }], items: [{ id: 'p1', kind: 'picture', album: 'a1', rating: 'A' }, { id: 'p2', kind: 'video', seconds: 48, album: 'a1', rating: 'C' }] }, save_achievement: null, show_member_work: null, order_member_works: null, ask_achievement_pictures: null,
  projects_home: { edits: true, all: true, waiting: 1, projects: [
    { id: 'pj1', name: 'Smart greenhouse', about: 'Water the garden', mentor: { id: 'u1', name: 'Test Admin' }, looking: 'embedded C and mechanics', places: 6, left: 3, show_team: true, people: 1, mine: true },
    { id: 'pj2', name: 'Nour 2', about: 'A line follower', mentor: { id: 'u2', name: 'Amina Belkacem' }, looking: 'firmware', places: 2, left: 1, show_team: true, people: 1 },
    { id: 'pj3', name: 'Club 3D printer', hidden_on: '2026-12-01', people: 0 }] },
  project_page: { id: 'pj2', name: 'Nour 2', mentor: { id: 'u2', name: 'Amina Belkacem' }, looking: 'firmware, PCB design', places: 2, left: 1, show_team: true, people: 1, edits: true, can_ask: true,
    objective: [{ k: 'p', c: [{ t: 'A faster line follower' }] }], team: [{ id: 'u3', name: 'Sara Meziane', part: 'Firmware' }] },
  project_requests: [{ id: 'pr1', person: { id: 'u3', name: 'Sara Meziane' }, project: 'pj1', project_name: 'Smart greenhouse', part: 'Embedded C', why: 'I built a soil sensor.', status: 'waiting', on: '2026-12-06' },
    { id: 'pr2', person: { id: 'u4', name: 'Anis Ferhat' }, project: 'pj1', project_name: 'Smart greenhouse', status: 'refused', on: '2026-12-05', by: 'Test Admin', by_me: true }],
  project_space: { id: 'pj1', name: 'Smart greenhouse', now: '2026-12-07T10:00', mentor: { id: 'u1', name: 'Test Admin' }, runs: true, started: '2026-11-02', left: 3, waiting: 1, limits: { pictures: 25000000, videos: 100000000 },
    objective: [{ k: 'p', c: [{ t: 'Water the garden' }] }], parts: [], team: [{ id: 'u3', name: 'Sara Meziane', part: 'Firmware' }],
    tasks: [{ id: 'pt1', title: 'Wire the soil sensor', state: 'handed', due: '2026-12-13T23:59', at: '2026-12-06T19:00', to: [{ id: 'u3', name: 'Sara Meziane' }] }] },
  project_task_page: { id: 'pt1', project: 'pj1', name: 'Smart greenhouse', title: 'Wire the soil sensor', state: 'handed', now: '2026-12-07T10:00', runs: true, due: '2026-12-13T23:59', at: '2026-12-06T19:00', to: [{ id: 'u3', name: 'Sara Meziane' }],
    body: [{ k: 'p', c: [{ t: 'Read it every minute' }] }], work: { note: 'Dry 3100', by: 'Sara Meziane' }, limits: { pictures: 25000000, videos: 100000000 } },
  change_project_work: {}, hand_in_project_task: {}, check_project_task: null, save_project_task: 'pt2', project_mate: null, project_mate_off: null, leave_project: null,
  save_project: null, set_project: null, delete_project: null, ask_project: null, withdraw_project_request: null, answer_project_request: null,
  meetings_list: { call: true, upcoming: [{ id: 'mt1', title: 'Board meeting', day: '2026-12-14', time: '18:00', place: 'Club room', invited: 2 }],
    history: [{ id: 'mt2', title: 'Media team', day: '2026-12-03', time: '13:00', place: 'B12', invited: 2, reported: true, report_by: 'Amina Belkacem', names: ['Amina Belkacem'], words: 'pictures' }] },
  meeting_page: { id: 'mt1', title: 'Board meeting', day: '2026-12-07', time: '09:00', place: 'Club room', invited: 2, runs: true, mine: true, seen_by: 'invited', begun: true, called_by: { id: 'u1', name: 'Test Admin' },
    to: [{ title: 't1', name: 'Media team', builtin: 'media_team', people: 1 }, { id: 'u2', name: 'Amina Belkacem' }], people: [{ id: 'u2', name: 'Amina Belkacem', came: true }, { id: 'u3', name: 'Rayan Haddad' }],
    programme: [{ k: 'ol', items: [[{ t: 'Budget' }]] }], added: [{ id: 'ad1', by: { id: 'u2', name: 'Amina Belkacem' }, body: [{ k: 'p', c: [{ t: 'The bus' }] }], files: [{ id: 'f1', name: 'bus.pdf', mime: 'application/pdf', size: 180000 }], mine: true },
      { id: 'ad2', by: { id: 'u3', name: 'Rayan Haddad' }, question: { id: 'ad2', kind: 'choice', label: { en: 'Which day?' }, settings: { choices: [{ value: 'c1', en: 'Saturday' }, { value: 'c2', en: 'Sunday' }] } },
        my: 'c1', answers: [{ name: 'Amina Belkacem', answer: 'c1' }] }] },
  meeting_titles: [{ id: 't1', name: 'Media team', builtin: 'media_team', people: ['u2'] }], save_meeting: 'mt1', delete_meeting: null,
  workshops_to_give_in: [{ id: 'w1', name: 'Embedded Systems' }],
  club_tickets: [ticket, { ...ticket, id: 'k3', title: 'Chairs for the open day', new: 0 }],
  tickets_about: [{ id: 'k1', title: 'Pictures for Roboko' }],
  task_page: { ...ticket, body: 'The podium and the team.', said: [{ k: 'p', c: [{ t: 'The podium and ' }, { t: 'the team.', b: true }] }], parts: [{ id: 'p1', kind: 'checklist', label: 'Shot list', items: [{ text: 'The podium', on: false }, { text: 'The team', on: true }] }, { id: 'p2', kind: 'link', url: 'https://example.test/x' }],
    about: { kind: 'workshop', id: 'w1', name: w.name }, shown: true, opened_on: '2026-12-06', on: true, runs: true, follows: true, may_take: true, taken: [], people: [{ id: 'u2', name: 'Amina Belkacem' }], offers: [],
    entries: [{ id: 'e1', kind: 'reply', by: { id: 'u2', name: 'Amina Belkacem' }, body: 'No rush.', day: '2026-12-06', time: '10:12' }] },
  save_task: 'k9', task_seen: null, delete_task: null, save_ticket_rules: null,
  ticket_targets: { person: true, titles: [{ id: 't1', name: 'Media team', builtin: 'media_team', people: 8 }, { id: 't2', name: 'Robotics lead', people: 1, only: 'Amina Belkacem' }] },
  ticket_rules: { edit: true, titles: [{ id: 't1', name: 'Media team', builtin: 'media_team', people: 8 }, { id: 't2', name: 'Robotics lead', people: 1 }], targets: ['t1'], rules: [{ target: 't1' }, { opener: 't1' }] },
  schedule_people: { titles: [{ id: 't1', name: 'Media team', builtin: 'media_team', people: ['u2', 'u3', 'u4', 'u5'] }, { id: 't2', name: 'Robotics lead', people: ['u2', 'u3'] }],
    people: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina.bk' }, { id: 'u3', name: 'Omar Benali' }, { id: 'u4', name: 'Lina Saadi' }, { id: 'u5', name: 'Sara Meziane' }] },
  busy_times: { busy: [{ person: 'u3', day: '2026-12-08', from: '09:40', to: '11:10', state: 'class', subject: 'Signals', kind: 'tutorial', room: 'A12' }, { person: 'u4', day: '2026-12-09', from: '08:00', to: '20:00', state: 'away' }], unknown: ['u5'], exams: [] },
  contacts_book: { limited: false, titles: [{ id: 't1', name: 'Media team', builtin: 'media_team' }], groups: [{ id: 'g1', name: 'Sponsoring', builtin: 'sponsoring', read: true, write: true, own: true }, { id: 'g2', name: 'Speakers', builtin: 'speakers', read: true, write: false }],
    entries: [{ id: 'c1', kind: 'person', name: 'Samir Haddad', edit: true, shared: [{id:'u3',name:'Rayan Haddad',title:'Media team',builtin:'media_team'}], role: 'partnerships', organisation: 'c2', organisation_name: 'Brandt', phone: '0661234567', email: 'samir@example.test', added_by: 'Amina Belkacem', added_on: '2026-12-07', groups: ['g1','g2'], notes: [{ id:'n2', mine:true, by:'Test Admin', on:'2026-12-06', body:'Call him' },{ id:'n1', by: 'Amina Belkacem', on: '2026-12-07', body: 'Wants a visit first' }] },
      { id: 'c2', kind: 'organisation', edit: true, name: 'Brandt', added_on: '2026-12-01', groups: ['g1'], years: [{ year: 2025, what: '40 000 DA' }] }],
    manage: { groups: [{ id: 'g1', name: 'Sponsoring', builtin: 'sponsoring', write_all: false, read: ['t2'], write: ['t2'] }], titles: [{ id: 't2', name: 'Robotics lead' }] } },
  profiles: { full_name: 'Test Admin', username: 'test.admin', phone: null, photo: null },
};
// A workshop's tasks, their hand-ins and the learning space.
{
  const nour = { id: 'u3', name: 'Nour Hamidi' }, team = { id: 'm4', n: 4, grp: 'A', job: 'The alert system', mentor: nour };
  const of = { workshop: 'w1', name: w.name, now: '2026-12-07T10:00' }, body = [{ k: 'p', c: [{ t: 'Print the temperature once a second.' }] }];
  const files = [{ file: 'f1', name: 'main.c', mime: 'text/x-csrc', size: 2000 }, { link: 'https://github.com/wameedh/embedded-systems', name: 'wameedh/embedded-systems' }];
  const line = { id: 'k5', n: 1, title: 'Read the TMP102', session: 's1', due: '2026-12-12T23:59', state: 'open' };
  const mine = { id: 'k6', title: 'Pick a buzzer', team, state: 'open', due: '2026-12-18T23:59' };
  const s1 = { id: 's1', n: 1, title: 'First steps', day: '2026-12-06', starts: '14:00', begun: true }, s2 = { id: 's2', n: 2, day: '2026-12-15', starts: '14:00', room: 'B201' };
  const work = { files, note: 'Works at 100 kHz.' }, page = { ...line, ...of, session_n: 1, body, files, may: true, draft: work };
  const task = { ...line, scope: 'all', counts: true, may_edit: true, of: 24, handed: 9, to_check: 2, done: 7, body, files };
  const nobody = { id: 'u5', name: 'Sara Meziane' };
  Object.assign(ANSWERS, {
    learning_space: { id: 'w1', name: w.name, slug: w.slug, now: of.now, repo: files[1].link, team, mentors: [{ ...team, to_check: 2 }], sessions: [s1, s2], tasks: [line, { ...mine, for_team: true }] },
    learning_session: { ...s1, ...of, body, files, tasks: [line] },
    workshop_task_page: page, change_work: page, hand_in: { ...page, state: 'handed', may: false, at: of.now, draft: null, work },
    team_page: { ...team, workshop: 'w1', body, files, people: [nobody, { id: 'u2', name: 'Amina Belkacem' }], tasks: [mine] },
    my_people: { ...of, team, body, files, tasks: [{ ...mine, of: 2, handed: 1, to_check: 1, may_edit: true }],
      people: [{ ...nobody, tasks: 2, did: 1, missed: [1] }, { id: 'u2', name: 'Amina Belkacem', tasks: 2, did: 2, signed_at: '2026-12-06T18:20', signed_by: 'Nour Hamidi' }] },
    person_work: { workshop: 'w1', name: w.name, id: 'u5', person: 'Sara Meziane', team, tasks_n: 2, did: 1, missed: [1], tasks: [{ ...line, state: 'handed', at: '2026-12-06T21:05', who: 'u5' }, { ...mine, who: 'u5' }] },
    workshop_tasks: { id: 'w1', name: w.name, now: of.now, may_all: true, groups: [{ id: 'g1', name: 'A' }], teams: [team], sessions: [s1, s2], people: [nobody, nour], tasks: [task, { ...mine, scope: 'teams', to: ['m4'], by: 'Nour Hamidi', may_edit: true, of: 1 }] },
    task_hand_ins: { ...line, ...of, may_edit: true, of: 3, handed: 2, to_check: 1, done: 1, list: [{ who: 'u5', name: 'Sara Meziane', people: ['u5'], state: 'handed', at: '2026-12-06T21:05' },
      { who: 'u2', name: 'Amina Belkacem', people: ['u2'], state: 'done', at: '2026-12-05T20:00' }, { who: 'u3', name: 'Nour Hamidi', people: ['u3'], state: 'open' }] },
    hand_in_page: { ...line, state: 'handed', at: '2026-12-06T21:05', workshop: 'w1', name: w.name, who: 'u5', person: 'Sara Meziane', people: ['u5'], work },
    save_workshop_task: 'k9', order_tasks: null, close_task: null, reopen_task: null, check_work: null, sign_off: null, save_team_job: null,
  });
}
const SESSION = { access_token: 'sample', refresh_token: 'sample', expires_at: new Date(2026, 11, 7, 11, 0, 0).getTime() / 1000, user: { id: 'u1', email: 'test@example.test' } };
const PLACES = ['workshops', 'w/embedded-systems', 'w/before-the-answers', 'club', 'inbox', 'inbox/n1', 'inbox/n3', 'me', 'me/tickets', 'tasks', 'tasks/club', 'tasks/k1', 'meetings', 'meetings/mt1', 'projects', 'projects/pj2', 'projects/requests', 'projects/pj1/space', 'projects/pj1/tasks/pt1', 'projects/mine', 'people/tickets', 'people/inactive', 'people/badges', 'people/recap', 'me/badges', 'me/year/2025', 'me/pictures', 'me/pictures/p1', 'me/certificates', 'me/certificates/c1', 'me/certificates/c2', 'verify', 'verify/W-2026-0142', 'me/card', 'me/edit', 'settings', 'manage', 'people', 'people/u2', 'u/u2',
  'workshop-management', 'workshop-management/archive', 'workshop-management/d1', 'workshop-management/w1/manage', 'workshop-management/w1/applications', 'workshop-management/w1/certificates', 'workshop-management/w1/certificates/c1/name', 'workshop-management/w1/certificates/c1/edit', 'workshop-management/w1/certificates/c1/check-page', 'workshop-management/w1/results', 'workshop-management/w1/groups', 'certificates', 'certificates/designs', 'certificates/feedback', 'certificates/c5/edit', 'certificates/c5/name', 'certificates/c5/check-page', 'certificates/cd1', 'media', 'media/all', 'media/hidden', 'media/review', 'media/upload', 'media/folders', 'media/f1', 'media/f2',
  'media/a1', 'media/picture/p1', 'audit-log', 'contacts', 'contacts/c1', 'contacts/c2', 'secretary', 'secretary/k2', 'secretary/k3', 'timetables', 'timetables/l1', 'timetables/l1-all', 'timetables/l3', 'timetables/l3-1', 'timetables/l3-2', 'timetables/year', 'timetables/free', 'me/schedule', 'logistics', 'logistics/i1', 'logistics/categories', 'logistics/loans', 'logistics/file', 'w/embedded-systems/learn', 'w/embedded-systems/learn/session/s1', 'w/embedded-systems/learn/task/k5', 'w/embedded-systems/learn/team/m4', 'w/embedded-systems/learn/my-team/m4', 'w/embedded-systems/learn/person/u5', 'w/embedded-systems/learn/task/k6/hand-ins', 'w/embedded-systems/learn/task/k6/hand-ins/u5', 'workshop-management/w1/tasks', 'workshop-management/w1/tasks/k5', 'logistics/components', 'club/components', 'club/components/manage', 'club/boards', 'club/achievements', 'club/achievements/ac1', 'club/members-projects', 'club/members', 'club/news', 'club/calendar', 'club/about', 'club/guide', 'club/guide/when', 'club/guide/videos', 'logistics/borrower/b1', 'me/loans', 'search', 'search?q=stm32&when=past&open=1', 'terms', 'club/alumni', 'delete-account', 'nowhere/at-all'];

// The addresses that open another page on purpose. Any other that does fails the test: signed
// out by mistake, every address shows Workshops and nothing looks wrong.
// Inbox on PC shows the list and a note side by side, the first one from the start: its address
// stays /inbox, and one's address opens that one.
const MOVES = { 'pc projects/mine': '/projects/pj1/space', 'phone projects/mine': '/projects/pj1/space', 'pc w/before-the-answers': '/w/embedded-systems', 'phone w/before-the-answers': '/w/embedded-systems', 'pc manage': '/workshops', 'pc media': '/media/a1', 'pc inbox/n1': '/inbox', 'pc inbox/n3': '/inbox' };

// The pages whose second column is always there, each with its reason. Any other side column needs
// a button that closes it.
const FIXED = [
  [/^\/(media|timetables)(\/|$)/, 'the albums or the groups are the narrow list, the page itself is beside it'],
  [/^\/w\/[^/]+(\/learn(\/.*)?)?$/, 'a workshop, and its learning space: what is read is beside the trace'],
  [/^\/me\/pictures\/./, 'a picture and what is known of it'],
  [/^\/projects/, 'the hub is the narrow list, the projects or the requests are beside it'],
  [/^\/club/, 'the tab is the narrow list, what was chosen is beside it'],
  [/^\/inbox/, 'one note is always open beside the list'],
  [/^\/me\/certificates/, 'one certificate is always open beside the list'],
  [/^\/workshop-management\/[^/]+\/certificates$/, 'one person is always open beside the list; the button goes back to the first'],
  [/^\/(workshop-management\/[^/]+\/)?certificates\/.+/, 'an editor: the certificate and its fields'],
  [/^\/workshop-management\/[^/]+(\/(manage|results))?$/, 'an editor and its preview; the results and their message'],
];
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2' };
const root = resolve(site);
const server = createServer((q, r) => {
  const p = join(root, decodeURIComponent(new URL(q.url, 'http://x').pathname));
  const f = p.startsWith(root) && existsSync(p) && extname(p) ? p : join(root, 'index.html');
  r.writeHead(200, { 'content-type': TYPES[extname(f)] ?? 'application/octet-stream', 'cache-control': 'max-age=3600' });
  r.end(readFileSync(f));
}).listen(0, '127.0.0.1');
await new Promise((r) => server.once('listening', r));
const base = `http://127.0.0.1:${server.address().port}/`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// What changes a ticket answers with the ticket as it is now.
for (const f of ['meeting_add', 'meeting_take_off', 'meeting_report', 'meeting_shown_to', 'meeting_ask', 'meeting_answer']) ANSWERS[f] = ANSWERS.meeting_page;
for (const f of ['task_do', 'task_status', 'task_tick', 'task_reply', 'task_add_people']) ANSWERS[f] = ANSWERS.task_page;
const PAGE = `(() => { const A = ${JSON.stringify(ANSWERS)}; const at = new Date(2026, 11, 7, 10, 0, 0).getTime(); const D = Date;
  // Apply asks for the profile's required answers first (P0.13): one address has them all, the other none.
  if (location.pathname === '/w/embedded-systems') { A.profile_answers = [{ question: 'q2', value: 'L3', unlocked: false }]; A.profiles = { ...A.profiles, phone: '+213661085217' }; }
  class F extends D { constructor(...a) { a.length ? super(...a) : super(at); } static now() { return at; } } window.Date = F;
  let n = 1; Math.random = () => (n = (n * 16807) % 2147483647) / 2147483647; crypto.randomUUID = () => 'id-' + n++;
  window.WebSocket = class { addEventListener() {} send() {} close() {} };
  localStorage.clear(); localStorage.setItem('wameedh.session', ${JSON.stringify(JSON.stringify(SESSION))});
  localStorage.setItem('wameedh.lang', 'en'); localStorage.setItem('wameedh.agreed', 'yes');
  window.__asked = []; window.__unknown = []; window.__busy = 0; window.__last = performance.now(); const real = window.fetch;
  // A short pause of the app (the next picture after a rating) has to be over too.
  const later = window.setTimeout, never = window.clearTimeout, soon = new Set(); const over = (id) => { if (soon.delete(id)) { window.__busy--; window.__last = performance.now(); } };
  window.setTimeout = (f, ms = 0, ...a) => { const id = later(() => { try { typeof f === 'function' ? f(...a) : eval(f); } finally { over(id); } }, ms); if (ms >= 100 && ms <= 1000) { soon.add(id); window.__busy++; } return id; };
  window.clearTimeout = (id) => { over(id); never(id); };
  window.fetch = async (r, i) => { const url = new URL(r.url ?? r, location.origin).href; if (url.startsWith(location.origin) && !url.includes('/api/')) return real(r, i);
    window.__busy++; try { let body = i?.body ?? ''; if (r instanceof Request && r.method !== 'GET') body = await r.clone().text();
    const u = new URL(url); __asked.push((r.method ?? i?.method ?? 'GET') + ' ' + u.pathname + u.search + ' ' + String(body).slice(0, 2000));
    let key = u.pathname.split('/').pop(); const one = String(body).match(/"(f\\d)"/)?.[1]; if (one && key + ' ' + one in A) key += ' ' + one; const known = key in A; if (!known && !u.pathname.startsWith('/api/')) __unknown.push(key); await null;
    const said = (t, status) => Object.defineProperty(new Response(t, { status, headers: { 'content-type': 'application/json' } }), 'url', { value: url });
    if (u.pathname.startsWith('/api/')) return said('{}', 503);
    return said(JSON.stringify(u.search.includes('username%2Cphone') ? [A.profiles] : known ? A[key] : u.pathname.includes('/rpc/') ? null : []), 200); }
    finally { window.__busy--; window.__last = performance.now(); } };
  // A link out of the app (the club's website) isn't followed: the test opens nothing of anyone's.
  window.addEventListener('click', (e) => { const l = e.target.closest?.('a[href]'); if (l && l.origin !== location.origin) { e.preventDefault(); __asked.push('LINK ' + l.href); } }, true);
  window.__things = () => [...document.querySelectorAll('#app button, #app a, #app input, #app select, #app textarea, #app summary, #app [role=button], #app [role=tab], #app [role=option], #app [role=menuitem], #app [tabindex="0"]')]
    .filter((e) => { const b = e.getBoundingClientRect(); return b.width && b.height && !e.disabled && getComputedStyle(e).visibility !== 'hidden' && !(e.type === 'file')
      // What lies under a profile opened over the page can't be reached.
      && !e.closest('[inert]')
      // Of a calendar's hundred years, the first, the chosen one and the next are enough.
      && !(e.matches('.dt-year:not(.dt-day-on)') && e.previousElementSibling && !e.previousElementSibling.matches('.dt-day-on')); });
  // A name that opens a profile: the page under it has to be the same once Back took it away.
  window.__under = () => [...document.querySelectorAll('.pc-main > :not(.over-page), #app > :not(.over-page):not(.pc-shell)')].map((e) => e.innerText).join(' ');
  window.__over = () => { const o = [...document.querySelectorAll('.over-page')].find((e) => !e.hidden); return !!o?.innerText.trim(); };
  window.__press = (k) => { const e = __things()[k]; if (!e) return false; const t = e.tagName; window.__named = e.matches('.name-link') && !__over() ? { under: __under() } : null;
    if ((t === 'INPUT' && !['checkbox', 'radio', 'button'].includes(e.type)) || t === 'TEXTAREA') { e.focus(); const p = t === 'INPUT' ? HTMLInputElement : HTMLTextAreaElement;
      Object.getOwnPropertyDescriptor(p.prototype, 'value').set.call(e, e.type === 'date' ? '2026-12-20' : e.type === 'time' ? '15:30' : e.type === 'number' ? '12' : 'amina');
      e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); } else { e.focus(); e.click(); } return true; };
  // A side panel is known by its place, not by its button, so one built without a button is found
  // too (abdallah, 30 Dec): a tall column at the end of the page, there from the start or opened
  // by a press while the page beside it stayed (its title is the same).
  window.__main = () => document.querySelector('.pc-main') ?? document.querySelector('#app');
  window.__title = () => __main()?.querySelector('h1')?.innerText ?? '';
  window.__panel = () => { const m = __main(); if (!m || document.querySelector('dialog[open]')) return null; const b = m.getBoundingClientRect(), rtl = document.dir === 'rtl' || document.documentElement.dir === 'rtl';
    return [...m.querySelectorAll('section, aside, article, div')].find((e) => { const r = e.getBoundingClientRect();
      return r.width >= 240 && r.width <= b.width * 0.72 && r.height >= innerHeight * 0.6 && Math.abs(rtl ? r.left - b.left : r.right - b.right) < 6 && !e.querySelector('.inspector-empty') && !e.closest('.inspector-empty') && e.innerText.trim(); }) ?? null; };
  window.__closes = () => [...(__panel()?.querySelectorAll('.panel-close button') ?? [])].some((e) => e.getBoundingClientRect().width);
  // A form being written closes with its own Cancel, and an empty click leaves it: what was typed stays.
  window.__cancels = () => [...(__panel()?.querySelectorAll('button') ?? [])].some((e) => e.innerText.trim() === 'Cancel' && e.getBoundingClientRect().width);
  // An empty box is known by its label, its placeholder, the icon in it, or its column's heading.
  window.__blank = () => [...document.querySelectorAll('#app input, #app textarea')].filter((e) => { const r = e.getBoundingClientRect();
    if (['checkbox', 'radio', 'button', 'file', 'range', 'color', 'hidden', 'date', 'time'].includes(e.type) || !r.width || !r.height || getComputedStyle(e).opacity === '0' || e.value || e.placeholder || e.closest('.field-box')?.querySelector('svg')) return false;
    const named = [...(e.labels ?? []), ...(e.getAttribute('aria-labelledby') ?? '').split(' ').map((i) => i && document.getElementById(i)).filter(Boolean), e.closest('table')?.querySelector('thead tr')?.children[e.closest('td')?.cellIndex]].filter(Boolean);
    return !named.some((l) => { const b = l.getBoundingClientRect(); return b.width > 2 && b.height > 2 && l.innerText.trim(); }); }).map((e) => e.getAttribute('aria-label') || e.labels?.[0]?.textContent.trim() || e.type);
  // The member card turns over when it is held, not when it is tapped, and a tap turns it back.
  window.__hold = async () => { const card = document.querySelector('article.card .card-qr')?.closest('.card'); if (!card) return null;
    const wait = (ms) => new Promise((r) => setTimeout(r, ms)), back = () => card.classList.contains('card-back');
    // What is under the finger now: turned over, the front and its number are gone from the page.
    const point = (type) => { const on = card.querySelector('.card-number') ?? card, b = on.getBoundingClientRect();
      on.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1, clientX: b.x + 5, clientY: b.y + 5 })); return on; };
    const press = async (ms) => { point('pointerdown'); await wait(ms); point('pointerup').click(); await wait(60); return back(); };
    if (await press(80)) return 'a tap turned it over';
    if (!await press(700)) return 'holding it did nothing';
    if (await press(80)) return 'a tap did not turn it back';
    return 'ok'; };
  window.__emptyClick = () => { if (document.querySelector('dialog[open], .menu')) return false;
    const main = __main(), side = __panel(); const b = main.getBoundingClientRect();
    for (let y = b.bottom - 12; y > b.top + 8; y -= 24) for (let x = b.left + 12; x < b.right - 8; x += 24) { const e = document.elementFromPoint(x, y);
      if (e && main.contains(e) && !side?.contains(e) && !e.closest('a, button, input, select, textarea, label, summary, nav, aside, header, .inspector, [role=row], [role=button], [role=option], [contenteditable], [tabindex]')) { e.click(); return true; } }
    return false; };
  // A real click opens these; one made by a script isn't allowed to.
  Object.defineProperty(navigator, 'share', { value: async (d) => { __asked.push('SHARE ' + JSON.stringify(d)); } });
  Object.defineProperty(navigator, 'clipboard', { value: { writeText: async (t) => { __asked.push('COPY ' + t); } } });
  window.open = (u) => { __asked.push('OPEN ' + u); return null; };
  const s = document.createElement('style'); s.textContent = '*,*::before,*::after{animation:none!important;transition:none!important}';
  document.addEventListener('DOMContentLoaded', () => document.head.append(s)); })()`;
// Written in a string: one it can't read would leave every page without its helpers, and every
// step waiting for them until GitHub stops it (31 Dec).
new Function(PAGE);

const ANDROID = `(() => { const ua = navigator.userAgent + ' Android 16';
  Object.defineProperty(navigator, 'userAgent', { get: () => ua });
  let pressed = { note: 'n1', session: 's1', answer: 'yes' };
  window.__TAURI_INTERNALS__ = { invoke: async (what) => { __asked.push('APP ' + what);
    if (what === 'plugin:notification|is_permission_granted') return true;
    if (what === 'plugin:notes|address') return { address: 'the-address-of-this-phone' };
    if (what === 'plugin:notes|pressed') { const p = pressed; pressed = {}; return p; }
    return null; } }; })()`;

const steps = {}, queue = [], seen = new Set();
const FIELDS = ['html', 'at', 'asked', 'panics', 'reached'];
const plain = (v) => JSON.stringify(v)?.replace(/127\.0\.0\.1(:|%3A)\d+/g, 'here');
const differs = (key) => FIELDS.filter((f) => plain(earlier[key][f]) !== plain(steps[key]?.[f]));
const earlier = like && JSON.parse(readFileSync(like, 'utf8'));
if (earlier) queue.push(...Object.keys(earlier).reverse().filter((k) => !only || only.includes(k.split(' ')[1])));
// An address that isn't among PLACES can be asked for too.
const first = (only ?? PLACES).flatMap((p) => [`pc ${p}`, `phone ${p}`]);
if (!earlier) queue.push(...[...first].reverse());
let spread = !!earlier, left = 0;
// Once every address is open: their buttons, the same list in every part, one share taken here.
const spreadOut = () => { spread = true; const buttons = [];
  for (const key of first) { const s = steps[key]; const same = `${key.split(' ')[0]} ${s.at} ${s.html}`;
    if (s.calm && !seen.has(same)) { seen.add(same); if (deep > 0) buttons.push(...s.things.map((_, i) => `${key} ${i}`)); } }
  queue.unshift(...buttons.filter((_, i) => i % shares === share - 1).reverse()); };
let working = 0;
// A long walk stopped in the middle goes on from its last hundred: <walk.json>.part.
const part = `${out}.part`, doing = new Set();
if (!earlier && existsSync(part)) {
  const was = JSON.parse(readFileSync(part, 'utf8'));
  Object.assign(steps, was.steps); was.seen.forEach((k) => seen.add(k)); spread = was.spread;
  queue.length = 0; queue.push(...was.queue);
  process.stderr.write(`going on from ${Object.keys(steps).length} steps\n`);
}
const save = () => { if (!earlier) writeFileSync(part, JSON.stringify({ steps, spread, seen: [...seen], queue: [...queue, ...doing] })); };
const edges = few || Math.max(1, cpus().length - 2);
const again = new Set(), wrong = {};
const FROZEN = 30000;
async function browser(k, tries = 3) {
  const profile = mkdtempSync(join(tmpdir(), 'wam-walk-'));
  const edge = spawn(process.platform === 'win32' ? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe' : 'microsoft-edge', ['--headless=new', '--disable-gpu', '--hide-scrollbars',
    `--remote-debugging-port=0`, `--user-data-dir=${profile}`, '--no-first-run',
    // GitHub's machine lives for this test only, and opens nothing but our own pages.
    ...(process.platform === 'win32' ? [] : ['--no-sandbox', '--disable-dev-shm-usage']), 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  let words = ''; edge.stderr.on('data', (d) => { if (words.length < 4000) words += d; }); edge.on('error', (e) => { words += e; });
  let target;
  for (let i = 0; i < 150 && !target; i++) { await sleep(200); try { const port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]; target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page'); } catch {} }
  if (!target && tries > 1) { edge.kill(); return browser(k, tries - 1); }
  if (!target) throw new Error(`Edge did not start: ${words}`);
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r, { once: true }));
  let id = 0; const waiting = new Map(); let panics = [];
  ws.addEventListener('message', (e) => { const m = JSON.parse(e.data);
    if (m.method === 'Runtime.exceptionThrown') panics.push(String(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text).split('\n')[0]);
    if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') panics.push(String(m.params.args[0]?.value).split('\n')[0].replace(/[\w\\/.-]+\.rs:\d+:\d+/g, '(code)'));
    waiting.get(m.id)?.(m.result ?? {}); waiting.delete(m.id); });
  // A page in an endless loop never answers: it is named, and its browser replaced.
  const send = (method, params = {}) => new Promise((r, no) => {
    const mine = ++id, late = setTimeout(() => { waiting.delete(mine); no(new Error('frozen')); }, FROZEN);
    waiting.set(mine, (v) => { clearTimeout(late); r(v); }); ws.send(JSON.stringify({ id: mine, method, params })); });
  const ask = async (expression) => (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.value;
  const close = async () => { ws.close(); edge.kill(); await sleep(400); try { rmSync(profile, { recursive: true, force: true }); } catch {} };
  await send('Page.enable'); await send('Runtime.enable');
  await send('Page.addScriptToEvaluateOnNewDocument', { source: PAGE });
  if (android) await send('Page.addScriptToEvaluateOnNewDocument', { source: ANDROID });
  const settled = async () => { let was, same = 0;
    for (let i = 0; i < 400 && same < 4; i++) { await sleep(40);
      const now = await ask(`(document.querySelector('#app') && !document.querySelector('.launch, .reveal-flash') && document.fonts.status === 'loaded' && window.__busy === 0 && performance.now() - window.__last > 120) ? document.querySelector('#app').outerHTML + location.pathname : ''`);
      same = now && now === was ? same + 1 : 0; was = now; }
    return same >= 4; };
  for (;;) {
    const key = queue.pop();
    if (!key) { if (!working) { if (spread) break; spreadOut(); continue; } await sleep(100); continue; }
    if (Object.keys(steps).length >= most && !earlier && !again.has(key)) { queue.push(key); left = queue.length; break; }
    working++; doing.add(key);
    const [view, place, ...presses] = key.split(' ');
    const phone = view === 'phone';
    try {
    await send('Emulation.setDeviceMetricsOverride', { width: phone ? 393 : 1440, height: phone ? 852 : 900, deviceScaleFactor: 1, mobile: false });
    panics = [];
    await send('Page.navigate', { url: base + place });
    let calm = await settled(), reached = true;
    let before = null;
    for (const [i, p] of presses.entries()) { if (!phone && !earlier && i === presses.length - 1) before = await ask(`({ title: __title(), panel: !!__panel() })`); reached = reached && !!(await ask(`__press(${+p})`)); calm = await settled() && calm; }
    const now = await ask(`({ html: document.querySelector('#app')?.outerHTML, at: location.pathname, asked: __asked, unknown: __unknown, arrows: __things().flatMap((e, i) => e.matches('.row-button:not([aria-current])') && e.lastElementChild?.matches('svg.icon-flip') ? [i] : []), things: __things().map((e) => (e.getAttribute('aria-label') || e.innerText || e.type || '').trim().slice(0, 40)) })`) ?? {};
    // A page of two columns stays as high as the window, each column scrolling by itself:
    // tried with something long in it.
    if (!phone && !earlier && !presses.length) now.grows = await ask(`[...document.querySelectorAll('.ls-split, .md, .titles')].some((e) => { const f = document.createElement('div'); f.style.cssText = 'flex:none;height:3000px'; e.lastElementChild?.append(f); const tall = e.getBoundingClientRect().height > innerHeight + 1; f.remove(); return tall; })`);
    now.blank = await ask('__blank()');
    // A sheet opened on a time and then on its date kept "Start time", without the month or the
    // arrows (31 Dec: the title was drawn once).
    now.noMonth = await ask(`[...document.querySelectorAll('dialog[open]')].some((d) => d.querySelector('.dt-grid') && !(d.querySelector('.dt-word') && d.querySelector('.dt-nav')))`);
    if (!presses.length && !earlier) now.hold = await ask('__hold()');
    const named = presses.length && !earlier && calm && await ask('!!window.__named');
    // A side panel that a press opened has a button to close it, and a click on empty space beside
    // it closes it, on every page (abdallah, 16, 24 and 29 Dec). Tried once what the page is has
    // been kept: the next step opens its address again.
    const opened = presses.length ? before?.title && !before.panel && await ask(`!!__panel() && __title() === ${JSON.stringify(before.title)}`)
      : !phone && !earlier && await ask(`!!__panel()`);
    if (opened && calm) {
      now.side = await ask(`__panel().className || __panel().tagName`); const closes = await ask(`__closes()`), form = !closes && await ask(`__cancels()`); now.noButton = !closes && !form;
      if (!form && await ask('__emptyClick()')) { await settled(); now.stays = await ask(`!!__panel()`); } }
    // A name opens its profile over the page, and Back only takes it away (abdallah, 29 Dec).
    if (named) { now.named = 'ok';
      if (!await ask('__over()')) now.named = 'nothing opened';
      else { await ask('history.back()'); await settled();
        if (await ask('__over()')) now.named = 'Back left the profile open';
        else if (!await ask('__named.under === __under()')) now.named = 'the page under it changed'; } }
    // Reads that start together may leave in either order.
    now.asked = now.asked?.map((q) => q.replace(/127\.0\.0\.1(:|%3A)\d+/g, 'here')).sort();
    steps[key] = { calm, reached, panics, ...now };
    // What an address keeps after its "?" (Search's words and filters) stays there and is asked.
    if (!presses.length && place.includes('?')) { const kept = place.slice(place.indexOf('?')), at = await ask('location.search'), words = new URLSearchParams(kept).get('q');
      if (at !== kept || !now.asked?.some((q) => q.includes(words))) panics.push(`the address kept ${at}, not ${kept}`); }
    if (panics.length) wrong[key] = panics;
    const same = `${view} ${now.at} ${now.html}`;
    if (!earlier && calm && presses.length && !again.has(key) && !seen.has(same) && presses.length < deep) {
      seen.add(same);
      // Breadth first: what is nearest to an address goes first.
      queue.unshift(...now.things.map((_, i) => `${key} ${i}`).reverse());
    }
    if (Object.keys(steps).length % 100 === 0) { process.stderr.write(`${Object.keys(steps).length} steps\n`); doing.delete(key); save(); }
    } catch (e) {
      if (e.message !== 'frozen') throw e;
      steps[key] = { calm: false, reached: true, frozen: true, panics: [] };
      process.stderr.write(`frozen: ${key}\n`);
      working--; doing.delete(key);
      await close();
      return browser(k);
    }
    working--; doing.delete(key);
  }
  await close();
}
const walk = (n) => Promise.all(Array.from({ length: n }, (_, k) => browser(k)));
await walk(edges);
for (let turn = 0; !earlier && turn < 2; turn++) {
  const off = Object.keys(steps).filter((k) => !steps[k].calm || !steps[k].reached);
  if (!off.length) break;
  console.log(`${off.length} not settled or without their button: taken again`);
  off.forEach((k) => again.add(k)); queue.length = 0; queue.push(...off);
  await walk(Math.min(off.length, 2));
}
const earlierSteps = Object.keys(steps).length;
for (let again = 0; earlier && again < 3; again++) {
  const off = Object.keys(steps).filter((k) => differs(k).length);
  writeFileSync(out, JSON.stringify(steps));
  // Most of them: a word or a button changed everywhere, not a busy PC.
  if (!off.length || off.length > earlierSteps / 3) break;
  console.log(`${off.length} differ: taken again`);
  queue.push(...off.reverse());
  await walk(Math.min(off.length, Math.ceil(edges / 2)));
}
server.close();
if (existsSync(part)) rmSync(part);
writeFileSync(out, JSON.stringify(steps));
const all = Object.entries(steps);
console.log(`${all.length} steps, ${new Set(all.map(([, s]) => s.html)).size} different pages, ${all.filter(([, s]) => !s.calm).length} not settled, ${all.filter(([, s]) => s.panics.length).length} with an error in the console`);
if (left) console.log(`${left} buttons not pressed: --most ${most} came first`);
if (!earlier) {
  const list = (what, of) => { if (of.length) { console.log(`\n${what}: ${of.length}`); of.forEach((l) => console.log(`  ${l}`)); process.exitCode = 1; } };
  const errors = new Map();
  for (const [key, said] of Object.entries(wrong)) for (const e of new Set(said)) errors.set(e, [...(errors.get(e) ?? []), key]);
  list('Errors in the console', [...errors].map(([e, keys]) => `${e}  <- ${keys.length} times, first ${keys[0]}`));
  list('An address opened another page', first.filter((k) => steps[k] && steps[k].at !== (MOVES[k] ?? `/${k.split(' ')[1].split('?')[0]}`)).map((k) => `${k} -> ${steps[k].at}`));
  if (!all.some(([, s]) => s.asked?.length)) list('The server was never asked anything', ['is the app signed in, and built with WAMEEDH_SUPABASE_URL?']);
  if (android) { const asked = all.flatMap(([, s]) => s.asked ?? []);
    const needs = { 'the address given to the server': (q) => /register_device .*"the-address-of-this-phone"/.test(q) && /"kind":"android"/.test(q),
      'the pressed answer sent': (q) => /answer_reminder .*"s1"/.test(q) && /"coming":true/.test(q) };
    list('The Android app misses', Object.entries(needs).filter(([, of]) => !asked.some(of)).map(([n]) => n)); }
  list('The page froze (an endless loop)', all.filter(([, s]) => s.frozen).map(([k]) => k));
  list('Never settled', all.filter(([, s]) => !s.calm && !s.frozen).map(([k]) => k));
  // Every answer came, and the page still says it loads.
  list('Loads for ever', all.filter(([, s]) => s.calm && /aria-busy="true"/.test(s.html ?? '')).map(([k]) => k));
  list('Its columns push the page past the window', all.filter(([, s]) => s.grows).map(([k]) => k));
  if (!earlier) { const by = new Map(); for (const [k, s] of all) for (const b of s.blank ?? []) by.set(`${s.at}: ${b}`, k); list('An empty box with nothing that says what it is', [...by].map(([b, k]) => `${b}  <- ${k}`)); }
  const sides = (of) => { const by = new Map(); for (const [k, s] of all) if (of(s)) { const page = `${k.split(' ')[1]}: ${s.side}`; by.set(page, [...(by.get(page) ?? []), k]); } return [...by].map(([p, ks]) => `${p}  <- ${ks.length} times, first ${ks[0]}`); };
  // On these the column at the side is half of the page itself, not something opened over it.
  const fixed = (s) => FIXED.some(([at]) => at.test(s.at));
  list('A side panel without a button to close it', sides((s) => s.noButton && !fixed(s)));
  list('A click on empty space leaves the side panel open', sides((s) => s.stays && !fixed(s)));
  console.log(`${all.filter(([, s]) => s.side).length} side panels tried`);
  const held = all.filter(([, s]) => s.hold);
  list('The member card held', held.filter(([, s]) => s.hold !== 'ok').map(([k, s]) => `${k}: ${s.hold}`));
  console.log(`${held.length} times the member card was held`);
  // An arrow at the end of a row says it opens something (abdallah's rule 6: Me's "Workshops
  // attended" and the titles beside People opened nothing, and no test said so).
  const still = new Map();
  for (const [key, s] of all) { const last = key.split(' ').pop(), on = steps[key.slice(0, -last.length - 1)];
    if (key.split(' ').length > 2 && s.calm && s.reached && on?.calm && on.arrows?.includes(+last) && s.at === on.at && s.html === on.html && s.asked?.length === on.asked?.length) still.set(`${s.at}: ${on.things[+last]}`, key); }
  list('A row with an arrow does nothing', [...still].map(([what, key]) => `${what}  <- ${key}`));
  // Two addresses that show the same page beside the list: the one chosen isn't drawn (1 Jan, Club
  // on PC always showed About). `/club` alone opens on its first page.
  const beside = new Map(), twins = [];
  for (const [key, s] of all) { const m = /^pc (club\/.+?)$/.exec(key), at = s.html?.indexOf('class="pj-content"') ?? -1;
    if (!m || m[1].includes(' ') || at < 0) continue;
    const page = s.html.slice(at, s.html.indexOf('</section></div>', at));
    if (beside.has(page)) twins.push(`${beside.get(page)} and ${m[1]}`); else beside.set(page, m[1]); }
  list('Two addresses show the same page', twins);
  const names = all.filter(([, s]) => s.named);
  list('A name that opens a profile', names.filter(([, s]) => s.named !== 'ok').map(([k, s]) => `${k}: ${s.named}`));
  console.log(`${names.length} names opened`);
  list('A calendar without its month or its arrows', all.filter(([, s]) => s.noMonth).map(([k]) => k));
  list('A button that was there is gone', all.filter(([, s]) => s.calm && !s.reached).map(([k]) => k));
  list('No sample answer for (add it to ANSWERS)', [...new Set(all.flatMap(([, s]) => s.unknown ?? []))]);
}
if (earlier) {
  let bad = 0;
  for (const key of Object.keys(steps)) {
    const off = differs(key);
    if (off.length) { bad++; if (bad <= 40) console.log(`${key}: ${off.join(', ')} differ`); }
  }
  console.log(`${all.length} steps compared, ${bad} different`);
  process.exitCode = bad ? 1 : 0;
}

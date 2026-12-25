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
// It fails (exit code 1) when a page has an error in the console, doesn't settle, loses a button
// it had, or asks the server something ANSWERS has no sample for; each is listed. Pages that
// don't settle or lose a button are taken again on a quiet machine first; an error counts even
// if it comes once.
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
const [share, shares] = (opt('--part') ?? '1/1').split('/').map(Number);
const [site, out] = args;

const w = { id: 'w1', name: 'Embedded Systems', slug: 'embedded-systems', summary: 'Program an STM32', description: 'Four evenings on one board.',
  room: 'A103', seats: 24, closes: 'date', closes_at: '2026-12-09T23:59', first_day: '2026-12-08', last_day: '2026-12-15', today: '2026-12-07',
  sessions: [{ day: '2026-12-08', starts: '14:00', title: 'First steps' }, { day: '2026-12-15', starts: '14:00', room: 'B201' }], status: 'open' };
const tiles = [{ id: 'p1', kind: 'picture', session: 's1', album: 'a1', by: 'Amina Belkacem', size: 2400000, rating: 'love' },
  { id: 'p2', kind: 'video', seconds: 75, session: 's1', album: 'a1' }, { id: 'p3', kind: 'picture', album: 'a1', hidden: true }];
const album = { id: 'a1', kind: 'workshop', name: 'Embedded Systems', day: '2026-12-06', pictures: 2, videos: 1, sessions: 1, strip: tiles };
const card = { id: 'f1', name: 'Visits to companies', folders: 1, pictures: 2, videos: 1, strip: tiles };
const empty = { id: 'f2', name: 'Condor, Mar 2026', folders: 0, pictures: 0, videos: 0, strip: [] };
const amina = { id: 'u2', full_name: 'Amina Belkacem', username: 'amina.bk', titles: [{ name: 'Media team', builtin: 'media_team' }], level: 'L3', since: '2025-10-01', email: 'amina@example.test', photo: false };
const name = (en) => ({ en, fr: en, ar: en });
const ANSWERS = {
  my_powers: { app_admin: true, asked: true, powers: {} },
  my_card: { member: true, card: 'W-0142', since: '2025-10-01', titles: [{ name: 'Media team', builtin: 'media_team' }] },
  my_tickets: [], my_application: null,
  people_list: [amina, { id: 'u3', full_name: 'Rayan Haddad', titles: [], since: '2026-01-04', closed: true }],
  find_people: [{ id: 'u2', name: 'Amina Belkacem', username: 'amina.bk' }],
  person_card: { titles: [{ name: 'Media team', builtin: 'media_team', since: '2026-10-01' }], powers: [{ key: 'workshops', view: true, edit: false }] },
  person_page: { ...amina, account_since: '2025-10-01', phone: '+213550000000' },
  public_profile: { ...amina, contacts: [], admin_view: true, stars: ['2026-11-02'] },
  standing_of: { may: true }, account_closing: { may: true }, person_log: [], person_stars: [],
  power_groups: [{ key: 'workshops', sort: 10, name: name('Workshops') }],
  powers: [{ key: 'workshops', sort: 10, per_event: true, grp: 'workshops', name: name('Workshops') }],
  powers_list: [], grant_right_list: [], audit_entries: [], past_boards: [{ start_year: 2025, people: [] }], no_posts_list: [],
  titles_overview: [{ id: 't1', name: 'President', builtin: 'president', on_board: true, all_powers: true, protected: true, holders: 1, holder: 'Amina Belkacem' }, { id: 't2', name: 'Robotics lead', holders: 0, powers: [{ key: 'workshops', view: true, edit: true }] }],
  titles_to_give: [{ id: 't2', name: 'Robotics lead', allowed: true, powers: [] }],
  profile_questions: [{ id: 'q1', key: 'phone', kind: 'phone', label: name('Phone'), required: true, locks: false }, { id: 'q2', key: 'level', kind: 'dropdown', label: name('Level'), options: [{ value: 'L3', ...name('L3') }], required: true, locks: true }],
  profile_questions_admin: { questions: [{ key: 'level', kind: 'dropdown', label: name('Level'), options: [{ value: 'L3', ...name('L3') }], required: true, locks: true, seen_by: 'everyone', fills_applications: true, answered: 4 }], fields: [] },
  workshops_all: [w, { ...w, id: 'w2', name: 'Git and the terminal', slug: 'git', status: 'over', sessions: [] }],
  workshops_week: { first: '2026-12-05', today: '2026-12-07', items: [{ id: 'w1', workshop: 'w1', name: w.name, slug: w.slug, day: '2026-12-08', starts: '14:00', ends: '16:00', room: 'A103', status: 'open', session: 1 }] },
  workshops_month: { month: '2026-12-01', first: '2026-11-28', last: '2027-01-01', today: '2026-12-07', items: [] },
  workshop_page: w, search_workshops: [{ id: 'w1', name: w.name, slug: w.slug, first: '2026-12-08', last: '2026-12-15', room: 'A103', past: false }],
  manage_today: { today: '2026-12-07', coming: [{ workshop: 'w1', name: w.name, day: '2026-12-08', starts: '14:00', open: true, applied: 3 }], drafts: [], tickets: [] },
  workshop_management: { can_create: true, drafts: [{ id: 'd1', name: 'Python for engineers', missing: ['artwork'], can_send: true }],
    published: [{ id: 'w1', name: w.name, next: '2026-12-08', starts: '14:00', applied: 3, can_archive: true }], archive: [{ id: 'w2', name: 'Git and the terminal', done: true, last: '2026-10-02', can_archive: true }] },
  workshop_editor: { id: 'd1', name: 'Python for engineers', summary: 'From zero', default_room: 'A103', seats: 24, seats_public: false, closes: 'date', closes_at: '2026-12-09T23:59', published: false, can_edit: true,
    sessions: [{ id: 's1', day: '2026-12-08', starts: '14:00', ends: '16:00' }], groups: [], questions: [], filled: { basics: true, sessions: true, seats: true } },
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
  logistics_inventory: { edits: true, out: 1, categories: [{ id: 'c1', code: 'MCU', name: 'Microcontrollers' }, { id: 'c2', code: 'SEN', name: 'Sensors' }],
    items: [{ id: 'i1', code: 'MCU-001', name: 'Arduino Uno', category: 'c1', description: 'ATmega328P board', total: 15, lent: 3, photo: 'f1', photo_name: 'uno.jpg', who: [{ loan: 'l1', name: 'Team Volt', n: 3, purpose: 'Hack It 2027', since: '2026-12-07' }] },
      { id: 'i2', code: 'SEN-001', name: 'Ultrasonic sensor', category: 'c2', total: 1, lent: 0, who: [] }] },
  item_history: [{ kind: 'written_off', n: 1, note: 'Burnt at the open day', by: 'Test Admin', on: '2026-12-06' }, { kind: 'added', n: 16, on: '2026-10-08' }],
  item_save: { id: 'i1' }, item_add_to: { id: 'i2' }, item_category_save: { id: 'c1' },
  upload_limits: {}, audience_subjects: [], audience_count: 12, handover: { year: 2027, on_day: '2027-07-01', titles: [{ title: 't1', name: 'President', builtin: 'president', all_powers: true, now: [{ id: 'u2', full_name: 'Amina Belkacem' }] }] },
  papers_book: { edit: true, limited: false, papers: [
    { id: 'k1', title: 'Let 3 guests into IGEE', followed: true, recipient: 'The head of security', day: '2026-12-04', status: 'waiting', parts: [{ kind: 'link', label: 'The form', value: 'example.test/form' }], scans: [{ id: 's1', name: 'page 1.jpg', mime: 'image/jpeg' }, { id: 's2', name: 'plan.pdf', mime: 'application/pdf' }], by: 'Amina Belkacem', title_name: 'Secretary', title_builtin: 'secretary', updates: [{ by: 'Amina Belkacem', on: '2026-12-04', at: '10:20', body: 'Handed in' }, { by: 'Amina Belkacem', on: '2026-12-06', at: '09:05', status: 'waiting' }] },
    { id: 'k2', title: 'Material we asked for', followed: false, day: '2026-10-04', by: 'Amina Belkacem' },
    { id: 'k3', title: 'Hall for the open day', followed: true, day: '2025-11-10', status: 'accepted', updates: [{ by: 'Test Admin', on: '2025-11-12', at: '10:00', status: 'accepted', body: 'Until 18:00', scans: [{ id: 's3', name: 'answer.jpg', mime: 'image/jpeg' }] }] }] },
  save_paper: 'k1', update_paper: null,
  timetables_book: { edit: true, odd_from: '2026-08-29', groups: [
    { level: 'L3', group: '1', changed: '2026-10-04', sessions: [{ id: 't1', day: 1, from: '08:00', to: '09:30', subject: 'Signals', kind: 'tutorial', room: 'A12', weeks: 'every' }, { id: 't2', day: 2, from: '09:40', to: '12:50', subject: 'Microcontrollers', kind: 'lab', room: 'Lab 2', weeks: 'odd' }] },
    { level: 'L3', group: '2', sessions: [] }, { level: 'M1', group: 'automation', changed: '2026-10-05', sessions: [{ id: 't3', day: 3, from: '13:00', to: '14:30', subject: 'Maths 3', weeks: 'every' }] }],
    periods: [{ id: 'y1', name: 'Winter holidays', from: '2026-12-18', to: '2027-01-02', kind: 'none' }, { id: 'y2', name: 'Ramadan', from: '2027-02-08', to: '2027-03-09', kind: 'mark', about: true, level: 'L3' }] },
  save_timetable_session: 't9', delete_timetable_session: null, copy_timetable: null, save_year_period: 'y9', delete_year_period: null, set_week_odd: null,
  contacts_book: { limited: false, titles: [{ id: 't1', name: 'Media team', builtin: 'media_team' }], groups: [{ id: 'g1', name: 'Sponsoring', builtin: 'sponsoring', read: true, write: true, own: true }, { id: 'g2', name: 'Speakers', builtin: 'speakers', read: true, write: false }],
    entries: [{ id: 'c1', kind: 'person', name: 'Samir Haddad', edit: true, shared: [{id:'u3',name:'Rayan Haddad',title:'Media team',builtin:'media_team'}], role: 'partnerships', organisation: 'c2', organisation_name: 'Brandt', phone: '0661234567', email: 'samir@example.test', added_by: 'Amina Belkacem', added_on: '2026-12-07', groups: ['g1','g2'], notes: [{ id:'n2', mine:true, by:'Test Admin', on:'2026-12-06', body:'Call him' },{ id:'n1', by: 'Amina Belkacem', on: '2026-12-07', body: 'Wants a visit first' }] },
      { id: 'c2', kind: 'organisation', edit: true, name: 'Brandt', added_on: '2026-12-01', groups: ['g1'], years: [{ year: 2025, what: '40 000 DA' }] }],
    manage: { groups: [{ id: 'g1', name: 'Sponsoring', builtin: 'sponsoring', write_all: false, read: ['t2'], write: ['t2'] }], titles: [{ id: 't2', name: 'Robotics lead' }] } },
  profiles: { full_name: 'Test Admin', username: 'test.admin', phone: null, photo: null },
};
const SESSION = { access_token: 'sample', refresh_token: 'sample', expires_at: new Date(2026, 11, 7, 11, 0, 0).getTime() / 1000, user: { id: 'u1', email: 'test@example.test' } };
const PLACES = ['workshops', 'w/embedded-systems', 'club', 'inbox', 'me', 'me/tickets', 'me/pictures', 'me/pictures/p1', 'me/card', 'me/edit', 'settings', 'manage', 'people', 'people/u2', 'u/u2',
  'workshop-management', 'workshop-management/archive', 'workshop-management/d1', 'media', 'media/all', 'media/hidden', 'media/review', 'media/upload', 'media/folders', 'media/f1', 'media/f2',
  'media/a1', 'media/picture/p1', 'audit-log', 'contacts', 'contacts/c1', 'contacts/c2', 'official-papers', 'official-papers/k2', 'official-papers/k3', 'timetables', 'timetables/l3-1', 'timetables/l3-2', 'timetables/year', 'logistics', 'logistics/i1', 'logistics/categories', 'search', 'terms', 'delete-account', 'nowhere/at-all'];

// The addresses that open another page on purpose. Any other that does fails the test: signed
// out by mistake, every address shows Workshops and nothing looks wrong.
const MOVES = { 'phone inbox': '/me', 'pc manage': '/workshops', 'pc media': '/media/a1' };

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

const PAGE = `(() => { const A = ${JSON.stringify(ANSWERS)}; const at = new Date(2026, 11, 7, 10, 0, 0).getTime(); const D = Date;
  class F extends D { constructor(...a) { a.length ? super(...a) : super(at); } static now() { return at; } } window.Date = F;
  let n = 1; Math.random = () => (n = (n * 16807) % 2147483647) / 2147483647; crypto.randomUUID = () => 'id-' + n++;
  window.WebSocket = class { addEventListener() {} send() {} close() {} };
  localStorage.clear(); localStorage.setItem('wameedh.session', ${JSON.stringify(JSON.stringify(SESSION))});
  localStorage.setItem('wameedh.lang', 'en'); localStorage.setItem('wameedh.agreed', 'yes');
  window.__asked = []; window.__unknown = []; window.__busy = 0; window.__last = performance.now(); const real = window.fetch;
  window.fetch = async (r, i) => { const url = new URL(r.url ?? r, location.origin).href; if (url.startsWith(location.origin) && !url.includes('/api/')) return real(r, i);
    window.__busy++; try { let body = i?.body ?? ''; if (r instanceof Request && r.method !== 'GET') body = await r.clone().text();
    const u = new URL(url); __asked.push((r.method ?? i?.method ?? 'GET') + ' ' + u.pathname + u.search + ' ' + String(body).slice(0, 2000));
    let key = u.pathname.split('/').pop(); const one = String(body).match(/"(f\\d)"/)?.[1]; if (one && key + ' ' + one in A) key += ' ' + one; const known = key in A; if (!known) __unknown.push(key); await null;
    const said = (t, status) => Object.defineProperty(new Response(t, { status, headers: { 'content-type': 'application/json' } }), 'url', { value: url });
    if (u.pathname.startsWith('/api/')) return said('{}', 503);
    return said(JSON.stringify(u.search.includes('username%2Cphone') ? [A.profiles] : known ? A[key] : u.pathname.includes('/rpc/') ? null : []), 200); }
    finally { window.__busy--; window.__last = performance.now(); } };
  window.__things = () => [...document.querySelectorAll('#app button, #app a, #app input, #app select, #app textarea, #app summary, #app [role=button], #app [role=tab], #app [role=option], #app [role=menuitem], #app [tabindex="0"]')]
    .filter((e) => { const b = e.getBoundingClientRect(); return b.width && b.height && !e.disabled && getComputedStyle(e).visibility !== 'hidden' && !(e.type === 'file'); });
  window.__press = (k) => { const e = __things()[k]; if (!e) return false; const t = e.tagName;
    if ((t === 'INPUT' && !['checkbox', 'radio', 'button'].includes(e.type)) || t === 'TEXTAREA') { e.focus(); const p = t === 'INPUT' ? HTMLInputElement : HTMLTextAreaElement;
      Object.getOwnPropertyDescriptor(p.prototype, 'value').set.call(e, e.type === 'date' ? '2026-12-20' : e.type === 'time' ? '15:30' : e.type === 'number' ? '12' : 'amina');
      e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); } else { e.focus(); e.click(); } return true; };
  // A real click opens these; one made by a script isn't allowed to.
  Object.defineProperty(navigator, 'share', { value: async (d) => { __asked.push('SHARE ' + JSON.stringify(d)); } });
  Object.defineProperty(navigator, 'clipboard', { value: { writeText: async (t) => { __asked.push('COPY ' + t); } } });
  window.open = (u) => { __asked.push('OPEN ' + u); return null; };
  const s = document.createElement('style'); s.textContent = '*,*::before,*::after{animation:none!important;transition:none!important}';
  document.addEventListener('DOMContentLoaded', () => document.head.append(s)); })()`;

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
  const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
  const ask = async (expression) => (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.value;
  await send('Page.enable'); await send('Runtime.enable');
  await send('Page.addScriptToEvaluateOnNewDocument', { source: PAGE });
  const settled = async () => { let was, same = 0;
    for (let i = 0; i < 400 && same < 4; i++) { await sleep(40);
      const now = await ask(`(document.querySelector('#app') && !document.querySelector('.launch') && document.fonts.status === 'loaded' && window.__busy === 0 && performance.now() - window.__last > 120) ? document.querySelector('#app').outerHTML + location.pathname : ''`);
      same = now && now === was ? same + 1 : 0; was = now; }
    return same >= 4; };
  for (;;) {
    const key = queue.pop();
    if (!key) { if (!working) { if (spread) break; spreadOut(); continue; } await sleep(100); continue; }
    if (Object.keys(steps).length >= most && !earlier && !again.has(key)) { queue.push(key); left = queue.length; break; }
    working++; doing.add(key);
    const [view, place, ...presses] = key.split(' ');
    const phone = view === 'phone';
    await send('Emulation.setDeviceMetricsOverride', { width: phone ? 393 : 1440, height: phone ? 852 : 900, deviceScaleFactor: 1, mobile: false });
    panics = [];
    await send('Page.navigate', { url: base + place });
    let calm = await settled(), reached = true;
    for (const p of presses) { reached = reached && !!(await ask(`__press(${+p})`)); calm = await settled() && calm; }
    const now = await ask(`({ html: document.querySelector('#app')?.outerHTML, at: location.pathname, asked: __asked, unknown: __unknown, things: __things().map((e) => (e.getAttribute('aria-label') || e.innerText || e.type || '').trim().slice(0, 40)) })`) ?? {};
    // Reads that start together may leave in either order.
    now.asked = now.asked?.map((q) => q.replace(/127\.0\.0\.1(:|%3A)\d+/g, 'here')).sort();
    steps[key] = { calm, reached, panics, ...now };
    if (panics.length) wrong[key] = panics;
    const same = `${view} ${now.at} ${now.html}`;
    if (!earlier && calm && presses.length && !again.has(key) && !seen.has(same) && presses.length < deep) {
      seen.add(same);
      // Breadth first: what is nearest to an address goes first.
      queue.unshift(...now.things.map((_, i) => `${key} ${i}`).reverse());
    }
    if (Object.keys(steps).length % 100 === 0) { process.stderr.write(`${Object.keys(steps).length} steps\n`); doing.delete(key); save(); }
    working--; doing.delete(key);
  }
  ws.close(); edge.kill(); await sleep(400);
  try { rmSync(profile, { recursive: true, force: true }); } catch {}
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
  const list = (what, of) => { if (of.length) { console.log(`\n${what}: ${of.length}`); of.slice(0, 60).forEach((l) => console.log(`  ${l}`)); process.exitCode = 1; } };
  const errors = new Map();
  for (const [key, said] of Object.entries(wrong)) for (const e of new Set(said)) errors.set(e, [...(errors.get(e) ?? []), key]);
  list('Errors in the console', [...errors].map(([e, keys]) => `${e}  <- ${keys.length} times, first ${keys[0]}`));
  list('An address opened another page', first.filter((k) => steps[k] && steps[k].at !== (MOVES[k] ?? `/${k.split(' ')[1]}`)).map((k) => `${k} -> ${steps[k].at}`));
  if (!all.some(([, s]) => s.asked?.length)) list('The server was never asked anything', ['is the app signed in, and built with WAMEEDH_SUPABASE_URL?']);
  list('Never settled', all.filter(([, s]) => !s.calm).map(([k]) => k));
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

// shots.mjs <site folder> <out folder> [filter] : a picture of every debug address of a
// debug build, on PC, on a phone and in Arabic on a phone (its first state in Arabic on PC too), to compare two builds with
// tools/compare-shots.py (a change that must not change how the app looks).
//   cp -r crates/ui/dist before      (then change the code, build, and again as after)
//   node tools/shots.mjs before shots-before
// It serves the folder itself, so the running dev server doesn't matter. The clock stands
// still at one time and nothing moves, so the same build gives the same pictures.
import { spawn, execFileSync } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, writeFileSync, mkdtempSync, mkdirSync, rmSync, existsSync } from 'node:fs';
import { cpus, tmpdir } from 'node:os';
import { join, extname, resolve } from 'node:path';

const [site, out, filter] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const python = process.platform === 'win32' ? 'python' : 'python3';
const list = JSON.parse(execFileSync(python, [join(import.meta.dirname, 'addresses.py'), '--json'], { encoding: 'utf8' }));
const jobs = [];
// WAMEEDH_AS=fr, day or fr,day: the same addresses in French or in Frostlight instead, for the
// look at each of them once per phase. Every text that is cut is named at the end.
const as = (process.env.WAMEEDH_AS || '').split(',').filter(Boolean);
const cut = [], covered = [];
for (const a of list)
  for (const s of a.states) {
    const h = (a.base + s).slice(1);
    if (filter && !h.match(filter)) continue;
    if (as.length) {
      for (const m of as) {
        if (!a.mods.includes(m === 'day' ? 'day' : 'lang')) continue;
        jobs.push([`${h}-${m}`, 1440, 900]);
        if (a.mods.includes('phone')) jobs.push([`${h}-${m}-phone`, 393, 852]);
      }
      continue;
    }
    jobs.push([h, 1440, 900]);
    // The main state in Arabic on PC too.
    if (a.mods.includes('lang') && s === a.states[0]) jobs.push([`${h}-ar`, 1440, 900]);
    if (a.mods.includes('phone')) {
      jobs.push([`${h}-phone`, 393, 852]);
      if (a.mods.includes('lang')) jobs.push([`${h}-ar-phone`, 393, 852]);
    }
  }
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css',
  '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2', '.json': 'application/json' };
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

// Before the page's own code: the clock stands at one time, and random is not.
const STILL = `(() => { const at = new Date(2026, 11, 7, 10, 0, 0).getTime(); const D = Date;
  class F extends D { constructor(...a) { a.length ? super(...a) : super(at); } static now() { return at; } }
  window.Date = F; let n = 1; Math.random = () => (n = (n * 16807) % 2147483647) / 2147483647;
  window.WebSocket = class { addEventListener() {} send() {} close() {} };
  const s = document.createElement('style'); s.textContent = '*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}';
  document.addEventListener('DOMContentLoaded', () => document.head.append(s)); })()`;

// The texts that don't fit their place, and a page wider than the screen.
const CUT = `(() => { const found = [];
  if (document.documentElement.scrollWidth > innerWidth + 1) found.push('the page is wider than the screen');
  for (const e of document.querySelectorAll('#app *')) {
    const c = getComputedStyle(e), words = [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join('').trim();
    if (!words || c.visibility === 'hidden' || !e.clientWidth || e.clientWidth < 2) continue;
    const wide = c.overflowX !== 'visible' && c.overflowX !== 'auto' && c.overflowX !== 'scroll' && e.scrollWidth > e.clientWidth + 1;
    const tall = c.webkitLineClamp !== 'none' && e.scrollHeight > e.clientHeight + 1;
    const out = e.closest('button,[role=tab]') && e.scrollWidth > e.clientWidth + 1;
    if (wide || tall || out) found.push(words.slice(0, 60));
  }
  return [...new Set(found)]; })()`;

// The cross that closes a side panel never lies on a message or a word.
const COVERS = `(() => { const found = [];
  for (const x of document.querySelectorAll('.panel-close .icon, .panel-close svg')) {
    const a = x.getBoundingClientRect(); if (!a.width) continue;
    const words = document.createTreeWalker(document.querySelector('#app') ?? document.body, NodeFilter.SHOW_TEXT);
    const boxes = [...document.querySelectorAll('.form-message, .offline-message')].map((e) => [e.innerText, [e.getBoundingClientRect()]]);
    for (let n; (n = words.nextNode()); ) { if (!n.data.trim() || n.parentElement.closest('.panel-close, dialog')) continue; const r = document.createRange(); r.selectNodeContents(n); boxes.push([n.data, [...r.getClientRects()]]); }
    for (const [text, rects] of boxes) if (rects.some((b) => b.width && b.left < a.right && b.right > a.left && b.top < a.bottom && b.bottom > a.top)) found.push('the cross lies on: ' + text.trim().slice(0, 50));
  }
  return [...new Set(found)]; })()`;

// No button leaves the page at its sides, unless it is in something that scrolls sideways.
const OUTSIDE = `(() => { const found = [], wide = innerWidth;
  for (const e of document.querySelectorAll('#app .btn, #app .icon-button, dialog[open] .btn')) {
    const b = e.getBoundingClientRect(); if (!b.width || getComputedStyle(e).visibility === 'hidden' || (b.left >= -1 && b.right <= wide + 1)) continue;
    let inside = false; for (let q = e.parentElement; q && !inside; q = q.parentElement) inside = /auto|scroll/.test(getComputedStyle(q).overflowX) && q.scrollWidth > q.clientWidth + 1 && q !== document.documentElement && q !== document.body;
    if (!inside) found.push('outside the page: ' + (e.innerText || e.getAttribute('aria-label') || e.className).trim().replace(/\\s+/g, ' ').slice(0, 50));
  }
  return [...new Set(found)]; })()`;

// A bar that stays at the bottom lies over the page: nothing of the page is drawn on it.
const OVERBAR = `(() => { const found = [];
  if (document.querySelector('dialog[open]')) return found;
  for (const bar of document.querySelectorAll('#app *')) {
    const c = getComputedStyle(bar); if (c.position !== 'sticky' || c.insetBlockEnd === 'auto' || c.visibility === 'hidden') continue;
    const b = bar.getBoundingClientRect(); if (!b.width || !b.height) continue;
    for (let y = b.top + 3; y < Math.min(b.bottom, innerHeight); y += 6) for (let x = b.left + 3; x < b.right; x += 6) {
      const top = document.elementFromPoint(x, y);
      if (top && !bar.contains(top) && !top.contains(bar) && bar.parentElement.contains(top)) found.push('drawn over a bar: ' + (top.innerText || top.getAttribute('class') || top.tagName).trim().replace(/\\s+/g, ' ').slice(0, 50));
    }
  }
  return [...new Set(found)]; })()`;

// On an Arabic page, a sentence somebody wrote in English or French keeps its full stop at its own end.
const WRONGEND = `(() => { const found = [];
  if (getComputedStyle(document.documentElement).direction !== 'rtl') return found;
  const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = words.nextNode()); ) {
    const said = n.data.trimEnd(); if (!/[A-Za-z\\u00C0-\\u024F][^\\u0600-\\u06FF]*[.!?:;,)\\u2026]$/.test(said) || /[\\u0600-\\u06FF]/.test(said)) continue;
    let block = n.parentElement; while (block.parentElement && getComputedStyle(block).display.startsWith('inline')) block = block.parentElement;
    if (!block.getBoundingClientRect().width || /[\\u0600-\\u06FF]/.test(block.textContent) || block.closest('script, style, svg')) continue;
    const at = (i) => { const r = document.createRange(); r.setStart(n, i); r.setEnd(n, i + 1); return r.getBoundingClientRect(); };
    const end = at(said.length - 1), before = at(said.length - 2);
    if (end.width && end.left < before.left && Math.abs(end.top - before.top) < 4) found.push('its last mark is at the wrong end: ' + said.trim().slice(0, 50));
  }
  return [...new Set(found)]; })()`;

// A row of tabs or buttons that slides sideways keeps its height on a long page, and no short word is broken in two.
const SQUEEZED = `(() => { const found = [];
  for (const e of document.querySelectorAll('#app [role=tablist], #app .btn, #app .field-box')) {
    const c = getComputedStyle(e); if (!e.getBoundingClientRect().width || c.visibility === 'hidden' || e.closest('[inert]')) continue;
    if (/auto|scroll|hidden/.test(c.overflowY) && e.scrollHeight > e.clientHeight + 4) found.push('squeezed: ' + (e.innerText || e.className).trim().replace(/\\s+/g, ' ').slice(0, 50) + ' (' + e.clientHeight + ' tall)');
  }
  const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = words.nextNode()); ) {
    if (!n.parentElement.getClientRects().length || n.parentElement.offsetWidth <= 1 || n.parentElement.closest('script, style, svg, textarea, .code')) continue;
    for (const w of n.data.matchAll(/[A-Za-z\\u00C0-\\u024F\\u0621-\\u064A]{3,14}|\\b[A-Z]-\\d{3}\\b/g)) {
      if ((n.data[w.index - 1] + n.data[w.index + w[0].length]).includes('\\u00AD')) continue;
      const r = document.createRange(); r.setStart(n, w.index); r.setEnd(n, w.index + w[0].length);
      const tops = [...r.getClientRects()].filter((b) => b.width > 0.5).map((b) => b.top);
      if (tops.length > 1 && Math.max(...tops) - Math.min(...tops) > 8) found.push('a word broken in two: ' + w[0]);
    }
  }
  return [...new Set(found)]; })()`;

// Text cut at its start by what holds it: scrolling never brings it back.
const CUTSTART = `(() => { const found = []; const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = words.nextNode()); ) {
    const p = n.parentElement; if (!n.data.trim() || !p.getClientRects().length || p.offsetWidth <= 1 || p.closest('script, style, svg, textarea, [inert]')) continue;
    const r = document.createRange(); r.selectNodeContents(n); const t = r.getBoundingClientRect(); if (!t.width) continue;
    for (let e = p; e && e !== document.body; e = e.parentElement) { const c = getComputedStyle(e); if (c.overflowX === 'visible') { if (c.position === 'fixed') break; continue; }
      const b = e.getBoundingClientRect(), rtl = c.direction === 'rtl', by = rtl ? t.right - b.right : b.left - t.left;
      if (by > 1.5 && Math.abs(e.scrollLeft) < 1) { found.push('cut at its start: ' + n.data.trim().slice(0, 40)); break; } if (Math.abs(e.scrollLeft) >= 1 || c.position === 'fixed') break; }
  }
  return [...new Set(found)]; })()`;

// One full stop, even after a French day that has its own ("4 déc."). Three dots are left alone.
const STOPS = `(() => { const found = [];
  for (const e of [document.querySelector('#app'), ...document.querySelectorAll('dialog[open]')]) for (const line of (e?.innerText ?? '').split('\\n'))
    if (/(^|[^.])[.][\\u2066-\\u2069]*[.](?![\\u2066-\\u2069]*[.])/.test(line)) found.push('two full stops: ' + line.trim().slice(0, 70));
  return [...new Set(found)]; })()`;

// In a low window a page scrolls; its buttons and cards are never crushed to fit.
const CRUSHED = `(() => { const found = [];
  for (const e of document.querySelectorAll('#app .btn, #app .list-card, #app .field-box')) {
    const c = getComputedStyle(e), b = e.getBoundingClientRect(); if (!b.width || c.visibility === 'hidden' || e.closest('[inert]')) continue;
    const low = e.matches('.btn, .field-box') ? b.height < 36 : c.overflowY === 'hidden' && e.scrollHeight > e.clientHeight + 2;
    if (low) found.push('crushed: ' + (e.innerText || e.className).trim().replace(/\\s+/g, ' ').slice(0, 50) + ' (' + Math.round(b.height) + ' tall)');
  }
  return [...new Set(found)]; })()`;

// WAMEEDH_BROWSERS: fewer when the PC is short of memory.
const edges = +process.env.WAMEEDH_BROWSERS || Math.max(1, Math.min(6, Math.floor(cpus().length / 2)));
const FROZEN = 30000;
const failed = [], frozen = [];
async function browser(k) {
  const profile = mkdtempSync(join(tmpdir(), 'wam-shots-'));
  const edge = spawn('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', ['--headless=new', '--disable-gpu',
    '--hide-scrollbars', `--remote-debugging-port=0`, `--user-data-dir=${profile}`, '--no-first-run', 'about:blank'], { stdio: 'ignore' });
  let target;
  for (let i = 0; i < 100 && !target; i++) {
    await sleep(200);
    try { const port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]; target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page'); } catch {}
  }
  if (!target) throw new Error('Edge did not start');
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r, { once: true }));
  let id = 0; const waiting = new Map();
  ws.addEventListener('message', (e) => { const m = JSON.parse(e.data); waiting.get(m.id)?.(m.result ?? {}); waiting.delete(m.id); });
  // A page in an endless loop never answers: it is named, and its browser replaced.
  const send = (method, params = {}) => new Promise((r, no) => {
    const mine = ++id, late = setTimeout(() => { waiting.delete(mine); no(new Error('frozen')); }, FROZEN);
    waiting.set(mine, (v) => { clearTimeout(late); r(v); }); ws.send(JSON.stringify({ id: mine, method, params })); });
  const ask = async (expression) => (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.value;
  const close = async () => { ws.close(); edge.kill(); await sleep(400); try { rmSync(profile, { recursive: true, force: true }); } catch {} };
  await send('Page.enable');
  await send('Page.addScriptToEvaluateOnNewDocument', { source: STILL });
  for (let job; (job = jobs.pop()); ) {
    const [h, width, height] = job;
    try {
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await send('Page.navigate', { url: `${base}?${encodeURIComponent(h)}#${h}` });
    let shot, same = 0;
    // Drawn once the app is there and two pictures in a row are the same.
    for (let i = 0; i < 240 && same < 2; i++) {
      await sleep(250);
      if (!(await ask(`!!document.querySelector('#app') && document.fonts.status === 'loaded'`))) continue;
      const now = (await send('Page.captureScreenshot', { format: 'png' })).data;
      same = now === shot ? same + 1 : 0; shot = now;
    }
    if (same < 2) failed.push(h);
    if (as.length) for (const t of (await ask(CUT)) ?? []) cut.push(`${h}: ${t}`);
    for (const t of (await ask(COVERS)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(OUTSIDE)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(OVERBAR)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(WRONGEND)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(SQUEEZED)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(STOPS)) ?? []) covered.push(`${h}: ${t}`);
    for (const t of (await ask(CUTSTART)) ?? []) covered.push(`${h}: ${t}`);
    if (shot) writeFileSync(join(out, `${h}.png`), Buffer.from(shot, 'base64'));
    if (width > 800) {
      await send('Emulation.setDeviceMetricsOverride', { width, height: 560, deviceScaleFactor: 1, mobile: false });
      for (const t of (await ask(`new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(${CRUSHED}))))`)) ?? []) covered.push(`${h}: ${t}`);
    }
    } catch (e) {
      if (e.message !== 'frozen') throw e;
      frozen.push(h);
      await close();
      return browser(k);
    }
  }
  await close();
}
const total = jobs.length;
await Promise.all(Array.from({ length: edges }, (_, k) => browser(k)));
server.close();
console.log(`${total} pictures in ${out}`, failed.length ? `not settled: ${failed.join(' ')}` : '', frozen.length ? `frozen (an endless loop): ${frozen.join(' ')}` : '');
if (as.length) console.log(cut.length ? `cut:\n${cut.sort().join('\n')}` : 'nothing is cut');
if (covered.length) console.log(`covered, crushed or outside:\n${covered.sort().join('\n')}`);
if (frozen.length || covered.length) process.exitCode = 1;

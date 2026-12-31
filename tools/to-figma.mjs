// to-figma.mjs <site folder> <out.html> <debug address> [address ...] : states already built and
// never drawn, as one HTML page made of plain boxes and lines, for Figma's html_to_figma
// (cssSelector ".frame", 20 addresses at most). An address that ends in -phone is 393 wide.
//   node tools/to-figma.mjs target/sites/android out.html message-offline message-offline-phone
// Each page is measured as the browser drew it, so what arrives in Figma is what the app shows.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, extname, resolve } from 'node:path';

const [site, out, ...asked] = process.argv.slice(2);
const all = asked.map((a) => a.replace(/^#/, ''));
if (!all.length || all.length > 20) { console.error('between 1 and 20 addresses'); process.exit(2); }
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

// The same still clock as shots.mjs.
const STILL = `(() => { const at = new Date(2026, 11, 7, 10, 0, 0).getTime(); const D = Date;
  class F extends D { constructor(...a) { a.length ? super(...a) : super(at); } static now() { return at; } }
  window.Date = F; let n = 1; Math.random = () => (n = (n * 16807) % 2147483647) / 2147483647;
  window.WebSocket = class { addEventListener() {} send() {} close() {} };
  const s = document.createElement('style'); s.textContent = '*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}';
  document.addEventListener('DOMContentLoaded', () => document.head.append(s)); })()`;

// The page as boxes placed inside one another, and its words line by line.
const FLAT = `(() => {
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
  const px = (n) => Math.round(n * 100) / 100 + 'px';
  const clear = (c) => c === 'transparent' || /, 0\\)$/.test(c) || / \\/ 0\\)$/.test(c);
  const BOX = ['background-color', 'border-radius', 'box-shadow', 'opacity'];
  const SIDES = ['top', 'right', 'bottom', 'left'];
  const PAINT = ['fill', 'stroke', 'stroke-width', 'stroke-linecap', 'stroke-linejoin', 'fill-rule', 'opacity', 'stroke-dasharray'];
  const words = (n, c, at) => {
    const lines = [], r = document.createRange();
    for (let i = 0; i < n.data.length; i++) {
      r.setStart(n, i); r.setEnd(n, i + 1); const b = [...r.getClientRects()].pop(); if (!b || (!b.width && /\\s/.test(n.data[i]))) continue;
      const last = lines[lines.length - 1];
      if (last && Math.abs(last.top - b.top) < 4) { last.text += n.data[i]; last.right = Math.max(last.right, b.right); last.left = Math.min(last.left, b.left); }
      else lines.push({ text: n.data[i], top: b.top, left: b.left, right: b.right, tall: b.height });
    }
    return lines.map((l) => { const text = l.text.replace(/\\s+$/, '').replace(/[\\u2060\\u2066-\\u2069]/g, ''); return text.trim() ? line(text, l.left, l.top, l.right - l.left, l.tall, c, at) : ''; }).join('');
  };
  const line = (text, left, top, wide, tall, c, at) => '<div style="position:absolute;white-space:pre;left:' + px(left - at.left) + ';top:' + px(top - at.top) + ';width:' + px(Math.ceil(wide) + 1) + ';height:' + px(tall) + ';line-height:' + px(tall)
    + ';font:' + esc(c.fontWeight + ' ' + c.fontSize + '/' + px(tall) + ' ' + c.fontFamily) + ';letter-spacing:' + c.letterSpacing + ';direction:' + c.direction + ';color:' + c.color + (c.textDecorationLine.includes('underline') ? ';text-decoration:underline' : '') + '">' + esc(text) + '</div>';
  const svg = (e) => { const k = e.cloneNode(true), a = [e, ...e.querySelectorAll('*')], b = [k, ...k.querySelectorAll('*')];
    a.forEach((x, i) => { const c = getComputedStyle(x); for (const p of PAINT) b[i].setAttribute(p, c.getPropertyValue(p).replace('px', '')); b[i].removeAttribute('class'); b[i].removeAttribute('style'); });
    k.setAttribute('xmlns', 'http://www.w3.org/2000/svg'); const r = e.getBoundingClientRect(); k.setAttribute('width', r.width); k.setAttribute('height', r.height);
    if (new DOMMatrix(getComputedStyle(e).transform).a < 0) k.innerHTML = '<g transform="translate(' + (e.viewBox.baseVal.width || r.width) + ' 0) scale(-1 1)">' + k.innerHTML + '</g>';
    return k.outerHTML; };
  const picture = (e) => { try { const k = document.createElement('canvas'), w = e.naturalWidth || e.width, h = e.naturalHeight || e.height; const s = Math.min(1, 800 / Math.max(w, h)); k.width = w * s; k.height = h * s; k.getContext('2d').drawImage(e, 0, 0, k.width, k.height); return k.toDataURL('image/png'); } catch { return ''; } };
  const top = [];
  const box = (e, at) => {
    const c = getComputedStyle(e); if (c.display === 'none' || /^(SCRIPT|STYLE|TEMPLATE|OPTION)$/.test(e.tagName)) return '';
    if (e.matches('dialog:modal') && !top.includes(e)) { top.push(e); return ''; }
    const r = e.getBoundingClientRect(), seen = c.visibility !== 'hidden' && +c.opacity > 0;
    if (c.display === 'contents') return [...e.childNodes].map((n) => n.nodeType === 3 ? (seen ? words(n, c, at) : '') : n.nodeType === 1 ? box(n, at) : '').join('');
    if (+c.opacity === 0 || (c.clipPath !== 'none' && r.width < 2) || (c.overflow === 'hidden' && (r.width < 2 || r.height < 2))) return '';
    let s = 'position:absolute;box-sizing:border-box;left:' + px(r.left - at.left) + ';top:' + px(r.top - at.top) + ';width:' + px(r.width) + ';height:' + px(r.height), drawn = false;
    // A colour seen through a drawing (the bulb on a certificate): the drawing itself, in that colour.
    const mask = seen && /url\\("?([^")]+\\.svg[^")]*)"?\\)/.exec(c.maskImage);
    if (mask) { const x = new XMLHttpRequest(); x.open('GET', mask[1], false); x.send(); const d = new DOMParser().parseFromString(x.responseText, 'image/svg+xml').documentElement;
      for (const k of d.querySelectorAll('[fill]')) if (k.getAttribute('fill') !== 'none') k.setAttribute('fill', c.backgroundColor);
      for (const k of d.querySelectorAll('[stroke]')) if (k.getAttribute('stroke') !== 'none') k.setAttribute('stroke', c.backgroundColor);
      d.setAttribute('fill', c.backgroundColor); d.setAttribute('width', r.width); d.setAttribute('height', r.height); return '<div style="' + s + '">' + d.outerHTML + '</div>'; }
    // A ring drawn as an inner shadow is a border in Figma, which drops inner shadows.
    const ring = seen && c.borderTopWidth === '0px' && c.boxShadow.match(/^(rgba?\\([^)]*\\)) 0px 0px 0px ([\\d.]+)px inset$/);
    if (seen) {
      for (const p of BOX) { const v = c.getPropertyValue(p); if (v && v !== 'none' && !(p === 'background-color' && clear(v)) && !(p === 'opacity' && v === '1') && !(ring && p === 'box-shadow') && !(p === 'border-radius' && v === '0px')) { s += ';' + p + ':' + v; drawn ||= p !== 'border-radius'; } }
      if (/gradient/.test(c.backgroundImage)) { s += ';background-image:' + c.backgroundImage; drawn = true; }
      for (const d of SIDES) { const w = c.getPropertyValue('border-' + d + '-width'), st = c.getPropertyValue('border-' + d + '-style'), k = c.getPropertyValue('border-' + d + '-color'); if (w !== '0px' && st !== 'none' && !clear(k)) { s += ';border-' + d + ':' + w + ' ' + st + ' ' + k; drawn = true; } }
      if (c.outlineStyle !== 'none' && c.outlineWidth !== '0px' && !clear(c.outlineColor)) { s += ';outline:' + c.outlineWidth + ' ' + c.outlineStyle + ' ' + c.outlineColor + ';outline-offset:' + c.outlineOffset; drawn = true; }
    }
    if (ring) { s += ';border:' + ring[2] + 'px solid ' + ring[1]; drawn = true; }
    const clips = /hidden|auto|scroll|clip/.test(c.overflowX + c.overflowY); if (clips) s += ';overflow:hidden';
    if (c.position !== 'static' && c.zIndex !== 'auto') s += ';z-index:' + c.zIndex;
    // Children are measured from inside this box's border.
    const inside = { left: r.left + (ring ? +ring[2] : /border-left:/.test(s) ? e.clientLeft : 0), top: r.top + (ring ? +ring[2] : /border-top:/.test(s) ? e.clientTop : 0) };
    let inner = '';
    if (e.matches('svg')) return seen && r.width ? '<div style="' + esc(s) + '">' + svg(e) + '</div>' : '';
    if (e.matches('img,canvas')) { const d = seen && r.width ? picture(e) : ''; return d ? '<img src="' + d + '" style="' + esc(s) + ';object-fit:' + c.objectFit + '">' : ''; }
    if (e.matches('input,textarea') && !/^(checkbox|radio|file|range)$/.test(e.type)) {
      const said = e.value || e.placeholder; if (said && seen) { const k = e.value ? c : { ...pick(c), color: getComputedStyle(e, '::placeholder').color };
        const l = parseFloat(c.lineHeight) || parseFloat(c.fontSize) * 1.4, left = r.left + e.clientLeft + parseFloat(c.paddingLeft);
        inner = e.matches('textarea') ? line(said, left, r.top + e.clientTop + parseFloat(c.paddingTop), e.clientWidth - parseFloat(c.paddingLeft) - parseFloat(c.paddingRight), l, k, inside).replace('white-space:pre;', 'white-space:pre-wrap;').replace(/;height:[^;]+/, '') : line(e.type === 'password' ? '••••••••' : said, left, r.top + (r.height - l) / 2, e.clientWidth, l, k, inside); }
    } else for (const n of e.childNodes) inner += n.nodeType === 3 ? (seen ? words(n, c, inside) : '') : n.nodeType === 1 ? box(n, inside) : '';
    for (const w of ['::before', '::after']) { const q = getComputedStyle(e, w); if (seen && q.content !== 'none' && q.content !== 'normal' && q.position === 'absolute' && +q.opacity > 0 && q.visibility !== 'hidden' && !clear(q.backgroundColor) && parseFloat(q.width)) { const d = '<div style="position:absolute;opacity:' + q.opacity + ';left:' + q.left + ';top:' + q.top + ';width:' + q.width + ';height:' + q.height + ';background:' + q.backgroundColor + ';border-radius:' + q.borderRadius + '"></div>'; inner = w === '::before' ? d + inner : inner + d; } }
    return drawn || inner ? '<div style="' + esc(s) + '">' + inner + '</div>' : '';
  };
  const pick = (c) => ({ fontWeight: c.fontWeight, fontSize: c.fontSize, fontFamily: c.fontFamily, letterSpacing: c.letterSpacing, direction: c.direction, textDecorationLine: '' });
  const at = { left: 0, top: 0 }; let page = box(document.body, at);
  for (let i = 0; i < top.length; i++) { const b = getComputedStyle(top[i], '::backdrop').backgroundColor; page += '<div style="position:absolute;inset:0;z-index:9000;background:' + b + '"></div><div style="position:absolute;inset:0;z-index:9001">' + box(top[i], at) + '</div>'; }
  return { page, ground: getComputedStyle(document.body).backgroundColor, tall: Math.max(innerHeight, Math.min(4000, document.documentElement.scrollHeight)) };
})()`;

const profile = mkdtempSync(join(tmpdir(), 'wam-shots-'));
const edge = spawn('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', ['--headless=new', '--disable-gpu', '--hide-scrollbars',
  '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', 'about:blank'], { stdio: 'ignore' });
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
const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
const ask = async (expression) => { const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description); return r.result?.value; };
await send('Page.enable');
await send('Page.addScriptToEvaluateOnNewDocument', { source: STILL });
let html = '', y = 0;
for (const h of all) {
  const width = /-phone$/.test(h) ? 393 : 1440, height = width === 393 ? 852 : 900;
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await send('Page.navigate', { url: `${base}?${encodeURIComponent(h)}#${h}` });
  let shot, same = 0;
  for (let i = 0; i < 120 && same < 2; i++) {
    await sleep(200);
    if (!(await ask(`!!document.querySelector('#app') && document.fonts.status === 'loaded'`))) continue;
    const now = (await send('Page.captureScreenshot', { format: 'png' })).data;
    same = now === shot ? same + 1 : 0; shot = now;
  }
  const { page, ground, tall } = await ask(FLAT);
  html += `<div class="frame" data-name="${h}" style="position:absolute;left:0;top:${y}px;width:${width}px;height:${tall}px;overflow:hidden;background:${ground}">${page}</div>\n`;
  y += tall + 100;
}
ws.close(); edge.kill(); server.close();
await sleep(300); try { rmSync(profile, { recursive: true, force: true }); } catch {}
writeFileSync(out, `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><style>body{margin:0;position:relative;height:${y}px}</style></head><body>\n${html}</body></html>`);
console.log(`${all.length} frames, ${Math.round(html.length / 1024)} KB, in ${out}`);

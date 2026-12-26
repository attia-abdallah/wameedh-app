// editor.mjs <site folder>
// Writes in the formatted text editor (`#rt-*` of a debug build) as a person does, with real
// keys and clicks in a browser without a window, and compares what would be saved with what it
// should be. It fails (exit code 1) and says which when one differs or the page has an error.
//   node tools/editor.mjs crates/ui/dist
import { spawn, spawnSync } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { extname, join, resolve } from 'node:path';

const root = resolve(process.argv[2]);
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2' };
const server = createServer((q, r) => {
  const p = join(root, decodeURIComponent(new URL(q.url, 'http://x').pathname));
  const f = p.startsWith(root) && existsSync(p) && extname(p) ? p : join(root, 'index.html');
  r.writeHead(200, { 'content-type': MIME[extname(f)] ?? 'application/octet-stream' });
  r.end(readFileSync(f));
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}/`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const profile = mkdtempSync(join(tmpdir(), 'wam-editor-'));
const windows = process.platform === 'win32';
const edge = spawn(windows ? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe' : 'microsoft-edge',
  ['--headless=new', '--disable-gpu', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run',
    // GitHub's machine lives for this test only, and opens nothing but our own pages.
    ...(windows ? [] : ['--no-sandbox', '--disable-dev-shm-usage']), 'about:blank'], { stdio: 'ignore' });
const shut = () => { if (windows) spawnSync('taskkill', ['/F', '/T', '/PID', String(edge.pid)], { stdio: 'ignore' }); else edge.kill(); };
process.on('exit', shut);
let target;
for (let i = 0; i < 100 && !target; i++) {
  await sleep(200);
  try {
    const port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0];
    target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page');
  } catch {}
}
if (!target) { console.log('the browser did not start'); process.exit(1); }
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0, errors = [];
const waiting = new Map();
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
  if (m.method === 'Runtime.exceptionThrown') errors.push(String(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text).slice(0, 400));
  if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') errors.push(String(m.params.args[0]?.value).slice(0, 400));
  waiting.get(m.id)?.(m.result ?? {}); waiting.delete(m.id);
});
const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
const ask = async (x) => { const r = await send('Runtime.evaluate', { expression: x, awaitPromise: true, returnByValue: true }); return r.exceptionDetails ? 'threw ' + r.exceptionDetails.exception?.description : r.result?.value; };
await send('Page.enable'); await send('Runtime.enable');
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
await send('Emulation.setDeviceMetricsOverride', { width: 1200, height: 1000, deviceScaleFactor: 1, mobile: false });

const CODES = { Enter: 13, Backspace: 8, Tab: 9, Escape: 27, ArrowLeft: 37, ArrowRight: 39, ArrowUp: 38, ArrowDown: 40, Home: 36, End: 35, Delete: 46 };
const key = async (k) => {
  const parts = k.split('+'), name = parts.pop();
  const modifiers = (parts.includes('Ctrl') ? 2 : 0) + (parts.includes('Shift') ? 8 : 0);
  const code = CODES[name] ?? name.toUpperCase().charCodeAt(0);
  const p = { key: name, code: CODES[name] ? name : 'Key' + name.toUpperCase(), windowsVirtualKeyCode: code, modifiers };
  // Letters with Ctrl do what the browser gives them in a text.
  const commands = { 'Ctrl+b': ['bold'], 'Ctrl+i': ['italic'], 'Ctrl+a': ['selectAll'] }[k];
  await send('Input.dispatchKeyEvent', { type: name === 'Enter' ? 'keyDown' : 'rawKeyDown', ...p, ...(name === 'Enter' ? { text: '\r' } : {}), ...(commands ? { commands } : {}) });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...p });
  await sleep(60);
};
const at = async (x) => ask(`(() => { const e = ${x}; if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const b = e.getBoundingClientRect(); return [b.x + b.width / 2, b.y + b.height / 2]; })()`);
const press = async (x) => {
  const p = await at(x);
  if (!Array.isArray(p)) return `nothing to press: ${x}`;
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: p[0], y: p[1], button: 'left', clickCount: 1 });
  await sleep(120);
};
const tool = (label) => press(`document.querySelector('.rt-tools [aria-label="${label}"]')`);
const button = (label) => press(`[...document.querySelectorAll('button')].find((b) => b.getClientRects().length && b.innerText.trim() === ${JSON.stringify(label)})`);
const type = async (t) => { await send('Input.insertText', { text: t }); await sleep(60); };
const paste = (t) => ask(`(() => { const d = new DataTransfer(); d.setData('text/plain', ${JSON.stringify(t)}); d.setData('text/html', '<h1 onclick=x>no</h1>'); document.querySelector('.rt-text').dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true })); })()`);
const end = async () => { await press(`document.querySelector('.rt-text > *')`); await ask(`document.querySelector('.rt-text').focus()`); await ask(`(() => { const r = document.createRange(), l = document.querySelector('.rt-text').lastElementChild; r.selectNodeContents(l); r.collapse(false); const s = getSelection(); s.removeAllRanges(); s.addRange(r); })()`); await sleep(80); };
const all = () => ask(`(() => { const r = document.createRange(); r.selectNodeContents(document.querySelector('.rt-text').lastElementChild); const s = getSelection(); s.removeAllRanges(); s.addRange(r); })()`);
const pressed = (label) => ask(`document.querySelector('.rt-tools [aria-label="${label}"]').getAttribute('aria-pressed') === 'true'`);

const P = (...c) => ({ k: 'p', c: c.map((x) => (typeof x === 'string' ? { t: x } : x)) });
const who = P('Who brings what:');
const c = (t) => (t ? [{ t }] : []);
const rows = (...r) => ({ k: 'table', rows: r.map((x) => x.map(c)) });
const three = [['Who', 'Brings'], ['Yanis', 'Bus prices'], ['Bilal', '']];

// Each: a page, what is done, what would be saved.
const TESTS = {
  'typing, and Enter': ['addtable', async () => { await end(); await type(' yes'); await key('Enter'); await type('more'); }, [P('Who brings what: yes'), P('more')]],
  'bold by key, on and off': ['addtable', async () => { await end(); await key('Ctrl+b'); await type(' all'); await key('Ctrl+b'); await type(' ok'); }, [P('Who brings what:', { t: ' all', b: true }, ' ok')]],
  'italic by its tool': ['addtable', async () => { await end(); await all(); await tool('Italic'); }, [P({ t: 'Who brings what:', i: true })]],
  'a list, left by an empty line': ['addtable', async () => { await end(); await key('Enter'); await tool('Numbered list'); await type('one'); await key('Enter'); await type('two'); await key('Enter'); await key('Enter'); await type('after'); }, [who, { k: 'ol', items: [c('one'), c('two')] }, P('after')]],
  'bullets on and off': ['addtable', async () => { await end(); await tool('Bulleted list'); if (!(await pressed('Bulleted list'))) return 'the tool is not pressed'; await tool('Bulleted list'); }, [who]],
  'code, its lines, and out of it': ['addtable', async () => { await end(); await key('Enter'); await tool('Code'); await type('int a;'); await key('Enter'); await type('  b();'); await key('Enter'); await key('Enter'); await type('after'); }, [who, { k: 'code', t: 'int a;\n  b();' }, P('after')]],
  'a line becomes code and back': ['addtable', async () => { await end(); await tool('Code'); if (!(await pressed('Code'))) return 'the tool is not pressed'; await tool('Code'); }, [who]],
  'pasting in code keeps its lines': ['addtable', async () => { await end(); await key('Enter'); await tool('Code'); await paste('a\r\n\tb <i>\r\nc'); await sleep(80); }, [who, { k: 'code', t: 'a\n\tb <i>\nc' }]],
  'pasting keeps the words only': ['addtable', async () => { await end(); await paste(' <b>x</b> javascript:1'); await sleep(80); }, [P('Who brings what: <b>x</b> javascript:1')]],
  'a new table is written in at once': ['addtable', async () => { await button('Add'); await sleep(500); await type('Who'); await key('Tab'); await type('Brings'); }, [who, rows(['Who', 'Brings'], ['', ''], ['', ''])]],
  'a row and a column more': ['table', async () => { await type('Tape'); await button('Add a row'); await type('Sara'); await button('Add a column'); await type('Soon'); }, [who, rows(['Who', '', 'Brings'], ['Yanis', '', 'Bus prices'], ['Bilal', '', 'Tape'], ['Sara', 'Soon', ''])]],
  'the table goes, Ctrl+Z brings it back': ['table', async () => { await button('Remove the table'); const gone = await ask(`document.getElementById('blocks').value`); if (gone.includes('table')) return 'the table stayed'; await key('Ctrl+z'); }, [who, rows(...three)]],
  'Ctrl+Z and Ctrl+Y over words': ['addtable', async () => { await end(); await type(' one'); await sleep(800); await type(' two'); await key('Ctrl+z'); await key('Ctrl+z'); await key('Ctrl+y'); }, [P('Who brings what: one')]],
  'writing after a table': ['table', async () => { await press(`document.querySelector('.rt-text > p[data-end]')`); await type('after'); }, [who, rows(...three), P('after')]],
  'Backspace after a table keeps it': ['table', async () => { await press(`document.querySelector('.rt-text > p[data-end]')`); await key('Backspace'); await type('x'); }, [who, rows(...three.slice(0, 2), ['Bilal', 'x'])]],
  'a link on what is chosen': ['addtable', async () => { await end(); await all(); await key('Ctrl+k'); await sleep(200); await type('wameedh.tech/a'); await key('Enter'); }, [P({ t: 'Who brings what:', href: 'https://wameedh.tech/a' })]],
  'a link with nothing chosen': ['addtable', async () => { await end(); await tool('Link'); await sleep(200); await type('a@b.dz'); await key('Enter'); }, [P('Who brings what:', { t: 'a@b.dz', href: 'mailto:a@b.dz' })]],
  'a link that is no address is refused': ['addtable', async () => { await end(); await all(); await tool('Link'); await sleep(200); await type('javascript:alert(1)'); await key('Enter'); if (!(await ask(`document.body.innerText.includes('Write a web address or an email')`))) return 'it does not say why'; }, [who]],
  'a link changes its address': ['link', async () => { await press(`document.querySelector('.rt-link textarea')`); await ask(`document.querySelector('.rt-link textarea').select()`); await type('https://a.dz'); await key('Enter'); }, [P('Rules are in the ', { t: 'printer guide', href: 'https://a.dz' }, '; read it before printing.')]],
  'a link goes with its address': ['link', async () => { await press(`document.querySelector('.rt-link textarea')`); await ask(`document.querySelector('.rt-link textarea').select()`); await key('Delete'); await key('Enter'); }, [P('Rules are in the printer guide; read it before printing.')]],
  'a picture gets its caption': ['gif', async () => { await press(`document.querySelector('.rt-figure')`); await press(`document.querySelector('.rt input.field-input')`); await type('The turn'); }, [P('How the line follower turns:'), { k: 'picture', file: 'circuit', name: 'The turn', gif: true }, P('It slows down before each turn.')]],
  'a picture is removed': ['gif', async () => { await press(`document.querySelector('.rt-figure')`); await button('Remove the picture'); }, [P('How the line follower turns:'), P('It slows down before each turn.')]],
  'everything deleted, then written again': ['lists', async () => { await end(); await key('Ctrl+a'); await key('Backspace'); await type('new'); await key('Enter'); await type('x'); }, [P('new'), P('x')]],
};

let bad = 0;
for (const [name, [page, act, want]] of Object.entries(TESTS)) {
  errors = [];
  await send('Page.navigate', { url: 'about:blank' });
  await send('Page.navigate', { url: `${base}#rt-${page}` });
  for (let i = 0; i < 150 && !(await ask(`!!document.querySelector('.rt-text')?.children.length`)); i++) await sleep(100);
  await sleep(500);
  const said = (await act()) ?? '';
  await sleep(200);
  const got = await ask(`document.getElementById('blocks').value`);
  const fine = !said && got === JSON.stringify(want) && !errors.length;
  if (!fine) bad++;
  console.log(`${fine ? 'fine' : 'WRONG'}  ${name}`);
  if (!fine) console.log([said, `  is     ${got}`, `  not    ${JSON.stringify(want)}`, ...errors.map((e) => '  console ' + e)].filter(Boolean).join('\n'));
}
console.log(`${Object.keys(TESTS).length} tried, ${bad} wrong`);
ws.close(); server.close(); shut(); await sleep(300);
try { rmSync(profile, { recursive: true, force: true }); } catch {}
process.exit(bad ? 1 : 0);

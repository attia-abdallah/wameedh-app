// shot.mjs <hash> <out.png> <w> <h>: one screenshot of the dev app (trunk serve on
// 127.0.0.1:1420, or the port in WAMEEDH_PORT; debug build) at exactly w x h, for checking a screen against Figma.
// Example: node tools/shot.mjs unlock-full-ar-phone unlock-ar.png 393 852
// Another session's dev server: WAMEEDH_PORT=1430 before it.
// An optional fifth argument x,y clicks there first (to check what a click does).
// Headless Edge won't make a window narrower than about 490, so the page size is set
// through the DevTools protocol instead (a 393 phone is drawn 393 wide, nothing around).
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [hash, out, w, h, click] = process.argv.slice(2);
const width = +w, height = +h;
const profile = mkdtempSync(join(tmpdir(), 'wam-shot-'));
const edge = spawn('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', [
  '--headless=new', '--disable-gpu', '--hide-scrollbars', `--remote-debugging-port=0`,
  `--user-data-dir=${profile}`, '--no-first-run', 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let target;
for (let i = 0; i < 50 && !target; i++) {
  await sleep(200);
  try { const port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]; target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page'); } catch {}
}
if (!target) { edge.kill(); throw new Error('Edge did not start'); }
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 0; const waiting = new Map();
ws.addEventListener('message', (e) => { const m = JSON.parse(e.data); if (waiting.has(m.id)) { waiting.get(m.id)(m.result); waiting.delete(m.id); } });
const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
await send('Page.enable');
await send('Page.navigate', { url: `http://127.0.0.1:${process.env.WAMEEDH_PORT ?? 1420}/#${hash}` });
await sleep(6000);
if (click) {
  const [x, y] = click.split(',').map(Number);
  for (const type of ['mousePressed', 'mouseReleased'])
    await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
  await sleep(800);
}
const shot = await send('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width, height, scale: 1 } });
writeFileSync(out, Buffer.from(shot.data, 'base64'));
ws.close(); edge.kill();
await sleep(300);
try { rmSync(profile, { recursive: true, force: true }); } catch {}

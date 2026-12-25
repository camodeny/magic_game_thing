// The whole path in a browser: an emulated Quest 3 (IWER) casts with real controller gestures, the desktop casts with
// the mouse, and `mv` draws through the multiview path a Quest uses. What spells do is measured by `cargo test`; this is
// for input, looks and the log.
//
//   ../../engine/noodle build-web . && (cd dist && python3 -m http.server 8951 &)
//   node tools/vrtest.mjs http://localhost:8951/ /path/to/out [vr] [more] [flat] [mv] [--garden]
//
// Writes <out>-*.png and <out>-<mode>.log, and exits with 1 if anything it expected in the log is missing. Uses puppeteer
// from the engine's tools/webtest (`npm i` there once). CHROME=/path/to/chrome overrides the browser. Until the garden
// has its own props this asks for the stand-ins; `--garden` doesn't.
import { createRequire } from 'node:module';
import fs from 'node:fs';

const require = createRequire(new URL('../../../engine/tools/webtest/package.json', import.meta.url));
const puppeteer = require('puppeteer-core');
const args = process.argv.slice(2);
const garden = args.includes('--garden');
const [base, out, ...picked] = args.filter((a) => a !== '--garden');
const modes = picked.length ? picked : ['vr', 'more', 'flat', 'mv'];
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let failed = false;

async function open(query, angle) {
  const browser = await puppeteer.launch({
    executablePath: process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    headless: 'new',
    args: ['--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--window-size=1280,720', '--use-angle=' + angle],
    defaultViewport: { width: 1280, height: 720 },
  });
  const page = await browser.newPage();
  const logs = [];
  page.on('console', (m) => logs.push(`[${m.type()}] ${m.text()}`));
  page.on('pageerror', (e) => logs.push(`[pageerror] ${e.message}`));
  await page.goto(base + query, { waitUntil: 'load', timeout: 120000 });
  await page.waitForFunction(() => document.getElementById('loading').classList.contains('hidden'), { timeout: 240000 });
  if (!garden) await page.evaluate(() => { noodle.state.knobs[3] = 1; });
  await wait(1500);
  return { browser, page, logs };
}

/// Every one of these has to turn up in the log, in this order.
function expect(mode, logs, wanted) {
  const events = logs.filter((l) => l.includes('rune event')).map((l) => l.split('rune event: ')[1]);
  let at = 0;
  for (const w of wanted) {
    const i = events.findIndex((e, k) => k >= at && (w instanceof RegExp ? w.test(e) : e.startsWith(w)));
    if (i < 0) { console.log(`MISSING in ${mode}: ${w}`); failed = true; } else at = i + 1;
  }
  const bad = logs.filter((l) => /^\[(error|pageerror)\]/.test(l) && !l.includes('status of 404'));
  if (bad.length) { failed = true; console.log(bad.join('\n')); }
  fs.writeFileSync(`${out}-${mode}.log`, logs.join('\n') + '\n');
  console.log(`--- ${mode}\n` + logs.filter((l) => l.includes('rune event') || l.includes('[test]')).join('\n'));
}
const stats = (page) => page.evaluate(() => 'draws, instances, triangles, shadow redrawn, bodies, awake, ms: ' + [...noodle.game.stats()].map((v) => +v.toFixed(3)).join(' '));

// Gestures, by hand (window.rr) or with the desktop's mouse (window.desk). Directions match src/spell.rs.
// Software drawing runs the game in slow motion, so there waiting takes `pace` times as long and a drag is one flick.
function gestures(pace = 1) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms * pace));
  const VERBS = ['Reveal', 'Create', 'Shape', 'Break', 'Transform', 'Divide', 'Force', 'Bind', 'Animate', 'Influence'];
  const ANG = [0, 36, 144, 180, 216, 324, 72, 108, 252, 288];
  const SLOTS = [0, 1, 5, 2, 4];
  const FORMS = {
    Create: ['Stone', 'Light', 'Water', 'Fire', 'Plant'], Shape: ['Plane', 'Sphere', 'Wall', 'Ring', 'Line'],
    Transform: ['Grow', 'Shrink', 'Harden', 'Soften', 'Freeze'], Divide: ['Duplicate', 'Split', 'Scatter'],
    Force: ['Lift', 'Push', 'Pull', 'Spin', 'Compress'], Bind: ['Self', 'Target', 'Ground', 'Together'],
    Animate: ['Orbit', 'Follow', 'Seek', 'Wander', 'Repeat'], Influence: ['Attract', 'Repel', 'Slow', 'Accelerate'],
    Reveal: ['Properties', 'Connections', 'Hidden', 'Memory'], Break: ['Undo', 'Dispel', 'Sever', 'Shatter'],
  };
  const verbDir = (verb, flat) => {
    const i = VERBS.indexOf(verb), a = (ANG[i] * Math.PI) / 180, x = Math.sin(a);
    const v = [x * 1.27, Math.cos(a) * 0.97, flat ? 0 : x * (i < 6 ? -0.72 : 0.57)];
    const n = Math.hypot(...v);
    return v.map((c) => c / n);
  };
  const slotDir = (verb, form) => { const a = (SLOTS[FORMS[verb].indexOf(form)] * Math.PI) / 3; return [Math.sin(a), Math.cos(a), 0]; };

  const d = window.noodleXrDevice, R = d?.controllers.right, L = d?.controllers.left;
  const move = async (dir, dist = 0.15, steps = 6) => {
    const { x, y, z } = R.position, k0 = [x, y, z];
    for (let k = 1; k <= steps; k++) {
      R.position.set(...k0.map((c, i) => c + dir[i] * dist * (k / steps)));
      await sleep(30);
    }
    await sleep(320); // ring lock (0.17 s) plus a margin for slow headless frames
  };
  window.rr = {
    R, L, sleep, move,
    /// The other hand's pointer, pitched down and turned left by this many radians.
    aim(pitch, yaw = 0) {
      L.position.set(-0.25, 1.3, -0.35);
      const [cy, sy, cp, sp] = [Math.cos(yaw / 2), Math.sin(yaw / 2), Math.cos(-pitch / 2), Math.sin(-pitch / 2)];
      L.quaternion.set(cy * sp, sy * cp, -sy * sp, cy * cp);
    },
    async open() {
      R.position.set(0.2, 1.3, -0.4);
      R.quaternion.set(0, 0, 0, 1);
      await sleep(150);
      R.setButtonValueImmediate('trigger', 1);
      await sleep(400);
    },
    async cast(pairs, { adjustUp = 0, hold = 0 } = {}) {
      await rr.open();
      for (const pair of pairs) {
        const [verb, form] = pair.split('.');
        await move(verbDir(verb));
        await move(slotDir(verb, form));
      }
      if (hold) await sleep(hold);
      if (adjustUp) {
        R.setButtonValueImmediate('squeeze', 1);
        await sleep(150);
        await move([0, 1, 0], adjustUp, 10);
        R.setButtonValueImmediate('squeeze', 0);
        await sleep(300);
      }
    },
    async release() {
      R.setButtonValueImmediate('trigger', 0);
      await sleep(600);
    },
  };
  const { sim } = noodle;
  const drag = async ([x, y]) => {
    const steps = pace > 1 ? 1 : 10, px = pace > 1 ? 200 : 28;
    for (let k = 0; k < steps; k++) { sim.moved[0] += x * px; sim.moved[1] -= y * px; await sleep(20); }
    await sleep(350);
  };
  window.desk = {
    sleep,
    look(yaw, pitch) { sim.yaw = yaw; sim.pitch = pitch; },
    async open() { sim.mouse[0] = true; await sleep(450); },
    async pairs(...list) {
      for (const pair of list) {
        const [verb, form] = pair.split('.');
        await drag(verbDir(verb, true));
        if (form) await drag(slotDir(verb, form));
      }
    },
    async release() { sim.mouse[0] = false; await sleep(500); },
    async key(k, ms = 100) { sim.keys.add(k); await sleep(ms); sim.keys.delete(k); await sleep(200); },
  };
}

async function enter(mode) {
  const { browser, page, logs } = await open('?emulate', 'metal');
  await page.evaluate(async () => { noodleXrDevice.stereoEnabled = true; await noodle.enterVR(); });
  logs.push(`[test] entered VR: ${await page.evaluate(() => !!noodle.state.session)}`);
  await wait(1500);
  await page.evaluate(gestures);
  const shot = (name) => page.screenshot({ path: `${out}-${mode}-${name}.png` });
  const step = async (name, fn) => { logs.push(`[test] ${name}`); await page.evaluate(fn); };
  return { browser, page, logs, shot, step };
}

async function vr() {
  const { browser, page, logs, shot, step } = await enter('vr');
  await shot('meadow');
  // The three spells of the Forge game's test, with the same gestures.
  await step('open rings', async () => {
    rr.aim(0.6);
    rr.R.position.set(0.2, 1.3, -0.4);
    rr.R.setButtonValueImmediate('trigger', 1);
    await rr.sleep(700);
  });
  await shot('rings');
  logs.push('[test] ' + (await stats(page)));
  await step('cancel', () => rr.release());
  await step('platform', async () => { rr.aim(0.6); await rr.cast(['Create.Stone', 'Shape.Plane', 'Bind.Self']); await rr.release(); });
  await wait(800);
  await shot('panel');
  await step('lift', async () => { rr.aim(1.45); await rr.cast(['Force.Lift'], { adjustUp: 0.3 }); await rr.release(); });
  await wait(4000);
  await shot('platform');
  await step('well', async () => { rr.aim(0.5); await rr.cast(['Create.Light', 'Influence.Attract', 'Animate.Wander']); await rr.release(); });
  await wait(5000);
  await shot('well');
  const book = async () => {
    rr.L.setButtonValueImmediate('y-button', 1);
    await rr.sleep(300);
    rr.L.setButtonValueImmediate('y-button', 0);
    await rr.sleep(700);
  };
  await step('spellbook', book);
  await shot('book');

  expect('vr', logs, [
    'cast opened (Right)', 'cast opened (Right)', 'picked Create', 'picked Stone', 'picked Shape', 'picked Plane', 'picked Bind', 'picked Self',
    'cast released: Create.Stone Shape.Plane Bind.Self -> ground (-0.2, 0.0, -2.3)', 'made creation', 'standing on creation',
    'cast opened (Right)', 'picked Force', 'picked Lift', 'cast released: Force.Lift -> creation', 'edited creation',
    'cast opened (Right)', 'picked Create', 'picked Light', 'picked Influence', 'picked Attract', 'picked Animate', 'picked Wander',
    'cast released: Create.Light Influence.Attract Animate.Wander', 'made creation',
  ]);
  await browser.close();
}

/// Beyond those three: the ring of forms, counting copies, other materials, edits.
async function more() {
  const { page, logs, shot, step, browser } = await enter('more');
  await step('forms ring', async () => { rr.aim(0.6); await rr.open(); await rr.move([0.746, 0.785, -0.423].map((v) => v / 1.163)); });
  await shot('forms');
  await step('stones', async () => { await rr.release(); rr.aim(0.4, 0.7); await rr.cast(['Create.Stone', 'Divide.Duplicate'], { hold: 1400 }); });
  await shot('count');
  await step('stones land', () => rr.release());
  await step('lights', async () => { rr.aim(0.35, -0.9); await rr.cast(['Create.Fire', 'Divide.Duplicate', 'Animate.Orbit']); await rr.release(); });
  await step('wall', async () => { rr.aim(0.9); await rr.cast(['Create.Plant', 'Shape.Wall', 'Transform.Harden']); await rr.release(); });
  await wait(500);
  await shot('creations');
  await step('undo', async () => { await rr.cast(['Break.Undo']); await rr.release(); });
  await step('memory', async () => { await rr.cast(['Reveal.Memory']); await rr.release(); });
  await shot('memory');
  logs.push('[test] ' + (await stats(page)));
  expect('more', logs, [
    'picked Create', 'cast cancelled (incomplete)', 'cast released: Create.Stone Divide.Duplicate', 'made creation',
    'cast released: Create.Fire Divide.Duplicate Animate.Orbit', 'made creation', 'cast released: Create.Plant Shape.Wall Transform.Harden', 'made creation',
    'cast released: Break.Undo -> creation', 'edited creation', 'cast released: Reveal.Memory -> creation', 'reveal Memory: Memory | Plant > Wall',
  ]);
  await browser.close();
}

/// On the page, with the mouse. `mv` is the same in software, two eyes at once.
async function flat(mode) {
  const { browser, page, logs } = await open(mode === 'mv' ? '?mvtest' : '', mode === 'mv' ? 'swiftshader' : 'metal');
  await page.evaluate(gestures, mode === 'mv' ? 3 : 1);
  const shot = async (name) => {
    if (mode !== 'mv') return page.screenshot({ path: `${out}-${mode}-${name}.png` });
    const data = await page.evaluate(() => document.getElementById('mvtest').toDataURL('image/png'));
    fs.writeFileSync(`${out}-mv-${name}.png`, Buffer.from(data.split(',')[1], 'base64'));
  };
  await page.evaluate(async () => { desk.look(0, -0.3); await desk.open(); });
  await shot('rings');
  await page.evaluate(async () => { await desk.pairs('Create.Fire', 'Divide.Duplicate', 'Animate.Orbit'); });
  await shot('aim');
  await page.evaluate(async () => { await desk.release(); desk.look(0.5, -0.4); await desk.open(); await desk.pairs('Create.Light', 'Influence.Attract'); await desk.release(); });
  await shot('well');
  await page.evaluate(async () => { desk.look(-0.5, -0.4); await desk.open(); await desk.pairs('Create.Stone', 'Shape.Plane'); await desk.release(); await desk.key('KeyB'); });
  await shot('book');
  logs.push('[test] ' + (await stats(page)));
  await page.evaluate(async () => { await desk.key('KeyB'); await desk.key('Tab'); });
  expect(mode, logs, [
    'cast released: Create.Fire Divide.Duplicate Animate.Orbit', 'made creation', 'cast released: Create.Light Influence.Attract', 'made creation',
    'cast released: Create.Stone Shape.Plane', 'made creation', 'meadow reset',
  ]);
  await browser.close();
}

for (const mode of modes) await (mode === 'vr' ? vr() : mode === 'more' ? more() : flat(mode));
process.exit(failed ? 1 : 0);

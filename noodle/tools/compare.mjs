// The Noodle garden next to the three.js one, from the same spot at the same moment.
//   ../../engine/noodle build-web . && node tools/compare.mjs [names or areas..] [options]
//
//   (nothing)            every pose in POSES
//   garden ridge-oak     all poses of an area, or one pose
//   --pose x,y,z,yaw,pitch   a spot of your own: y is metres above the ground, yaw 0 looks along -Z and 90 along -X
//   --out dir            where the pictures go (default /tmp/compare)
//   --at 20              the moment both clocks are stopped at, in seconds
//   --live               leave the clocks running
//   --time               no pictures and no three.js: Noodle's draws, triangles and milliseconds at full speed
//   --mv                 no three.js: a picture of the multiview path that a Quest uses, with its draws
//   --noodle-js 'code'   run in the Noodle page before each picture (`noodle`, `noodleXrDevice`), and
//   --three-js 'code'    in the prototype, where every global of js/*.js is in reach: `ridge.strike(new V3(39, 8, -29))`
//
// Each picture is <out>/<name>.png: Noodle, three.js, and the difference times four. The left eye of an emulated Quest 3.
// Both pages are served from here, so there is no server to start and no port to clash.
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const GAME = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), ROOT = path.resolve(GAME, '..');
const ENGINE = process.env.NOODLE ?? path.resolve(ROOT, '../engine');
const puppeteer = createRequire(ENGINE + '/tools/webtest/')('puppeteer-core');

// Name: x, metres above the ground, z, yaw, pitch.
const POSES = {
  'garden-spawn': [0, 1.6, 0, 0, 0],
  'garden-back': [0, 1.6, 0, 180, -5],
  'garden-compass': [0, 1.6, 1.5, 0, -50],
  'garden-ground': [-1.5, 0.5, -2.6, 60, -20],
  'garden-props': [-3.0, 1.0, -1.6, 20, -20],
  'garden-owl': [0.9, 1.1, -5.2, 40, -15],
  'garden-chest': [-3.5, 1.7, -7.0, 50, 0],
  'garden-path': [0.6, 1.6, -7.0, -10, -15],
  'garden-cottages': [-4.5, 1.6, -12.5, 20, 0],
  'garden-brow': [11.5, 1.6, -13.5, -35, -15],
  'garden-gate': [-3.5, 1.6, -14, 10, 5],
  'garden-high': [0, 9, 12, 0, -25],
  'orchard-tree': [2.2, 1.6, -15.5, -15, 15],
  'orchard-door': [3.8, 1.5, -18.2, -10, 5],
  'orchard-strands': [0, 1.6, -7, 0, 15],
  'orchard-west': [-10, 1.6, 5.5, 60, 15],
  'glades-starfall': [-5.6, 1.6, -34.5, 9, 5],
  'glades-bellwood': [36, 1.6, 16, -114, 5],
  'glades-village': [0, 1.6, 38, 180, 0],
  'glades-lotus': [-39, 1.6, -3, 86, -8],
  'glades-causeway': [-2.7, 1.6, -17, 9, -5],
  'glades-afar': [-3, 8, 10, 0, -18], // a name plaque from 30 m
  'wonder-islands': [0, 14, 5, 35, -8],
  'wonder-mill': [-10, 10, -18, 33, -5],
  'wonder-koi': [-40.5, 1.6, -3.3, 86, 18],
  'spirits-hare': [-0.6, 0.7, -2.2, 38, -15],
  'spirits-air': [0, 1.6, 4, 0, 10],
  'tide-migrant': [39, 1.6, -29, -5, 14],
  'tide-gate': [0, 1.6, 0, 0, 20], // for an event: start one with --noodle-js and --three-js
  'ridge-trail': [39, 1.45, -29, 0, 7.5],
  'ridge-seeds': [38, 1.6, -33, 15, 10],
  'ridge-oak': [42, 1.6, -31, -40, 15],
  'ridge-grass': [39, 0.6, -31, 30, -15],
  'ridge-afar': [18, 1.6, -14, -55, 8],
  'yard-murals': [3.6, 1.6, -5.2, -30, 0],
  'yard-lectern': [0, 1.6, -0.5, 90, -15],
  'yard-run': [7.4, 1.7, 1.8, -65, -15],
  'yard-tablet': [6.9, 1.5, -0.7, 36, -8],
  'yard-bay': [12.6, 1.6, 0.4, -80, 0],
};

// The prototype scatters things with Math.random. Before each of these lines it is given the same dice (shared.rs) as the
// area here, so both pictures show the same blades of grass: file, the start of the line, seed (JavaScript).
const DICE = [
  ['vegetation', 'for (let i = 0; i < 27; i++) {', 1],
  ['vegetation', 'for (let i = 0; i < 560; i++) {', 2],
  ['vegetation', 'for (let i = 0; i < 55; i++) {', 3],
  ['vegetation', 'for (let i = 0; i < n; i++) {\n    const angle', 4],
  ['vegetation', '  for (const [x, y, z, s, t, col] of blossomTufts)', 5],
  ['glades', 'for (let i = 0; i < 24; i++) {', '10 + id'],
  ['glades', 'for (let i = 0; i < clumps.count; i++) {', '20 + id'],
  ['spirits', 'for (let i = 0; i < flurryCount; i++) {\n  flecks', 21],
  ['tide', 'for (let i = 0; i < count; i++) seeds', 22],
];

const args = process.argv.slice(2), names = [];
const opt = { out: '/tmp/compare', at: 20 };
for (let i = 0; i < args.length; i++) {
  const o = args[i].replace(/^--/, '');
  if (o === args[i]) names.push(o);
  else opt[o] = ['live', 'time', 'mv'].includes(o) ? true : args[++i];
}
const poses = opt.pose ? [['pose', opt.pose.split(',').map(Number)]]
  : Object.entries(POSES).filter(([n]) => !names.length || names.some((k) => n === k || n.startsWith(k + '-')));
if (!poses.length) throw new Error(`no such pose or area: ${names}`);
fs.mkdirSync(opt.out, { recursive: true });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

const TYPES = { html: 'text/html', js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', json: 'application/json', svg: 'image/svg+xml', png: 'image/png', jpg: 'image/jpeg' };
async function serve(folder, change = (_, d) => d) {
  const server = http.createServer((req, res) => {
    const name = decodeURIComponent(new URL(req.url, 'http://x').pathname).replace(/\/$/, '/index.html'), file = path.join(folder, name);
    if (!file.startsWith(folder) || !fs.existsSync(file)) return void res.writeHead(404).end();
    res.writeHead(200, { 'content-type': TYPES[file.split('.').pop()] ?? 'application/octet-stream' }).end(change(name, fs.readFileSync(file)));
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  return `http://localhost:${server.address().port}/`;
}
function loadDice(name, data) {
  const lines = DICE.filter(([f]) => name === `/js/${f}.js`);
  if (!lines.length) return data;
  let text = data.toString();
  for (const [f, line, seed] of lines) {
    if (text.split(line).length !== 2) throw new Error(`DICE: ${f}.js should have this once: ${line}`);
    text = text.replace(line, () => `Math.random = window.__dice(${seed});\n${line}`);
  }
  return text;
}
const size = opt.time ? [3360, 1760] : [2200, 1100];
async function open(url, { angle = 'metal', ua, init } = {}) {
  const browser = await puppeteer.launch({
    executablePath: process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', headless: 'new', protocolTimeout: 600000,
    args: ['--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=' + angle, `--window-size=${size}`],
    defaultViewport: { width: size[0], height: size[1] },
  });
  const page = await browser.newPage(), who = ua ? 'three.js' : 'noodle';
  page.on('pageerror', (e) => console.log(`[${who} crashed]`, e.message));
  page.on('console', (m) => { if (m.type() === 'error' && !m.text().includes('404')) console.log(`[${who}]`, m.text()); });
  if (ua) await page.setUserAgent(ua);
  if (init) await page.evaluateOnNewDocument(init);
  await page.goto(url, { waitUntil: 'load', timeout: 120000 });
  return page;
}
/// Runs in both pages: look from here. The rig is already there, so the headset only has to be `y` above it.
function look(device, y, yaw, pitch) {
  const [a, b] = [yaw, pitch].map((d) => (d * Math.PI) / 360), [sy, cy, sp, cp] = [Math.sin(a), Math.cos(a), Math.sin(b), Math.cos(b)];
  device.position.set(0, y, 0);
  device.quaternion.set(cy * sp, sy * cp, -sy * sp, cy * cp);
  // Hands out of the picture: behind the back and under the ground.
  for (const c of [device.controllers.left, device.controllers.right]) c.position.set(5 * Math.sin(2 * a), y - 3, 5 * Math.cos(2 * a));
}
const inject = `window.__look = ${look};`;

// ---- Noodle
const noodleSite = await serve(path.join(GAME, 'dist'));
const noodle = await open(noodleSite + (opt.mv ? '?mvtest' : '?emulate'), { angle: opt.mv ? 'swiftshader' : 'metal', init: inject });
await noodle.waitForFunction(() => document.getElementById('loading').classList.contains('hidden'), { timeout: 240000 });
await noodle.addStyleTag({ content: '#hint, #vr, #status { display: none }' });
if (!opt.mv) await noodle.evaluate(async () => {
  const raf = XRSession.prototype.requestAnimationFrame;
  XRSession.prototype.requestAnimationFrame = function (f) { return raf.call(this, (t, frame) => f(window.__stopped ?? t, frame)); };
  noodleXrDevice.stereoEnabled = true;
  await noodle.enterVR();
});
await wait(2500); // props come to rest
async function placeNoodle([x, y, z, yaw, pitch]) {
  await noodle.evaluate((mv, stop, x, y, z, yaw, pitch) => {
    window.__stopped = stop;
    noodle.state.knobs = [1, x, z, mv ? y - 1.6 : 0]; // see Garden::update; without the emulator the eyes are 1.6 m up
    if (mv) [noodle.sim.yaw, noodle.sim.pitch] = [yaw, pitch].map((d) => (d * Math.PI) / 180);
    else window.__look(noodleXrDevice, y, yaw, pitch);
  }, !!opt.mv, opt.live || opt.time ? null : opt.at * 1000, x, y, z, yaw, pitch);
  if (opt['noodle-js']) await noodle.evaluate(opt['noodle-js']);
}

const mean = (a) => a.reduce((x, y) => x + y, 0) / a.length;
const mid = (a) => [...a].sort((x, y) => x - y)[a.length >> 1] ?? NaN;
if (opt.time || opt.mv) {
  for (const [name, pose] of poses) {
    await placeNoodle(pose);
    await wait(opt.mv ? 2500 : 1500);
    const r = await noodle.evaluate(async (time) => {
      const probe = (noodle.state.probe = { cpu: [], gap: [], physics: [], particles: [], render: [], gpu: [] });
      if (time) await new Promise((r) => setTimeout(r, 4000));
      noodle.state.probe = null;
      return { stats: [...noodle.game.stats()], probe, mv: document.getElementById('mvtest')?.toDataURL('image/png') };
    }, !!opt.time);
    const [draws, , triangles, shadow, bodies, awake] = r.stats;
    const what = opt.mv ? 'both eyes at once' : 'one eye at a time, so main draws count twice';
    let line = `${name}: ${draws} draws, ${Math.round(triangles)} triangles (${what}; shadows ${shadow ? 'redrawn, included' : 'unchanged'}), ${awake}/${bodies} bodies awake`;
    if (opt.time) line += ` | engine ${mean(r.probe.cpu).toFixed(3)} ms (render ${mean(r.probe.render).toFixed(3)}, physics ${mean(r.probe.physics).toFixed(3)}; mean of ${r.probe.cpu.length} frames), gpu ${mid(r.probe.gpu).toFixed(2)} ms (median)`;
    if (r.mv) { fs.writeFileSync(`${opt.out}/${name}-mv.png`, Buffer.from(r.mv.split(',')[1], 'base64')); line += ` | ${opt.out}/${name}-mv.png`; }
    console.log(line);
  }
  await noodle.browser().close();
  process.exit();
}

// ---- three.js, as a Quest sees it (fewer blades of grass, a smaller shadow map)
const iwer = await (await fetch('https://cdn.jsdelivr.net/npm/iwer@2.8.0/build/iwer.min.js')).text();
const threeSite = await serve(ROOT, loadDice);
const three = await open(threeSite, {
  ua: 'Mozilla/5.0 (X11; Linux x86_64; Quest 3) AppleWebKit/537.36 (KHTML, like Gecko) OculusBrowser/38.0 Chrome/138.0 Safari/537.36',
  init: `${iwer};
    const dev = (window.__dev = new IWER.XRDevice(IWER.metaQuest3)); dev.installRuntime({ forceInstall: true }); dev.stereoEnabled = true;
    window.__dice = (seed) => { let s = Math.imul(seed, 0x9e3779b9) | 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 8) / 2 ** 24; }; };
    Math.random = window.__dice(99); ${inject}`,
});
await three.waitForFunction(() => { const b = document.getElementById('vr'); return b && !b.disabled && !b.hidden; }, { timeout: 120000 });
await three.addStyleTag({ content: '#launch, #menu, #cross, #toast { display: none !important }' });
await three.evaluate(() => document.getElementById('vr').click());
await three.waitForFunction(() => renderer.xr.isPresenting, { timeout: 60000 });
await wait(2500);
async function placeThree([x, y, z, yaw, pitch]) {
  await three.evaluate((stop, x, y, z, yaw, pitch) => {
    if (stop !== null) { clock.getDelta = () => 0; clockT = stop; }
    player.position.set(x, surfaceHeight(x, z), z);
    window.__look(__dev, y, yaw, pitch);
  }, opt.live ? null : Number(opt.at), x, y, z, yaw, pitch);
  if (opt['three-js']) await three.evaluate(opt['three-js']);
}

for (const [name, pose] of poses) {
  await Promise.all([placeNoodle(pose), placeThree(pose)]);
  await wait(900);
  const eye = { x: 0, y: 0, width: size[0] / 2, height: size[1] };
  const shots = await Promise.all([noodle, three].map((p) => p.screenshot({ clip: eye, encoding: 'base64' })));
  const { png, share } = await noodle.evaluate(async (...shots) => {
    const [a, b] = await Promise.all(shots.map(async (s) => { const i = new Image(); i.src = 'data:image/png;base64,' + s; await i.decode(); return i; }));
    const { width: w, height: h } = a, g = Object.assign(document.createElement('canvas'), { width: w * 3, height: h }).getContext('2d');
    g.drawImage(a, 0, 0); g.drawImage(b, w, 0);
    const [A, B, D] = [g.getImageData(0, 0, w, h), g.getImageData(w, 0, w, h), g.createImageData(w, h)], share = [0, 0, 0, 0];
    for (let i = 0; i < A.data.length; i += 4) {
      let most = 0;
      for (let k = 0; k < 3; k++) { const d = Math.abs(A.data[i + k] - B.data[i + k]); most = Math.max(most, d); D.data[i + k] = d * 4; }
      D.data[i + 3] = 255; share[most <= 4 ? 0 : most <= 16 ? 1 : most <= 48 ? 2 : 3] += 100 / (w * h);
    }
    g.putImageData(D, w * 2, 0);
    return { png: g.canvas.toDataURL(), share };
  }, ...shots);
  fs.writeFileSync(`${opt.out}/${name}.png`, Buffer.from(png.split(',')[1], 'base64'));
  const [draws, , triangles] = await noodle.evaluate(() => [...noodle.game.stats()]);
  console.log(`${name}: pixels within 4 of 255 steps: ${share[0].toFixed(1)}%, 16: ${share[1].toFixed(1)}%, 48: ${share[2].toFixed(1)}%, more: ${share[3].toFixed(1)}% | Noodle ${draws} draws, ${Math.round(triangles)} triangles for two eyes | ${opt.out}/${name}.png`);
}
await Promise.all([noodle, three].map((p) => p.browser().close()));
process.exit();

// What the magic costs: milliseconds of CPU per frame, draws and triangles in an emulated headset, drawn for real by the
// Mac's GPU. Run it alone.   node tools/cost.mjs http://localhost:8951/ [cpu slowdown, 1 if left out]
import { createRequire } from 'node:module';
const require = createRequire(new URL('../../../engine/tools/webtest/package.json', import.meta.url));
const puppeteer = require('puppeteer-core');
const [base, slow = '1'] = process.argv.slice(2);
const browser = await puppeteer.launch({
  executablePath: process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', headless: 'new',
  args: ['--ignore-gpu-blocklist', '--use-angle=metal', '--window-size=1280,720'], defaultViewport: { width: 1280, height: 720 },
});
const page = await browser.newPage();
let made = 0;
page.on('console', (m) => { made += m.text().includes('made creation'); });
await page.goto(base + '?emulate');
await page.waitForFunction(() => document.getElementById('loading').classList.contains('hidden'), { timeout: 60000 });
await page.evaluate(async () => { noodleXrDevice.stereoEnabled = true; await noodle.enterVR(); });
await page.emulateCPUThrottling(Number(slow));
const measure = (name) => page.evaluate(async (name) => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms)), { perf } = noodle.state;
  await wait(500);
  const [f, ms] = [perf.frames, perf.engineMs];
  await wait(3000);
  const s = noodle.game.stats();
  return `${name}: ${((perf.engineMs - ms) / (perf.frames - f)).toFixed(3)} ms, ${s[0]} draws, ${s[2]} triangles (both eyes), ${s[5]}/${s[4]} bodies awake, ${s[9]} sparks`;
}, name);
console.log(await measure('nothing going on'));
await page.evaluate(() => { noodle.state.knobs[3] = 1; });
console.log(await measure('with stand-in props'));
await page.evaluate(async () => {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms)), d = noodleXrDevice, R = d.controllers.right, L = d.controllers.left;
  const ANG = { Create: 36, Divide: 324, Influence: 288, Animate: 252 };
  const verb = (v) => { const a = ANG[v] * Math.PI / 180, x = Math.sin(a); return [x * 1.27, Math.cos(a) * 0.97, x * (v === 'Create' || v === 'Divide' ? -0.72 : 0.57)]; };
  const slot = (k) => [Math.sin(k * Math.PI / 3), Math.cos(k * Math.PI / 3), 0];
  const go = async (dir) => { const p = R.position, n = Math.hypot(...dir), s = [p.x, p.y, p.z]; for (let k = 1; k <= 6; k++) { R.position.set(...s.map((c, i) => c + dir[i] / n * 0.025 * k)); await wait(25); } await wait(250); };
  window.spell = async (yaw, hold, ...moves) => {
    L.position.set(-0.25, 1.3, -0.35); L.quaternion.set(-0.24 * Math.cos(yaw / 2), 0.97 * Math.sin(yaw / 2), 0.24 * Math.sin(yaw / 2), 0.97 * Math.cos(yaw / 2));
    R.position.set(0.2, 1.3, -0.4); R.quaternion.set(0, 0, 0, 1); await wait(100);
    R.setButtonValueImmediate('trigger', 1); await wait(300);
    for (const [v, k] of moves) { await go(verb(v)); await go(slot(k)); }
    await wait(hold);
  };
  window.done = async () => { R.setButtonValueImmediate('trigger', 0); await wait(200); };
  await spell(0, 0);
});
console.log(await measure('rings open'));
await page.evaluate(async () => {
  await done();
  // Six creations of eight copies: fires that orbit and lights that pull.
  for (let i = 0; i < 6; i++) { await spell(1.5 - i * 0.6, 4000, ['Create', i % 2 ? 1 : 2], ...(i % 2 ? [['Influence', 0]] : [['Animate', 4]]), ['Divide', 0]); await done(); }
});
console.log(await measure(`${made} creations of eight`));
await browser.close();

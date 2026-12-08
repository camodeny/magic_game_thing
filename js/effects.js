// Particle bursts and the timed-effects queue (after, wave, rise).
// ---------- particles
const PN = 1200,
  pPos = new Float32Array(PN * 3),
  pCol = new Float32Array(PN * 3),
  pBase = new Float32Array(PN * 3),
  pVel = new Float32Array(PN * 3),
  pLife = new Float32Array(PN),
  pMax = new Float32Array(PN),
  pGrav = new Float32Array(PN);
for (let i = 0; i < PN; i++) pPos[i * 3 + 1] = -999;
const pGeo = new THREE.BufferGeometry();
pGeo.setAttribute("position", new THREE.BufferAttribute(pPos, 3));
pGeo.setAttribute("color", new THREE.BufferAttribute(pCol, 3));
const points = new THREE.Points(
  pGeo,
  new THREE.PointsMaterial({
    size: 0.13,
    map: dotTex,
    vertexColors: true,
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
  }),
);
points.frustumCulled = false;
scene.add(points);
let pNext = 0;
const tc = new THREE.Color();
function burst(pos, color, n = 24, speed = 3, life = 0.8, up = 0, grav = 1) {
  tc.set(color);
  for (let k = 0; k < n; k++) {
    const i = pNext;
    pNext = (pNext + 1) % PN;
    pPos[i * 3] = pos.x;
    pPos[i * 3 + 1] = pos.y;
    pPos[i * 3 + 2] = pos.z;
    const th = rand(0, Math.PI * 2),
      ph = Math.acos(rand(-1, 1)),
      s = speed * rand(0.3, 1);
    pVel[i * 3] = Math.sin(ph) * Math.cos(th) * s;
    pVel[i * 3 + 1] = Math.cos(ph) * s + up;
    pVel[i * 3 + 2] = Math.sin(ph) * Math.sin(th) * s;
    const l = rand(0.85, 1.15);
    pBase[i * 3] = Math.min(1, tc.r * l);
    pBase[i * 3 + 1] = Math.min(1, tc.g * l);
    pBase[i * 3 + 2] = Math.min(1, tc.b * l);
    pLife[i] = pMax[i] = life * rand(0.6, 1);
    pGrav[i] = grav;
  }
}
function updateParticles(dt) {
  for (let i = 0; i < PN; i++) {
    if (pLife[i] <= 0) continue;
    pLife[i] -= dt;
    if (pLife[i] <= 0) {
      pPos[i * 3 + 1] = -999;
      continue;
    }
    pVel[i * 3 + 1] -= 3 * pGrav[i] * dt;
    const d = Math.exp(-dt * 1.5);
    for (let k = 0; k < 3; k++) {
      pVel[i * 3 + k] *= d;
      pPos[i * 3 + k] += pVel[i * 3 + k] * dt;
    }
    const f = Math.min(1, (pLife[i] / pMax[i]) * 2);
    for (let k = 0; k < 3; k++) pCol[i * 3 + k] = pBase[i * 3 + k] * f;
  }
  pGeo.attributes.position.needsUpdate = true;
  pGeo.attributes.color.needsUpdate = true;
}

// ---------- effects
let effects = [];
const addFx = (f) => effects.push(f);
// effects may add more effects while running (e.g. after() spawning a block), so collect into a fresh list
function runEffects(dt) {
  const cur = effects;
  effects = [];
  for (const f of cur) if (f(dt)) effects.push(f);
}
function after(t, fn) {
  addFx((dt) => {
    t -= dt;
    if (t > 0) return true;
    fn();
    return false;
  });
}
function wave(pos, color, maxR, dur = 0.6) {
  const m = new THREE.Mesh(
    new THREE.RingGeometry(0.85, 1, 56),
    basic(color, {
      transparent: true,
      side: THREE.DoubleSide,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
    }),
  );
  m.rotation.x = -Math.PI / 2;
  m.position.copy(pos);
  m.position.y += 0.06;
  scene.add(m);
  let t = 0;
  addFx((dt) => {
    t += dt;
    const k = t / dur;
    m.scale.setScalar(0.1 + k * maxR);
    m.material.opacity = 1 - k;
    if (k >= 1) {
      scene.remove(m);
      m.geometry.dispose();
      m.material.dispose();
      return false;
    }
    return true;
  });
}
function rise(mesh, toY, dur, solid) {
  const fromY = mesh.position.y;
  let t = 0;
  addFx((dt) => {
    t += dt;
    const k = Math.min(1, t / dur),
      e = 1 - (1 - k) ** 3;
    mesh.position.y = fromY + (toY - fromY) * e;
    if (solid) solid.box.setFromObject(mesh);
    return k < 1 && !mesh.userData.gone;
  });
}

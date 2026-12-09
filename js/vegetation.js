// Wind: swaying grass, wind streaks, tree groves, boulders, flowers, motes, and the per-frame scenery update.
// ---------- wind: blade geometry, swaying grass material, drifting wind streaks
const WIND = new V3(0.87, 0, 0.49);
function bladeGeo() {
  const H = 0.55,
    W = 0.026,
    pos = [],
    col = [],
    nrm = [],
    idx = [],
    rows = 4;
  for (let r = 0; r <= rows; r++) {
    const t = r / rows,
      w = W * Math.pow(1 - t, 0.75) * (r === rows ? 0 : 1),
      z = t * t * 0.08,
      c = 0.72 + 0.28 * t;
    if (r < rows) {
      pos.push(-w, t * H, z, w, t * H, z);
      col.push(c, c, c, c, c, c);
      nrm.push(0, 1, 0, 0, 1, 0);
    } else {
      pos.push(0, H, z);
      col.push(1, 1, 1);
      nrm.push(0, 1, 0);
    }
  }
  for (let r = 0; r < rows - 1; r++) {
    const a = r * 2;
    idx.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
  }
  const a = (rows - 1) * 2;
  idx.push(a, a + 1, a + 2);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setIndex(idx);
  return g;
}
const grassMat = toon(0xffffff, 0.15);
grassMat.vertexColors = true;
grassMat.side = THREE.DoubleSide;
const grassTime = { value: 0 };
grassMat.onBeforeCompile = function (sh) {
  celShader.call(this, sh);
  sh.uniforms.uTime = grassTime;
  sh.fragmentShader = sh.fragmentShader.replace(
    "#include <normal_fragment_begin>",
    "float faceDirection=1.0;vec3 normal=normalize(vNormal);vec3 geometryNormal=normal;",
  );
  sh.vertexShader = sh.vertexShader
    .replace("#include <common>", "#include <common>\nuniform float uTime;")
    .replace(
      "#include <project_vertex>",
      `
vec4 mvPosition=vec4(transformed,1.0);
#ifdef USE_INSTANCING
mvPosition=instanceMatrix*mvPosition;
#endif
float hh=position.y/0.55;vec2 wp=mvPosition.xz;
float gust=sin(uTime*0.7-wp.x*0.11-wp.y*0.06)*0.5+0.5;
float wv=sin(uTime*2.4-wp.x*0.8-wp.y*0.5)*0.35+gust*0.9;
mvPosition.xz+=vec2(0.87,0.49)*wv*hh*hh*0.17;mvPosition.y-=wv*wv*hh*hh*0.04;
mvPosition=modelViewMatrix*mvPosition;gl_Position=projectionMatrix*mvPosition;`,
    );
};
const streaks = [];
let streakT = 1;
function spawnStreak() {
  const n = 28,
    g = new THREE.BufferGeometry(),
    pos = new Float32Array(n * 6),
    col = new Float32Array(n * 6),
    idx = [];
  for (let i = 0; i < n - 1; i++) {
    const a = i * 2;
    idx.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
  }
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.setIndex(idx);
  const mesh = new THREE.Mesh(
    g,
    new THREE.MeshBasicMaterial({
      vertexColors: true,
      transparent: true,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      side: THREE.DoubleSide,
    }),
  );
  mesh.frustumCulled = false;
  scene.add(mesh);
  const me = camera.getWorldPosition(new V3()),
    side = new V3(-WIND.z, 0, WIND.x),
    head = me.clone().addScaledVector(WIND, -rand(5, 9)).addScaledVector(side, rand(-6, 6));
  head.y = rand(0.5, 3.2);
  const hist = [];
  for (let i = 0; i < n; i++) hist.push(head.clone());
  streaks.push({
    mesh,
    pos,
    col,
    head,
    hist,
    t: 0,
    life: rand(2.4, 3.6),
    ph: rand(0, 6),
    loopAt: Math.random() < 0.55 ? rand(0.7, 1.6) : -9,
  });
}
function updateStreaks(dt) {
  streakT -= dt;
  if (streakT <= 0 && streaks.length < 5) {
    spawnStreak();
    streakT = rand(0.7, 1.8);
  }
  const cam = camera.getWorldPosition(tv1),
    side = new V3(-WIND.z, 0, WIND.x),
    v = new V3(),
    d = new V3(),
    o = new V3();
  for (let k = streaks.length - 1; k >= 0; k--) {
    const s = streaks[k];
    s.t += dt;
    const lt = (s.t - s.loopAt) / 0.9;
    if (lt > 0 && lt < 1) {
      const a = lt * Math.PI * 2;
      v.copy(WIND)
        .multiplyScalar(Math.cos(a) * 4.5)
        .setY(Math.sin(a) * 4.5)
        .addScaledVector(side, 1.2);
    } else
      v.copy(WIND)
        .multiplyScalar(4.5)
        .addScaledVector(side, Math.sin(s.t * 2.6 + s.ph) * 1.3)
        .setY(Math.cos(s.t * 2 + s.ph) * 0.5);
    s.head.addScaledVector(v, dt);
    s.hist.pop();
    s.hist.unshift(s.head.clone());
    const fade = Math.min(1, s.t / 0.5) * Math.max(0, Math.min(1, (s.life - s.t) / 0.7)),
      n = s.hist.length;
    for (let i = 0; i < n; i++) {
      const p = s.hist[i];
      d.subVectors(s.hist[Math.max(0, i - 1)], s.hist[Math.min(n - 1, i + 1)]);
      o.subVectors(cam, p);
      const w = 0.012 * Math.sin((Math.PI * (i + 0.5)) / n);
      d.cross(o).normalize().multiplyScalar(w);
      s.pos.set([p.x + d.x, p.y + d.y, p.z + d.z, p.x - d.x, p.y - d.y, p.z - d.z], i * 6);
      const c = 0.34 * fade * Math.pow(1 - i / n, 0.6);
      s.col.set([c, c, c, c, c, c], i * 6);
    }
    s.mesh.geometry.attributes.position.needsUpdate = true;
    s.mesh.geometry.attributes.color.needsUpdate = true;
    if (s.t >= s.life) {
      scene.remove(s.mesh);
      s.mesh.geometry.dispose();
      s.mesh.material.dispose();
      streaks.splice(k, 1);
    }
  }
}
{
  // groves of painterly trees, instanced so hundreds stay cheap
  // deterministic lump: same geometry reads as hand-painted blobs, not perfect spheres
  function jumbleGeo(geo, amt, freq, seed) {
    const p = geo.attributes.position;
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i),
        y = p.getY(i),
        z = p.getZ(i);
      const n = vnoise(x * freq + seed, (y + z) * freq - seed) - 0.5,
        n2 = vnoise(z * freq - seed * 1.7, (x - y) * freq + seed) - 0.5,
        k = 1 + n * amt;
      p.setXYZ(i, x * k + n2 * amt * 0.2, y * (1 + n * amt * 0.7), z * k - n2 * amt * 0.15);
    }
    geo.computeVertexNormals();
    return geo;
  }
  const okTree = (x, z) => {
    const r = Math.hypot(x, z),
      h = terrainH(x, z);
    if (r < 17 || nearGatewayPath(x, z, 4) || nearLakeLandmark(x, z, 4) || h < LAKE.y + 0.6 || h > 40)
      return false;
    const e = 2;
    return (
      Math.abs(terrainH(x + e, z) - terrainH(x - e, z)) + Math.abs(terrainH(x, z + e) - terrainH(x, z - e)) <
      3
    );
  };
  const trees = [];
  for (let g = 0; g < 30; g++) {
    const a = rand(0, Math.PI * 2),
      r = rand(28, 190),
      cx = Math.cos(a) * r,
      cz = Math.sin(a) * r,
      n = 4 + ((Math.random() * 12) | 0),
      spread = rand(5, 14);
    for (let k = 0; k < n; k++) {
      const x = cx + rand(-spread, spread),
        z = cz + rand(-spread, spread);
      if (okTree(x, z)) trees.push([x, z, rand(1.1, 2.3)]);
    }
  }
  for (let k = 0; k < 30; k++) {
    const a = rand(0, Math.PI * 2),
      r = rand(19, 60),
      x = Math.cos(a) * r,
      z = Math.sin(a) * r;
    if (okTree(x, z)) trees.push([x, z, rand(1, 2)]);
  }
  const trunkGeo = jumbleGeo(new THREE.CylinderGeometry(0.13, 0.24, 1, 7, 3), 0.22, 1.6, 11.3);
  const trunks = new THREE.InstancedMesh(trunkGeo, toon(0xffffff, 0.2), trees.length);
  const crownGeo = jumbleGeo(new THREE.IcosahedronGeometry(1, 2), 0.34, 1.15, 3.7);
  // organic cluster: tall tuft, wide shoulders, low drooping puffs; no longer a symmetric ball
  const PUFF = [
    [0, 0.08, 0, 1],
    [0.62, -0.28, 0.28, 0.74],
    [-0.58, -0.26, -0.3, 0.78],
    [0.18, 0.56, -0.12, 0.64],
    [-0.22, -0.36, 0.58, 0.6],
    [0.3, -0.42, -0.5, 0.55],
    [-0.05, 0.85, 0.25, 0.42],
  ];
  const crowns = new THREE.InstancedMesh(crownGeo, toon(0xffffff, 0.35), trees.length * PUFF.length);
  const dm = new THREE.Object3D(),
    c = new THREE.Color(),
    ct = new THREE.Color();
  let ci = 0;
  trees.forEach(([x, z, s], i) => {
    const y = terrainH(x, z),
      th = 1.2 + s * 0.9;
    dm.position.set(x, y + th / 2 - 0.1, z);
    dm.rotation.set(rand(-0.05, 0.05), rand(0, 6.28), rand(-0.05, 0.05));
    dm.scale.set(s * rand(0.9, 1.1), th, s * rand(0.9, 1.1));
    dm.updateMatrix();
    trunks.setMatrixAt(i, dm.matrix);
    trunks.setColorAt(i, ct.setHSL(0.07 + rand(-0.015, 0.015), rand(0.38, 0.5), rand(0.24, 0.32)));
    const hue = rand(0.23, 0.3),
      lt = rand(0.26, 0.37),
      ry = rand(0, 6);
    for (const [dx, dy, dz, k] of PUFF) {
      const ox = dx * Math.cos(ry) - dz * Math.sin(ry),
        oz = dx * Math.sin(ry) + dz * Math.cos(ry);
      dm.position.set(x + ox * s * 1.35, y + th + s * 0.85 + dy * s * 1.25, z + oz * s * 1.35);
      dm.rotation.set(rand(-0.4, 0.4), rand(0, 6.28), rand(-0.4, 0.4));
      dm.scale.set(
        s * 1.35 * k * rand(0.95, 1.25),
        s * 1.05 * k * rand(0.85, 1.05),
        s * 1.35 * k * rand(0.9, 1.15),
      );
      dm.updateMatrix();
      crowns.setMatrixAt(ci, dm.matrix);
      // painterly light: sunlit tops go yellow-green, shaded skirts go deep green
      const lift = THREE.MathUtils.clamp(0.5 + dy * 0.9, 0, 1);
      crowns.setColorAt(
        ci,
        c.setHSL(hue + rand(-0.02, 0.025), rand(0.45, 0.6), lt + (lift - 0.5) * 0.13 + rand(-0.025, 0.025)),
      );
      ci++;
    }
  });
  if (trunks.instanceColor) trunks.instanceColor.needsUpdate = true;
  if (crowns.instanceColor) crowns.instanceColor.needsUpdate = true;
  shade(trunks);
  shade(crowns);
  scene.add(trunks, crowns);
  // Soft, instanced contact shade gives each grove a foothold in the meadow.
  const shadows = new THREE.InstancedMesh(groundShadowGeo, groundShadowMat, trees.length);
  trees.forEach(([x, z, size], i) => {
    const sx = x - size * 0.55,
      sz = z - size * 0.4;
    dm.position.set(sx, surfaceHeight(sx, sz) + 0.07, sz);
    dm.rotation.set(-Math.PI / 2, 0, 0);
    dm.scale.set(size * 4.2, size * 3.5, 1);
    dm.updateMatrix();
    shadows.setMatrixAt(i, dm.matrix);
  });
  scene.add(shadows);
}
{
  // ruins, boulders, grass
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * Math.PI * 2 + 0.2,
      h = rand(1, 3.2);
    const p = new THREE.Mesh(new THREE.CylinderGeometry(0.35, 0.4, h, 8), toon(0xbdb6a8));
    p.position.set(Math.cos(a) * 14, h / 2, Math.sin(a) * 14);
    scene.add(shade(p));
  }
  // mossy boulders scattered outside the yard — lumpy variants, painterly tints, no gameplay role
  function boulderGeo(seed, squash) {
    const g = new THREE.IcosahedronGeometry(1, 1),
      p = g.attributes.position;
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i),
        y = p.getY(i),
        z = p.getZ(i);
      const n = vnoise(x * 1.4 + seed, (y + z) * 1.4 - seed) - 0.5,
        n2 = vnoise(z * 1.8 - seed * 2.1, (x - y) * 1.8 + seed) - 0.5,
        k = 1 + n * 0.5;
      p.setXYZ(i, x * k + n2 * 0.14, y * k * squash, z * k - n2 * 0.12);
    }
    g.computeVertexNormals();
    return g;
  }
  const rockGeos = [boulderGeo(4.2, 0.82), boulderGeo(17.9, 0.95), boulderGeo(31.5, 0.7)];
  const rockTints = [0x9b978a, 0x8f8b80, 0xa8a094, 0x87837a].map((c) => toon(c, 0.4));
  const mossTints = [0x7f9f48, 0x6f9240, 0x8fae4e].map((c) => toon(c, 0.32));
  for (let i = 0; i < 40; i++) {
    const a = rand(0, Math.PI * 2),
      r = rand(18, 90),
      s = rand(0.5, 2.4),
      g = new THREE.Group();
    if (
      nearGatewayPath(Math.cos(a) * r, Math.sin(a) * r, s * 1.5) ||
      nearLakeLandmark(Math.cos(a) * r, Math.sin(a) * r, s * 1.5) ||
      Math.hypot(Math.cos(a) * r - LAKE.x, Math.sin(a) * r - LAKE.z) < LAKE.r * 1.15
    )
      continue;
    const rk = new THREE.Mesh(rockGeos[i % 3], rockTints[i % 4]);
    rk.scale.set(s * rand(1, 1.45), s * rand(0.7, 1.0), s * rand(0.9, 1.3));
    rk.rotation.set(rand(-0.25, 0.25), rand(0, 6), rand(-0.25, 0.25));
    g.add(rk);
    const ms = new THREE.Mesh(rockGeos[(i + 1) % 3], mossTints[i % 3]);
    ms.scale.set(rk.scale.x * rand(0.38, 0.58), rk.scale.y * rand(0.08, 0.15), rk.scale.z * rand(0.35, 0.58));
    ms.position.set(rand(-0.18, 0.18) * s, rk.scale.y * rand(0.55, 0.7), rand(-0.18, 0.18) * s);
    ms.rotation.y = rand(0, 6);
    g.add(ms);
    if (i % 3 === 0) {
      const pb = new THREE.Mesh(rockGeos[(i + 2) % 3], rockTints[(i + 1) % 4]),
        ps = s * rand(0.25, 0.4);
      pb.scale.set(ps, ps * 0.7, ps);
      pb.position.set(rand(0.9, 1.3) * s * (Math.random() < 0.5 ? -1 : 1), ps * 0.15, rand(-0.6, 0.6) * s);
      pb.rotation.y = rand(0, 6);
      g.add(pb);
    }
    g.position.set(Math.cos(a) * r, terrainH(Math.cos(a) * r, Math.sin(a) * r) + s * 0.08, Math.sin(a) * r);
    g.rotation.y = rand(0, 6);
    scene.add(shade(g));
  }
  // grass and flowers
  const propClearings = Object.values(PROP_SPOTS).flat();
  const spot = () => {
    for (;;) {
      const a = rand(0, Math.PI * 2),
        r = 4.15 + 60 * Math.pow(Math.random(), 1.15),
        x = Math.cos(a) * r,
        z = Math.sin(a) * r;
      if (Math.abs(x - LEDGE.x) < 1.8 && Math.abs(z - LEDGE.z) < 1.8) continue;
      if (terrainH(x, z) < LAKE.y + 0.3) continue;
      if (x > 6.8 && x < 16.4 && z > -2.9 && z < 2) continue; // the Lodestone Run (puzzles.js)
      if (propClearings.some(([px, pz]) => Math.hypot(x - px, z - pz) < 0.72)) continue;
      if (nearGatewayPath(x, z, -3) && gatewayStones.some(([sx, sz]) => Math.hypot(x - sx, z - sz) < 0.68))
        continue;
      return [x, z];
    }
  };
  const dm = new THREE.Object3D(),
    col = new THREE.Color(),
    NG = LOWEND ? 24000 : 56000;
  const grass = new THREE.InstancedMesh(bladeGeo(), grassMat, NG);
  for (let i = 0; i < NG; i++) {
    const [x, z] = spot(),
      nearProps = propClearings.some(([px, pz]) => Math.hypot(x - px, z - pz) < 0.7),
      s = rand(0.55, 1.35) * (nearProps ? 0.35 : 1);
    dm.position.set(x, terrainH(x, z), z);
    dm.rotation.set(0, rand(0, 6.28), 0);
    dm.scale.set(s * rand(0.8, 1.3), s, s);
    dm.updateMatrix();
    grass.setMatrixAt(i, dm.matrix);
    const patch = vnoise(x * 0.055 + 13, z * 0.055 - 7);
    grass.setColorAt(
      i,
      col.setHSL(
        0.225 + patch * 0.04 + rand(-0.01, 0.01),
        rand(0.4, 0.53),
        0.34 + patch * 0.13 + rand(-0.025, 0.025),
      ),
    );
  }
  grass.receiveShadow = true;
  grass.frustumCulled = false;
  scene.add(grass);
  const petals = (() => {
    const v = [];
    for (let j = 0; j < 5; j++) {
      const a = (j * Math.PI * 2) / 5,
        b = ((j + 0.5) * Math.PI * 2) / 5,
        c = ((j + 1) * Math.PI * 2) / 5;
      v.push(
        0,
        0,
        0,
        Math.cos(a) * 0.035,
        0,
        Math.sin(a) * 0.035,
        Math.cos(b) * 0.075,
        0.012,
        Math.sin(b) * 0.075,
        0,
        0,
        0,
        Math.cos(b) * 0.075,
        0.012,
        Math.sin(b) * 0.075,
        Math.cos(c) * 0.035,
        0,
        Math.sin(c) * 0.035,
      );
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(v, 3));
    return g;
  })();
  const NF = LOWEND ? 3600 : 7200,
    flowers = new THREE.InstancedMesh(petals, basic(0xffffff, { side: THREE.DoubleSide }), NF);
  for (let i = 0; i < NF; i++) {
    const [x, z] = spot();
    dm.position.set(x, terrainH(x, z) + rand(0.12, 0.32), z);
    dm.rotation.set(rand(-0.3, 0.3), rand(0, 6.28), rand(-0.3, 0.3));
    dm.scale.setScalar(rand(0.7, 1.3));
    dm.updateMatrix();
    flowers.setMatrixAt(i, dm.matrix);
    flowers.setColorAt(i, col.set([0xffffff, 0xffffff, 0xfff6d8, 0xffcf3a, 0xffb52e, 0x9fb8ff][i % 6]));
  }
  scene.add(flowers);
}
// drifting motes of light over the yard
const MN = 90,
  mPos = new Float32Array(MN * 3),
  mSeed = [];
for (let i = 0; i < MN; i++)
  mSeed.push([rand(-16, 16), rand(0.4, 4.5), rand(-16, 16), rand(0, 6.28), rand(0.2, 0.6)]);
const motes = new THREE.Points(
  new THREE.BufferGeometry().setAttribute("position", new THREE.BufferAttribute(mPos, 3)),
  new THREE.PointsMaterial({
    size: 0.07,
    map: dotTex,
    color: 0xfff3b8,
    transparent: true,
    opacity: 0.75,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
  }),
);
motes.frustumCulled = false;
scene.add(motes);
function updateScenery(dt) {
  gateGlow.opacity = 0.55 + 0.12 * Math.sin(clockT * 0.75);
  for (let i = 0; i < gateMoteSeeds.length; i++) {
    const m = gateMoteSeeds[i],
      t = clockT * m[4] + m[3];
    gateMotePositions[i * 3] = m[0] + Math.sin(t) * 0.14;
    gateMotePositions[i * 3 + 1] = 0.4 + ((m[1] + clockT * m[4]) % 5.4);
    gateMotePositions[i * 3 + 2] = m[2] + Math.cos(t) * 0.12;
  }
  gateMoteGeometry.attributes.position.needsUpdate = true;
  const x = player.position.x,
    z = player.position.z,
    y = terrainH(x, z);
  sun.target.position.set(x, y, z);
  sun.position.copy(sun.target.position).add(daylight.sunOffset);
  cloudRig.rotation.y += dt * 0.004;
  waterTex.offset.set(clockT * 0.006, clockT * 0.002);
  lakeTime.value = clockT;
  grassTime.value = clockT;
  updateStreaks(dt);
  lakeShimmer.position.x = Math.sin(clockT * 0.15) * 0.16;
  for (let i = 0; i < MN; i++) {
    const m = mSeed[i],
      t = clockT * m[4] + m[3];
    mPos[i * 3] = m[0] + Math.sin(t) * 1.2;
    mPos[i * 3 + 1] = m[1] + Math.sin(t * 1.7) * 0.4;
    mPos[i * 3 + 2] = m[2] + Math.cos(t * 0.8) * 1.2;
  }
  motes.geometry.attributes.position.needsUpdate = true;
  if (flashT > 0) {
    flashT -= dt;
    flashLight.intensity = flashI * Math.max(0, flashT / flashDur);
  }
}

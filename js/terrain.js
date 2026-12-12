// Analytic terrain height (shared by physics and scenery), the ground mesh and its height sampling.
// ---------- terrain (height is analytic so physics, grass and trees all agree)
const sstep = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
// Interpolates within one grid quad, split along the same diagonal as THREE.PlaneGeometry.
const triLerp = (u, v, a, b, c, d) =>
  u + v <= 1 ? a + (b - a) * u + (c - a) * v : d + (c - d) * (1 - u) + (b - d) * (1 - v);
function hash2(x, z) {
  const s = Math.sin(x * 127.1 + z * 311.7) * 43758.5453;
  return s - Math.floor(s);
}
function vnoise(x, z) {
  const xi = Math.floor(x),
    zi = Math.floor(z),
    xf = x - xi,
    zf = z - zi,
    u = xf * xf * (3 - 2 * xf),
    v = zf * zf * (3 - 2 * zf);
  const a = hash2(xi, zi),
    b = hash2(xi + 1, zi),
    c = hash2(xi, zi + 1),
    d = hash2(xi + 1, zi + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
function fbm(x, z, o) {
  let s = 0,
    a = 0.5,
    f = 1;
  for (let i = 0; i < o; i++) {
    s += a * vnoise(x * f, z * f);
    f *= 2.03;
    a *= 0.5;
  }
  return s;
}
const LAKE = { x: 14, z: -58, r: 22, y: -1.3 };
const OBSERVATORY = { x: LAKE.x + 7, z: LAKE.z - 28 };
function nearSegment(x, z, ax, az, bx, bz, radius) {
  const dx = bx - ax,
    dz = bz - az,
    t = THREE.MathUtils.clamp(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1);
  return Math.hypot(x - (ax + t * dx), z - (az + t * dz)) < radius;
}
// Sight lines kept clear of trees, rocks and tall grass.
function nearGatewayPath(x, z, margin = 0) {
  return nearSegment(x, z, -3, -4, -39, -52, 5 + margin);
}
function nearLakeLandmark(x, z, margin = 0) {
  return nearSegment(x, z, LAKE.x, LAKE.z + LAKE.r * 1.1, OBSERVATORY.x, OBSERVATORY.z, 5 + margin);
}
function ridged(x, z, o) {
  let s = 0,
    a = 0.5,
    f = 1;
  for (let i = 0; i < o; i++) {
    s += a * (1 - Math.abs(2 * vnoise(x * f, z * f) - 1));
    f *= 2.1;
    a *= 0.5;
  }
  return s;
}
const MESAS = [
  [-95, -120, 34, 26],
  [120, -95, 28, 20],
  [-140, 60, 40, 30],
  [70, 150, 30, 22],
  [175, 40, 26, 34],
];
const PEAKS = [
  [-87, -325, 136, 148],
  [73, -396, 118, 122],
  [235, -286, 172, 142],
  [-290, -180, 125, 158],
  [-367, 98, 155, 148],
  [126, 347, 146, 159],
];
function terrainH(x, z) {
  const r = Math.hypot(x, z);
  if (r < 19) return 0;
  let h = (fbm(x * 0.016 + 5, z * 0.016 + 9, 3) - 0.42) * 11 * sstep(19, 60, r);
  const ld = Math.hypot(x - LAKE.x, z - LAKE.z);
  h = Math.min(h, h * sstep(0, LAKE.r * 1.4, ld) - 4.5 * (1 - sstep(LAKE.r * 0.5, LAKE.r * 1.2, ld)));
  if (r > 80) {
    for (const [mx, mz, R, H] of MESAS) {
      const d = Math.hypot(x - mx, z - mz) + (vnoise(x * 0.06, z * 0.06) - 0.5) * 14;
      if (d < R + 14)
        h = Math.max(h, H * sstep(R + 12, R, d) + fbm(x * 0.04, z * 0.04, 2) * 4 * sstep(R, R - 10, d));
    }
  }
  if (r > 190) {
    const k = sstep(230, 410, r);
    h += (ridged(x * 0.0055 + 31, z * 0.0055 + 17, 5) - 0.38) * k * 155 + k * 23;
  }
  // Broad alpine ridges with smaller eroded spurs, beyond the playable valley.
  if (r > 160) {
    let crest = 0;
    for (const [px, pz, height, width] of PEAKS) {
      const d = Math.hypot(x - px, z - pz);
      crest = Math.max(crest, height * (1 - d / width));
    }
    h = Math.max(h * 0.72, (crest + (ridged(x * 0.012, z * 0.012, 4) - 0.36) * 67) * sstep(160, 245, r));
  }
  return h;
}
// The terrain is a square grid centred on the yard; surfaceHeight() samples the same grid.
const TERRAIN_SIZE = 1100,
  TERRAIN_DIVS = LOWEND ? 170 : 220,
  TERRAIN_STEP = TERRAIN_SIZE / TERRAIN_DIVS;
const SAND = new THREE.Color(0xb8a77c);
// Grass on gentle ground, rock on steep or high slopes, sand at the lake's edge.
const terrainColor = (() => {
  const grass = new THREE.Color(),
    rock = new THREE.Color(),
    snow = new THREE.Color(0xfff9e9);
  return (x, z, h, out) => {
    const e = 1.5,
      dx = terrainH(x + e, z) - terrainH(x - e, z),
      dz = terrainH(x, z + e) - terrainH(x, z - e),
      slope = 1 - (2 * e) / Math.hypot(dx, 2 * e, dz),
      n = fbm(x * 0.025, z * 0.025, 3);
    grass.setHSL(0.22 + n * 0.11, 0.48 + n * 0.16, 0.34 + n * 0.09);
    const strata = Math.sin(h * 0.58 + n * 4.0) * 0.5 + 0.5;
    rock.setHSL(0.55 + n * 0.066, 0.29, 0.32 + n * 0.16 + strata * 0.09);
    out
      .copy(grass)
      .lerp(rock, Math.max(sstep(0.2, 0.34, slope), sstep(110, 170, h) * sstep(0.1, 0.2, slope)));
    out.lerp(rock, sstep(14, 55, h));
    if (h > 65) out.lerp(snow, sstep(80, 92, h + 26 * n - 46 * slope));
    if (Math.hypot(x - LAKE.x, z - LAKE.z) < LAKE.r * 1.15 && h < LAKE.y + 0.6) out.lerp(SAND, 0.7);
    return out;
  };
})();
const ground = (() => {
  const SZ = TERRAIN_SIZE,
    N = TERRAIN_DIVS,
    g = new THREE.PlaneGeometry(SZ, SZ, N, N);
  g.rotateX(-Math.PI / 2);
  const p = g.attributes.position,
    col = new Float32Array(p.count * 3),
    c = new THREE.Color();
  for (let i = 0; i < p.count; i++) {
    const x = p.getX(i),
      z = p.getZ(i),
      h = terrainH(x, z);
    p.setY(i, h);
    terrainColor(x, z, h, c);
    col.set([c.r, c.g, c.b], i * 3);
  }
  // Refine only the lake's local terrain cells; the patch boundary interpolates
  // the original mesh so the high-detail lake blends without cracks.
  const step = TERRAIN_STEP,
    sub = 4,
    ix0 = Math.max(0, Math.floor((LAKE.x - 42 + SZ / 2) / step)),
    ix1 = Math.min(N, Math.ceil((LAKE.x + 42 + SZ / 2) / step)),
    iz0 = Math.max(0, Math.floor((LAKE.z - 42 + SZ / 2) / step)),
    iz1 = Math.min(N, Math.ceil((LAKE.z + 42 + SZ / 2) / step));
  const nx = (ix1 - ix0) * sub,
    nz = (iz1 - iz0) * sub,
    baseCount = p.count,
    verts = Array.from(p.array),
    uvs = Array.from(g.attributes.uv.array),
    cols = Array.from(col),
    indices = [],
    baseIndex = g.index.array;
  for (let iz = 0; iz < N; iz++)
    for (let ix = 0; ix < N; ix++) {
      if (ix >= ix0 && ix < ix1 && iz >= iz0 && iz < iz1) continue;
      const k = (iz * N + ix) * 6;
      for (let t = 0; t < 6; t++) indices.push(baseIndex[k + t]);
    }
  // Locates fractional grid coordinates within the coarse mesh for border blending.
  const coarseCell = (gx, gz) => {
    const ix = Math.min(N - 1, Math.floor(gx)),
      iz = Math.min(N - 1, Math.floor(gz));
    return { u: gx - ix, v: gz - iz, k: iz * (N + 1) + ix };
  };
  const coarseLerp = ({ u, v, k }, get) => triLerp(u, v, get(k), get(k + 1), get(k + N + 1), get(k + N + 2));
  for (let j = 0; j <= nz; j++)
    for (let i = 0; i <= nx; i++) {
      const gx = ix0 + i / sub,
        gz = iz0 + j / sub,
        x = -SZ / 2 + gx * step,
        z = -SZ / 2 + gz * step,
        edge = i === 0 || j === 0 || i === nx || j === nz;
      if (edge) {
        const cell = coarseCell(gx, gz);
        verts.push(
          x,
          coarseLerp(cell, (k) => p.getY(k)),
          z,
        );
        for (let ch = 0; ch < 3; ch++) cols.push(coarseLerp(cell, (k) => col[k * 3 + ch]));
      } else {
        const h = terrainH(x, z);
        terrainColor(x, z, h, c);
        verts.push(x, h, z);
        cols.push(c.r, c.g, c.b);
      }
      uvs.push(gx / N, 1 - gz / N);
    }
  for (let j = 0; j < nz; j++)
    for (let i = 0; i < nx; i++) {
      const a = baseCount + j * (nx + 1) + i,
        b = a + nx + 1;
      indices.push(a, b, a + 1, b, b + 1, a + 1);
    }
  g.setAttribute("position", new THREE.Float32BufferAttribute(verts, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(cols, 3));
  g.setIndex(indices);
  g.userData.lakeRefinement = { ix0, iz0, nx, nz, sub, baseCount };
  g.deleteAttribute("normal");
  g.computeVertexNormals();
  // Match border normals to the neighbouring coarse vertices to avoid a toon seam.
  const normals = g.attributes.normal,
    nv = new THREE.Vector3();
  for (let j = 0; j <= nz; j++)
    for (let i = 0; i <= nx; i++) {
      if (i !== 0 && j !== 0 && i !== nx && j !== nz) continue;
      const cell = coarseCell(ix0 + i / sub, iz0 + j / sub);
      nv.set(
        coarseLerp(cell, (k) => normals.getX(k)),
        coarseLerp(cell, (k) => normals.getY(k)),
        coarseLerp(cell, (k) => normals.getZ(k)),
      ).normalize();
      normals.setXYZ(baseCount + j * (nx + 1) + i, nv.x, nv.y, nv.z);
    }
  normals.needsUpdate = true;
  g.computeBoundingBox();
  g.computeBoundingSphere();
  // A seamless painted grain breaks up broad interpolated terrain colors.
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 256;
  const cx = canvas.getContext("2d");
  cx.fillStyle = "#deded5";
  cx.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 4500; i++) {
    const x = Math.random() * 256,
      y = Math.random() * 256,
      r = rand(0.5, 3);
    cx.fillStyle = i % 3 ? "rgba(255,255,245,0.075)" : "rgba(66,77,53,0.055)";
    cx.beginPath();
    cx.ellipse(x, y, r * 1.8, r, rand(0, 3.14), 0, 6.283);
    cx.fill();
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.repeat.set(70, 70);
  tex.anisotropy = Math.min(4, renderer.capabilities.getMaxAnisotropy());
  const m = new THREE.Mesh(g, toon(0xffffff, 0));
  m.material.vertexColors = true;
  m.material.map = tex;
  return m;
})();
ground.receiveShadow = true;
scene.add(ground);
rayTargets.push(ground);
// Interpolate the rendered terrain triangles for small ground-level details.
function surfaceHeight(x, z) {
  const n = TERRAIN_DIVS,
    p = ground.geometry.attributes.position,
    gx = (x + TERRAIN_SIZE / 2) / TERRAIN_STEP,
    gz = (z + TERRAIN_SIZE / 2) / TERRAIN_STEP,
    ref = ground.geometry.userData.lakeRefinement;
  let ix, iz, u, v, k, stride;
  if (
    ref &&
    gx >= ref.ix0 &&
    gz >= ref.iz0 &&
    gx < ref.ix0 + ref.nx / ref.sub &&
    gz < ref.iz0 + ref.nz / ref.sub
  ) {
    const fx = (gx - ref.ix0) * ref.sub,
      fz = (gz - ref.iz0) * ref.sub;
    ix = Math.floor(fx);
    iz = Math.floor(fz);
    u = fx - ix;
    v = fz - iz;
    stride = ref.nx + 1;
    k = ref.baseCount + iz * stride + ix;
  } else {
    ix = Math.floor(gx);
    iz = Math.floor(gz);
    if (ix < 0 || iz < 0 || ix >= n || iz >= n) return terrainH(x, z);
    u = gx - ix;
    v = gz - iz;
    stride = n + 1;
    k = iz * stride + ix;
  }
  return triLerp(u, v, p.getY(k), p.getY(k + 1), p.getY(k + stride), p.getY(k + stride + 1));
}
const groundShadowMat = basic(0x253528, {
  map: dotTex,
  transparent: true,
  opacity: 0.22,
  depthWrite: false,
});
const groundShadowGeo = new THREE.PlaneGeometry(1, 1);

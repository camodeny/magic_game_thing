// The lake and its shore, the lakeside observatory, the old gateway arch, the yard plaza and stepping stones.
const lakeTime = { value: 0 };
const waterTex = (() => {
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d");
  g.fillStyle = "#b0d8df";
  g.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 260; i++) {
    const x = rand(0, 256),
      y = rand(0, 256),
      w = rand(4, 25);
    g.strokeStyle = i % 3 ? "rgba(242,255,249,0.17)" : "rgba(209,241,235,0.09)";
    g.lineWidth = rand(0.5, 2);
    g.beginPath();
    g.moveTo(x, y);
    g.quadraticCurveTo(x + w * 0.5, y + rand(-2, 2), x + w, y);
    g.stroke();
  }
  const t = new THREE.CanvasTexture(c);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(3, 3);
  return t;
})();
{
  // Water is pale over the shallows and deepens toward the basin.
  const radius = LAKE.r * 1.25,
    rings = 30,
    segments = 96,
    positions = [],
    uvs = [],
    colors = [],
    depths = [],
    indices = [];
  const shallow = new THREE.Color(0x8fc7bb),
    deep = new THREE.Color(0x2d7895),
    color = new THREE.Color();
  for (let r = 0; r <= rings; r++) {
    const d = (radius * r) / rings;
    for (let i = 0; i <= segments; i++) {
      const a = (i / segments) * Math.PI * 2,
        x = Math.cos(a) * d,
        z = Math.sin(a) * d;
      positions.push(x, z, 0);
      uvs.push(x / (radius * 2) + 0.5, z / (radius * 2) + 0.5);
      const depth = LAKE.y - terrainH(LAKE.x + x, LAKE.z - z);
      color.copy(shallow).lerp(deep, sstep(0.15, 3.2, depth));
      colors.push(color.r, color.g, color.b);
      depths.push(depth);
    }
  }
  for (let r = 0; r < rings; r++)
    for (let i = 0; i < segments; i++) {
      const n = r * (segments + 1) + i;
      indices.push(n, n + 1, n + segments + 1, n + 1, n + segments + 2, n + segments + 1);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uvs, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.setAttribute("lakeDepth", new THREE.Float32BufferAttribute(depths, 1));
  g.setIndex(indices);
  g.computeVertexNormals();
  const mat = new THREE.MeshToonMaterial({
    color: 0xffffff,
    map: waterTex,
    gradientMap: gradTex,
    vertexColors: true,
    side: THREE.DoubleSide,
    transparent: true,
    depthWrite: false,
  });
  mat.userData.rim = 0.35;
  mat.onBeforeCompile = function (sh) {
    celShader.call(this, sh);
    Object.assign(sh.uniforms, daylightUniforms, { uLakeTime: lakeTime });
    sh.vertexShader = sh.vertexShader
      .replace(
        "#include <common>",
        "#include <common>\nvarying vec2 vLakeCoord; varying float vLakeDepth; attribute float lakeDepth;",
      )
      .replace(
        "#include <begin_vertex>",
        "#include <begin_vertex>\nvLakeCoord=position.xy; vLakeDepth=lakeDepth;",
      );
    sh.fragmentShader = sh.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>\nvarying vec2 vLakeCoord; varying float vLakeDepth; uniform float uLakeTime; ${daylightGLSL}`,
      )
      .replace(
        "gl_FragColor = vec4( outgoingLight, diffuseColor.a );",
        `float horizon=pow(1.0-abs(dot(normalize(vViewPosition),normalize(normal))),3.0);
    vec2 q=vLakeCoord;float wave=sin(q.y*1.9+sin(q.x*.27+uLakeTime*.27)*1.5-uLakeTime*.55)*sin(q.x*.6+q.y*.5+uLakeTime*.18);
    float glint=smoothstep(.65,.9,wave);float bands=pow(max(0.0,sin(q.y*2.8+sin(q.x*.5+uLakeTime*.35)*1.1-uLakeTime*.45)),7.0);
    float path=exp(-pow((q.x-3.0+sin(q.y*.18+uLakeTime*.18)*.6)/3.5,2.0));
    float shore=1.0-smoothstep(.0,.9,vLakeDepth);diffuseColor.a*=smoothstep(-.25,.8,vLakeDepth);outgoingLight=mix(outgoingLight,vec3(.65,.82,.74),shore*.2);
    vec3 worldView = inverseTransformDirection(normalize(vViewPosition), viewMatrix);
    vec3 rippleNormal = normalize(vec3(.042*cos(q.x*.9+q.y*2.2-uLakeTime), 1.0,
      .075*sin(q.y*1.8-q.x*.25+uLakeTime*.85)));
    vec3 reflectedWorld = reflect(-worldView, rippleNormal);
    vec3 skyTint = daylightSky(reflectedWorld);
    float sunSpark = pow(max(dot(reflectedWorld, sunDirection), 0.0), 65.0);
    outgoingLight = mix(outgoingLight, skyTint, .15+horizon*.56);
    outgoingLight += vec3(.18,.21,.20)*glint*(.35+.65*horizon)
      +vec3(.21,.24,.22)*bands*path+vec3(1.0,.72,.46)*sunSpark*.95;
    gl_FragColor = vec4( outgoingLight, diffuseColor.a );`,
      );
  };
  const w = new THREE.Mesh(g, mat);
  w.rotation.x = -Math.PI / 2;
  w.position.set(LAKE.x, LAKE.y, LAKE.z);
  w.receiveShadow = false;
  scene.add(w);
}
// Place shore details against the actual rendered terrain, not its coarser analytic approximation.
{
  const banks = [];
  for (let i = 0; i < 90; i++) {
    if (vnoise(i * 0.13 + 9, 4) < 0.43) continue;
    const a = (i / 90) * Math.PI * 2 + rand(-0.018, 0.018);
    let best = null,
      err = Infinity;
    for (let r = 13; r < 30; r += 0.65) {
      const x = LAKE.x + Math.cos(a) * r,
        z = LAKE.z + Math.sin(a) * r,
        y = surfaceHeight(x, z);
      if (Math.abs(y - LAKE.y - 0.12) < err) {
        best = [x, y, z, a];
        err = Math.abs(y - LAKE.y - 0.12);
      }
    }
    if (best && err < 0.4) banks.push(best);
  }
  const reedGeo = new THREE.ConeGeometry(0.045, 1, 4),
    reedMat = toon(0x728957, 0.05),
    seedGeo = new THREE.CylinderGeometry(0.035, 0.035, 0.22, 5),
    seedMat = toon(0x796044, 0.05);
  const count = banks.length * 3,
    reeds = new THREE.InstancedMesh(reedGeo, reedMat, count),
    heads = new THREE.InstancedMesh(seedGeo, seedMat, count),
    o = new THREE.Object3D();
  let n = 0;
  for (const [x, y, z] of banks)
    for (let j = 0; j < 3; j++) {
      const dx = rand(-0.35, 0.35),
        dz = rand(-0.35, 0.35),
        h = rand(0.55, 1.15);
      o.position.set(x + dx, y + h / 2, z + dz);
      o.rotation.set(rand(-0.12, 0.12), rand(0, 6), rand(-0.12, 0.12));
      o.scale.set(1, h, 1);
      o.updateMatrix();
      reeds.setMatrixAt(n, o.matrix);
      o.position.y = y + h;
      o.scale.set(1, 1, 1);
      o.updateMatrix();
      heads.setMatrixAt(n, o.matrix);
      n++;
    }
  scene.add(reeds, heads);
  const rockGeo = new THREE.IcosahedronGeometry(1, 1),
    rockMat = toon(0x8d9c91, 0.08),
    rocks = new THREE.InstancedMesh(rockGeo, rockMat, Math.ceil(banks.length / 4));
  n = 0;
  for (let i = 0; i < banks.length; i += 4) {
    const [x, y, z] = banks[i],
      sz = rand(0.28, 0.65);
    o.position.set(x, y + sz * 0.12, z);
    o.rotation.set(rand(-0.3, 0.3), rand(0, 6), rand(-0.3, 0.3));
    o.scale.set(sz * 1.3, sz * 0.55, sz);
    o.updateMatrix();
    rocks.setMatrixAt(n++, o.matrix);
  }
  scene.add(rocks);
  // A few pads gather near sheltered parts of the shoreline.
  const pads = [];
  for (let i = 0; i < banks.length; i += 5) {
    const [x, y, z] = banks[i],
      dx = LAKE.x - x,
      dz = LAKE.z - z,
      len = Math.hypot(dx, dz);
    for (let k = 0; k < 3; k++) {
      const d = rand(1.5, 4),
        px = x + (dx / len) * d + rand(-0.45, 0.45),
        pz = z + (dz / len) * d + rand(-0.45, 0.45);
      if (surfaceHeight(px, pz) < LAKE.y - 0.15) pads.push([px, pz, rand(0.14, 0.25)]);
    }
  }
  const padGeo = new THREE.CircleGeometry(1, 12, 0, Math.PI * 1.9),
    padMat = toon(0x6c9254, 0.08),
    padMesh = new THREE.InstancedMesh(padGeo, padMat, pads.length);
  n = 0;
  for (const [x, z, size] of pads) {
    o.position.set(x, LAKE.y + 0.035, z);
    o.rotation.set(-Math.PI / 2, 0, rand(0, 6.28));
    o.scale.set(size, size, 1);
    o.updateMatrix();
    padMesh.setMatrixAt(n++, o.matrix);
  }
  scene.add(padMesh);
}
// Weathered lakeside observatory: a small destination across the water.
{
  const { x, z } = OBSERVATORY,
    y = terrainH(x, z),
    group = new THREE.Group(),
    stone = toon(0xa3a497, 0.1),
    trim = toon(0x777f79, 0.08),
    roof = toon(0x567d7b, 0.1);
  const add = (g, m, px, py, pz, rz = 0) => {
    const o = new THREE.Mesh(g, m);
    o.position.set(px, py, pz);
    o.rotation.z = rz;
    group.add(o);
    return o;
  };
  add(new THREE.CylinderGeometry(3.1, 3.3, 0.35, 8), trim, 0, 0.2, 0);
  for (let i = 0; i < 6; i++) {
    const a = (i * Math.PI) / 3,
      h = i === 1 ? 2.3 : 3.3;
    add(
      new THREE.CylinderGeometry(0.24, 0.3, h, 7),
      stone,
      Math.cos(a) * 2.25,
      h / 2 + 0.35,
      Math.sin(a) * 2.25,
      i === 1 ? 0.08 : 0,
    );
  }
  add(new THREE.CylinderGeometry(2.8, 2.8, 0.28, 8), trim, 0, 3.75, 0);
  add(new THREE.ConeGeometry(3.15, 1.45, 8), roof, 0, 4.6, 0);
  add(new THREE.SphereGeometry(0.18, 8, 6), trim, 0, 5.45, 0);
  group.position.set(x, y, z);
  group.rotation.y = 0.2;
  group.scale.setScalar(1.35);
  scene.add(shade(group));
}
// Broken horizontal glints catch the light without billboard-like rings.
const lakeShimmer = new THREE.Group();
scene.add(lakeShimmer);
{
  const geo = new THREE.PlaneGeometry(1, 1),
    mat = basic(0xd9f0e6, { transparent: true, opacity: 0.32, depthWrite: false, side: THREE.DoubleSide });
  const count = LOWEND ? 90 : 150,
    marks = new THREE.InstancedMesh(geo, mat, count),
    o = new THREE.Object3D();
  for (let i = 0; i < count; i++) {
    const a = rand(0, 6.283),
      r = 15 * Math.sqrt(Math.random()),
      x = LAKE.x + Math.cos(a) * r,
      z = LAKE.z + Math.sin(a) * r;
    o.position.set(x, LAKE.y + 0.025, z);
    o.rotation.set(-Math.PI / 2, 0, rand(-0.07, 0.07));
    o.scale.set(rand(0.25, 1.1), rand(0.015, 0.04), 1);
    o.updateMatrix();
    marks.setMatrixAt(i, o.matrix);
  }
  lakeShimmer.add(marks);
}
// A faint, slow pulse makes the old arch feel enchanted without implying a portal.
const gateGlow = basic(0x83e4e7, {
  transparent: true,
  opacity: 0.6,
  depthWrite: false,
  blending: THREE.AdditiveBlending,
});
const gateMoteGeometry = new THREE.BufferGeometry(),
  gateMotePositions = new Float32Array(40 * 3),
  gateMoteSeeds = Array.from({ length: 40 }, (_, i) => [
    -1.7 + 3.4 * hash2(i, 1),
    0.4 + 5.2 * hash2(i, 2),
    -0.4 + 0.8 * hash2(i, 3),
    6.28 * hash2(i, 4),
    0.12 + 0.18 * hash2(i, 5),
  ]);
// A fragment of an old ceremonial arch, partly reclaimed by the meadow.
{
  const group = new THREE.Group(),
    stone = toon(0xb3b2a1, 0.12),
    dark = toon(0x818c7d, 0.08),
    moss = toon(0x71855b, 0.12),
    gold = toon(0xb9a779, 0.2);
  const piece = (geo, mat, x, y, z, rz = 0) => {
    const m = new THREE.Mesh(geo, mat);
    m.position.set(x, y, z);
    m.rotation.z = rz;
    group.add(m);
    return m;
  };
  const shaft = new THREE.CylinderGeometry(0.58, 0.68, 3.9, 8),
    base = new THREE.CylinderGeometry(0.9, 1, 0.45, 8),
    cap = new THREE.CylinderGeometry(0.9, 0.72, 0.35, 8);
  for (const side of [-1, 1]) {
    piece(base, dark, side * 2.5, 0.23, 0);
    piece(shaft, stone, side * 2.5, 2.35, 0, side * 0.025);
    piece(cap, stone, side * 2.5, 4.48, 0);
    piece(new THREE.CylinderGeometry(0.78, 0.78, 0.09, 8), gold, side * 2.5, 4.65, 0);
  }
  const arch = new THREE.Mesh(new THREE.TorusGeometry(2.5, 0.34, 8, 32, Math.PI), stone);
  arch.position.set(0, 4.65, 0);
  group.add(arch);
  const inner = new THREE.Mesh(new THREE.TorusGeometry(2.12, 0.055, 6, 32, Math.PI), gold);
  inner.position.set(0, 4.65, 0.37);
  group.add(inner);
  const arcLight = new THREE.Mesh(new THREE.TorusGeometry(2.12, 0.065, 6, 32, Math.PI), gateGlow);
  arcLight.position.set(0, 4.65, 0.43);
  group.add(arcLight);
  for (const side of [-1, 1])
    for (let i = 0; i < 3; i++) {
      const mark = new THREE.Mesh(new THREE.RingGeometry(0.07, 0.095, 4), gateGlow);
      mark.position.set(side * 2.5, 1.35 + i * 0.78, 0.63);
      mark.rotation.z = Math.PI / 4;
      group.add(mark);
    }
  const sigil = new THREE.Mesh(new THREE.RingGeometry(0.18, 0.24, 4), gateGlow);
  sigil.position.set(0, 7.15, 0.42);
  sigil.rotation.z = Math.PI / 4;
  group.add(sigil);
  // A thin aurora in the opening uses local space, so it stays fixed in VR.
  const veil = new THREE.Mesh(
    new THREE.PlaneGeometry(4.0, 6.65),
    new THREE.ShaderMaterial({
      uniforms: { time: lakeTime },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      vertexShader: `
      varying vec2 veilUV;
      void main() {
        veilUV = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,
      fragmentShader: `
      uniform float time;
      varying vec2 veilUV;
      void main() {
        vec2 p = veilUV;
        float x = p.x * 2.0 - 1.0;
        float arch = 0.69 + 0.31 * sqrt(max(0.0, 1.0 - x*x));
        float edge = smoothstep(0.0, .16, arch - p.y) *
          smoothstep(0.0, .2, 1.0 - abs(x)) * smoothstep(0.0, .18, p.y);
        float folds = .5 + .5 * sin(x*19.0 + sin(p.y*5.0-time*.65)*2.5 + time*.3);
        vec3 color = mix(vec3(.23,.44,.72), vec3(.40,.94,.78), folds);
        gl_FragColor = vec4(color, edge * (.12 + .27 * folds * folds));
        #include <encodings_fragment>
      }`,
    }),
  );
  veil.position.set(0, 3.44, 0);
  group.add(veil);
  gateMoteGeometry.setAttribute("position", new THREE.BufferAttribute(gateMotePositions, 3));
  const particles = new THREE.Points(
    gateMoteGeometry,
    new THREE.PointsMaterial({
      size: 0.19,
      map: dotTex,
      color: 0x8bffef,
      transparent: true,
      opacity: 0.88,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
    }),
  );
  particles.frustumCulled = false;
  group.add(particles);
  // Broken masonry and creeping moss soften the outline.
  const rubble = new THREE.IcosahedronGeometry(1, 0);
  for (let i = 0; i < 15; i++) {
    const x = rand(-4.8, 4.8),
      z = rand(-2.4, 2.4),
      m = piece(rubble, i % 4 ? stone : dark, x, 0.2, z, rand(-1, 1));
    m.scale.set(rand(0.3, 0.75), rand(0.2, 0.4), rand(0.3, 0.7));
  }
  for (let i = 0; i < 15; i++) {
    const side = i % 2 ? 1 : -1,
      y = rand(0.3, 4.1),
      leaf = piece(new THREE.IcosahedronGeometry(0.14, 0), moss, side * 2.5 + rand(-0.5, 0.5), y, 0.55);
    leaf.scale.set(rand(0.7, 1.5), rand(0.8, 2), 0.5);
  }
  const x = -24,
    z = -32;
  group.position.set(x, terrainH(x, z), z);
  group.rotation.y = -0.3;
  scene.add(shade(group));
  veil.castShadow = false;
  for (const side of [-1, 1]) {
    const px = x + Math.cos(-0.3) * side * 2.5,
      pz = z - Math.sin(-0.3) * side * 2.5,
      m = new THREE.Mesh(groundShadowGeo, groundShadowMat);
    m.rotation.x = -Math.PI / 2;
    m.position.set(px, surfaceHeight(px, pz) + 0.035, pz);
    m.scale.set(2.5, 2, 1);
    scene.add(m);
  }
}
const plaza = new THREE.Mesh(new THREE.CircleGeometry(4, 48), toon(0x776c59, 0));
plaza.rotation.x = -Math.PI / 2;
plaza.position.y = 0.005;
plaza.receiveShadow = true;
scene.add(plaza);
rayTargets.push(plaza);
for (const r of [1.4, 3.6]) {
  const m = new THREE.Mesh(new THREE.RingGeometry(r - 0.04, r, 64), basic(0xb89f6a));
  m.rotation.x = -Math.PI / 2;
  m.position.y = 0.01;
  scene.add(m);
}
// Hand-cut paving: individual warm stone wedges over a dark mortar bed.
{
  const positions = [],
    colors = [],
    palette = [0x989481, 0xa7a692, 0x99937f, 0xafaa92, 0xa09c89],
    c = new THREE.Color();
  for (const [inner, outer, count, offset] of [
    [0.38, 1.34, 12, 0],
    [1.46, 2.43, 20, 0.08],
    [2.54, 3.53, 28, 0],
    [3.64, 3.98, 32, 0.04],
  ]) {
    for (let i = 0; i < count; i++) {
      const a = offset + (i * 2 * Math.PI) / count + 0.012,
        b = offset + ((i + 1) * 2 * Math.PI) / count - 0.012,
        r0 = inner + 0.018,
        r1 = outer - 0.018;
      const verts = [
        [r0 * Math.cos(a), r0 * Math.sin(a)],
        [r1 * Math.cos(a), r1 * Math.sin(a)],
        [r1 * Math.cos(b), r1 * Math.sin(b)],
        [r0 * Math.cos(b), r0 * Math.sin(b)],
      ];
      c.set(palette[(i + count) % palette.length]);
      for (const j of [0, 2, 1, 0, 3, 2]) {
        positions.push(verts[j][0], 0.013, verts[j][1]);
        colors.push(c.r, c.g, c.b);
      }
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  geo.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  geo.computeVertexNormals();
  const mat = toon(0xffffff, 0.05);
  mat.vertexColors = true;
  mat.side = THREE.DoubleSide;
  const tiles = new THREE.Mesh(geo, mat);
  tiles.receiveShadow = true;
  scene.add(tiles);
  const center = new THREE.Mesh(new THREE.CircleGeometry(0.36, 24), toon(0x9f9273));
  center.rotation.x = -Math.PI / 2;
  center.position.y = 0.015;
  scene.add(center);
}
const gatewayStones = [];
// Irregular stepping stones lead from the practice circle toward the old gate.
{
  const geo = new THREE.CylinderGeometry(1, 1, 0.12, 7),
    mat = toon(0xb5ad92, 0.08),
    stones = new THREE.InstancedMesh(geo, mat, 22),
    dummy = new THREE.Object3D();
  for (let i = 0; i < 22; i++) {
    const t = i / 21,
      x = -3 - t * 21 + Math.sin(i * 2.3) * 0.55 * Math.min(1, (1 - t) * 10),
      z = -4 - t * 28 + Math.cos(i * 1.7) * 0.5 * Math.min(1, (1 - t) * 10);
    gatewayStones.push([x, z]);
    dummy.position.set(x, terrainH(x, z) + 0.02, z);
    dummy.rotation.set(0, i * 1.7, 0);
    dummy.scale.set(rand(0.45, 0.8), 1, rand(0.32, 0.58));
    dummy.updateMatrix();
    stones.setMatrixAt(i, dummy.matrix);
    stones.setColorAt(i, new THREE.Color([0xf0e8d6, 0xd4d4c2, 0xe3d8bd, 0xf3e8cf][i % 4]));
  }
  stones.receiveShadow = true;
  scene.add(stones);
}
// Soft shade just beyond the stones' edges anchors the path to the meadow.
{
  const mat = groundShadowMat.clone();
  mat.opacity = 0.38;
  const shadows = new THREE.InstancedMesh(groundShadowGeo, mat, gatewayStones.length),
    o = new THREE.Object3D();
  gatewayStones.forEach(([x, z], i) => {
    o.position.set(x, surfaceHeight(x, z) + 0.025, z);
    o.rotation.set(-Math.PI / 2, 0, i * 1.7);
    o.scale.set(1.65, 1.2, 1);
    o.updateMatrix();
    shadows.setMatrixAt(i, o.matrix);
  });
  scene.add(shadows);
}

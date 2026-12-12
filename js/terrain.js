// A floating garden sloping gently onto a walkable sea of mist.
const smoothGarden = (a, b, x) => {
  const t = THREE.MathUtils.clamp((x - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};
function terrainH(x, z) {
  const r = Math.hypot(x, z) + 1.6 * Math.sin(x * 0.34) * Math.sin(z * 0.45);
  const hills = Math.sin(x * 0.37 + z * 0.19) * 0.45 + Math.cos(z * 0.46) * 0.48;
  return smoothGarden(13, 21, r) * hills - 4.8 * smoothGarden(23, 34, r);
}
const ground = (() => {
  const n = 160,
    g = new THREE.PlaneGeometry(n, n, n, n).rotateX(-Math.PI / 2),
    p = g.attributes.position;
  const colors = [],
    c = new THREE.Color(),
    blue = new THREE.Color(0x403779),
    mist = new THREE.Color(0xe6aecb);
  for (let i = 0; i < p.count; i++) {
    const x = p.getX(i),
      z = p.getZ(i),
      y = terrainH(x, z);
    p.setY(i, y);
    const k = 0.45 + 0.22 * Math.sin(x * 0.46 + z * 0.5) + 0.22 * Math.sin(x * 0.24 - z * 0.78);
    c.set(0x258e85)
      .lerp(blue, k)
      .lerp(mist, smoothGarden(21, 32, Math.hypot(x, z)));
    colors.push(c.r, c.g, c.b);
  }
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.computeVertexNormals();
  const mat = toon(0xffffff, 0);
  mat.vertexColors = true;
  const m = new THREE.Mesh(g, mat);
  m.receiveShadow = true;
  scene.add(m);
  rayTargets.push(m);
  return m;
})();
function surfaceHeight(x, z) {
  const a = Math.floor(x),
    b = Math.floor(z),
    u = x - a,
    v = z - b;
  const left = terrainH(a + 1, b),
    right = terrainH(a, b + 1);
  return u + v <= 1
    ? terrainH(a, b) * (1 - u - v) + left * u + right * v
    : terrainH(a + 1, b + 1) * (u + v - 1) + left * (1 - v) + right * (1 - u);
}

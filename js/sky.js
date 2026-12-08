// Sky dome, sun disc and drifting cloud banks.
{
  // sky dome
  const g = new THREE.SphereGeometry(600, 32, 16),
    p = g.attributes.position,
    col = [];
  const top = new THREE.Color(0x568ec3),
    bot = new THREE.Color(0xd5e4e1);
  for (let i = 0; i < p.count; i++) {
    const t = Math.pow(THREE.MathUtils.clamp((p.getY(i) / 600) * 1.6 + 0.02, 0, 1), 0.6);
    const c = bot.clone().lerp(top, t);
    col.push(c.r, c.g, c.b);
  }
  g.setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
  const sky = new THREE.Mesh(
    g,
    new THREE.MeshBasicMaterial({
      vertexColors: true,
      side: THREE.BackSide,
      fog: false,
      depthWrite: false,
    }),
  );
  sky.renderOrder = -1;
  scene.add(sky);
}
const cloudRig = new THREE.Group();
scene.add(cloudRig);
{
  // sun disc and drifting clouds
  const dir = sun.position.clone().normalize();
  for (const [sz, op, col] of [
    [150, 0.55, 0xffe2a8],
    [46, 1, 0xfff6dc],
  ]) {
    const sp = new THREE.Sprite(glowMat(col, op));
    sp.position.copy(dir).multiplyScalar(560);
    sp.scale.setScalar(sz);
    sp.renderOrder = -0.5;
    scene.add(sp);
  }
  // Soft layered cloud banks painted into a shared translucent texture.
  const canvas = document.createElement("canvas");
  canvas.width = 512;
  canvas.height = 256;
  const ctx = canvas.getContext("2d");
  for (let i = 0; i < 180; i++) {
    const x = 256 + (Math.random() - 0.5) * 390,
      y = 135 + (Math.random() - 0.5) * 70;
    const taper = Math.max(0, 1 - Math.abs(x - 256) / 220),
      radius = rand(15, 45) * taper;
    if (radius < 1) continue;
    const grad = ctx.createRadialGradient(x, y, 0, x, y, radius);
    grad.addColorStop(0, "rgba(255,255,255,0.09)");
    grad.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.ellipse(x, y, radius * 1.7, radius * 0.65, 0, 0, Math.PI * 2);
    ctx.fill();
  }
  const tex = new THREE.CanvasTexture(canvas),
    mat = new THREE.MeshBasicMaterial({
      map: tex,
      transparent: true,
      opacity: 0.85,
      depthWrite: false,
      fog: false,
      side: THREE.DoubleSide,
    }),
    geo = new THREE.PlaneGeometry(1, 1);
  for (let i = 0; i < 18; i++) {
    const a = (i / 18) * Math.PI * 2 + rand(-0.12, 0.12),
      r = rand(300, 470),
      cloud = new THREE.Mesh(geo, mat);
    cloud.position.set(Math.cos(a) * r, rand(95, 180), Math.sin(a) * r);
    cloud.rotation.y = -Math.PI / 2 - a;
    cloud.scale.set(rand(120, 230), rand(55, 85), 1);
    cloudRig.add(cloud);
  }
}

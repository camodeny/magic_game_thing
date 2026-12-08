// Static solids that bodies and the player stand on, and the high ledge.
// ---------- solids, ground height
const solids = [];
function addSolid(mesh, perm) {
  const s = { mesh, box: new THREE.Box3().setFromObject(mesh), perm };
  solids.push(s);
  return s;
}
function groundAt(x, z, refY) {
  let h = terrainH(x, z);
  for (const s of solids) {
    const b = s.box;
    if (
      x > b.min.x - 0.05 &&
      x < b.max.x + 0.05 &&
      z > b.min.z - 0.05 &&
      z < b.max.z + 0.05 &&
      b.max.y <= refY + 0.5 &&
      b.max.y > h
    )
      h = b.max.y;
  }
  return h;
}
const stoneMat = toon(0xa9a39a);
{
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d");
  g.fillStyle = "#e8e6df";
  g.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 3000; i++) {
    const x = rand(0, 256),
      y = rand(0, 256);
    g.fillStyle = i % 2 ? "rgba(86,83,72,0.055)" : "rgba(255,255,245,0.1)";
    g.fillRect(x, y, rand(0.5, 3), rand(0.5, 2));
  }
  // Fine mineral seams, kept subtle so the hidden glyphs remain legible.
  for (let i = 0; i < 16; i++) {
    const x = rand(0, 256),
      y = rand(0, 256);
    g.strokeStyle = "rgba(65,68,61,0.14)";
    g.lineWidth = rand(0.5, 1.3);
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x + rand(-12, 12), y + rand(8, 24));
    g.lineTo(x + rand(-16, 16), y + rand(24, 40));
    g.stroke();
  }
  stoneMat.map = new THREE.CanvasTexture(c);
}
{
  // the high ledge
  const m = new THREE.Mesh(new THREE.BoxGeometry(3, 3, 3), stoneMat);
  m.position.set(LEDGE.x, 1.5, LEDGE.z);
  scene.add(shade(m));
  rayTargets.push(m);
  addSolid(m, true);
}

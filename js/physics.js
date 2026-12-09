// The Rapier world: terrain collider, collision groups, the player's collider, stepping and ray queries.
// RAPIER is loaded and initialised by index.html before any game script runs.
// ---------- world
const world = new RAPIER.World({ x: 0, y: -9.8, z: 0 });
const physEvents = new RAPIER.EventQueue(true);
// Collision groups: a collider's 32-bit groups value is (membership << 16) | filter.
const G_GROUND = 0x0001,
  G_BODY = 0x0002,
  G_PLAYER = 0x0004;
const groups = (member, filter) => member * 0x10000 + filter;
const GROUND_GROUPS = groups(G_GROUND, 0xffff),
  BODY_GROUPS = groups(G_BODY, 0xffff),
  PLAYER_GROUPS = groups(G_PLAYER, G_BODY),
  QUERY_GROUND = groups(0xffff, G_GROUND),
  QUERY_BODY = groups(0xffff, G_BODY);

// ---------- terrain: a heightfield sampled from the rendered ground, covering the area bodies can reach
const PHYS_SPAN = 200,
  PHYS_CELLS = 200;
{
  const n = PHYS_CELLS,
    h = new Float32Array((n + 1) * (n + 1));
  // Rapier stores the heights column by column: column j runs along x, row i along z.
  for (let j = 0; j <= n; j++)
    for (let i = 0; i <= n; i++)
      h[j * (n + 1) + i] = surfaceHeight(
        -PHYS_SPAN / 2 + (j * PHYS_SPAN) / n,
        -PHYS_SPAN / 2 + (i * PHYS_SPAN) / n,
      );
  world.createCollider(
    // No FIX_INTERNAL_EDGES: in Rapier 0.21 it lets round shapes fall through at some spots.
    RAPIER.ColliderDesc.heightfield(n, n, h, { x: PHYS_SPAN, y: 1, z: PHYS_SPAN })
      .setFriction(0.8)
      .setCollisionGroups(GROUND_GROUPS),
  );
}

// ---------- the player: a kinematic capsule that follows the head so walking nudges props aside
const playerRb = world.createRigidBody(RAPIER.RigidBodyDesc.kinematicPositionBased());
world.createCollider(RAPIER.ColliderDesc.capsule(0.45, 0.25).setCollisionGroups(PLAYER_GROUPS), playerRb);
// Grapples and resets jump the capsule there instead of sweeping it through everything on the way.
function syncPlayerCollider() {
  const cw = camera.getWorldPosition(tv1).setY(player.position.y + 0.85);
  if (grap || cw.distanceTo(playerRb.translation()) > 1) playerRb.setTranslation(cw, true);
  else moveKinematic(playerRb, cw);
}

// ---------- stepping: whole steps of at most 1/60 s, so a slow frame doesn't destabilise stacks
const PHYS_MAX_STEP = 1 / 60;
// Kinematic bodies get one target pose per frame. stepWorld spreads each move across the
// substeps, so a moving solid pushes props at its real speed rather than all in the first substep.
const kinematicMoves = new Map();
function moveKinematic(rb, pos, quat) {
  kinematicMoves.set(rb, { pos: new V3().copy(pos), quat: quat ? new THREE.Quaternion().copy(quat) : null });
}
const kp0 = new V3(),
  kq = new THREE.Quaternion();
function stepWorld(dt) {
  const n = Math.max(1, Math.ceil(dt / PHYS_MAX_STEP - 1e-6));
  world.timestep = dt / n;
  const moves = [];
  for (const [rb, m] of kinematicMoves) moves.push({ rb, ...m, p0: rb.translation(), q0: rb.rotation() });
  kinematicMoves.clear();
  for (let i = 1; i <= n; i++) {
    for (const m of moves) {
      m.rb.setNextKinematicTranslation(kp0.copy(m.p0).lerp(m.pos, i / n));
      if (m.quat) m.rb.setNextKinematicRotation(kq.copy(m.q0).slerp(m.quat, i / n));
    }
    world.step(physEvents);
  }
}

// ---------- queries
const physRay = new RAPIER.Ray({ x: 0, y: 0, z: 0 }, { x: 0, y: -1, z: 0 });
// Casts from `from` along unit `dir`; returns { t, collider } or null.
function castPhysRay(from, dir, maxT, queryGroups, exclude) {
  physRay.origin = { x: from.x, y: from.y, z: from.z };
  physRay.dir = { x: dir.x, y: dir.y, z: dir.z };
  const hit = world.castRay(physRay, maxT, true, undefined, queryGroups, exclude);
  return hit ? { t: hit.timeOfImpact, collider: hit.collider } : null;
}
const DOWN = new V3(0, -1, 0);
// Height of the highest walkable surface at (x, z) that is no more than 0.5 above refY.
// Surfaces the ray starts inside (a wall taller than refY) are skipped, as are props.
function groundAt(x, z, refY) {
  const from = tv2.set(x, refY + 0.5, z),
    outside = Math.max(Math.abs(x), Math.abs(z)) > PHYS_SPAN / 2 - 1;
  let skip;
  for (let k = 0; k < 4; k++) {
    const hit = castPhysRay(from, DOWN, from.y + 200, QUERY_GROUND, skip);
    if (!hit) return terrainH(x, z);
    if (hit.t > 0) {
      const y = from.y - hit.t;
      return outside ? Math.max(y, terrainH(x, z)) : y;
    }
    skip = hit.collider;
  }
  return terrainH(x, z);
}

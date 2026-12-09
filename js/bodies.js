// Physics bodies (props, debris, conjured objects), Shape reshaping, and creations.
// ---------- bodies
const bodies = [];
function addBody(mesh, o) {
  const b = {
    mesh,
    vel: new V3(),
    av: new V3(),
    h: o.h,
    r: o.r,
    kind: o.kind || "crate",
    home: o.home ? mesh.position.clone() : null,
    homeRot: mesh.rotation.clone(),
    bounce: o.bounce ?? 0.25,
    hold: 0,
    float: 0,
    tether: 0,
    wellT: 0,
    life: o.life ?? Infinity,
    dead: false,
    fx: null,
    flash: 0,
    mats: [],
    baseScale: mesh.scale.x,
    h0: o.h,
    r0: o.r,
    sx: 1,
    sy: 1,
    form: null,
    morph: 0,
    spikes: null,
  };
  mesh.traverse((c) => {
    c.userData.body = b;
    if (c.isMesh && c.material) {
      c.material = c.material.clone();
      b.mats.push(c.material);
    }
  });
  shade(mesh);
  scene.add(mesh);
  bodies.push(b);
  rayTargets.push(mesh);
  if (b.home) {
    b.contact = new THREE.Mesh(
      new THREE.PlaneGeometry(1, 1),
      basic(0x293d25, { map: dotTex, transparent: true, opacity: 0.32, depthWrite: false }),
    );
    b.contact.rotation.x = -Math.PI / 2;
    scene.add(b.contact);
  }
  return b;
}
function killBody(b) {
  if (b.dead) return;
  b.dead = true;
  b.hold = b.float = b.tether = 0;
  scene.remove(b.mesh);
  if (b.fx) b.fx.visible = false;
  const i = rayTargets.indexOf(b.mesh);
  if (i >= 0) rayTargets.splice(i, 1);
  if (tethered === b) releaseTether();
  clearProps(b);
  if (b.home)
    after(4, () => {
      if (b.dead) resetBody(b);
    });
}
function resetBody(b) {
  b.dead = false;
  if (!b.mesh.parent) scene.add(b.mesh);
  if (!rayTargets.includes(b.mesh)) rayTargets.push(b.mesh);
  b.mesh.position.copy(b.home);
  b.mesh.rotation.copy(b.homeRot);
  b.morph++;
  b.sx = b.sy = 1;
  b.h = b.h0;
  b.r = b.r0;
  b.form = null;
  setSpikes(b, false);
  bodyScale(b);
  b.vel.set(0, 0, 0);
  b.av.set(0, 0, 0);
  b.hold = b.float = b.tether = b.wellT = 0;
  b.inWell = null;
  clearProps(b);
  burst(b.mesh.position, 0xffffff, 16, 1.5, 0.6);
}
// Shape: bodies can be reshaped (sx = width factor, sy = height factor) and spiked
function bodyScale(b, k = 1) {
  const s = b.baseScale * k;
  b.mesh.scale.set(s * b.sx, s * b.sy, s * b.sx);
}
const FORMS = { slab: [1.9, 0.32], beam: [0.6, 2.3] };
function reshape(b, form) {
  const [tx, ty] = form ? FORMS[form] : [1, 1];
  b.form = form;
  b.h = b.h0 * ty;
  b.r = b.r0 * tx;
  const x0 = b.sx,
    y0 = b.sy,
    id = ++b.morph;
  let t = 0;
  b.flash = 0.3;
  addFx((dt) => {
    if (b.dead || b.morph !== id) return false;
    t += dt;
    const k = Math.min(1, t / 0.25),
      e = 1 - (1 - k) ** 3;
    b.sx = x0 + (tx - x0) * e;
    b.sy = y0 + (ty - y0) * e;
    bodyScale(b);
    return k < 1;
  });
}
function setSpikes(b, on) {
  if (!!b.spikes === on) return;
  if (!on) {
    for (const m of b.spikes) b.mesh.remove(m);
    b.spikes = null;
    return;
  }
  b.spikes = [];
  const L = b.r0 * 1.1;
  for (const [x, y, z] of [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 0, 1],
    [0, 0, -1],
    [0, 1, 0],
  ]) {
    const m = new THREE.Mesh(new THREE.ConeGeometry(b.r0 * 0.3, L, 6), toon(0xb7ad9c));
    const n = new V3(x, y, z);
    m.position.copy(n).multiplyScalar((y ? b.h0 : b.r0 * 0.85) + L * 0.4);
    m.quaternion.setFromUnitVectors(new V3(0, 1, 0), n);
    m.userData.body = b;
    m.castShadow = true;
    b.mats.push(m.material);
    b.mesh.add(m);
    b.spikes.push(m);
  }
}
function shove(b, v) {
  if (tethered === b) releaseTether();
  b.vel.add(v);
  b.stuck = 0;
  b.hold = 0;
  b.float = 0;
  b.av.set(rand(-5, 5), rand(-5, 5), rand(-5, 5));
  b.flash = 0.3;
}
function makeCrate(s = 0.6, col = 0xb5793f) {
  const g = new THREE.Group();
  g.add(new THREE.Mesh(new THREE.BoxGeometry(s, s, s), toon(col)));
  const band = new THREE.Mesh(new THREE.BoxGeometry(s * 1.02, s * 0.16, s * 1.02), toon(0x6b4423));
  g.add(band);
  return g;
}
function makeBarrel() {
  const g = new THREE.Group();
  g.add(new THREE.Mesh(new THREE.CylinderGeometry(0.28, 0.28, 0.8, 12), toon(0x8a5a33)));
  for (const y of [-0.25, 0.25]) {
    const r = new THREE.Mesh(new THREE.CylinderGeometry(0.29, 0.29, 0.06, 12), toon(0x55595e));
    r.position.y = y;
    g.add(r);
  }
  return g;
}
function makeDummy() {
  const g = new THREE.Group();
  const post = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.05, 0.7, 8), toon(0x7a5232));
  post.position.y = -0.5;
  const torso = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.24, 0.75, 10), toon(0xe2bf6a));
  torso.position.y = 0.15;
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.17, 12, 10), toon(0xf0d9a0));
  head.position.y = 0.7;
  const tgt = new THREE.Mesh(new THREE.CircleGeometry(0.11, 20), toon(0xd8433b));
  tgt.position.set(0, 0.2, 0.235);
  const rim = new THREE.Mesh(new THREE.RingGeometry(0.115, 0.14, 24), toon(0x674c37));
  rim.position.set(0, 0.2, 0.237);
  const bull = new THREE.Mesh(new THREE.CircleGeometry(0.043, 20), toon(0xf3dfaa));
  bull.position.set(0, 0.2, 0.239);
  const seam = new THREE.Mesh(new THREE.TorusGeometry(0.205, 0.012, 5, 18), toon(0xa98954));
  seam.rotation.x = Math.PI / 2;
  seam.position.y = 0.38;
  const armGeo = new THREE.CylinderGeometry(0.045, 0.045, 0.65, 7),
    arms = new THREE.Mesh(armGeo, toon(0x795638));
  arms.rotation.z = Math.PI / 2;
  arms.position.y = 0.32;
  g.add(post, torso, head, arms, seam, rim, tgt, bull);
  return g;
}
function makeOrb() {
  return new THREE.Mesh(new THREE.SphereGeometry(0.18, 16, 12), basic(0xffe680));
}
function placeBody(mesh, x, y, z, o) {
  mesh.position.set(x, y, z);
  mesh.lookAt(0, y, 0);
  return addBody(mesh, Object.assign({ home: true }, o));
}
for (const [x, z] of PROP_SPOTS.dummy) placeBody(makeDummy(), x, 0.85, z, { h: 0.85, r: 0.3, kind: "dummy" });
for (const [x, z] of PROP_SPOTS.crate) placeBody(makeCrate(), x, 0.3, z, { h: 0.3, r: 0.36 });
for (const [x, z] of PROP_SPOTS.barrel)
  placeBody(makeBarrel(), x, 0.4, z, { h: 0.4, r: 0.32, kind: "barrel" });
placeBody(makeCrate(0.5, 0xe0b13a), LEDGE.x, 3.25, LEDGE.z, { h: 0.25, r: 0.3, kind: "chest" });

function settle(v, step, dt) {
  const t = Math.round(v / step) * step;
  return v + (t - v) * (1 - Math.exp(-dt * 6));
}
function updateBodies(dt) {
  const pierced = [];
  for (const b of bodies) {
    if (b.dead) continue;
    const p = b.mesh.position;
    if (b.life !== Infinity) {
      b.life -= dt;
      if (b.life <= 0) {
        killBody(b);
        continue;
      }
      if (b.life < 0.6) bodyScale(b, Math.max(0.01, b.life / 0.6));
    }
    if (b.flash > 0) {
      b.flash -= dt;
      const f = Math.max(0, Math.min(1, b.flash * 2));
      for (const m of b.mats) if (m.emissive) m.emissive.setRGB(f * 0.9, f * 0.75, f * 0.3);
    }
    // fixed bodies never move; heavy ones take only part of any push (puzzles.js)
    if (b.fixed) {
      b.vel.set(0, 0, 0);
      b.av.set(0, 0, 0);
      continue;
    }
    if (b.mass > 1) heavyStep(b);
    if (b.tether > 0) {
      b.tether -= dt;
      const tp = tetherPoint();
      const want = tp.sub(p).multiplyScalar(12);
      b.vel.lerp(want, 1 - Math.exp(-dt * 14));
      p.addScaledVector(b.vel, dt);
      b.mesh.rotation.y += dt;
      if (b.tether <= 0) releaseTether();
      continue;
    }
    if (b.wellT > 0) {
      b.wellT -= dt;
      p.addScaledVector(b.vel, dt);
      b.mesh.rotation.y += dt * 3;
      continue;
    }
    if (b.hold > 0) {
      b.hold -= dt;
      b.vel.multiplyScalar(Math.exp(-dt * 6));
      p.addScaledVector(b.vel, dt);
      b.mesh.rotation.y += dt * 0.6;
      continue;
    }
    // a Sticky object stuck to a wall stays put until shoved or its friction changes (properties.js)
    if (b.stuck) {
      if (frictionLevel(b) === 1) {
        b.vel.set(0, 0, 0);
        continue;
      }
      b.stuck = 0;
    }
    if (b.float > 0) {
      b.float -= dt;
      b.vel.y += 1.0 * dt;
      b.vel.multiplyScalar(Math.exp(-dt * 0.9));
    } else b.vel.y -= 9.8 * dt;
    p.addScaledVector(b.vel, dt);
    b.mesh.rotation.x += b.av.x * dt;
    b.mesh.rotation.y += b.av.y * dt;
    b.mesh.rotation.z += b.av.z * dt;
    b.av.multiplyScalar(Math.exp(-dt * 1.5));
    let hitWall = false;
    for (const s of solids) {
      const bx = s.box;
      if (p.y - b.h < bx.max.y - 0.08 && p.y + b.h > bx.min.y) {
        const x0 = bx.min.x - b.r,
          x1 = bx.max.x + b.r,
          z0 = bx.min.z - b.r,
          z1 = bx.max.z + b.r;
        if (p.x > x0 && p.x < x1 && p.z > z0 && p.z < z1) {
          const a = p.x - x0,
            c = x1 - p.x,
            d = p.z - z0,
            e = z1 - p.z,
            m = Math.min(a, c, d, e);
          if (m === a) {
            p.x = x0;
            hitWall = true;
            if (b.vel.x > 0) b.vel.x *= -0.3;
          } else if (m === c) {
            p.x = x1;
            hitWall = true;
            if (b.vel.x < 0) b.vel.x *= -0.3;
          } else if (m === d) {
            p.z = z0;
            hitWall = true;
            if (b.vel.z > 0) b.vel.z *= -0.3;
          } else {
            p.z = z1;
            hitWall = true;
            if (b.vel.z < 0) b.vel.z *= -0.3;
          }
        }
      }
    }
    if (hitWall) propsHitWall(b);
    const gy = groundAt(p.x, p.z, p.y - b.h) + b.h;
    if (p.y <= gy) {
      p.y = gy;
      if (b.vel.y < -6 && isBrittle(b)) pierced.push(b);
      if (b.vel.y < -2.5) {
        sndThud(p, -b.vel.y, b.kind);
        if (b.vel.y < -5) burst(p, 0xcdbf9a, 8, 1.5, 0.5, 0.5, 0.6);
      }
      if (b.vel.y < 0) {
        b.vel.y = -b.vel.y * b.bounce;
        if (b.vel.y < 0.6) b.vel.y = 0;
      }
      const f = Math.exp(-dt * groundDrag(b));
      propsOnGround(b, dt);
      b.vel.x *= f;
      b.vel.z *= f;
      b.av.multiplyScalar(Math.exp(-dt * 4));
      if (b.kind !== "orb" && b.kind !== "boulder") {
        const st = b.kind === "dummy" || b.kind === "barrel" ? Math.PI * 2 : b.form ? Math.PI : Math.PI / 2;
        b.mesh.rotation.x = settle(b.mesh.rotation.x, st, dt);
        b.mesh.rotation.z = settle(b.mesh.rotation.z, st, dt);
      }
    }
    if (p.y < -30 || p.length() > 90) {
      if (b.home) resetBody(b);
      else killBody(b);
    }
  }
  for (let i = 0; i < bodies.length; i++) {
    const a = bodies[i];
    if (a.dead) continue;
    for (let j = i + 1; j < bodies.length; j++) {
      const c = bodies[j];
      if (c.dead) continue;
      const pa = a.mesh.position,
        pc = c.mesh.position,
        min = a.r + c.r;
      tv1.subVectors(pc, pa);
      const d = tv1.length();
      if (d < min && d > 1e-4) {
        tv1.divideScalar(d);
        const ia = a.hold > 0 || a.tether > 0 ? 0 : 1 / massOf(a),
          ic = c.hold > 0 || c.tether > 0 ? 0 : 1 / massOf(c);
        if (ia + ic === 0) continue;
        const ov = min - d;
        pa.addScaledVector(tv1, (-ov * ia) / (ia + ic));
        pc.addScaledVector(tv1, (ov * ic) / (ia + ic));
        const rel = tv2.subVectors(c.vel, a.vel).dot(tv1);
        if (rel < -2.5) {
          if (a.spikes && !c.spikes && c.kind !== "debris") pierced.push(c);
          else if (c.spikes && !a.spikes && a.kind !== "debris") pierced.push(a);
        }
        // Frozen objects are brittle: a hard knock shatters them.
        if (rel < -4) {
          if (isBrittle(a)) pierced.push(a);
          if (isBrittle(c)) pierced.push(c);
        }
        if (rel < 0) {
          const im = -rel * 0.6;
          a.vel.addScaledVector(tv1, (-im * ia) / (ia + ic));
          c.vel.addScaledVector(tv1, (im * ic) / (ia + ic));
        }
      }
    }
  }
  for (const b of pierced) shatter(b);
  for (let i = bodies.length - 1; i >= 0; i--) if (bodies[i].dead && !bodies[i].home) bodies.splice(i, 1);
  for (const b of bodies) {
    if (b.contact) {
      const p = b.mesh.position,
        y = groundAt(p.x, p.z, p.y - b.h),
        height = Math.max(0, p.y - b.h - y);
      b.contact.visible = !b.dead && height < 2;
      b.contact.position.set(p.x, y + 0.025, p.z);
      b.contact.material.opacity = 0.55 * Math.max(0, 1 - height / 2);
      b.contact.scale.setScalar(Math.max(0.8, b.r * 3.7 + height * 0.3));
    }
    const on = !b.dead && (b.hold > 0 || b.float > 0 || b.tether > 0 || b.wellT > 0);
    if (on && !b.fx) {
      b.fx = new THREE.Mesh(
        new THREE.TorusGeometry(b.r * 1.5, 0.02, 6, 32),
        basic(0x4fc3ff, { transparent: true, opacity: 0.85, blending: THREE.AdditiveBlending }),
      );
      scene.add(b.fx);
    }
    if (b.fx) {
      b.fx.visible = on;
      if (on) {
        b.fx.position.copy(b.mesh.position);
        b.fx.rotation.x = Math.PI / 2 + Math.sin(clockT * 2) * 0.4;
        b.fx.rotation.z += 0.03;
        b.fx.material.color.set(
          b.tether > 0 ? VC.Force : b.wellT > 0 ? "#8a6bff" : b.float > 0 ? "#bfe9ff" : VC.Bind,
        );
      }
    }
  }
}

// ---------- creations
let creations = [];
function tagCreation(mesh, c) {
  mesh.traverse((o) => (o.userData.creation = c));
}
function addCreation(c) {
  creations = creations.filter((x) => !(x.body && x.body.dead));
  creations.push(c);
  if (c.mesh) {
    tagCreation(c.mesh, c);
    rayTargets.push(c.mesh);
  }
  if (creations.length > 16) removeCreation(creations[0], true);
  if (c.life) after(c.life, () => removeCreation(c, true));
  return c;
}
function removeCreation(c, quiet) {
  const i = creations.indexOf(c);
  if (i < 0) return;
  creations.splice(i, 1);
  if (c.body) killBody(c.body);
  if (c.mesh) {
    c.mesh.userData.gone = true;
    const pos = new V3();
    c.mesh.getWorldPosition(pos);
    scene.remove(c.mesh);
    const k = rayTargets.indexOf(c.mesh);
    if (k >= 0) rayTargets.splice(k, 1);
    if (!quiet) burst(pos, 0xd9cbb0, 30, 3, 0.8, 1);
  }
  if (c.solid) {
    const k = solids.indexOf(c.solid);
    if (k >= 0) solids.splice(k, 1);
  }
}
function creationPos(c) {
  return c.body ? c.body.mesh.position : c.mesh.getWorldPosition(new V3());
}

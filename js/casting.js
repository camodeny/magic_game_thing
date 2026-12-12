// The rune rings: casting state, ring building, picking, aiming and releasing a spell.
// ---------- casting
const cast = {
  active: false,
  anchor: new V3(),
  verbs: [],
  level: "verb",
  modIdx: null,
  ring: null,
  lock: 0,
  hover: -1,
  lastEmit: new V3(),
};
const label = makeTextPlane(0.44, 0.1, 1024, 232);
scene.add(label.mesh);
label.mesh.visible = false;
let labelT = 0;
const laser = new THREE.Line(
  new THREE.BufferGeometry().setFromPoints([new V3(), new V3()]),
  new THREE.LineBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0.7 }),
);
laser.frustumCulled = false;
laser.visible = false;
scene.add(laser);
const reticle = new THREE.Mesh(
  new THREE.RingGeometry(0.1, 0.14, 32),
  basic(0xffffff, { transparent: true, opacity: 0.9, side: THREE.DoubleSide, depthTest: false }),
);
reticle.renderOrder = 998;
reticle.visible = false;
scene.add(reticle);
const toast = $("toast");
let toastT = 0;
function showMsg(a, color, b = "") {
  const g = label.g;
  g.clearRect(0, 0, 1024, 232);
  g.fillStyle = "rgba(14,18,36,.8)";
  g.beginPath();
  g.roundRect ? g.roundRect(8, 8, 1008, 216, 40) : g.rect(8, 8, 1008, 216);
  g.fill();
  g.fillStyle = color;
  g.font = "700 64px system-ui,sans-serif";
  g.textAlign = "center";
  g.textBaseline = "middle";
  g.fillText(a, 512, b ? 84 : 116, 980);
  if (b) {
    g.fillStyle = "#dfe4ff";
    g.font = "400 44px system-ui,sans-serif";
    g.fillText(b, 512, 166, 980);
  }
  label.tex.needsUpdate = true;
  label.mesh.visible = renderer.xr.isPresenting;
  labelT = 2.6;
  toast.textContent = b ? a + " — " + b : a;
  toast.style.opacity = 1;
  toastT = 2.6;
}
function handPos(out) {
  return cast.hand === "mouse" ? mouseHand(out) : cast.hand.getWorldPosition(out);
}
// A combo takes the colour of its first verb in spell-table order, so it looks the same whatever order you pick in.
function curColor() {
  return cast.verbs.length ? VC[comboKey(cast.verbs).split("+")[0]] : "#ffffff";
}
function knownMods() {
  const k = comboKey(cast.verbs),
    sp = SPELLS[k];
  return sp && discovered.has(k) ? sp : null;
}
// Two-ring test (TWO_RINGS): where a slot sits, as a direction from the rings' centre in the face's frame
// (x right, y up, z toward the face). Both rings are upright; ring 1's right side swings away from the face,
// ring 2's swings toward it.
const ringLineGeo = new THREE.RingGeometry(SLOT_R - 0.0012, SLOT_R + 0.0012, 64);
// The rings are squat: wider than they are tall. This returns a slot's place on a ring of radius 1.
function leanDir(deg, toward) {
  const a = THREE.MathUtils.degToRad(deg),
    side = Math.sin(a) * LEAN * RING2_WIDE;
  return new V3(side, Math.cos(a) * RING2_TALL, toward ? side : -side);
}
// Bake the selection circle and compass marks into one shared texture.
const compassMap = (() => {
  const c = document.createElement("canvas");
  c.width = c.height = 512;
  const g = c.getContext("2d");
  g.translate(256, 256);
  g.strokeStyle = "#ffe1a5";
  g.shadowColor = "#301837";
  g.shadowBlur = 5;
  for (const radius of [191, 208]) {
    g.lineWidth = radius === 208 ? 4 : 2;
    g.beginPath();
    g.arc(0, 0, radius, 0, Math.PI * 2);
    g.stroke();
  }
  for (let i = 0; i < 72; i++) {
    g.lineWidth = i % 6 === 0 ? 5 : 2;
    g.beginPath();
    g.moveTo(0, i % 6 === 0 ? 181 : 196);
    g.lineTo(0, i % 6 === 0 ? 237 : 205);
    g.stroke();
    g.rotate(Math.PI / 36);
  }
  return new THREE.CanvasTexture(c);
})();
const compassSize = (SELECT_R * 512) / 208;
const compassGeometry = new THREE.PlaneGeometry(compassSize, compassSize);
function nearestSlot(local) {
  let best = -1,
    bd = -2;
  cast.ring.userData.meshes.forEach((m, i) => {
    if (!m) return;
    const dot = local.dot(m.userData.dir);
    if (dot > bd) {
      bd = dot;
      best = i;
    }
  });
  return best;
}
function buildRing() {
  if (cast.ring) {
    scene.remove(cast.ring);
    cast.ring.traverse((o) => {
      if (o.material) o.material.dispose();
    });
  }
  const slots = new Array(6).fill(null);
  if (cast.level === "verb")
    VERBS.forEach((v, i) => (slots[i] = { glyph: v, label: v, color: VC[v], off: cast.verbs.includes(v) }));
  else if (cast.level === "mod") {
    const sp = knownMods(),
      col = curColor();
    if (sp) sp.mods.forEach((m, i) => (slots[MOD_SLOTS[i]] = { glyph: "dot", label: m.name, color: col }));
    else MOD_SLOTS.forEach((s) => (slots[s] = { glyph: "?", label: "", color: "#c9c4ff" }));
    if (cast.verbs.length < 3) slots[3] = { glyph: "Return", label: "Chain", color: "#ffffff" };
  }
  const grp = new THREE.Group();
  grp.userData.born = clockT;
  grp.userData.meshes = [];
  const center = new THREE.Mesh(
    new THREE.RingGeometry(0.009, 0.011, 24),
    basic(curColor(), { transparent: true, depthTest: false, depthWrite: false }),
  );
  center.renderOrder = 999;
  grp.add(center);
  const guide = new THREE.Mesh(
    compassGeometry,
    basic(0xffffff, { map: compassMap, transparent: true, opacity: 0, depthTest: false, depthWrite: false }),
  );
  guide.renderOrder = 999;
  grp.add(guide);
  grp.userData.guide = guide;
  const geo = new THREE.PlaneGeometry(SLOT_SIZE, SLOT_SIZE);
  const two = TWO_RINGS && cast.level === "verb",
    disc = TWO_RINGS ? RING2_DISC : 1;
  if (TWO_RINGS) grp.scale.setScalar(RING2_SCALE);
  slots.forEach((s, i) => {
    if (!s) {
      grp.userData.meshes.push(null);
      return;
    }
    const m = new THREE.Mesh(
      geo,
      basic(0xffffff, {
        map: slotTexture(s.glyph, s.label, s.color),
        transparent: true,
        depthTest: false,
        depthWrite: false,
        opacity: 0,
      }),
    );
    const a = (i * Math.PI) / 3;
    m.userData.dir = two ? leanDir(i * 60, false) : new V3(Math.sin(a), Math.cos(a), 0);
    m.position.copy(m.userData.dir).multiplyScalar(SLOT_R);
    m.userData.dir.normalize();
    m.renderOrder = 1000;
    m.userData.base = s.off ? 0.22 : 1;
    m.userData.size = disc;
    grp.add(m);
    grp.userData.meshes.push(m);
  });
  grp.userData.lines = [];
  if (two) {
    // slots 6 and up: the second ring
    RING2_SLOTS.forEach(([deg, name]) => {
      const m = new THREE.Mesh(
        geo,
        basic(0xffffff, {
          map: slotTexture("dot", name, RING2_COLOR),
          transparent: true,
          depthTest: false,
          depthWrite: false,
          opacity: 0,
        }),
      );
      m.userData.dir = leanDir(deg, true);
      m.position.copy(m.userData.dir).multiplyScalar(SLOT_R);
      m.userData.dir.normalize();
      m.renderOrder = 1000;
      m.userData.base = 1;
      m.userData.size = disc;
      grp.add(m);
      grp.userData.meshes.push(m);
    });
    for (const toward of [false, true]) {
      const line = new THREE.Mesh(
        ringLineGeo,
        basic(toward ? RING2_COLOR : 0xffdc9a, {
          transparent: true,
          opacity: 0,
          depthTest: false,
          depthWrite: false,
          side: THREE.DoubleSide,
        }),
      );
      line.rotation.y = toward ? -Math.PI / 4 : Math.PI / 4;
      line.scale.set(RING2_WIDE, RING2_TALL, 1);
      line.renderOrder = 999;
      grp.add(line);
      grp.userData.lines.push(line);
    }
  }
  grp.position.copy(cast.anchor);
  scene.add(grp);
  cast.ring = grp;
}
function startCast(h) {
  releaseTether();
  Object.assign(cast, {
    active: true,
    hand: h,
    verbs: [],
    level: "verb",
    modIdx: null,
    lock: 0,
    hover: -1,
  });
  handPos(cast.anchor);
  cast.lastEmit.copy(cast.anchor);
  buildRing();
  sndOpen();
  pulse(h, 0.2, 15);
}
function pathText() {
  let s = cast.verbs.join(" › ");
  if (cast.level === "verb" && cast.verbs.length) s += " › …";
  if (cast.level === "done") {
    const sp = knownMods();
    s += " · " + (sp ? sp.mods[cast.modIdx].name : "?");
  }
  return s;
}
function pick(slot, hp) {
  if (cast.level === "verb" && slot >= 6) {
    // a placeholder on the second ring: name it and stay on the verb rings so another can be tried
    sndPick(slot - 6, 2);
    pulse(cast.hand, 0.45, 25);
    burst(hp, RING2_COLOR, 16, 1.2, 0.4);
    cast.anchor.copy(hp);
    cast.lock = 0.3;
    showMsg("Second ring · " + RING2_SLOTS[slot - 6][1], RING2_COLOR, "No spell here yet");
    labelT = 99;
    return;
  }
  if (cast.level === "verb") {
    const v = VERBS[slot];
    if (cast.verbs.includes(v)) return;
    cast.verbs.push(v);
    cast.level = "mod";
  } else if (cast.level === "mod") {
    if (slot === 3 && cast.verbs.length < 3) {
      cast.level = "verb";
    } else {
      const mi = MOD_SLOTS.indexOf(slot);
      if (mi < 0) return;
      const sp = knownMods();
      if (sp && mi >= sp.mods.length) return;
      cast.modIdx = mi;
      cast.level = "done";
    }
  } else return;
  sndPick(slot, cast.verbs.length - 1);
  pulse(cast.hand, 0.45, 25);
  cast.anchor.copy(hp);
  cast.lock = 0.1;
  buildRing();
  showMsg(pathText(), curColor());
  labelT = 99;
}
function updateCast(dt) {
  const hp = handPos(new V3());
  if (cast.lock > 0) {
    cast.lock -= dt;
    cast.anchor.copy(hp);
  }
  const r = cast.ring;
  r.position.copy(cast.anchor);
  r.quaternion.copy(camera.getWorldQuaternion(tq));
  const local = hp
    .clone()
    .sub(cast.anchor)
    .applyQuaternion(r.quaternion.clone().invert())
    .divideScalar(r.scale.x);
  let d = Math.hypot(local.x, local.y);
  let a = Math.atan2(local.x, local.y);
  if (a < 0) a += Math.PI * 2;
  let slot = Math.round(a / (Math.PI / 3)) % 6;
  if (TWO_RINGS && cast.level === "verb") {
    // with two crossed rings the hand's depth counts too: take whichever slot it is heading for
    d = local.length();
    slot = nearestSlot(local);
  }
  const vis = alwaysRings ? 1 : THREE.MathUtils.clamp((clockT - r.userData.born - RING_DELAY) / 0.12, 0, 1);
  r.userData.meshes.forEach((m, i) => {
    if (!m) return;
    m.material.opacity = m.userData.base * vis;
    m.scale.setScalar((i === slot && d > 0.025 ? 1.28 : 1) * m.userData.size);
  });
  r.userData.guide.material.opacity = 0.92 * vis;
  for (const l of r.userData.lines) l.material.opacity = 0.8 * vis;
  if (d > SELECT_R && cast.lock <= 0 && cast.level !== "done") pick(slot, hp);
  if (hp.distanceTo(cast.lastEmit) > 0.012) {
    burst(hp, curColor(), 2, 0.08, 0.7, 0, 0.15);
    cast.lastEmit.copy(hp);
  }
  label.mesh.position.copy(hp).add(new V3(0, 0.13, 0));
  if (cast.verbs.length) {
    const src = aimSource();
    const c = makeCtx(src);
    const g = laser.geometry.attributes.position;
    g.setXYZ(0, src.pos.x, src.pos.y, src.pos.z);
    g.setXYZ(1, c.point.x, c.point.y, c.point.z);
    g.needsUpdate = true;
    laser.material.color.set(curColor());
    laser.visible = true;
    reticle.position.copy(c.point).addScaledVector(c.normal, 0.02);
    reticle.lookAt(c.point.clone().add(c.normal));
    reticle.material.color.set(curColor());
    reticle.visible = true;
  }
}
function aimSource() {
  if (cast.hand === "mouse" || !renderer.xr.isPresenting) return camRay();
  const o = controllers.find((c) => c !== cast.hand && c.userData.connected);
  return ctrlRay(o || cast.hand);
}
const raycaster = new THREE.Raycaster();
function makeCtx(src) {
  raycaster.set(src.pos, src.dir);
  raycaster.far = 70;
  const hits = raycaster.intersectObjects(rayTargets, true);
  const c = {
    origin: src.pos,
    dir: src.dir,
    ref: src.ref,
    body: null,
    creation: null,
    normal: new V3(0, 1, 0),
    point: null,
  };
  for (const h of hits) {
    let o = h.object,
      skip = false;
    while (o) {
      if (o.userData.body) {
        if (o.userData.body === tethered) skip = true;
        else c.body = o.userData.body;
        break;
      }
      if (o.userData.creation) {
        c.creation = o.userData.creation;
        break;
      }
      o = o.parent;
    }
    if (skip) {
      c.body = null;
      continue;
    }
    c.point = h.point.clone();
    if (h.face) c.normal = h.face.normal.clone().transformDirection(h.object.matrixWorld);
    break;
  }
  if (!c.point) {
    c.point = src.pos.clone().addScaledVector(src.dir, 14);
    if (src.dir.y < -0.01) {
      const t = -src.pos.y / src.dir.y;
      if (t > 0 && t < 70) c.point = src.pos.clone().addScaledVector(src.dir, t);
    }
  }
  return c;
}
function endCast() {
  cast.active = false;
  if (cast.ring) {
    scene.remove(cast.ring);
    cast.ring = null;
  }
  laser.visible = false;
  reticle.visible = false;
  labelT = 2.6;
  if (!cast.verbs.length) {
    label.mesh.visible = false;
    return;
  }
  const c = makeCtx(aimSource());
  const hp = handPos(new V3());
  const k = comboKey(cast.verbs),
    sp = SPELLS[k];
  if (!sp) {
    burst(hp, 0x9aa0b5, 26, 2.2, 0.6, 1);
    burst(hp, 0xffd27a, 10, 3, 0.35);
    sndFizzle();
    pulse(cast.hand, 0.8, 120);
    showMsg("Fizzle", "#b8bdd6", FIZZLE[k] || "The runes slip apart.");
    return;
  }
  const mod = sp.mods[(cast.modIdx ?? 0) % sp.mods.length];
  const note = mod.fn(c) || "";
  if (cast.verbs.length === 1) playVerbVisual(cast.verbs[cast.verbs.length - 1], c);
  sndCast(cast.verbs, c.point);
  flash(c.point, curColor());
  glow(c.point, curColor(), 1.6);
  glow(hp, curColor(), 0.5, 0.25);
  const isNew = !discovered.has(k);
  if (isNew) {
    discovered.add(k);
    saveFound();
    drawBook();
    sndNew();
  }
  pulse(cast.hand, 0.9, 60);
  burst(hp, curColor(), 20, 1.5, 0.5);
  showMsg(
    sp.name + " · " + mod.name,
    curColor(),
    isNew ? "New spell discovered!" + (note ? " " + note : "") : note,
  );
}

//! The four outer gardens at the ends of their causeways, and every chimney's smoke (js/glades.js).
//!
//! The causeways are in sight of the common, so they are merged with its decorations. Each glade has two groups of its
//! own, as in three.js: the landmark and the trees, and the details that only show from within 34 m (grass, flowers,
//! embers). The astrolabe, the bells and the ripples turn in `glades_motion.glsl`, a mesh for each glade.

use super::*;
use crate::shared::Dice;
use std::f32::consts::{FRAC_PI_2, PI};

const GOLD: u32 = 0xf5ac5d;
const BARK: u32 = 0x785037;
/// Clumps of grass in each glade: what three.js drew on the headset.
const CLUMPS: usize = 5800;
const EMBERS: usize = 144;

/// A glade in its own frame: `u` metres across the causeway, `v` metres back along it towards the common.
struct Site {
    glade: Glade,
    yaw: f32,
}

fn sites() -> [Site; 4] {
    glades().map(|glade| Site { glade, yaw: -glade.angle })
}

impl Site {
    fn world(&self, u: f32, h: f32, v: f32) -> Vec3 {
        let Glade { centre: c, dir: d, .. } = self.glade;
        vec3(c.x - d.y * u - d.x * v, h, c.y + d.x * u - d.y * v)
    }
    fn floor(&self, u: f32, v: f32) -> f32 {
        let p = self.world(u, 0.0, v);
        height(p.x, p.z)
    }
    /// An ornament that is turned with the glade. `at` is (u, height, v).
    fn put(&self, o: &mut Ornaments, form: Form, tint: u32, at: Vec3, size: Vec3) {
        o.add(form, tint, self.world(at.x, at.y, at.z), size, Vec3::Y * self.yaw, false);
    }
    fn put_lit(&self, o: &mut Ornaments, form: Form, tint: u32, at: Vec3, size: Vec3) {
        o.add(form, tint, self.world(at.x, at.y, at.z), size, Vec3::Y * self.yaw, true);
    }
    fn lantern(&self, o: &mut Ornaments, at: Vec3, s: f32) {
        o.lantern(self.world(at.x, at.y, at.z), s);
    }
}

/// Where a hare sits by each causeway, for `spirits`: x, z, scale and the way it faces.
pub fn hare_homes() -> Vec<(f32, f32, f32, f32)> {
    let home = |s: Site| (s.world(-1.47, 1.08, 6.0), s.yaw);
    sites().map(home).iter().map(|(p, yaw)| (p.x, p.z, 1.0, *yaw)).collect()
}

/// Buttoncap Village: seven cottages that face the lane, each with the size its lamp goes by.
fn cottages() -> [(Transform, f32); 7] {
    let [_, _, site, _] = sites();
    std::array::from_fn(|i| {
        let side = i as f32 - 3.0;
        let (u, v) = (side * 2.76, -5.1 + side.abs() * 2.9);
        let s = [1.1, 0.86, 1.1, 1.84, 0.92, 1.34, 0.84][i];
        (Transform::new(site.world(u, site.floor(u, v), v), Quat::rot_y(site.yaw - u * 0.084)).scaled(Vec3::splat(s * 1.06)), s)
    })
}

pub struct Glades {
    centres: [V2; 4],
    /// The looks that feel spells: `look[0]` holds how strongly each glade does.
    motion: LookId,
    embers: LookId,
}

pub fn spawn(b: &mut Build) -> Glades {
    let quiet = [[0.0; 4]];
    let motion = b.look(Look::custom(&["shaders/glades_motion.glsl"]).double_sided().uniforms(&quiet));
    let embers = b.look(Look::custom(&["shaders/glades_embers.glsl"]).double_sided().blend(Blend::Add).uniforms(&quiet));
    for (id, site) in sites().iter().enumerate() {
        let centre = site.world(0.0, site.floor(0.0, 0.0), 0.0);
        let (all, details) = (b.group(centre, 105.0), b.group(centre, 34.0));
        causeway(site, &mut b.common);

        let mut grove = Ornaments::new(0.0);
        let mut moving = Moving::new(id);
        match id {
            0 => starfall(site, &mut grove, &mut moving, &mut b.sky_blockers),
            1 => bellwood(site, &mut grove, &mut moving, &mut b.sky_blockers),
            2 => village(&mut grove, b, all),
            _ => lotus(site, &mut grove, &mut moving, &mut b.sky_blockers),
        }
        trees(id, site, &mut grove, &mut b.sky_blockers);
        meadow(id, site, &mut grove, b, details);
        grove.finish(b, Some(all));
        moving.spawn(b, motion, all);
        spawn_embers(id, site, b, embers, details);
    }
    plaques(b);
    smoke(b);
    Glades { centres: glades().map(|g| g.centre), motion, embers }
}

impl Area for Glades {
    /// Bells swing, the astrolabe swells and embers rise when a spell lands within 12 m.
    fn update(&mut self, now: &mut Now) {
        let (wake, energy) = (now.shared.wake.point, now.shared.wake.energy(now.engine.time));
        let pulse = self.centres.map(|c| energy * (1.0 - (c.x - wake.x).hypot(c.y - wake.z) / 12.0).max(0.0));
        for look in [self.motion, self.embers] {
            now.engine.render.set_uniform(look, 0, pulse);
        }
    }
}

/// A trail of stones back to the common, with lantern posts, and lanterns on both gates (whose wood is `garden`'s).
fn causeway(s: &Site, o: &mut Ornaments) {
    for j in 0..44 {
        let n = j as f32;
        let (u, v) = ((n * 1.47).sin() * 0.22, 3.0 + n * 0.78);
        let tint = if j % 2 == 1 { 0x867961 } else { 0x99866d };
        s.put(o, Form::Pearl, tint, vec3(u, s.floor(u, v) - 0.085, v), vec3(0.76, 0.14, 0.48));
        if j % 5 == 1 {
            let w = if j % 2 == 0 { 1.48 } else { -1.48 };
            let h = s.floor(w, v);
            s.put(o, Form::Post, BARK, vec3(w, h + 0.51, v), vec3(0.07, 1.16, 0.07));
            s.lantern(o, vec3(w, h + 1.36, v), 1.2);
        }
    }
    for v in [14.0, 26.0] {
        let base = s.floor(0.0, v);
        for side in [-1.48, 1.48] {
            s.lantern(o, vec3(side, base + 2.54, v + 0.16), 1.2);
        }
        if v == 14.0 {
            s.put_lit(o, Form::Gem, s.glade.tint, vec3(0.0, base + 3.28, v + 0.21), vec3(0.29, 0.5, 0.12));
        }
    }
}

type Blockers = Vec<(Vec3, f32)>;

/// Starfall Court: an astrolabe in a ring of pillars.
fn starfall(s: &Site, o: &mut Ornaments, moving: &mut Moving, blockers: &mut Blockers) {
    let y = s.floor(0.0, 0.0);
    let middle = s.world(0.0, y + 4.0, 0.0);
    for j in 0..3 {
        let n = j as f32;
        let tint = if j == 1 { s.glade.tint } else { GOLD };
        moving.ring(&ornament::torus(3.28 - n * 0.46, 0.054, 6, 64), tint, middle, s.yaw, 0.18 + n * 0.14, n * 0.7);
    }
    let star = Transform::default().scaled(Vec3::splat(1.21));
    moving.add(Form::Gem.mesh(), &star, 0xffe391, middle, s.yaw, [RING, 0.65, 0.0]);
    for i in 0..12 {
        let a = i as f32 * PI / 6.0;
        let (u, v) = (a.cos() * 3.84, a.sin() * 3.84);
        if v > 2.8 {
            continue;
        }
        let h = 1.7 + 0.62 * (a * 4.0).cos();
        s.put(o, Form::Cap, 0x685283, vec3(u, y + h * 0.5, v), vec3(0.38, h, 0.38));
        s.put_lit(o, Form::Gem, s.glade.tint, vec3(u, y + h + 0.37, v), vec3(0.24, 0.53, 0.24));
        blockers.extend([0.25, 0.75, 1.2].map(|k| (s.world(u, y + h * k, v), 0.3)));
    }
}

/// Bellwood: a curved arcade of trees, whose brass bells hang at different heights.
fn bellwood(s: &Site, o: &mut Ornaments, moving: &mut Moving, blockers: &mut Blockers) {
    let y = s.floor(0.0, 0.0);
    for i in 0..7 {
        let a = (i as f32 - 3.0) * 0.46;
        let (u, v) = (a.sin() * 4.8, -a.cos() * 4.8);
        let h = y + 4.8 + 1.6 * a.cos();
        s.put(o, Form::Post, BARK, vec3(u, (h + y) / 2.0, v), vec3(0.19, h - y, 0.19));
        s.put(o, Form::Pearl, 0xb7b345, vec3(u, h + 0.13, v), vec3(1.84, 1.03, 1.45));
        s.put(o, Form::Pearl, 0xdacd64, vec3(u + 0.72, h + 0.63, v), vec3(1.17, 0.85, 1.22));
        s.put(o, Form::Brick, BARK, vec3(u, h - 0.6, v + 1.26), vec3(0.23, 0.24, 2.88));
        blockers.extend([(s.world(u, h + 0.13, v), 1.4), (s.world(u + 0.72, h + 0.63, v), 1.05)]);

        let (rope, phase) = (1.21 + (i % 3) as f32 * 0.38, i as f32 * 0.8);
        let top = s.world(u, h - 0.61, v + 2.4);
        // Rope, bell, rim and clapper, as they hang from the pivot: how far down, and the size.
        for (form, kind, tint, down, size) in [
            (Form::Stem, LIT_BELL, GOLD, rope / 2.0, vec3(0.025, rope, 0.025)),
            (Form::Cap, LIT_BELL, 0xf5af49, rope + 0.34, vec3(0.59, 0.77, 0.59)),
            (Form::Loop, BELL, 0xffdf8b, rope + 0.74, Vec3::splat(0.62)),
            (Form::Pearl, BELL, 0xffe9a2, rope + 0.89, vec3(0.17, 0.21, 0.17)),
        ] {
            let flat = Quat::rot_x(if form == Form::Loop { FRAC_PI_2 } else { 0.0 });
            moving.add(form.mesh(), &Transform::new(-Vec3::Y * down, flat).scaled(size), tint, top, s.yaw, [kind, phase, 0.0]);
        }
    }
}

/// Buttoncap Village, a lamp by every door.
fn village(o: &mut Ornaments, b: &mut Build, group: GroupId) {
    let mut homes = Mesh::default();
    for (at, s) in cottages() {
        homes.merge(b.model("Cottage"), &at, Vec3::ONE);
        o.lights.extend([-0.899, 0.899].map(|x| at.point(vec3(x, 0.93, 1.12))));
        o.lantern(at.point(vec3(0.87, 1.18, 0.94)), s * 0.82);
        b.sky_blockers.push((at.point(vec3(0.0, 1.2, 0.0)), 2.2 * at.scale.x));
    }
    let homes = Painted::new(b.engine.render.add_painted(&homes), b.looks.unlit).group(group);
    b.engine.world.spawn((Transform::default(), homes));
}

/// Lotus Spring. The pond is shallow enough to walk across.
fn lotus(s: &Site, o: &mut Ornaments, moving: &mut Moving, blockers: &mut Blockers) {
    let y = s.floor(0.0, 0.0);
    s.put(o, Form::Post, 0x226b88, vec3(0.0, y + 0.02, 0.0), vec3(5.0, 0.055, 5.0));
    for j in 0..4 {
        let ripple = ornament::torus(1.2 + j as f32 * 0.9, 0.023, 5, 64);
        moving.ring(&ripple, 0x87ffdc, s.world(0.0, y + 0.085, 0.0), s.yaw, 0.0, FRAC_PI_2);
    }
    for j in 0..16 {
        let a = j as f32 * 2.4;
        let (r, tint, lean) = if j < 8 { (1.3, 0xfd659b, -0.98) } else { (0.65, 0xffb2b5, -0.53) };
        let at = s.world(a.cos() * r, y + 0.93, a.sin() * r);
        o.add(Form::Ball, tint, at, vec3(0.56, 1.52, 0.41), vec3(0.0, s.yaw - a, lean), false);
    }
    s.put_lit(o, Form::Pearl, 0xffed9a, vec3(0.0, y + 2.03, 0.0), Vec3::splat(0.58));
    for i in 0..21 {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let r = 3.14 + (i % 5) as f32 * 0.46;
        s.put(o, Form::Pearl, 0x389b89, vec3(r * cos, y + 0.09, r * sin), vec3(0.53, 0.06, 0.46));
    }
    blockers.push((s.world(0.0, y + 1.1, 0.0), 1.7));
}

/// Small flowering trees round each glade, a lantern in every other one.
fn trees(id: usize, s: &Site, o: &mut Ornaments, blockers: &mut Blockers) {
    let mut dice = Dice::new(10 + id as u32);
    for i in 0..24 {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let r = dice.range(9.5, 14.7);
        let (u, v) = (cos * r, sin * r);
        if v > 0.0 && u.abs() < 3.0 {
            continue;
        }
        let (base, size) = (s.floor(u, v), dice.range(0.67, 1.54));
        s.put(o, Form::Cap, BARK, vec3(u, base + 1.16 * size, v), vec3(0.25, 2.6, 0.25) * size);
        for j in 0..6 {
            let (sin, cos) = (j as f32 * 2.4).sin_cos();
            let tint = [0x788835, 0x9baa44, 0xb6af45, 0xbc913d][(i + j) % 4];
            let at = vec3(u + size * sin, base + (2.24 + j as f32 * 0.24) * size, v + size * cos);
            s.put(o, Form::Pearl, tint, at, vec3(1.27, 0.94, 1.26) * size);
            blockers.push((s.world(at.x, at.y, at.z), 1.1 * size));
        }
        if i % 2 == 1 {
            s.lantern(o, vec3(u, base + 1.57 * size, v + size), size * 0.88);
        }
    }
}

/// Grass in the glade and along its causeway, tinted towards the glade's own colour, and a few flowers.
fn meadow(id: usize, s: &Site, grove: &mut Ornaments, b: &mut Build, details: GroupId) {
    let (low, top) = (hex(0x94a22f), hex(s.glade.tint));
    let (clump, mut dice) = (garden::clump(), Dice::new(20 + id as u32));
    let (mut grass, mut flowers) = (Scenery::new(0.0), Ornaments::new(0.0));
    for i in 0..CLUMPS {
        // An f32 would be off by a centimetre or two.
        let a = i as f64 * 2.4;
        let (sin, cos) = (a.sin() as f32, a.cos() as f32);
        let r = dice.range(1.28, 14.0);
        let (u, v) = if i % 5 == 0 {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            (side * dice.range(1.04, 3.4), dice.range(11.0, 25.0))
        } else {
            (r * cos, r * sin)
        };
        let clear = (v > 0.0 && u.abs() < 0.8) || (id == 3 && u.hypot(v) < 5.0);
        let size = if clear { 0.0 } else { dice.range(0.8, 1.64) };
        let tint = low.lerp(top, dice.range(0.02, 0.25));
        if clear {
            continue;
        }
        let h = s.floor(u, v);
        let turn = Quat::rot_y((a % std::f64::consts::TAU) as f32);
        let at = Transform::new(s.world(u, h - 0.022, v), turn).scaled(Vec3::splat(size));
        grass.plant(&clump, &at, tint, Flex::Height(1.0), 0.0);
        if i % 18 == 0 {
            // Too thin to see from beyond the details' reach, so the stems can be merged with the trees.
            s.put(grove, Form::Stem, 0x627532, vec3(u, h + 0.2, v), vec3(0.013, 0.44, 0.013));
            let tint = if i % 36 == 0 { 0xffefba } else { s.glade.tint };
            flowers.add(Form::Bloom, tint, s.world(u, h + 0.44, v), vec3(0.088, 0.062, 0.088), vec3(0.6, s.yaw, sin), true);
        }
    }
    let look = Painted::new(MeshId::NONE, b.looks.meadow).group(details);
    grass.spawn(b.engine, look);
    flowers.finish(b, Some(details));
}

fn spawn_embers(id: usize, s: &Site, b: &mut Build, look: LookId, details: GroupId) {
    let copies: Vec<_> = (0..EMBERS)
        .map(|i| {
            let [a, r, h] = [2.4, 13.0, 71.0].map(|k| (i as f64 * k % std::f64::consts::TAU) as f32);
            SwarmCopy::new([a, r, h, (i % 5) as f32], [id as f32, 0.0, 0.0, 0.0]).tint(hex(s.glade.tint))
        })
        .collect();
    let speck = Mesh { bounds: Some((vec3(-6.5, -0.5, -6.5), vec3(6.5, 7.5, 6.5))), ..Mesh::quad() };
    let mesh = b.engine.render.add_swarm(&speck, &copies);
    let at = Transform::at(s.world(0.0, s.floor(0.0, 0.0), 0.0));
    b.engine.world.spawn((at, Painted::new(mesh, look).group(details)));
}

/// The name of each glade, over its outer gate.
fn plaques(b: &mut Build) {
    let mut signs = Mesh::default();
    for (id, s) in sites().iter().enumerate() {
        let at = Transform::new(s.world(0.0, s.floor(0.0, 26.0) + 3.24, 26.3), Quat::rot_y(s.yaw));
        let layer = vec![[id as f32, 0.0, 0.0, 0.0]; 4];
        signs.merge(&Mesh { data: [layer, vec![], vec![]], ..Mesh::plane(2.36, 0.554) }, &at, Vec3::ONE);
    }
    let names: Vec<_> = (0..4).map(|i| format!("textures/glades_plaque_{i}.png")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let names = b.engine.render.load_texture_array(&names, Wrap::Clamp);
    let look = b.look(Look::custom(&["shaders/glades_plaque.glsl"]).texture(names).blend(Blend::Alpha));
    b.still(&signs, look, Casts::No);
}

/// Seven puffs of smoke over every chimney of the garden and the village, in one draw.
fn smoke(b: &mut Build) {
    let village = cottages().map(|(at, _)| at.point(garden::CHIMNEY));
    let tops: Vec<_> = garden::chimneys().into_iter().chain(village).collect();
    let puff = |i: usize, j: usize| (j as f32 + i as f32 * 0.618) / 7.0;
    let copies: Vec<_> =
        tops.iter().enumerate().flat_map(|(i, p)| (0..7).map(move |j| SwarmCopy::new([p.x, p.y, p.z, puff(i, j)], [0.0; 4]))).collect();
    let far = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (lo, hi) = tops.iter().fold(far, |(l, h), &p| (l.min(p), h.max(p)));
    let quad = Mesh { bounds: Some((lo - Vec3::splat(1.5), hi + vec3(1.5, 3.5, 1.5))), ..Mesh::quad() };
    let look = b.look(Look::custom(&["shaders/glades_smoke.glsl"]).double_sided().blend(Blend::Alpha));
    let mesh = b.engine.render.add_swarm(&quad, &copies);
    b.engine.world.spawn((Transform::default(), Painted::new(mesh, look)));
}

/// Kinds of moving piece, as `glades_motion.glsl` numbers them.
const RING: f32 = 0.0;
const BELL: f32 = 1.0;
const LIT_BELL: f32 = 2.0;

/// The pieces of a glade that turn about a pivot, in one mesh. Its vertices are where they are from their pivots.
struct Moving {
    glade: f32,
    mesh: Mesh,
    /// Everywhere they can get to.
    bounds: (Vec3, Vec3),
}

impl Moving {
    fn new(id: usize) -> Moving {
        Moving { glade: id as f32, mesh: Mesh::default(), bounds: (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)) }
    }
    /// `how`: its kind and the two numbers that go with it.
    fn add(&mut self, piece: &Mesh, at: &Transform, tint: u32, pivot: Vec3, yaw: f32, how: [f32; 3]) {
        let first = self.mesh.vertices.len();
        self.mesh.merge(piece, at, hex(tint));
        let all = self.mesh.vertices.len();
        for (data, own) in self.mesh.data.iter_mut().zip([[pivot.x, pivot.y, pivot.z, yaw], [how[0], self.glade, how[1], how[2]]]) {
            data.truncate(first); // merging fills it up with zeros
            data.resize(all, own);
        }
        let reach = self.mesh.vertices[first..].iter().fold(0.0f32, |r, v| r.max(v.pos.len())) * 1.17;
        self.bounds = (self.bounds.0.min(pivot - Vec3::splat(reach)), self.bounds.1.max(pivot + Vec3::splat(reach)));
    }
    /// js/glades.js `spin`.
    fn ring(&mut self, ring: &Mesh, tint: u32, middle: Vec3, yaw: f32, speed: f32, tilt: f32) {
        self.add(ring, &Transform::default(), tint, middle, yaw, [RING, speed, tilt]);
    }
    fn spawn(self, b: &mut Build, look: LookId, group: GroupId) {
        if self.mesh.vertices.is_empty() {
            return;
        }
        let mesh = b.engine.render.add_painted(&Mesh { bounds: Some(self.bounds), ..self.mesh });
        b.engine.world.spawn((Transform::default(), Painted::new(mesh, look).casts(Casts::No).group(group)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glades_face_the_common() {
        for s in sites() {
            let gate = s.world(0.0, 0.0, 26.0);
            assert!((gate.flat().len() - 20.0).abs() < 1e-3, "26 m back along a causeway of 46 m");
            // The plaque's front.
            assert!((Quat::rot_y(s.yaw) * Vec3::Z).dot(-gate) > 0.0);
        }
        assert_eq!(hare_homes().len(), 4);
    }
    #[test]
    fn moving_pieces_stay_in_their_bounds() {
        let mut m = Moving::new(1);
        let hang = Transform::at(-Vec3::Y * 2.0);
        m.add(Form::Gem.mesh(), &hang, 0xffffff, vec3(5.0, 9.0, 0.0), 0.3, [BELL, 0.0, 0.0]);
        m.add(Form::Gem.mesh(), &hang, 0xffffff, vec3(-5.0, 9.0, 0.0), 0.3, [LIT_BELL, 0.0, 0.0]);
        assert!(m.bounds.0.x < -8.0 && m.bounds.1.x > 8.0 && m.bounds.0.y < 6.0);
        assert_eq!((m.mesh.data[0][0][0], m.mesh.data[1][24]), (5.0, [LIT_BELL, 1.0, 0.0, 0.0]));
    }
}

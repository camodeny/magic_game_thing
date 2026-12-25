//! Floating gardens, lantern koi, moths, and the blossoms that open under walking feet (js/wonder.js).
//!
//! The islands stand still, so they are merged with the common's decorations. Everything else is a swarm whose shader
//! does what the prototype did for each copy each frame. The CPU only notices steps, and tells the moths where you are.

use super::*;
use crate::shared::Dice;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4};

const GOLD: u32 = 0xffca61;
const CREAM: u32 = 0xffefbc;
const PLUM: u32 = 0x54305d;
const LEAF: u32 = 0x96a94b;

/// x, z and size of the islands. Every other one has a windmill, the rest have three towers.
const ISLANDS: [(f32, f32, f32); 11] = [
    (-19.0, -32.0, 1.41),
    (13.0, -37.0, 0.89),
    (34.0, -9.0, 1.26),
    (28.0, 30.0, 1.69),
    (-18.0, 35.0, 1.54),
    (-38.0, 17.0, 1.21),
    (-40.0, -22.0, 0.84),
    (8.0, -66.0, 1.34),
    (65.0, 15.0, 1.27),
    (-9.0, 67.0, 1.51),
    (-69.0, -14.0, 1.45),
];
/// Where the sails turn, in an island's own space.
const HUB: Vec3 = vec3(0.0, 4.32, 1.72);
/// How many blossoms there can be at once, and how long one lives.
const BLOSSOMS: usize = 48;
const BLOSSOM_LIFE: f64 = 2.65;

pub struct Wonders {
    centres: [V2; 4],
    moths: Entity,
    moth_look: LookId,
    blossoms: Entity,
    blossom_look: LookId,
    dice: Dice,
    /// The next blossom to open, and when the last one did.
    next: usize,
    opened: f64,
    /// Where the player's head was at the last step.
    last: Option<Vec3>,
}

pub fn spawn(b: &mut Build) -> Wonders {
    islands(b);
    koi(b);
    let (moths, moth_look) = moths(b);
    let (blossoms, blossom_look) = blossoms(b);
    let centres = glades().map(|g| g.centre);
    Wonders { centres, moths, moth_look, blossoms, blossom_look, dice: Dice::new(30), next: 0, opened: f64::NEG_INFINITY, last: None }
}

impl Area for Wonders {
    fn update(&mut self, now: &mut Now) {
        let engine = &mut *now.engine;
        let eye = engine.input.head.pos;
        // Moths live along the causeways and can be seen from 16 m.
        let near = self.centres.iter().any(|c| {
            let along = ((eye.x * c.x + eye.z * c.y) / 46.0).clamp(3.0, 45.2) / 46.0;
            (c.x * along - eye.x).hypot(c.y * along - eye.z) < 18.0
        });
        if near {
            engine.render.set_uniform(self.moth_look, 0, [eye.x, eye.y, eye.z, 0.0]);
        }
        self.walk(engine, eye);
        for (e, shown) in [(self.moths, near), (self.blossoms, engine.time - self.opened < BLOSSOM_LIFE)] {
            if let Some(p) = engine.world.get_mut::<Painted>(e) {
                p.shown = shown;
            }
        }
    }
}

impl Wonders {
    /// Two blossoms open ahead for every 0.32 m walked, steps around the room included.
    fn walk(&mut self, engine: &mut Engine, eye: Vec3) {
        let step = (eye - self.last.unwrap_or(eye)).flat();
        let d = step.len();
        if self.last.is_none() || d > 1.6 {
            self.last = Some(eye);
            return;
        }
        if d <= 0.32 {
            return;
        }
        self.last = Some(eye);
        if (engine.input.rig.pos.y - height(eye.x, eye.z)).abs() >= 0.22 {
            return;
        }
        let ahead = step * (1.0 / d);
        for side in [-1.0, 1.0] {
            let at = eye + vec3(ahead.z, 0.0, -ahead.x) * (side * self.dice.range(0.24, 0.52)) + ahead * 1.18;
            let clock = engine.render.clock();
            engine.render.set_uniform(self.blossom_look, self.next, [at.x, height(at.x, at.z), at.z, clock]);
            self.next = (self.next + 1) % BLOSSOMS;
        }
        self.opened = engine.time;
    }
}

/// js/wonder.js `part`: add a piece whose light is painted into its colours. `turn` is in "YXZ" order.
fn part(m: &mut Mesh, form: &Mesh, tint: u32, at: Vec3, size: Vec3, turn: Vec3) {
    let first = m.vertices.len();
    let at = Transform { pos: at, rot: super::turn(turn), scale: size };
    m.merge(form, &at, Vec3::ONE);
    m.uv.clear();
    let c = hex(tint);
    for (v, own) in m.vertices[first..].iter_mut().zip(&form.vertices) {
        let [x, y, z, _] = own.normal.map(|n| n as f32 / 127.0);
        let n = at.rot * vec3(x, y, z);
        let light = 0.83 + 0.17 * n.y - 0.09 * n.x;
        v.color = pack_shade(c * light + Vec3::Z * ((1.0 - light) * 0.24), 1.0);
    }
}

fn island(windmill: bool) -> Mesh {
    use Form::*;
    let mut m = Mesh::default();
    let cone = ornament::cylinder(0.0, 1.0, 1.0, 14, false);
    let mut put = |form: &Mesh, tint, at, size| part(&mut m, form, tint, at, size, Vec3::ZERO);
    put(&ornament::cylinder(1.0, 0.26, 1.0, 11, false), 0x736353, vec3(0.0, -1.65, 0.0), vec3(3.74, 3.3, 3.74));
    for i in 0..15 {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let s = 0.65 + 0.44 * (i as f32 * 47.0).sin();
        let (rock, moss) = if i % 2 == 1 { (0x72548f, 0x229892) } else { (0x493763, LEAF) };
        put(Gem.mesh(), rock, vec3(cos * 2.54, -0.88, sin * 2.54), vec3(0.91, 1.87 * s, 1.1));
        put(Pearl.mesh(), moss, vec3(cos * 2.99, 0.14, sin * 2.99), vec3(0.83, 0.47 + 0.19 * s, 0.87));
        if i % 3 == 0 {
            let drop = 1.6 + s * 2.3;
            put(Post.mesh(), GOLD, vec3(cos * 3.37, -drop / 2.0, sin * 3.37), vec3(0.025, drop, 0.025));
            put(Gem.mesh(), CREAM, vec3(cos * 3.37, -drop, sin * 3.37), vec3(0.23, 0.51, 0.23));
        }
    }
    put(Pearl.mesh(), 0x88a14c, vec3(0.0, 0.27, 0.0), vec3(3.52, 0.59, 3.52));
    put(Gem.mesh(), 0xffbb7f, vec3(0.0, -3.71, 0.0), vec3(0.66, 1.34, 0.66));
    for x in [-2.35, 2.35] {
        for k in 0..7 {
            let (sin, cos) = (k as f32 * 2.4).sin_cos();
            let at = vec3(x + 0.68 * cos, 2.36 + k as f32 * 0.13, 0.39 + 0.75 * sin);
            put(Pearl.mesh(), [0xadbf54, 0xdabc52, 0x718c38][k % 3], at, vec3(0.94, 0.76, 0.91));
        }
    }
    if windmill {
        put(&ornament::cylinder(0.83, 1.36, 4.24, 16, false), 0xffddac, vec3(0.0, 2.64, -0.49), Vec3::ONE);
        for y in [1.0, 3.5, 4.69] {
            put(Post.mesh(), PLUM, vec3(0.0, y, -0.49), vec3(1.39 - y * 0.099, 0.16, 1.39 - y * 0.099));
        }
        put(&cone, 0xbf562d, vec3(0.0, 5.71, -0.49), vec3(1.53, 2.29, 1.53));
        put(Ball.mesh(), GOLD, vec3(0.0, 6.94, -0.49), Vec3::splat(0.19));
        put(Brick.mesh(), PLUM, vec3(0.0, 1.37, 0.79), vec3(0.79, 1.32, 0.13));
        put(Ball.mesh(), CREAM, vec3(0.0, 1.64, 0.89), vec3(0.23, 0.23, 0.06));
        for i in 0..8 {
            let (sin, cos) = (i as f32 * FRAC_PI_4).sin_cos();
            put(Ball.mesh(), 0xffad42, vec3(1.12 * cos, 2.86, 1.12 * sin - 0.49), vec3(0.21, 0.34, 0.21));
        }
    } else {
        for (x, y, z) in [(-1.23, 2.35, 0.12), (0.0, 3.78, -0.95), (1.23, 2.35, 0.12)] {
            put(Post.mesh(), 0xe2bf92, vec3(x, y * 0.5 + 0.33, z), vec3(0.73, y, 0.73));
            put(&cone, 0x486570, vec3(x, y + 1.35, z), vec3(1.12, 2.25, 1.12));
            put(Gem.mesh(), GOLD, vec3(x, y + 2.67, z), vec3(0.15, 0.39, 0.15));
            for j in 0..6 {
                let (sin, cos) = (j as f32 * FRAC_PI_3).sin_cos();
                put(Ball.mesh(), CREAM, vec3(x + 0.73 * cos, y - 0.22, z + 0.73 * sin), vec3(0.15, 0.27, 0.15));
            }
        }
    }
    part(&mut m, Loop.mesh(), GOLD, vec3(0.0, -3.39, 0.0), Vec3::ONE, vec3(1.57, 0.0, 0.0));
    for side in [-1.0, 1.0] {
        part(&mut m, Post.mesh(), PLUM, vec3(side * 2.35, 1.5, 0.35), vec3(0.16, 2.1, 0.16), Vec3::Z * (side * -0.14));
    }
    m
}

/// The sails of a windmill: four, each a spar, a sheet and a coral hem.
fn sails() -> Mesh {
    let mut m = Mesh::default();
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        for (tint, across, out, z, size) in [
            (PLUM, 0.0, 1.5, 0.0, vec3(0.11, 3.08, 0.11)),
            (CREAM, 0.31, 1.98, 0.0, vec3(0.56, 2.12, 0.067)),
            (0xf07770, 0.31, 2.76, 0.05, vec3(0.57, 0.21, 0.052)),
        ] {
            part(&mut m, Form::Brick.mesh(), tint, Quat::rot_z(a) * vec3(across, out, z), size, Vec3::Z * a);
        }
    }
    part(&mut m, Form::Ball.mesh(), GOLD, Vec3::Z * 0.1, Vec3::splat(0.39), Vec3::ZERO);
    part(&mut m, Form::Ball.mesh(), CREAM, Vec3::Z * 0.36, Vec3::splat(0.2), Vec3::ZERO);
    m
}

/// Windmills and hilltop towers, clear of the walking routes.
fn islands(b: &mut Build) {
    let lands = [island(true), island(false)];
    let mut turning = vec![];
    let mut bounds = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (i, (x, z, size)) in ISLANDS.into_iter().enumerate() {
        let yaw = (-x).atan2(-z);
        let at = Transform::new(on_ground(x, z) - Vec3::Y * 0.6, Quat::rot_y(yaw)).scaled(Vec3::splat(size));
        b.common.lit.add(&lands[i % 2], &at, Vec3::ONE);
        // Rock, the pair of trees, and what stands between them.
        let tops: &[(f32, f32, f32, f32)] = if i % 2 == 0 {
            &[(0.0, 1.8, -0.49, 1.3), (0.0, 3.9, -0.49, 1.1), (0.0, 5.6, -0.49, 1.0)]
        } else {
            &[(-1.23, 2.4, 0.12, 1.2), (0.0, 3.6, -0.95, 1.2), (1.23, 2.4, 0.12, 1.2), (0.0, 5.3, -0.95, 0.8)]
        };
        let land = [(0.0, -0.4, 0.0, 3.4), (0.0, -2.2, 0.0, 2.2), (-2.35, 2.7, 0.39, 1.3), (2.35, 2.7, 0.39, 1.3)];
        b.sky_blockers.extend(land.iter().chain(tops).map(|&(x, y, z, r)| (at.point(vec3(x, y, z)), r * size)));
        if i % 2 == 0 {
            let hub = at.point(HUB);
            // A ball as wide as the sails would block what passes between them.
            b.sky_blockers.push((hub, 2.0 * size));
            turning.push(SwarmCopy::new([hub.x, hub.y, hub.z, size], [yaw, turning.len() as f32, 0.0, 0.0]));
            let reach = Vec3::splat(3.2 * size);
            bounds = (bounds.0.min(hub - reach), bounds.1.max(hub + reach));
        }
    }
    let look = b.look(Look::custom(&["shaders/wonder_rotors.glsl"]).double_sided());
    swarm(b, Mesh { bounds: Some(bounds), ..sails() }, &turning, look, None);
}

fn swarm(b: &mut Build, mesh: Mesh, copies: &[SwarmCopy], look: LookId, group: Option<GroupId>) -> Entity {
    let mesh = b.engine.render.add_swarm(&mesh, copies);
    b.engine.world.spawn((Transform::default(), Painted { group, casts: Casts::No, ..Painted::new(mesh, look) }))
}

/// A lantern koi, its nose along +X.
fn koi_model() -> Mesh {
    let mut m = Mesh::default();
    let mut put = |form: &Mesh, tint, at, size, turn| part(&mut m, form, tint, at, size, turn);
    let ball = Form::Ball.mesh();
    put(&ornament::sphere(32, 18), 0xffecc2, Vec3::ZERO, vec3(0.88, 0.39, 0.364), Vec3::ZERO);
    put(ball, 0xff8750, vec3(-0.65, 0.0, 0.0), vec3(0.43, 0.2, 0.16), Vec3::ZERO);
    for side in [-1.0, 1.0] {
        // Tail, fins, eyes and whiskers.
        put(ball, 0xff9b60, vec3(-1.14, 0.21 * side, 0.0), vec3(0.57, 0.163, 0.069), vec3(0.0, 0.0, -side * 0.54));
        put(ball, 0xffdb87, vec3(-1.22, 0.145 * side, 0.0), vec3(0.54, 0.09, 0.05), vec3(0.0, 0.0, -side * 0.35));
        put(ball, 0xff9d64, vec3(-0.19, -0.16, 0.42 * side), vec3(0.43, 0.057, 0.21), vec3(side * 0.33, -side * 0.4, -0.04));
        put(ball, 0xffc24d, vec3(0.53, 0.05, side * 0.29), vec3(0.117, 0.123, 0.065), Vec3::ZERO);
        put(ball, 0x281942, vec3(0.54, 0.055, side * 0.325), vec3(0.092, 0.103, 0.054), Vec3::ZERO);
        put(Form::Pearl.mesh(), CREAM, vec3(0.574, 0.088, side * 0.37), Vec3::splat(0.029), Vec3::ZERO);
        put(ball, GOLD, vec3(0.84, -0.12, side * 0.154), vec3(0.027, 0.024, 0.18), vec3(side * 0.48, 0.0, 0.0));
    }
    put(ball, 0xffbf69, vec3(-0.18, 0.34, 0.0), vec3(0.39, 0.115, 0.05), vec3(0.0, 0.0, 0.25));
    m
}

/// Five schools of four, one by the common and one in each glade, each fish with sixteen sparks behind it.
fn koi(b: &mut Build) {
    let [court, wood, village, spring] = glades().map(|g| g.centre);
    // The village's keep to the clearing in front of the roofs.
    let lane = glades()[2].dir * 3.4;
    let schools = [
        (v2(-10.0, 5.0), 3.24, 3.8),
        (court, 4.6, 6.34),
        (wood, 6.1, 7.2),
        (v2(village.x - lane.x, village.y - lane.y), 4.23, 2.86),
        (spring, 4.6, 5.6),
    ];
    let fish_look = b.look(Look::custom(&["shaders/wonder_koi.glsl"]).double_sided());
    let spark_look = b.look(Look::custom(&["shaders/wonder_koi.glsl"]).define("SPARKS").double_sided().blend(Blend::Add));
    let model = koi_model();
    for (i, (at, y, r)) in schools.into_iter().enumerate() {
        let middle = vec3(at.x, y, at.y);
        let near = b.group(middle, 32.0);
        let reach = vec3(r + 2.2, 2.9, r + 2.2);
        let bounds = Some((middle - reach, middle + reach));
        let copy = |j: usize, spark: usize| {
            let size = if j == 0 { 0.53 } else { 0.32 + 0.12 * (j as f32 * 2.0).cos() };
            SwarmCopy::new([at.x, y, at.y, r], [i as f32, j as f32, size, spark as f32])
        };
        let fish: Vec<_> = (0..4).map(|j| copy(j, 0)).collect();
        let sparks: Vec<_> = (0..64).map(|k| copy(k / 16, k % 16)).collect();
        swarm(b, Mesh { bounds, ..model.clone() }, &fish, fish_look, Some(near));
        swarm(b, Mesh { bounds, ..Mesh::quad() }, &sparks, spark_look, Some(near));
    }
}

/// js/wonder.js `wing`: its outline, as three.js's `ShapeGeometry(wing, 7)` follows it. All of it can be seen from the
/// root at the origin, so a fan of triangles from there fills it.
fn wing() -> Mesh {
    let curve = |p: [(f32, f32); 4], t: f32| {
        let k = 1.0 - t;
        let w = [k * k * k, 3.0 * k * k * t, 3.0 * k * t * t, t * t * t];
        p.iter().zip(w).fold(Vec3::ZERO, |sum, (p, w)| sum + vec3(p.0, p.1, 0.0) * w)
    };
    let mut m = Mesh::default();
    m.vertex(Vec3::ZERO, Vec3::Z);
    for d in 1..=7 {
        m.vertex(curve([(0.0, 0.0), (0.17, 0.61), (0.83, 0.76), (0.68, 0.33)], d as f32 / 7.0), Vec3::Z);
    }
    for d in 1..=7 {
        let (t, k) = (d as f32 / 7.0, 1.0 - d as f32 / 7.0);
        let p = vec3(0.68, 0.33, 0.0) * (k * k) + vec3(0.61, 0.04, 0.0) * (2.0 * k * t) + vec3(0.36, -0.01, 0.0) * (t * t);
        m.vertex(p, Vec3::Z);
    }
    for d in 1..=7 {
        m.vertex(curve([(0.36, -0.01), (0.7, -0.36), (0.27, -0.69), (0.1, -0.26)], d as f32 / 7.0), Vec3::Z);
    }
    m.indices.extend((2..m.vertices.len() as u32).flat_map(|i| [0, i, i - 1]));
    m
}

/// Moths over the flowers on both verges of each causeway.
fn moths(b: &mut Build) -> (Entity, LookId) {
    let mut model = Mesh::default();
    for side in [-1.0, 1.0] {
        model.merge(&wing(), &Transform::default().scaled(vec3(side, 1.0, 1.0)), Vec3::ONE);
    }
    model.merge(Form::Pearl.mesh(), &Transform::default().scaled(vec3(0.052, 0.32, 0.04)), Vec3::ONE);
    let mut homes = vec![];
    for g in glades() {
        for j in 0..21 {
            let out = 3.0 + j as f32 * 2.11;
            let side = if j % 2 == 1 { -1.0 } else { 1.0 } * (1.16 + 0.47 * (j as f32 * 3.7).sin());
            let at = on_ground(g.dir.x * out - g.dir.y * side, g.dir.y * out + g.dir.x * side);
            let tint = hex([0x55ffe2, 0xff9d46, 0xff81d3, 0x9d98ff][j % 4]);
            homes.push(SwarmCopy::new([at.x, at.y, at.z, homes.len() as f32], [0.0; 4]).tint(tint));
        }
    }
    let look = b.look(Look::custom(&["shaders/wonder_moths.glsl"]).double_sided().uniforms(&[[0.0; 4]]));
    let bounds = Some((vec3(-50.0, -1.0, -50.0), vec3(50.0, 5.0, 50.0)));
    (swarm(b, Mesh { bounds, ..model }, &homes, look, None), look)
}

/// Six petals round a cream middle.
fn blossoms(b: &mut Build) -> (Entity, LookId) {
    let mut m = Mesh { bounds: Mesh::EVERYWHERE, ..Mesh::default() };
    let pearl = Form::Pearl.mesh();
    for i in 0..6 {
        let a = i as f32 * FRAC_PI_3;
        let tint = if i % 2 == 1 { 0xff8ebb } else { 0xffcbc2 };
        part(&mut m, pearl, tint, vec3(0.089 * a.cos(), 0.035, 0.089 * a.sin()), vec3(0.087, 0.036, 0.054), vec3(0.0, -a, 0.24));
    }
    part(&mut m, pearl, CREAM, vec3(0.0, 0.078, 0.0), vec3(0.068, 0.055, 0.068), Vec3::ZERO);
    // None has opened yet.
    let look = b.look(Look::custom(&["shaders/wonder_blossoms.glsl"]).double_sided().uniforms(&[[0.0, 0.0, 0.0, -1e6]; BLOSSOMS]));
    (swarm(b, m, &[SwarmCopy::new([0.0; 4], [0.0; 4]); BLOSSOMS], look, None), look)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_wing_is_a_fan() {
        let m = wing();
        assert_eq!(m.vertices.len(), 22);
        for t in m.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| m.vertices[t[i] as usize].pos);
            assert!((b - a).cross(c - a).z > -1e-4, "this triangle folds back: {b:?} {c:?}");
        }
    }
    #[test]
    fn painted_light_comes_from_above() {
        let mut m = Mesh::default();
        part(&mut m, Form::Brick.mesh(), 0x808080, Vec3::ZERO, Vec3::ONE, Vec3::ZERO);
        let top = m.vertices.iter().find(|v| v.normal[1] == 127).unwrap().color;
        let under = m.vertices.iter().find(|v| v.normal[1] == -127).unwrap().color;
        assert_eq!((top[0], under[0]), (128, 84));
        assert!(under[2] > under[0], "shade is blue");
    }
}

//! The Moon Tide, and the whale that circles beyond the glades (js/tide.js).
//!
//! Reveal > Hidden, cast into open sky, opens a gate up there for 16.5 seconds: a second landscape in real perspective,
//! three whales that swim out of it and over the garden, gold in the wind, and a warmer sky. All of it is in a frame fixed
//! where the player stood, so the visitors pass overhead without ever steering the view.
//!
//! The whale out there is one draw and one `Transform`. The tide is three more: the visitors (one mesh, three copies), the
//! gorge, and everything that adds light. Each frame of it, this file says where the visitors are, where the leader's tail
//! has been, and how bright things are; `shaders/tide.glsl` does the rest.

use super::*;
use crate::event;
use crate::shared::Dice;
use std::f32::consts::{PI, TAU};

/// How long it lasts, in seconds.
const LENGTH: f32 = 16.5;
/// As many as three.js showed on a headset.
const GLITTER: usize = 270;
/// Each visitor's size.
const SIZES: [f32; 3] = [1.48, 0.58, 0.41];
/// The middle of a visitor's crown.
const JEWEL: Vec3 = vec3(2.08, 2.26, 0.0);
/// How many points the leader's tail has left behind on each side, 30 for each second.
const WAKE: usize = 73;
/// When the wakes begin.
const WAKES_FROM: f32 = 5.8;
/// Where they are in the air's uniforms, after its settings and five glows.
const WAKES_AT: usize = 11;
const GOLD: u32 = 0xffefb0;

pub struct Tide {
    /// `Engine::time` when it began.
    since: Option<f64>,
    age: f32,
    /// Where the player stood, facing the way they aimed.
    root: Transform,
    /// All of it, and the gorge, which goes earlier.
    group: GroupId,
    gate_group: GroupId,
    gorge: Entity,
    air: Entity,
    pod: [Entity; 3],
    migrant: Entity,
    whale_look: LookId,
    gorge_look: LookId,
    air_look: LookId,
}

/// The gate's place in the tide's frame: 24 m ahead and 10 m up, tilted towards the player.
fn gate() -> Transform {
    Transform::new(vec3(-6.0, 10.0, -22.0), turn(vec3(0.34, 0.26, 0.0)))
}

pub fn spawn(b: &mut Build) -> Tide {
    let valley = b.picture("valley.jpg");
    let cloudfall = b.picture("cloudfall.jpg");
    let tide = |part: &str| Look::custom(&["shaders/tide.glsl"]).define(part);
    let whale_look = b.look(tide("WHALE").texture(valley).double_sided().uniforms(&[[0.0; 4]; 4]));
    let gorge_look = b.look(tide("GORGE").texture(valley).texture(cloudfall).double_sided().uniforms(&[[0.0; 4]; 4]));
    let air_look = b.look(tide("AIR").blend(Blend::Add).double_sided().uniforms(&[[0.0; 4]; WAKES_AT + 2 * WAKE]));
    let [group, gate_group] = [0; 2].map(|_| b.engine.render.add_group(Group { shown: false, near: None }));

    let mut whale = whale();
    let mut put = |m: &Mesh, look: LookId, change: &dyn Fn(Painted) -> Painted| {
        let mesh = b.engine.render.add_painted(m);
        b.engine.world.spawn((Transform::default(), change(Painted::new(mesh, look).casts(Casts::No))))
    };
    let migrant = put(&whale, whale_look, &|p| Painted { extra: 1.0, ..p });
    adorn(&mut whale);
    let first = put(&whale, whale_look, &|p| p.group(group));
    let gorge = put(&relief(), gorge_look, &|p| p.group(gate_group));
    // Behind other see-through things, as js/tide.js has it.
    let air = put(&air(), air_look, &|p| p.group(group).order(-2));
    let visitor = *b.engine.world.get::<Painted>(first).unwrap();
    let pod = [first, b.engine.world.spawn((Transform::default(), visitor)), b.engine.world.spawn((Transform::default(), visitor))];
    Tide { since: None, age: 0.0, root: Transform::default(), group, gate_group, gorge, air, pod, migrant, whale_look, gorge_look, air_look }
}

impl Area for Tide {
    fn update(&mut self, now: &mut Now) {
        let engine = &mut *now.engine;
        if let Some(t) = engine.world.get_mut::<Transform>(self.migrant) {
            *t = migrant(engine.time as f32);
        }
        if now.shared.reset && self.since.is_some() {
            self.end(engine, now.sky);
        }
        for c in &now.shared.released {
            let hidden = c.steps.len() == 1 && (c.steps[0].verb, c.steps[0].form) == ("Reveal", "Hidden");
            if hidden && c.aim.open_sky {
                self.begin(engine, c.aim.dir);
            }
        }
        // tools/compare.mjs holds it at a moment.
        let held = (engine.knobs[0] >= 2.0).then(|| engine.knobs[0] - 2.0);
        if let Some(age) = held {
            self.begin(engine, -Vec3::Z);
            self.since = Some(engine.time - age as f64);
        }
        let Some(since) = self.since else { return };
        let age = (engine.time - since) as f32;
        if age > LENGTH {
            return self.end(engine, now.sky);
        }
        if held.is_none() {
            music(engine, self.age, age);
        }
        self.age = age;
        let warm = smooth(0.0, 1.8, age) * (1.0 - smooth(12.0, LENGTH, age));
        now.sky.set_tide(engine, warm);
        self.show(engine, age, warm);
    }
}

impl Tide {
    fn begin(&mut self, engine: &mut Engine, aim: Vec3) {
        if self.since.is_some() {
            return;
        }
        // Follow the aiming hand. Straight up, that says nothing, so follow the eyes.
        let ahead = if aim.flat().len() < 0.1 { engine.input.head.forward() } else { aim };
        self.root = Transform::new(engine.input.rig.pos, Quat::rot_y((-ahead.x).atan2(-ahead.z)));
        (self.since, self.age) = (Some(engine.time), -1.0);
        engine.render.group_mut(self.group).shown = true;
        let gate = self.root.compose(&gate());
        for (e, at) in [(self.gorge, gate), (self.air, self.root)] {
            *engine.world.get_mut::<Transform>(e).unwrap() = at;
        }
        // The rows of the way back from the world into the gate's frame.
        let axes = Mat3::from_quat(gate.rot);
        for (i, a) in [axes.x, axes.y, axes.z].into_iter().enumerate() {
            for look in [self.whale_look, self.gorge_look] {
                engine.render.set_uniform(look, i, [a.x, a.y, a.z, -a.dot(gate.pos)]);
            }
        }
        event!("moon tide begins (aim {:.2}, {:.2}, {:.2})", aim.x, aim.y, aim.z);
    }

    fn end(&mut self, engine: &mut Engine, sky: &mut Sky) {
        self.since = None;
        for g in [self.group, self.gate_group] {
            engine.render.group_mut(g).shown = false;
        }
        engine.render.set_uniform(self.whale_look, 3, [0.0; 4]);
        sky.set_tide(engine, 0.0);
        event!("moon tide ends");
    }

    fn show(&mut self, engine: &mut Engine, age: f32, warm: f32) {
        let open = smooth(0.0, 1.45, age) * (1.0 - smooth(7.8, 10.7, age));
        let render = &mut engine.render;
        render.group_mut(self.gate_group).shown = open > 0.001;
        for look in [self.whale_look, self.gorge_look] {
            render.set_uniform(look, 3, [age, open, warm, 0.0]);
        }
        let mut glow = |i: usize, at: Vec3, size: f32, strength: f32| {
            render.set_uniform(self.air_look, 1 + 2 * i, [at.x, at.y, at.z, size * 0.5]);
            render.set_uniform(self.air_look, 2 + 2 * i, [strength, 0.0, 0.0, 0.0]);
        };
        let gate = gate();
        glow(0, gate.point(Vec3::Z * -0.5), 21.0, 0.07 * open);
        glow(1, gate.point(Vec3::Z * 0.1), 10.0 * open, open * (1.0 - smooth(0.35, 1.48, age)));
        for (i, e) in self.pod.into_iter().enumerate() {
            let time = swim_time(age, i);
            let at = visitor(time, i);
            let there = at.scale.x > 0.001;
            // The crown shines once it is clear of the gorge.
            glow(2 + i, at.point(JEWEL), 1.7 * at.scale.x, if there { 0.82 * smooth(0.0, 0.55, time) } else { 0.0 });
            *engine.world.get_mut::<Transform>(e).unwrap() = self.root.compose(&at);
            engine.world.get_mut::<Painted>(e).unwrap().shown = there;
        }

        let size = visitor(swim_time(age, 0), 0).scale.x;
        let wakes = age > WAKES_FROM && size > 0.001;
        engine.render.set_uniform(self.air_look, 0, [age, warm, wakes as u32 as f32, 0.0]);
        for i in 0..if wakes { WAKE } else { 0 } {
            let then = (age - i as f32 / 30.0).max(WAKES_FROM);
            let at = visitor(swim_time(then, 0), 0);
            for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
                let p = at.point(fluke(then, side));
                let width = (0.41 + i as f32 * 0.007) * size;
                engine.render.set_uniform(self.air_look, WAKES_AT + k * WAKE + i, [p.x, p.y, p.z, width]);
            }
        }
    }
}

/// The notes that fall due between two moments (js/tide.js `tone`): a rising chime, then a slow chord for each beat.
fn music(engine: &Engine, was: f32, age: f32) {
    let due = |beat: f32| was < beat && beat <= age;
    let ear = engine.input.head.pos;
    for (i, f) in [392.0, 587.0, 784.0, 988.0, 1175.0, 1568.0].into_iter().enumerate() {
        if due(i as f32 * 0.22) {
            engine.tone(ear, f, f * 1.002, 2.3, 0.055, 0.0);
        }
    }
    for (beat, note) in [(1.45, 196.0), (3.7, 294.0), (5.3, 247.0), (7.2, 392.0), (9.1, 294.0), (10.6, 196.0)] {
        for ratio in [1.0, 1.5, 2.0] {
            if due(beat) {
                engine.tone(ear, note * ratio, note * ratio * 0.998, 3.8, 0.044 / ratio, 0.0);
            }
        }
    }
}

// ---- where whales swim

/// js/tide.js `update`: a slow circle, 111 m out.
fn migrant(time: f32) -> Transform {
    let a = 0.008 * time - 0.576;
    let pos = vec3(-111.0 * a.sin(), 35.0 + 3.0 * (a * 4.0).sin(), -111.0 * a.cos());
    let rot = turn(vec3(-0.39 + 0.12 * (a * 5.0).sin(), PI + a, 0.08 * (a * 4.0).cos()));
    Transform::new(pos, rot).scaled(vec3(4.52, 3.38, 4.07))
}

/// Each visitor's own clock: 0 as it comes through the gate.
fn swim_time(age: f32, i: usize) -> f32 {
    age - 3.58 - i as f32 * 0.97
}

/// js/tide.js `place`: where visitor `i` is, in the tide's frame. It faces +X.
fn visitor(time: f32, i: usize) -> Transform {
    let p = (time / 11.0).clamp(0.0, 1.0);
    let (mut pos, mut ahead) = curve(&PATH, p, None);
    ahead = ahead.normalize();
    if time < 0.0 {
        // All three are on their way before the gate opens, the calves on either side of the leader.
        let d = -time;
        let bend = [-0.55, 0.15, -0.48][i];
        let lift = [0.44, 0.57, 0.69][i];
        pos += ahead * (-d * (4.7 + 0.84 * d)) + vec3(bend, lift, 0.0) * (d * d);
        ahead = (ahead * (4.7 + 1.68 * d) - vec3(bend, lift, 0.0) * (2.0 * d)).normalize();
    }
    let right = ahead.cross(Vec3::Y).normalize();
    let rot = Quat::rot_y((-ahead.z).atan2(ahead.x)) * Quat::rot_z(ahead.y.clamp(-1.0, 1.0).asin());
    let roll = Quat::rot_x(0.21 + 0.23 * (time * 1.3).sin());
    pos.y += 0.46 * (time * 1.45).sin();
    if i > 0 {
        let (side, up) = if i == 1 { (-4.5, 2.35) } else { (3.4, -1.42) };
        pos += right * (side * (0.74 + 0.26 * smooth(0.0, 2.0, time))) + Vec3::Y * up;
    }
    Transform::new(pos, rot * roll).scaled(Vec3::splat(SIZES[i] * (1.0 - smooth(8.1, 10.7, time))))
}

/// The tip of the leader's tail, in its own frame: as `flex` in the shader bends it.
fn fluke(age: f32, side: f32) -> Vec3 {
    let x = -5.99;
    vec3(x, 0.22 + 1.04 * (age * 2.15 + x * 0.79).sin() + 0.35, side * 2.48 + 0.28 * (age * 1.8 + x * 0.74).cos())
}

const PATH: [Vec3; 8] = [
    vec3(-6.0, 10.0, -22.0),
    vec3(-5.0, 9.0, -17.0),
    vec3(-2.3, 7.7, -12.0),
    vec3(2.0, 7.0, -9.6),
    vec3(8.0, 8.4, -8.4),
    vec3(16.0, 13.0, -12.0),
    vec3(28.0, 19.0, -21.0),
    vec3(49.0, 36.0, -46.0),
];

/// How long, high and wide a whale is, from its tail to its forehead.
const PROFILE: [Vec3; 10] = [
    vec3(-4.7, 0.08, 0.12),
    vec3(-4.15, 0.23, 0.23),
    vec3(-3.0, 0.46, 0.46),
    vec3(-1.4, 0.94, 0.98),
    vec3(0.4, 1.38, 1.42),
    vec3(1.9, 1.53, 1.56),
    vec3(3.16, 1.33, 1.47),
    vec3(4.04, 0.85, 1.04),
    vec3(4.37, 0.39, 0.48),
    vec3(4.46, 0.0, 0.0),
];

/// three.js `CatmullRomCurve3`: the point at `t` (0 to 1) and the way on from there. Without a tension it is "centripetal".
fn curve(points: &[Vec3], t: f32, tension: Option<f32>) -> (Vec3, Vec3) {
    let last = points.len() - 1;
    let p = last as f32 * t;
    let i = (p as usize).min(last - 1);
    let w = p - i as f32;
    let (b, c) = (points[i], points[i + 1]);
    let a = if i > 0 { points[i - 1] } else { b * 2.0 - c };
    let d = if i + 2 <= last { points[i + 2] } else { c * 2.0 - b };
    let (from, to) = match tension {
        Some(k) => ((c - a) * k, (d - b) * k),
        None => {
            let gap = |p: Vec3, q: Vec3| p.distance(q).sqrt();
            let (x, y, z) = (gap(a, b), gap(b, c), gap(c, d));
            (((b - a) / x - (c - a) / (x + y) + (c - b) / y) * y, ((c - b) / y - (d - b) / (y + z) + (d - c) / z) * y)
        }
    };
    let (k2, k3) = ((c - b) * 3.0 - from * 2.0 - to, (b - c) * 2.0 + from + to);
    (b + (from + (k2 + k3 * w) * w) * w, from + (k2 * 2.0 + k3 * (3.0 * w)) * w)
}

// ---- what they are made of

/// js/tide.js `surface`: a sheet of cols x rows squares.
fn surface(cols: u32, rows: u32, f: impl Fn(f32, f32) -> Vec3) -> Mesh {
    let mut m = Mesh::default();
    for j in 0..=rows {
        for i in 0..=cols {
            let (u, v) = (i as f32 / cols as f32, j as f32 / rows as f32);
            let k = m.vertex(f(u, v), Vec3::Y);
            m.uv.push([u, v]);
            if i * j > 0 {
                m.indices.extend([k - cols - 2, k - 1, k, k - cols - 2, k, k - cols - 1]);
            }
        }
    }
    m.smooth_shaded()
}

/// Add a piece whose `aData0` says what it is.
fn add(to: &mut Mesh, piece: &Mesh, at: &Transform, tint: u32, what: [f32; 4]) {
    let first = to.vertices.len();
    to.merge(piece, at, hex(tint));
    to.uv.resize(to.vertices.len(), [0.0; 2]);
    to.data[0].resize(first, [0.0; 4]);
    to.data[0].resize(to.vertices.len(), what);
    to.data[0][first..].fill(what);
}

/// Body and fins, looking along +X.
fn whale() -> Mesh {
    // As far as the shader bends it.
    let mut m = Mesh { bounds: Some((vec3(-7.2, -3.3, -5.4), vec3(5.0, 3.8, 5.4))), ..Default::default() };
    let still = Transform::default();
    let body = surface(86, 52, |u, v| {
        let p = curve(&PROFILE, u, Some(0.46)).0;
        let (s, c) = (v * TAU).sin_cos();
        vec3(p.x, p.y * s - 0.12 * (p.x - 2.6).max(0.0), p.z * c)
    });
    add(&mut m, &body, &still, 0xffffff, [0.0; 4]);
    for side in [-1.0, 1.0] {
        // JavaScript's sin(PI) is a hair above zero, but an f32's may be below it.
        let swell = |u: f32, power: f32| (u * PI).sin().max(0.0).powf(power);
        let front = surface(32, 18, |u, v| {
            let w = swell(u, 0.64);
            let x = 1.43 - 3.83 * u + (v - 0.5) * (1.48 * w + 0.55 * (1.0 - u));
            vec3(x, -0.48 + 0.38 * w * (PI * v).sin() + 0.41 * u * u, side * (1.02 + 3.68 * u + 0.4 * w))
        });
        let tail = surface(32, 16, |u, v| {
            let w = swell(u, 0.71);
            vec3(-4.44 - 1.55 * u + (v - 0.5) * (1.33 * w + 0.52 * (1.0 - u)), 0.15 * w + 0.22 * u * u, side * 2.48 * u)
        });
        for fin in [front, tail] {
            add(&mut m, &fin, &still, 0xffffff, [1.0, 0.0, 0.0, 0.0]);
        }
    }
    m
}

/// What a visitor wears: eyes, a tilted crown, and a single wish hanging over it.
fn adorn(m: &mut Mesh) {
    const OWN_COLOR: [f32; 4] = [2.0, 0.0, 0.0, 0.0];
    let ball = ornament::sphere(20, 14);
    let mut bead = |on: &Transform, tint: u32, at: Vec3, size: Vec3| {
        add(m, &ball, &on.compose(&Transform::at(at).scaled(size)), tint, OWN_COLOR);
    };
    for s in [-1.0, 1.0] {
        let eye = Transform::new(vec3(3.14, -0.09, s * 1.47), Quat::rot_y(s * 0.29));
        bead(&eye, GOLD, Vec3::ZERO, vec3(0.225, 0.222, 0.077));
        bead(&eye, 0x141538, vec3(0.0, 0.0, s * 0.052), vec3(0.19, 0.19, 0.082));
        bead(&eye, GOLD, vec3(0.047, 0.066, s * 0.133), Vec3::splat(0.055));
        bead(&eye, GOLD, vec3(-0.067, -0.065, s * 0.127), Vec3::splat(0.024));
        for i in 0..4 {
            let n = i as f32;
            bead(&Transform::default(), GOLD, vec3(2.7 - n * 0.17, 0.12 + 0.13 * n.sin(), s * 1.544), Vec3::splat(0.046 - n * 0.006));
        }
    }
    let crown = Transform::new(vec3(2.08, 1.91, 0.0), Quat::rot_x(1.21) * Quat::rot_z(0.2));
    add(m, &ornament::torus(0.88, 0.026, 8, 64), &crown, GOLD, OWN_COLOR);
    add(m, &ornament::octahedron(), &Transform::at(JEWEL).scaled(vec3(0.22, 0.343, 0.22)), GOLD, OWN_COLOR);
}

/// The gorge: a painting on a relief, so that near cliffs move against far peaks. In the gate's frame.
fn relief() -> Mesh {
    let sheet = surface(96, 80, |u, v| {
        let (x, y) = ((u - 0.5) * 3.6, (v - 0.5) * 3.6);
        let west = 1.0 - smooth(-0.52, -0.18, x + 0.11 * y);
        let east = smooth(0.53, 0.91, x - 0.16 * y);
        let cliffs = west.max(east) * (1.0 - smooth(0.23, 0.84, y));
        let cloud = 1.0 - smooth(-0.96, -0.57, y);
        let depth = 135.0 - 93.0 * cliffs.max(cloud);
        // Out along the lines of sight from the middle, with a margin for heads that move sideways.
        let k = 6.32 * (1.0 + depth / 24.6);
        vec3(x * k, y * k, -depth)
    });
    // It is only ever seen in the opening.
    Mesh { bounds: Some((vec3(-9.5, -7.5, -0.1), vec3(9.5, 7.5, 0.1))), ..sheet }
}

/// Everything that adds light. In the tide's frame.
fn air() -> Mesh {
    let mut m = Mesh { bounds: Mesh::EVERYWHERE, ..Default::default() };
    let still = Transform::default();
    for i in 0..2 {
        let n = i as f32;
        let ribbon = surface(180, 4, |u, v| vec3(130.0 * (u - 0.5), 10.0 + n * 10.0 + v * 24.0, -41.0 + 8.0 * (12.0 * u + n * 4.0).sin()));
        add(&mut m, &ribbon, &still, 0xffcf6b, [0.0; 4]);
    }
    // All four corners in one place. The shader pulls them apart.
    let mut speck = |at: Vec3, tint: u32, what: [f32; 4]| {
        let mut quad = Mesh::quad();
        quad.uv = quad.vertices.iter().map(|v| [v.pos.x, v.pos.y]).collect();
        quad.vertices.iter_mut().for_each(|v| v.pos = at);
        add(&mut m, &quad, &still, tint, what);
    };
    let mut dice = Dice::new(22);
    for _ in 0..GLITTER {
        speck(vec3(dice.roll(), dice.roll(), dice.roll()), 0xffffff, [1.0, 0.0, 0.0, 0.0]);
    }
    for (i, tint) in [0xffd080, 0xffdf91, 0xffb747, 0xffb747, 0xffb747].into_iter().enumerate() {
        speck(Vec3::ZERO, tint, [2.0, i as f32, 0.0, 0.0]);
    }
    for side in 0..2 {
        let first = m.vertices.len();
        add(&mut m, &surface(WAKE as u32 - 1, 1, |u, _| Vec3::X * u), &still, 0xffffff, [3.0, 0.0, 0.0, 0.0]);
        for (i, d) in m.data[0][first..].iter_mut().enumerate() {
            d[1] = (side * WAKE + i % WAKE) as f32;
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_sky_above_the_common_and_cottages_in_the_way() {
        let eye = Vec3::Y * 1.3;
        let blocks = |dir: Vec3| garden::COTTAGES.iter().any(|&(x, z, s)| meets(eye, dir.normalize(), garden::cottage(x, z, s).point(vec3(0.0, 1.2, 0.0)), 2.2 * s));
        assert!(!blocks(Vec3::Y) && !blocks(vec3(0.0, 0.77, -0.64)));
        let (x, z, s) = garden::COTTAGES[3];
        assert!(blocks(garden::cottage(x, z, s).point(vec3(0.0, 2.0, 0.0)) - eye));
    }

    #[test]
    fn curves_pass_through_their_points() {
        for (i, p) in PATH.iter().enumerate() {
            assert!(curve(&PATH, i as f32 / 7.0, None).0.distance(*p) < 1e-4, "point {i}");
        }
        assert!(curve(&PROFILE, 1.0, Some(0.46)).0.distance(PROFILE[9]) < 1e-5);
        let (a, ahead) = curve(&PATH, 0.4, None);
        let step = curve(&PATH, 0.401, None).0 - a;
        assert!(step.normalize().dot(ahead.normalize()) > 0.9999);
    }

    #[test]
    fn visitors_swim_where_they_look() {
        for i in 0..3 {
            for t in [-6.0, -2.0, 0.5, 3.0, 7.0] {
                let at = visitor(t, i);
                let step = visitor(t + 0.01, i).pos - visitor(t - 0.01, i).pos;
                // The calves keep station beside the leader, so in a bend they slide a little.
                let along = (at.rot * Vec3::X).dot(step.normalize());
                assert!(along > if i == 0 { 0.95 } else { 0.7 }, "visitor {i} at {t} s: {along}");
                assert!((at.rot * Vec3::Y).y > 0.5, "right way up");
            }
            assert_eq!(visitor(11.0, i).scale.x, 0.0, "gone at the end");
        }
        // The leader comes through the middle of the gate.
        assert!(visitor(0.0, 0).pos.distance(gate().pos) < 1e-4);
    }

    #[test]
    fn meshes_say_what_they_are() {
        let mut w = whale();
        let plain = w.vertices.len();
        adorn(&mut w);
        assert!(w.vertices.len() <= 0xffff && w.data[0].len() == w.vertices.len() && w.uv.len() == w.vertices.len());
        assert!(w.data[0][..plain].iter().all(|d| d[0] < 2.0) && w.data[0][plain..].iter().all(|d| d[0] == 2.0));
        let a = air();
        assert_eq!(a.data[0].last().unwrap()[..2], [3.0, 2.0 * WAKE as f32 - 1.0]);
        assert!(w.vertices.iter().chain(&a.vertices).all(|v| v.pos.is_finite()));
    }
}

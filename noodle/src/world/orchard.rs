//! The orchard: six wishing trees with fluted bark, painted blossom and hanging lanterns, the round door and the window
//! in the big one behind the path, and the strands of lanterns between it and the two gate posts.
//!
//! Lanterns, door and posts go into `b.common`. The rest is one mesh for each look and quarter of the garden: bark and
//! tufts, which cast shadows, and the florets round the tufts, which don't. Nothing here moves.
//!
//! From js/orchard.js and js/vegetation.js (florets). [`Curve`] is three.js's, and `ridge` grows its oaks with it too.

use super::*;
use crate::shared::Dice;
use std::f32::consts::FRAC_PI_2;
use std::f64::consts::TAU;

/// x, z, scale, and where the first branch points.
pub const TREES: [(f32, f32, f64, f64); 6] =
    [(4.45, -22.5, 0.937, 0.65), (-12.0, -15.0, 0.62, 1.0), (-15.0, 8.0, 0.79, 2.0), (11.0, 16.0, 0.92, 3.0), (8.7, -14.9, 0.83, 5.0), (19.0, -6.0, 0.62, 4.0)];

/// Florets are painted up to this bright, and vertex colours stop at 1.
const BRIGHT: f32 = 1.13;

/// Pieces waiting to be merged, in squares of 48 m that meet at the spawn point, as in `b.common`. A whole tree goes
/// into the square it is rooted in.
struct Trees {
    bark: Scenery,
    tufts: Scenery,
    florets: Scenery,
    dice: Dice,
}

pub fn spawn(b: &mut Build) {
    let mut trees = Trees { bark: Scenery::new(48.0), tufts: Scenery::new(48.0), florets: Scenery::new(48.0), dice: Dice::new(5) };
    for tree in TREES {
        wishing_tree(b, &mut trees, tree);
    }
    let foot = height(4.45, -22.5);
    door(&mut b.common, vec3(4.28, foot, -21.26), 1.25);
    window_pane(&mut b.common, vec3(4.3, foot + 2.62, -21.56), 0.34);

    let mut ropes = Mesh::default();
    for side in [-1.0, 1.0] {
        let post = vec3(side * 5.0, 3.48, -11.2);
        b.common.add(Form::Post, 0x593246, vec3(post.x, 1.65, post.z), vec3(0.075, 3.7, 0.075), Vec3::ZERO, false);
        b.common.add(Form::Gem, 0xffcf64, vec3(post.x, 3.62, post.z), vec3(0.13, 0.33, 0.13), Vec3::ZERO, true);
        strand(&mut b.common, &mut ropes, post, vec3(side * 10.0, 4.2, -15.5), 1.28, 7);
    }
    let rope = b.look(Look::toon(0.32).unshaded());
    b.still(&ropes, rope, Casts::No);

    let [blossom, floret] = ["orchard_blossom.png", "orchard_floret.png"].map(|p| b.picture(p));
    // three.js left the edges of the florets as dark as filtering makes them.
    let cards = Look { restore_edges: false, ..Look::unlit().texture(floret).cutout(0.55) };
    for (pieces, look) in [
        (trees.bark, Look::toon(0.07).double_sided()),
        (trees.tufts, Look::unlit().texture(blossom)),
        (trees.florets, cards.color(Vec3::splat(BRIGHT))),
    ] {
        let look = b.look(look);
        pieces.spawn(b.engine, Painted::new(MeshId::NONE, look));
    }
}

/// js/orchard.js `wishingTree`: a trunk, ten roots, and seventeen branches with five tufts of blossom on each tip and a
/// lantern under every other one.
fn wishing_tree(b: &mut Build, trees: &mut Trees, (tx, tz, s, first): (f32, f32, f64, f64)) {
    let (x, y, z) = (tx as f64, height(tx, tz) as f64, tz as f64);
    let pt = |u: f64, v: f64, w: f64, r: f64| (d3(x + u * s, y + v * s, z + w * s), r * s);
    let mut limbs = vec![vec![
        pt(0.0, -0.44, 0.0, 1.55),
        pt(-0.24, 1.0, 0.08, 1.16),
        pt(0.18, 2.5, 0.0, 0.88),
        pt(-0.24, 4.1, 0.0, 0.61),
        pt(0.34, 5.5, 0.22, 0.36),
        pt(-0.32, 7.0, 0.3, 0.04),
    ]];
    for i in 0..10 {
        let (dz, dx) = (i as f64 * 2.4).sin_cos();
        limbs.push(vec![
            pt(0.0, 1.4, 0.0, 0.54),
            pt(dx, 0.5, dz, 0.39),
            pt(dx * 1.9, 0.23, dz * 1.8, 0.21),
            pt(dx * 3.0, -0.15, dz * 3.0, 0.04),
        ]);
    }
    let s1 = s as f32;
    for i in 0..17 {
        let n = i as f64;
        let t = n / 17.0;
        let (dz, dx) = (n * 2.4 + first).sin_cos();
        let spread = 4.35 - 3.35 * t;
        let h = 4.25 + t * 3.24 + 0.33 * (n * 6.82).sin();
        let end = pt(dx * spread, h, dz * spread, 0.032);
        limbs.push(vec![
            pt(0.0, 2.05 + t * 3.4, 0.0, 0.37 - t * 0.14),
            pt(dx * spread * 0.45, h - 1.28, dz * spread * 0.47, 0.23),
            pt(dx * spread * 0.85, h - 0.98, dz * spread * 0.82, 0.14),
            end,
        ]);
        let tip = end.0.near();
        for j in 0..5 {
            let k = j as f32 * 2.4 + i as f32;
            let at = tip + vec3(k.cos() * 0.91, 0.58 * (j as f32 * 4.0 + i as f32).sin(), k.sin() * 0.95) * s1;
            let tint = hex([0x657c41, 0x90a340, 0xb7bc45, 0xe1ce4b, 0xf3d150][((t * 3.0) as usize + j % 3).min(4)]);
            let ball = Transform::new(at, turn(vec3(0.0, k, 0.16 * k.sin()))).scaled(vec3(1.24, 0.78, 1.18) * s1);
            trees.tufts.at(tx, tz).merge(Form::Tuft.mesh(), &ball, tint);
            florets(trees.florets.at(tx, tz), &mut trees.dice, at, s1, tint);
            b.sky_blockers.push((at, s1));
        }
        if i % 2 == 0 {
            let line = (1.08 + 0.83 * (i as f32 * 5.0).cos()) * s1;
            b.common.add(Form::Post, 0xa17556, tip - Vec3::Y * (line / 2.0 + 0.6 * s1), vec3(0.014 * s1, line, 0.014 * s1), Vec3::ZERO, false);
            b.common.lantern(tip - Vec3::Y * (line + 0.72 * s1), 0.87 * s1);
        }
    }
    for l in &limbs {
        limb(trees.bark.at(tx, tz), l, &mut b.sky_blockers);
    }
}

/// js/orchard.js `limb`: a tapered sweep through these points (each with its radius), with flat faces and fluted colour.
fn limb(bark: &mut Mesh, points: &[(D3, f64)], sky_blockers: &mut Vec<(Vec3, f32)>) {
    let steps = points.len() * 3;
    let flutes = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|j| pack_shade(hex(0x805539) * (0.86 + 0.14 * (j as f32 * 3.0).sin()), 1.0));
    let mut last: Option<[Vec3; 9]> = None;
    for (i, (centre, n, b)) in Curve::new(points.iter().map(|p| p.0).collect()).frames(steps).into_iter().enumerate() {
        let along = i as f64 / steps as f64 * (points.len() - 1) as f64;
        let lo = along as usize;
        let (r0, r1) = (points[lo].1, points[(lo + 1).min(points.len() - 1)].1);
        let r = r0 + (r1 - r0) * (along - lo as f64);
        sky_blockers.push((centre.near(), r as f32));
        let ring: [Vec3; 9] = std::array::from_fn(|j| {
            let (sin, cos) = (j as f64 * TAU / 9.0).sin_cos();
            (centre + n * (r * cos) + b * (r * sin)).near()
        });
        if let Some(last) = last {
            for j in 0..9 {
                let k = (j + 1) % 9;
                for [a, b, c] in [[last[j], last[k], ring[j]], [ring[j], last[k], ring[k]]] {
                    let normal = (c - b).cross(a - b).normalize();
                    let corners = [a, b, c].map(|p| bark.vertex(p, normal));
                    corners.iter().for_each(|&v| bark.vertices[v as usize].color = flutes[j]);
                    bark.indices.extend(corners);
                }
            }
        }
        last = Some(ring);
    }
}

/// js/vegetation.js: nine scalloped cards round a tuft of blossom, as many as three.js drew on the headset.
fn florets(out: &mut Mesh, dice: &mut Dice, tuft: Vec3, s: f32, tint: Vec3) {
    let card = Mesh::plane(1.0, 1.0);
    for j in 0..9 {
        let a = j as f32 * 2.4 + tuft.x;
        let h = dice.range(-0.8, 0.95);
        let r = (1.0 - h * h).sqrt();
        let at = tuft + vec3(r * a.cos() * 1.19, h * 0.85, r * a.sin() * 1.17) * s;
        let rot = turn(vec3(-h, FRAC_PI_2 - a, dice.range(-0.55, 0.55)));
        let shade = 0.78 + 0.21 * h + dice.range(0.0, 0.15);
        out.merge(&card, &Transform::new(at, rot).scaled(vec3(1.74 * s, 1.56 * s, 1.0)), tint * (shade / BRIGHT));
    }
}

/// js/orchard.js `strand`: `count` lanterns on a sagging line.
fn strand(o: &mut Ornaments, ropes: &mut Mesh, from: Vec3, to: Vec3, sag: f32, count: usize) {
    let steps = count * 4;
    let mut line = vec![];
    for i in 0..=steps {
        let k = i as f32 / steps as f32;
        let p = from.lerp(to, k) - Vec3::Y * (4.0 * k * (1.0 - k) * sag);
        line.push(d3(p.x as f64, p.y as f64, p.z as f64));
        if i % 4 == 2 {
            o.lantern(p - Vec3::Y * 0.19, 0.69);
        }
    }
    tube(ropes, &Curve::new(line), steps, 0.016, 4, pack_shade(hex(0x46233a), 1.0));
}

/// A round amber pane in a ring, behind a cross.
fn window_pane(o: &mut Ornaments, at: Vec3, r: f32) {
    o.add(Form::Ball, 0xffd272, at, vec3(r, r, r * 0.25), Vec3::ZERO, true);
    o.add(Form::Loop, 0x6c3041, at + Vec3::Z * 0.03, Vec3::splat(r), Vec3::ZERO, false);
    for roll in [0.0, FRAC_PI_2] {
        o.add(Form::Brick, 0x99482e, at + Vec3::Z * (r * 0.26), vec3(r * 0.1, r * 1.93, r * 0.09), Vec3::Z * roll, false);
    }
    o.lights.push(at + Vec3::Z * 0.19);
}

/// A round door of seven planks with a brass ring, a knob and a window.
fn door(o: &mut Ornaments, foot: Vec3, s: f32) {
    let middle = foot + Vec3::Y * (s * 0.73);
    o.add(Form::Post, 0x442443, middle, vec3(s * 0.73, s * 0.13, s * 0.73), Vec3::X * FRAC_PI_2, false);
    o.add(Form::Loop, 0xf6ad56, middle + Vec3::Z * 0.075, vec3(s * 0.73, s * 0.73, s * 0.83), Vec3::ZERO, false);
    for i in -3..=3 {
        let n = i as f32;
        let h = (0.64f32 * 0.64 - n * n * 0.029).sqrt() * 2.0;
        let tint = if i % 2 != 0 { 0x207878 } else { 0x368c84 };
        o.add(Form::Brick, tint, middle + vec3(n * s * 0.17, 0.0, 0.083), vec3(s * 0.153, h * s, 0.06), Vec3::ZERO, false);
    }
    window_pane(o, foot + vec3(0.0, s * 0.93, 0.12), s * 0.224);
    o.add(Form::Ball, 0xffcf69, foot + vec3(s * 0.41, s * 0.65, 0.16), Vec3::splat(s * 0.077), Vec3::ZERO, false);
}

// ---- three.js r128's curves, in f64 as JavaScript has it: a branch follows the slope of its curve, which three.js
// measures over a ten-thousandth of it, too little for an f32.

/// A point or direction in f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
pub const fn d3(x: f64, y: f64, z: f64) -> D3 {
    D3 { x, y, z }
}
impl std::ops::Add for D3 {
    type Output = D3;
    fn add(self, o: D3) -> D3 {
        d3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::Sub for D3 {
    type Output = D3;
    fn sub(self, o: D3) -> D3 {
        self + o * -1.0
    }
}
impl std::ops::Mul<f64> for D3 {
    type Output = D3;
    fn mul(self, k: f64) -> D3 {
        d3(self.x * k, self.y * k, self.z * k)
    }
}
impl D3 {
    pub fn dot(self, o: D3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: D3) -> D3 {
        d3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> D3 {
        let l = self.len();
        if l == 0.0 { self } else { self * (1.0 / l) }
    }
    pub fn lerp(self, o: D3, k: f64) -> D3 {
        self + (o - self) * k
    }
    /// As the engine has it.
    pub fn near(self) -> Vec3 {
        vec3(self.x as f32, self.y as f32, self.z as f32)
    }
}

/// `CatmullRomCurve3`: a smooth line through three points or more.
pub struct Curve {
    points: Vec<D3>,
    /// How long it is up to each 200th of the way (`getLengths`).
    lengths: Vec<f64>,
}

impl Curve {
    pub fn new(points: Vec<D3>) -> Curve {
        let mut c = Curve { points, lengths: vec![0.0] };
        let (mut last, mut sum) = (c.point(0.0), 0.0);
        for i in 1..=200 {
            let p = c.point(i as f64 / 200.0);
            sum += (p - last).len();
            c.lengths.push(sum);
            last = p;
        }
        c
    }
    /// `getPoint`: `t` from 0 to 1, as much of it between any two points.
    pub fn point(&self, t: f64) -> D3 {
        let p = &self.points;
        let end = p.len() - 1;
        let along = end as f64 * t;
        let i = (along as usize).min(end - 1);
        let k = along - i as f64;
        let before = if i > 0 { p[i - 1] } else { p[0] + p[0] - p[1] };
        let after = if i + 2 <= end { p[i + 2] } else { p[end] + p[end] - p[end - 1] };
        let (from, to) = (p[i], p[i + 1]);
        // Centripetal: time goes with the square root of the distance.
        let gap = |a: D3, b: D3| (b - a).len().sqrt();
        let or = |v: f64, other: f64| if v < 1e-4 { other } else { v };
        let d1 = or(gap(from, to), 1.0);
        let (d0, d2) = (or(gap(before, from), d1), or(gap(to, after), d1));
        let slope = |a: D3, b: D3, c: D3, x: f64, y: f64| ((b - a) * (1.0 / x) - (c - a) * (1.0 / (x + y)) + (c - b) * (1.0 / y)) * d1;
        let (s0, s1) = (slope(before, from, to, d0, d1), slope(from, to, after, d1, d2));
        let (k2, k3) = (k * k, k * k * k);
        from + s0 * k + ((to - from) * 3.0 - s0 * 2.0 - s1) * k2 + ((from - to) * 2.0 + s0 + s1) * k3
    }
    /// `getUtoTmapping`: the `t` at a fraction `u` of the length.
    fn at_length(&self, u: f64) -> f64 {
        let end = self.lengths.len() - 1;
        let want = u * self.lengths[end];
        let i = self.lengths.partition_point(|l| *l <= want).clamp(1, end) - 1;
        let (a, b) = (self.lengths[i], self.lengths[i + 1]);
        (i as f64 + (want - a) / (b - a)) / end as f64
    }
    /// `getPointAt` and `computeFrenetFrames`: evenly spaced points, each with two directions across the curve that turn
    /// with it as little as they can.
    pub fn frames(&self, steps: usize) -> Vec<(D3, D3, D3)> {
        let ts: Vec<f64> = (0..=steps).map(|i| self.at_length(i as f64 / steps as f64)).collect();
        let along: Vec<D3> = ts.iter().map(|t| (self.point((t + 1e-4).min(1.0)) - self.point((t - 1e-4).max(0.0))).unit()).collect();
        let t0 = along[0];
        let (x, y, z) = (t0.x.abs(), t0.y.abs(), t0.z.abs());
        let thinnest = if z <= x.min(y) { d3(0.0, 0.0, 1.0) } else if y <= x { d3(0.0, 1.0, 0.0) } else { d3(1.0, 0.0, 0.0) };
        let mut n = t0.cross(t0.cross(thinnest).unit());
        (0..=steps)
            .map(|i| {
                if i > 0 {
                    let axis = along[i - 1].cross(along[i]);
                    if axis.len() > f64::EPSILON {
                        let axis = axis.unit();
                        let (sin, cos) = along[i - 1].dot(along[i]).clamp(-1.0, 1.0).acos().sin_cos();
                        n = n * cos + axis.cross(n) * sin + axis * (axis.dot(n) * (1.0 - cos));
                    }
                }
                (self.point(ts[i]), n, along[i].cross(n))
            })
            .collect()
    }
}

/// `TubeGeometry(curve, segments, radius, sides)`.
pub fn tube(m: &mut Mesh, curve: &Curve, segments: usize, radius: f64, sides: u32, color: [u8; 4]) {
    let (base, row) = (m.vertices.len() as u32, sides + 1);
    for (p, n, b) in curve.frames(segments) {
        for j in 0..row {
            let (sin, cos) = (j as f64 / sides as f64 * TAU).sin_cos();
            let out = (b * sin - n * cos).unit();
            let i = m.vertex((p + out * radius).near(), out.near());
            m.vertices[i as usize].color = color;
        }
    }
    for j in 0..segments as u32 {
        for i in 0..sides {
            let (a, d) = (base + row * j + i, base + row * j + i + 1);
            m.indices.extend([a, a + row, d, a + row, d + row, d]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_pass_through_their_ends_and_frames_stay_square() {
        let points = vec![d3(0.0, -0.44, 0.0), d3(-0.24, 1.0, 0.08), d3(0.18, 2.5, 0.0), d3(-0.24, 4.1, 0.0)];
        let c = Curve::new(points.clone());
        for (i, p) in points.iter().enumerate() {
            assert!((c.point(i as f64 / 3.0) - *p).len() < 1e-9);
        }
        let frames = c.frames(12);
        assert!((frames[0].0 - points[0]).len() < 1e-9 && (frames[12].0 - points[3]).len() < 1e-9);
        let gaps: Vec<f64> = frames.windows(2).map(|w| (w[1].0 - w[0].0).len()).collect();
        assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 0.02), "evenly spaced: {gaps:?}");
        for (_, n, b) in frames {
            assert!((n.len() - 1.0).abs() < 1e-6 && (b.len() - 1.0).abs() < 1e-6 && n.dot(b).abs() < 1e-6);
        }
    }
}

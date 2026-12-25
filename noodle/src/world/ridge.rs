//! Windseed Ridge, the hillside north-east of the garden (js/ridge.js): stone courses and stepping stones, three
//! wind-bent oaks, a painted meadow, and five giant seed heads that shed when a spell strikes one.
//!
//! three.js placed everything with one generator, [`Roll`], which its canvases used too. [`Layout`] rolls it in the same
//! order, so this is the same hill, stone for stone. All of it is in the hill's own space, whose origin is the trailhead.
//!
//! | Draw | What | Look |
//! |---|---|---|
//! | strokes | stones, stems, leaves, bark | `ridge_stroke.glsl`; casts shadows |
//! | crowns | leaf cards of the oaks | unlit, swaying |
//! | shade | a rough ball for each spray of leaves, which only the sun sees | |
//! | meadow, 4 patches | grass, poppies, daisies; gone beyond 39 m | `ridge_meadow.glsl` |
//! | threads, silks | all seeds, as two swarms | `ridge_silk.glsl` |
//!
//! While the seeds fly, `update` tells the shaders how long ago the strike was. Otherwise it only thins the meadow as you
//! walk away.

use super::orchard::{Curve, D3, d3, tube};
use super::*;
use std::f64::consts::{PI, TAU};

/// The hill is drawn within this distance of the trailhead, and its meadow thins out over this one.
const HILL_RANGE: f32 = 65.0;
const MEADOW_RANGE: [f32; 2] = [16.0, 39.0];
/// A spell this close outside a seed head still strikes it, and it can't be struck again before it has regrown.
const REACH: f32 = 0.14;
const REGROWN: f32 = 7.0;
/// Seeds on a head, leaf cards in a spray, and cards of grass tried: what three.js had on the headset.
const SEEDS: usize = 99;
const SPRAY_CARDS: usize = 12;
const GRASS: usize = 15_500;
/// How far grass, poppies and daisies bend, and the leaves of the oaks.
const BREEZE: [f32; 3] = [0.09, 0.135, 0.12];
const LEAF_BREEZE: f32 = 0.065;
/// js/ridge.js `windMaterial`.
const LEAF_SWAY: Sway = Sway {
    wave_speed: 1.83,
    ripple_speed: 3.6,
    wave_dir: [0.81, 0.36],
    ripple_dir: [-1.34, 0.62],
    bias: 0.0,
    wave_amp: 1.0,
    ripple_amp: 0.32,
    cross: 0.34,
    cross_ripple: 0.0,
    droop: 0.0,
};
/// Leaves and grass are painted up to this bright, and vertex colours stop at 1.
const BRIGHT: f32 = 1.25;

/// Where the hill's own space is.
const HILL: Vec3 = vec3(RIDGE.x, 0.0, RIDGE.y);

fn floor(x: f64, z: f64) -> f64 {
    height(RIDGE.x + x as f32, RIDGE.y + z as f32) as f64
}

/// The trail: its x on the hill at z.
fn path(z: f64) -> f64 {
    -1.18 + 0.71 * (z * 0.57).sin() - 0.13 * z
}

/// js/ridge.js `roll`.
struct Roll(u32);

impl Roll {
    fn roll(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * self.0 as f64 / 4294967296.0
    }
    /// What a canvas rolled: the pictures are files now, painted from the same rolls.
    fn skip(&mut self, n: usize) {
        for _ in 0..n {
            self.roll(0.0, 1.0);
        }
    }
}

struct Seed {
    dir: Vec3,
    length: f32,
    delay: f32,
    phase: f32,
    speed: f32,
}

#[derive(Clone, Copy)]
struct Head {
    centre: Vec3,
    radius: f32,
}

/// A painted card (js/ridge.js `stamp`). `turn`: "YXZ" angles.
struct Card {
    at: Vec3,
    size: [f32; 2],
    turn: Vec3,
    tint: Vec3,
}
impl Card {
    fn add_to(&self, m: &mut Mesh, card: &Mesh, data: impl Fn([f32; 2]) -> [f32; 4]) {
        let at = Transform::new(self.at, turn(self.turn)).scaled(vec3(self.size[0], self.size[1], 1.0));
        m.merge(card, &at, self.tint / BRIGHT);
        m.data[0].truncate(m.vertices.len() - card.vertices.len());
        m.data[0].extend(card.uv.iter().map(|uv| data(*uv)));
    }
}

/// Everything on the hill, in the order js/ridge.js made it.
struct Layout {
    r: Roll,
    /// Stones, stems, leaves and bark. Alpha 1 has a brush grain, 0 none.
    strokes: Mesh,
    /// The same for what has normals of its own: stems and cores.
    smooth: Mesh,
    /// Corners in `strokes` after the stones, the seed heads and the oaks.
    corners: [usize; 3],
    heads: Vec<Head>,
    seeds: Vec<Seed>,
    /// Along each trunk: points and radii.
    trunks: Vec<Vec<(Vec3, f32)>>,
    /// All of the oaks' wood, as balls.
    wood: Vec<(Vec3, f32)>,
    /// Bunches of leaves: middle, scale of the oak, brightness.
    sprays: Vec<(D3, f64, f64)>,
    leaves: Vec<Card>,
    /// Grass, poppies, daisies.
    fields: [Vec<Card>; 3],
}

impl Layout {
    fn new() -> Layout {
        let mut l = Layout {
            r: Roll(417),
            strokes: Mesh::default(),
            smooth: Mesh::default(),
            corners: [0; 3],
            heads: vec![],
            seeds: vec![],
            trunks: vec![],
            wood: vec![],
            sprays: vec![],
            leaves: vec![],
            fields: [vec![], vec![], vec![]],
        };
        l.r.skip(12_000 * 5); // the grain
        l.stones();
        l.corners[0] = l.strokes.vertices.len();
        l.r.skip(72 * 2); // the fluff
        for (x, z, height, lean, radius) in [
            (-3.63, -7.4, 3.54, 0.69, 0.88),
            (-2.16, -7.08, 2.22, 0.78, 0.55),
            (-4.43, -6.36, 2.12, -0.26, 0.59),
            (-1.66, -5.68, 1.18, 0.16, 0.33),
            (-5.42, -9.65, 2.48, 0.22, 0.57),
        ] {
            l.seed_head(x, z, height, lean, radius);
        }
        l.corners[1] = l.strokes.vertices.len();
        for (x, z, s) in [(-6.01, -3.56, 1.05), (11.84, -5.1, 0.62), (-10.0, 2.0, 0.94)] {
            l.oak(x, z, s);
        }
        l.corners[2] = l.strokes.vertices.len();
        l.r.skip(420 * 5); // the leaves
        l.crowns();
        l.r.skip(58 * 4); // the grass
        l.fields[0] = l.field(GRASS, false);
        l.r.skip(3 * 2); // a poppy
        l.fields[1] = l.field(650, true);
        l.r.skip(3 * 2); // a daisy
        l.fields[2] = l.field(940, true);
        l
    }

    fn corner(&mut self, p: D3, color: Vec3) -> u32 {
        let i = self.strokes.vertex(p.near(), Vec3::ZERO);
        self.strokes.vertices[i as usize].color = pack_shade(color, 1.0);
        i
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.strokes.indices.extend([a, b, c, a, c, d]);
    }

    /// Weathered blocks strewn over the hill, and the stepping stones of the trail.
    fn stones(&mut self) {
        for _ in 0..220 {
            let (x, z) = (self.r.roll(-12.0, 13.0), self.r.roll(-11.0, 3.0));
            if (x - path(z)).abs() < 1.14 {
                continue;
            }
            let r = self.r.roll(0.09, 0.45) * if x.abs() > 4.0 { 1.75 } else { 1.0 };
            let (angle, tilt) = (self.r.roll(-3.0, 3.0), self.r.roll(-0.44, 0.44));
            self.stone(d3(x, floor(x, z), z), d3(r * 1.5, r, r * 1.31), angle, tilt, true);
        }
        for j in 0..24 {
            let z = 1.0 - j as f64 * 0.52;
            let x = path(z) + self.r.roll(-0.25, 0.25);
            let w = self.r.roll(0.94, 1.51);
            let (angle, tilt) = (self.r.roll(-0.42, 0.42), self.r.roll(-0.09, 0.09));
            self.stone(d3(x, floor(x, z) - 0.08, z), d3(w, 0.23, 0.66), angle, tilt, false);
        }
    }

    /// Chipped corners, darker feet, and lichen along the lip if it has `moss`.
    fn stone(&mut self, at: D3, size: D3, angle: f64, tilt: f64, moss: bool) {
        const OUTLINE: [(f64, f64); 8] =
            [(-0.43, -0.5), (-0.5, -0.41), (-0.5, 0.41), (-0.4, 0.5), (0.42, 0.5), (0.5, 0.39), (0.5, -0.43), (0.4, -0.5)];
        let rock = hex([0xbaa787, 0xcbb692, 0xc1b59b, 0xada58e, 0xc3ae91][self.r.roll(0.0, 5.0) as usize]);
        let start = self.strokes.vertices.len() as u32;
        for (level, k) in [(-0.5, 0.9), (-0.39, 1.0), (0.41, 1.0), (0.5, 0.93)] {
            for (u, v) in OUTLINE {
                let a = size.x * (u * k + self.r.roll(-0.04, 0.04));
                let b = size.z * (v * k + self.r.roll(-0.04, 0.04));
                let c = size.y * (level + self.r.roll(-0.046, 0.046));
                let dx = a * tilt.cos() - c * tilt.sin();
                let p = d3(dx * angle.cos() + b * angle.sin(), c * tilt.cos() + a * tilt.sin(), b * angle.cos() - dx * angle.sin());
                let color = if moss && level > self.r.roll(0.15, 0.49) { hex(0x888439) } else { rock };
                let shade = self.r.roll(0.89, 1.04) * (0.93 + 0.18 * level);
                self.corner(at + p, color * shade as f32);
            }
        }
        for j in 0..24 {
            let (a, b) = (start + j, start + j / 8 * 8 + (j + 1) % 8);
            self.quad(a, b, b + 8, a + 8);
        }
        for j in 1..7 {
            self.strokes.indices.extend([start, start + j + 1, start + j, start + 24, start + 24 + j, start + 25 + j]);
        }
    }

    /// A stem with nine leaves round its foot, a golden core, and a spiral of seeds.
    fn seed_head(&mut self, x: f64, z: f64, height: f64, lean: f64, radius: f64) {
        let root = d3(x, floor(x, z) - 0.09, z);
        let centre = root + d3(lean, height, 0.07);
        let stalk = Curve::new(vec![
            root,
            root + d3(-lean * 0.24, height * 0.34, 0.12),
            centre + d3(-lean * 0.26, -height * 0.3, -0.12),
            centre,
        ]);
        tube(&mut self.smooth, &stalk, 18, 0.038 * height / 3.0, 7, pack_shade(hex(0x92a343), 0.0));
        for j in 0..9 {
            let (sin, cos) = (j as f64 * 2.4).sin_cos();
            let l = self.r.roll(0.45, 1.1);
            let from = stalk.point(0.06 + j as f64 * 0.02);
            let green = hex(if j % 2 == 1 { 0x778f34 } else { 0x99a943 });
            for k in 0..=10 {
                let u = k as f64 / 10.0;
                let w = 0.155 * (PI * u).sin() * if k % 2 == 1 { 0.67 } else { 1.0 };
                for side in [-1.0, 0.0, 1.0] {
                    let out = d3(u * l * cos + side * w * sin, l * (1.9 * u - 1.65 * u * u) + side.abs() * w * 0.36, u * l * sin - side * w * cos);
                    let i = self.corner(from + out, green * (0.62 + 0.42 * u) as f32);
                    if k > 0 && side >= 0.0 {
                        self.quad(i - 4, i - 3, i, i - 1);
                    }
                }
            }
        }
        let mut core = Mesh { uv: vec![], ..ornament::sphere(16, 12) };
        core.vertices.iter_mut().for_each(|v| v.color = pack_shade(hex(0xce8033), 0.0));
        self.smooth.merge(&core, &Transform::at(centre.near()).scaled(Vec3::splat(0.19 * radius as f32)), Vec3::ONE);
        for i in 0..SEEDS {
            let y = 1.0 - 2.0 * (i as f64 + 0.5) / SEEDS as f64;
            let r = (1.0 - y * y).sqrt();
            let (sin, cos) = (i as f64 * 2.4).sin_cos();
            self.seeds.push(Seed {
                dir: d3(r * cos, y, r * sin).near(),
                length: (radius * self.r.roll(0.87, 1.08)) as f32,
                delay: self.r.roll(0.02, 1.58) as f32,
                phase: self.r.roll(0.0, TAU) as f32,
                speed: self.r.roll(0.64, 1.72) as f32,
            });
        }
        self.heads.push(Head { centre: centre.near(), radius: radius as f32 });
    }

    /// Fluted bark swept round a trunk, nine roots, and nineteen boughs with three forks each, which carry the leaves.
    fn oak(&mut self, x: f64, z: f64, s: f64) {
        let foot = floor(x, z) - 0.23;
        let point = |u: f64, y: f64, v: f64| d3(x + s * u, foot + s * y, z + s * v);
        let trunk = [(0.0, 0.0, 0.0), (0.35, 1.5, 0.0), (0.16, 2.65, 0.23), (1.27, 4.46, 0.0), (1.04, 6.9, -0.68)];
        let first = self.wood.len();
        self.limb(s, trunk.map(|(u, y, v)| point(u, y, v)).to_vec(), 1.08, 0.15);
        self.trunks.push(self.wood[first..].to_vec());
        for j in 0..9 {
            let (sin, cos) = (j as f64 * 2.4).sin_cos();
            let root = [point(0.26, 1.59, 0.0), point(0.8 * cos, 0.58, 0.8 * sin), point(1.8 * cos, 0.29, 1.8 * sin), point(3.0 * cos, -0.23, 3.0 * sin)];
            self.limb(s, root.to_vec(), 0.38, 0.025);
        }
        for j in 0..19 {
            let n = j as f64;
            let l = self.r.roll(2.3, 4.8);
            let (dx, dz) = (l * (n * 2.4).cos(), l * (n * 2.4).sin());
            let y = 6.37 + n * 0.15;
            let joint = point(0.86 + dx * 0.73, y - 0.84, dz * 0.67);
            let tip = point(1.52 + dx, y, dz);
            let from = point(if j < 6 { 0.22 } else { 1.0 }, 2.6 + n * 0.14, 0.06);
            self.limb(s, vec![from, point(0.63 + dx * 0.38, y - 1.18, dz * 0.43), joint, tip], 0.34, 0.042);
            for _ in 0..3 {
                let fork = d3(self.r.roll(-1.4, 1.36), self.r.roll(-0.52, 1.18), self.r.roll(-1.28, 1.28));
                let to = tip + fork * s;
                self.limb(s, vec![joint, tip.lerp(to, 0.43), to], 0.11, 0.014);
                let shade = self.r.roll(0.92, 1.25);
                self.sprays.push((to, s, shade));
            }
        }
    }

    fn limb(&mut self, s: f64, points: Vec<D3>, radius: f64, end: f64) {
        let steps = points.len() * 3;
        let start = self.strokes.vertices.len() as u32;
        let flutes = [(); 11].map(|_| self.r.roll(0.78, 1.16));
        for (i, (p, n, b)) in Curve::new(points).frames(steps).into_iter().enumerate() {
            let r = s * (end + (radius - end) * (1.0 - i as f64 / steps as f64).powf(1.45));
            self.wood.push((p.near(), r as f32));
            for (j, flute) in flutes.into_iter().enumerate() {
                let (sin, cos) = (j as f64 * TAU / 11.0 + i as f64 * 0.059).sin_cos();
                let shade = flute * self.r.roll(0.89, 1.18);
                let bark = hex(if j % 3 != 0 { 0x775239 } else { 0x503d32 });
                let c = self.corner(p + (n * cos + b * sin) * (r * flute), bark * shade as f32);
                if i > 0 {
                    let next = start + i as u32 * 11 + (j as u32 + 1) % 11;
                    self.quad(c - 11, next - 11, next, c);
                }
            }
        }
    }

    /// Leaf cards round each spray, gold above and green below.
    fn crowns(&mut self) {
        for i in 0..self.sprays.len() {
            let (p, s, shade) = self.sprays[i];
            for j in 0..SPRAY_CARDS {
                let a = j as f64 * 2.4;
                let up = self.r.roll(-1.0, 1.0);
                let r = s * 1.45 * (1.0 - up * up).sqrt();
                let w = s * self.r.roll(1.52, 2.45);
                self.leaves.push(Card {
                    at: (p + d3(r * a.cos(), up * s, r * a.sin())).near(),
                    size: [w as f32, (s * 1.62) as f32],
                    turn: d3(-up * 1.35, PI / 2.0 - a, self.r.roll(-0.6, 0.6)).near(),
                    tint: hex(0x416349).lerp(hex(0xf8d149), (0.51 + 0.46 * up) as f32) * shade as f32,
                });
            }
        }
    }

    /// Cards in a spiral over the hill, clear of the trail. Any first part of it covers the whole hill, only thinner.
    fn field(&mut self, tries: usize, flowers: bool) -> Vec<Card> {
        let mut cards = vec![];
        for j in 0..tries {
            let r = 15.0 * self.r.roll(0.0, 1.0).sqrt();
            let (sin, cos) = (j as f64 * 2.4).sin_cos();
            let (x, z) = (r * cos, r * sin - 3.0);
            if (x - path(z)).abs() < self.r.roll(0.44, 0.81) && z > -11.0 {
                continue;
            }
            let tuft = 0.48 + 0.24 * (x * 1.42 + z * 0.8).sin() + 0.27 * (x * 0.61 - z * 1.27).sin();
            if flowers && tuft < 0.5 {
                continue;
            }
            let size = self.r.roll(0.55, 1.22) * (0.6 + 0.64 * tuft);
            let color = if flowers { hex(0xfff9e9) } else { hex(0x72a84b).lerp(hex(0xf5d964), tuft as f32) };
            // Darker under the big oak.
            let oak = 1.0 - smooth(1.0, 5.0, (x + 4.0).hypot(z + 3.0) as f32) as f64;
            let shade = self.r.roll(0.82, 1.17) * (1.0 - 0.41 * oak * (0.77 + 0.22 * (x * 3.0 + z * 4.0).cos()));
            let (w, h) = if flowers { (0.36, 0.64) } else { (0.67, 0.45) };
            cards.push(Card {
                at: d3(x, floor(x, z) - 0.046, z).near(),
                size: [(size * w) as f32, (size * h) as f32],
                turn: Vec3::Y * self.r.roll(-PI, PI) as f32,
                tint: color * shade as f32,
            });
        }
        cards
    }

    fn stroke_mesh(&self) -> Mesh {
        let mut m = self.strokes.clone().smooth_shaded();
        m.merge(&self.smooth, &Transform::default(), Vec3::ONE);
        m
    }
    fn leaf_mesh(&self) -> Mesh {
        let (card, mut m) = (Mesh::plane(1.0, 1.0), Mesh::default());
        for c in &self.leaves {
            c.add_to(&mut m, &card, |[_, v]| sway_data(c.at.x, c.at.z, LEAF_BREEZE * (1.0 - v) * (1.0 - v), 0.0));
        }
        m
    }
    fn shade_mesh(&self) -> Mesh {
        let (ball, mut m) = (Mesh::icosphere(0), Mesh::default());
        for &(p, s, _) in &self.sprays {
            m.merge(&ball, &Transform::at(p.near()).scaled(vec3(1.04, 0.79, 1.08) * s as f32), Vec3::ONE);
        }
        m
    }
    /// Four patches that meet in the middle of the hill, so that those behind you are skipped.
    fn meadow(&self) -> Scenery {
        // Rooted at its bottom edge, with a row of corners half way up, so that it bends.
        let mut card = Mesh::default();
        for v in [0.0, 0.5, 1.0] {
            for u in [0.0, 1.0] {
                card.vertex(vec3(u - 0.5, 1.0 - v, 0.0), Vec3::Z);
                card.uv.push([u, v]);
            }
        }
        card.indices.extend([0, 2, 1, 2, 3, 1, 2, 4, 3, 4, 5, 3]);
        let mut out = Scenery::new(20.0);
        for (kind, cards) in self.fields.iter().enumerate() {
            for (i, c) in cards.iter().enumerate() {
                let along = (i + 1) as f32 / cards.len() as f32;
                c.add_to(out.at(c.at.x, c.at.z + 3.0), &card, |_| [c.at.x, c.at.z, kind as f32, along]);
            }
        }
        out
    }
    /// One copy for each seed, those furthest from the trailhead first: the silks are see-through.
    fn swarm(&self) -> Vec<SwarmCopy> {
        let mut heads: Vec<usize> = (0..self.heads.len()).collect();
        heads.sort_by(|a, b| self.heads[*a].centre.z.total_cmp(&self.heads[*b].centre.z));
        let copy = |head: usize, s: &Seed| SwarmCopy::new([s.dir.x, s.dir.y, s.dir.z, s.phase], [s.length, s.delay, s.speed, head as f32]);
        heads.into_iter().flat_map(|h| self.seeds[h * SEEDS..(h + 1) * SEEDS].iter().map(move |s| copy(h, s))).collect()
    }
    /// Everywhere the seeds can drift to.
    fn swarm_bounds(&self) -> Option<(Vec3, Vec3)> {
        let boxes = self.heads.iter().map(|h| (h.centre - Vec3::splat(h.radius * 1.5), h.centre + Vec3::splat(h.radius * 1.5)));
        let (low, high) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
        // After 4.15 s, the longest flight.
        Some((low - vec3(1.6, 0.5, 9.0), high + vec3(13.2, 5.0, 1.0)))
    }
}

/// js/ridge.js `silk`: a square of 4 x 4 pieces, cupped into a parachute.
fn silk() -> Mesh {
    let mut m = Mesh::default();
    for z in 0..=4 {
        for x in 0..=4 {
            let (u, v) = (x as f32 / 4.0, z as f32 / 4.0);
            let (px, pz) = ((u - 0.5) * 0.235, (v - 0.5) * 0.235);
            let i = m.vertex(vec3(px, 0.27 + 2.8 * (px * px + pz * pz), pz), Vec3::Y);
            m.uv.push([u, v]);
            if x < 4 && z < 4 {
                m.indices.extend([i, i + 5, i + 1, i + 5, i + 6, i + 1]);
            }
        }
    }
    m
}

fn thread() -> Mesh {
    let mut m = ornament::cylinder(0.003, 0.005, 0.28, 4, false);
    m.vertices.iter_mut().for_each(|v| v.pos.y += 0.14);
    m
}

pub struct Ridge {
    heads: Vec<Head>,
    /// What a spell aimed at a seed head hits, and its size now (1 is whole).
    targets: Vec<(Entity, f32)>,
    /// `Engine::time` of the last strike.
    struck: f64,
    shed: bool,
    meadow: LookId,
    silks: [LookId; 2],
    /// Where on the hill the gust started.
    gust: Vec3,
}

pub fn spawn(b: &mut Build) -> Ridge {
    let l = Layout::new();
    let hill = b.group(HILL, HILL_RANGE);
    let near = b.group(HILL, MEADOW_RANGE[1]);
    let place = |b: &mut Build, mesh: &Mesh, look: LookId, casts: Casts, group: GroupId| {
        let mesh = b.engine.render.add_painted(mesh);
        b.engine.world.spawn((Transform::at(HILL), Painted::new(mesh, look).casts(casts).group(group)));
    };

    let grain = b.engine.render.load_texture("textures/ridge_grain.png", Wrap::Repeat);
    let look = b.look(Look::custom(&["shaders/ridge_stroke.glsl"]).texture(grain).double_sided());
    place(b, &l.stroke_mesh(), look, Casts::Yes, hill);

    let leaves = b.picture("ridge_leaves.png");
    let look = b.look(Look::unlit().texture(leaves).cutout(0.43).color(Vec3::splat(BRIGHT)).swaying(LEAF_SWAY));
    place(b, &l.leaf_mesh(), look, Casts::No, hill);
    place(b, &l.shade_mesh(), b.looks.unlit, Casts::Only, hill);

    let cards = ["textures/ridge_grass.png", "textures/ridge_poppy.png", "textures/ridge_daisy.png"];
    let cards = b.engine.render.load_texture_array(&cards, Wrap::Clamp);
    let meadow = Look::custom(&["shaders/ridge_meadow.glsl"]).texture(cards).cutout(0.43);
    let meadow = b.look(meadow.uniforms(&[[1e3, 0.0, 0.0, BRIGHT], [BREEZE[0], BREEZE[1], BREEZE[2], 1.0]]));
    for m in l.meadow().meshes() {
        place(b, &m, meadow, Casts::No, near);
    }

    let mut numbers = vec![[1e3, 0.0, 0.0, 0.0]];
    numbers.extend(l.heads.iter().map(|h| [h.centre.x, h.centre.y, h.centre.z, h.radius]));
    let fluff = b.picture("ridge_fluff.png");
    let seed = Look::custom(&["shaders/ridge_silk.glsl"]).uniforms(&numbers);
    let sail = seed.clone().define("SILK").texture(fluff).double_sided().blend(Blend::Alpha);
    let silks = [(thread(), seed), (silk(), sail)].map(|(mesh, look)| {
        let look = b.look(look);
        let mesh = b.engine.render.add_swarm(&Mesh { bounds: l.swarm_bounds(), ..mesh }, &l.swarm());
        b.engine.world.spawn((Transform::at(HILL), Painted::new(mesh, look).casts(Casts::No).group(hill)));
        look
    });

    // Rays stop at the seed heads, also between the threads, and at the oaks. Nobody bumps into either.
    let targets = l.heads.iter().enumerate().map(|(i, h)| {
        let e = b.engine.world.spawn((Transform::at(HILL + h.centre), Name(format!("SeedHead{i}"))));
        b.engine.attach_body(e, &Body::fixed(Shape::Sphere(h.radius * 0.93)).sensor());
        (e, 1.0)
    });
    let targets = targets.collect();
    for trunk in &l.trunks {
        for w in trunk.windows(4).step_by(3) {
            let (from, to) = (w[0].0, w[3].0);
            let bark = Shape::Capsule { half: (to - from).len() * 0.5, radius: (w[0].1 + w[3].1) * 0.5 };
            let at = Transform::new(HILL + (from + to) * 0.5, Quat::from_to(Vec3::Y, (to - from).normalize()));
            let e = b.engine.world.spawn((at, Name("Oak".into())));
            b.engine.attach_body(e, &Body::fixed(bark).sensor());
        }
    }
    b.sky_blockers.extend(l.wood.iter().filter(|w| w.1 > 0.04).map(|&(p, r)| (HILL + p, r)));

    Ridge { heads: l.heads, targets, struck: f64::NEG_INFINITY, shed: false, meadow, silks, gust: Vec3::ZERO }
}

/// How big a seed head's target is: it shrinks while the head is bare (js/ridge.js `scatter`).
fn target_size(age: f32) -> f32 {
    1.0 - 0.68 * smooth(1.3, 2.0, age) * (1.0 - smooth(4.4, 6.7, age))
}

impl Ridge {
    /// js/ridge.js `strike`: which head a spell that landed here hits, if they have regrown.
    fn hit(&self, point: Vec3, at: f64) -> Option<Head> {
        let rested = at - self.struck >= REGROWN as f64;
        self.heads.iter().find(|h| rested && point.distance(HILL + h.centre) <= h.radius + REACH).copied()
    }
}

impl Area for Ridge {
    fn update(&mut self, now: &mut Now) {
        let engine = &mut *now.engine;
        // For tools/compare.mjs, `noodle.state.knobs = [2, x, y, z]`: a spell lands there.
        if let [2.0, x, y, z] = engine.knobs {
            now.shared.wake = crate::shared::GardenWake { point: vec3(x, y, z), at: engine.time };
        }
        let wake = now.shared.wake;
        if let Some(head) = self.hit(wake.point, wake.at) {
            (self.struck, self.gust, self.shed) = (wake.at, head.centre, true);
            crate::event!("seed head struck at {:.2} {:.2} {:.2}", wake.point.x, wake.point.y, wake.point.z);
        }
        if self.shed {
            let mut age = (engine.time - self.struck) as f32;
            for (e, size) in &mut self.targets {
                let new = target_size(age);
                if new != *size {
                    engine.resize(*e, Vec3::splat(new / *size));
                    *size = new;
                }
            }
            if age > REGROWN {
                (self.shed, age) = (false, 1e3);
            }
            engine.render.set_uniform(self.meadow, 0, [age, self.gust.x, self.gust.z, BRIGHT]);
            for look in self.silks {
                engine.render.set_uniform(look, 0, [age, 0.0, 0.0, 0.0]);
            }
        }
        let away = (engine.input.head.pos - HILL).flat().len();
        let drawn = 1.0 - smooth(MEADOW_RANGE[0], MEADOW_RANGE[1], away);
        engine.render.set_uniform(self.meadow, 1, [BREEZE[0], BREEZE[1], BREEZE[2], drawn]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers read from js/ridge.js as it runs on a headset.
    #[test]
    fn the_hill_is_the_prototypes() {
        let l = Layout::new();
        assert_eq!(l.r.0, 1991319537, "as many rolls, in the same order");
        assert_eq!(l.corners, [7168, 7168 + 1485, 7168 + 1485 + 31350]);
        assert_eq!(l.leaves.len(), 2052);
        assert_eq!(l.fields.each_ref().map(|f| f.len()), [14913, 326, 419]);
        assert_eq!((l.heads.len(), l.seeds.len(), l.swarm().len()), (5, 495, 495));
        assert_eq!((l.meadow().meshes().count(), l.trunks.len()), (4, 3));
    }

    #[test]
    fn a_strike_needs_a_head_and_time_to_regrow() {
        let head = Head { centre: vec3(-3.0, 9.0, -7.0), radius: 0.9 };
        let id = Renderer::default().add_look(Look::unlit());
        let mut r = Ridge { heads: vec![head], targets: vec![], struck: f64::NEG_INFINITY, shed: false, meadow: id, silks: [id; 2], gust: Vec3::ZERO };
        let edge = HILL + head.centre + Vec3::X * 1.03;
        assert!(r.hit(edge, 5.0).is_some() && r.hit(edge + Vec3::X * 0.02, 5.0).is_none());
        r.struck = 5.0;
        assert!(r.hit(edge, 5.0).is_none() && r.hit(edge, 11.9).is_none() && r.hit(edge, 12.0).is_some());
        assert_eq!((target_size(0.0), target_size(7.0)), (1.0, 1.0));
        assert!((target_size(3.0) - 0.32).abs() < 1e-6);
    }
}

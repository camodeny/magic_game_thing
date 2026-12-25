//! Ornaments: the small shapes the garden is decorated with (js/orchard.js `gardenForms`, `ornament`): path stones,
//! flower stems and petals, lantern parts, fence rails, gems. three.js drew each shape as one `InstancedMesh`. Here an
//! area adds them to an [`Ornaments`], which merges them into two meshes for each patch of ground: lit and glowing.
//!
//! The shapes have the corners, normals and winding of three.js r128's, so sizes and turns carry over as they are:
//! `ornament("ball", tint, x, y, z, w, h, d, rx, ry, rz, lit)` is
//! `o.add(Form::Ball, tint, vec3(x, y, z), vec3(w, h, d), vec3(rx, ry, rz), lit)`.

use super::{Build, Looks};
use noodle::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Three-sided, without ends: flower stems.
    Stem,
    /// 10 x 7 ball with texture coordinates, for the orchard's leaves: `Form::Tuft.mesh()` in a `Scenery` with their look.
    Tuft,
    /// 12 x 8 ball.
    Ball,
    /// 8 x 5 ball: stepping stones.
    Pearl,
    /// Cone cut off at 0.38 of its width, 12 sides.
    Cap,
    /// Scalloped petals round a golden middle. Always glows.
    Bloom,
    /// Cylinder, 10 sides.
    Post,
    /// Box, 1 m each way.
    Brick,
    /// Ring in the XY plane, 0.065 thick.
    Loop,
    /// Octahedron.
    Gem,
}

impl Form {
    pub fn mesh(self) -> &'static Mesh {
        static FORMS: OnceLock<[Mesh; 10]> = OnceLock::new();
        let plain = |w, h| Mesh { uv: vec![], ..sphere(w, h) };
        &FORMS.get_or_init(|| {
            [
                cylinder(1.0, 1.0, 1.0, 3, true),
                sphere(10, 7),
                plain(12, 8),
                plain(8, 5),
                cylinder(0.38, 1.0, 1.0, 12, false),
                bloom(),
                cylinder(1.0, 1.0, 1.0, 10, false),
                Mesh::unit_box(),
                torus(1.0, 0.065, 6, 32),
                octahedron(),
            ]
        })[self as usize]
    }
}

/// three.js `Euler(r.x, r.y, r.z, "YXZ")`.
pub fn turn(r: Vec3) -> Quat {
    Quat::rot_y(r.y) * Quat::rot_x(r.x) * Quat::rot_z(r.z)
}

/// Decorations waiting to be merged. None of them cast shadows.
pub struct Ornaments {
    /// Lit, in [`Looks::toon`]. Whole meshes with vertex colours can go in here too.
    pub toon: Scenery,
    /// As they are, seen from both sides, in [`Looks::unlit_double`]. Models with their light painted in are at home here.
    pub lit: Scenery,
    /// Where lanterns and windows glow (js/orchard.js `lanternLights`).
    pub lights: Vec<Vec3>,
}

impl Ornaments {
    /// `chunk`: as in `Scenery::new`. 0 suits a small area with a group of its own.
    pub fn new(chunk: f32) -> Ornaments {
        Ornaments { toon: Scenery::new(chunk), lit: Scenery::new(chunk), lights: vec![] }
    }
    /// `turn`: angles in three.js's "YXZ" order. `lit`: glows rather than being lit, as three.js's flag of that name.
    pub fn add(&mut self, form: Form, tint: u32, pos: Vec3, size: Vec3, turn: Vec3, lit: bool) {
        let at = Transform { pos, rot: self::turn(turn), scale: size };
        self.place(form, hex(tint), &at, lit);
    }
    pub fn place(&mut self, form: Form, tint: Vec3, at: &Transform, lit: bool) {
        let into = if lit || form == Form::Bloom { &mut self.lit } else { &mut self.toon };
        into.add(form.mesh(), at, tint);
    }
    /// js/orchard.js `lantern(x, y, z, s)`, with its light.
    pub fn lantern(&mut self, at: Vec3, s: f32) {
        self.add(Form::Ball, 0xffc663, at, vec3(0.17, 0.245, 0.17) * s, Vec3::ZERO, true);
        for side in [-1.0, 1.0] {
            self.add(Form::Post, 0x8c4a31, at + Vec3::Y * (side * 0.22 * s), vec3(0.108, 0.071, 0.108) * s, Vec3::ZERO, false);
        }
        self.add(Form::Gem, 0xf05b42, at - Vec3::Y * (0.35 * s), vec3(0.05, 0.132, 0.05) * s, Vec3::ZERO, false);
        self.lights.push(at);
    }
    /// For an area's own ornaments, shown and hidden with `group`. The halos of their lights are always there.
    pub fn finish(self, b: &mut Build, group: Option<GroupId>) {
        let lights = self.spawn(b.engine, &b.looks, group);
        b.common.lights.extend(lights);
    }
    pub(super) fn spawn(self, engine: &mut Engine, looks: &Looks, group: Option<GroupId>) -> Vec<Vec3> {
        for (pieces, look) in [(self.toon, looks.toon), (self.lit, looks.unlit_double)] {
            pieces.spawn(engine, Painted { group, casts: Casts::No, ..Painted::new(MeshId::NONE, look) });
        }
        self.lights
    }
}

/// three.js `SphereGeometry(1, w, h)`.
pub fn sphere(w: u32, h: u32) -> Mesh {
    let mut m = Mesh::default();
    for y in 0..=h {
        for x in 0..=w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let p = vec3(-(u * TAU).cos() * (v * PI).sin(), (v * PI).cos(), (u * TAU).sin() * (v * PI).sin());
            m.vertex(p, p);
            m.uv.push([u, v]);
        }
    }
    let at = |x: u32, y: u32| y * (w + 1) + x;
    for y in 0..h {
        for x in 0..w {
            let (a, b, c, d) = (at(x + 1, y), at(x, y), at(x, y + 1), at(x + 1, y + 1));
            if y != 0 {
                m.indices.extend([a, b, d]);
            }
            if y != h - 1 {
                m.indices.extend([b, c, d]);
            }
        }
    }
    m
}

/// three.js `CylinderGeometry(top, bottom, height, sides, 1, open)`.
pub fn cylinder(top: f32, bottom: f32, height: f32, sides: u32, open: bool) -> Mesh {
    let mut m = Mesh::default();
    let around = |i: u32| (i as f32 / sides as f32 * TAU).sin_cos();
    for (r, y) in [(top, height / 2.0), (bottom, -height / 2.0)] {
        for i in 0..=sides {
            let (s, c) = around(i);
            m.vertex(vec3(r * s, y, r * c), vec3(s, (bottom - top) / height, c).normalize());
        }
    }
    for i in 0..sides {
        let (a, b) = (i, i + sides + 1);
        m.indices.extend([a, b, a + 1, b, b + 1, a + 1]);
    }
    if !open {
        for (r, side) in [(top, 1.0), (bottom, -1.0)] {
            let middle = m.vertex(Vec3::Y * (side * height / 2.0), Vec3::Y * side);
            for i in 0..=sides {
                let (s, c) = around(i);
                m.vertex(vec3(r * s, side * height / 2.0, r * c), Vec3::Y * side);
            }
            for i in middle + 1..=middle + sides {
                m.indices.extend(if side > 0.0 { [i, i + 1, middle] } else { [i + 1, i, middle] });
            }
        }
    }
    m
}

/// three.js `TorusGeometry(radius, tube, sides, segments)`, in the XY plane.
pub fn torus(radius: f32, tube: f32, sides: u32, segments: u32) -> Mesh {
    Mesh::torus(radius, tube, sides, segments)
}

/// three.js `OctahedronGeometry(1)`: flat faces.
pub fn octahedron() -> Mesh {
    let mut m = Mesh::default();
    for (x, y, z) in [(1, 1, 1), (1, 1, -1), (1, -1, 1), (1, -1, -1), (-1, 1, 1), (-1, 1, -1), (-1, -1, 1), (-1, -1, -1)] {
        let n = vec3(x as f32, y as f32, z as f32);
        let [a, b, c] = [Vec3::X * n.x, Vec3::Y * n.y, Vec3::Z * n.z].map(|p| m.vertex(p, n.normalize()));
        m.indices.extend(if x * y * z > 0 { [a, b, c] } else { [a, c, b] });
    }
    m
}

/// js/orchard.js `gardenForms.bloom`.
fn bloom() -> Mesh {
    let mut m = Mesh::default();
    let mut point = |p: Vec3, c: Vec3| {
        let i = m.vertex(p, Vec3::Y);
        m.vertices[i as usize].color = pack_shade(c, 1.0);
    };
    point(vec3(0.0, 0.38, 0.0), vec3(1.0, 0.64, 0.16));
    for i in 0..20 {
        let r = if i % 4 == 0 { 0.48 } else if i % 2 == 1 { 0.86 } else { 1.0 };
        let (x, z) = (i as f32 * PI / 10.0).sin_cos();
        point(vec3(0.32 * x, 0.19, 0.32 * z), vec3(0.72, 0.43, 0.18));
        point(vec3(r * x, r * 0.64 - 0.15, r * z), vec3(1.0, 0.98, 0.93));
    }
    for i in 0..20 {
        let (j, k) = (1 + i * 2, 1 + (i + 1) % 20 * 2);
        m.indices.extend([0, j, k, j, j + 1, k, k, j + 1, k + 1]);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forms_face_outward() {
        use Form::*;
        for f in [Stem, Tuft, Ball, Pearl, Cap, Post, Brick, Gem] {
            let m = f.mesh();
            for t in m.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| m.vertices[t[i] as usize]);
                let n = (b.pos - a.pos).cross(c.pos - a.pos);
                assert!(n.len() < 1e-6 || n.dot(a.pos + b.pos + c.pos) > 0.0, "{f:?} has an inside-out triangle");
                assert!(n.len() < 1e-6 || a.normal[0] as f32 * n.x + a.normal[1] as f32 * n.y + a.normal[2] as f32 * n.z > 0.0, "{f:?}");
            }
        }
    }
    #[test]
    fn ornaments_merge_by_look() {
        let mut o = Ornaments::new(48.0);
        o.lantern(vec3(1.0, 2.0, 3.0), 1.0);
        o.add(Bloom, 0xffcd62, vec3(-1.0, 0.0, 3.0), Vec3::ONE, Vec3::ZERO, false);
        use Form::Bloom;
        assert_eq!((o.toon.meshes().count(), o.lit.meshes().count(), o.lights.len()), (1, 2, 1));
    }
}

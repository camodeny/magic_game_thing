//! The training garden round the spawn point, and the pattern for the other areas: the inlaid compass underfoot, a golden
//! meadow, bellflowers and glowing mushrooms, the stone path to the wishing tree, the broken path and rail fence on the
//! brow of the hill, painted cottages, the lantern house, and the gates of the four causeways.
//!
//! All of it stands still, so all of it is merged: decorations into `b.common`, the rest into a mesh for each look. The
//! meadow bends in the vertex shader.
//!
//! From js/vegetation.js, js/orchard.js `gardenCottage`, js/glades.js (gates) and js/solids.js (the lantern house).

use super::*;
use crate::shared::{Dice, Ground};
use std::f32::consts::{FRAC_PI_2, TAU};

/// js/orchard.js: x, z and scale of the cottages.
pub const COTTAGES: [(f32, f32, f32); 6] =
    [(-6.4, -17.0, 0.8), (-9.1, -18.9, 1.27), (12.12, -18.1, 0.85), (-13.0, 4.0, 1.12), (4.0, 14.0, 1.4), (-3.0, 16.0, 0.89)];

/// Where a cottage stands: on the ground, turned a little towards the common.
pub fn cottage(x: f32, z: f32, s: f32) -> Transform {
    Transform::new(on_ground(x, z), Quat::rot_y((-x).atan2(-z) * 0.7)).scaled(Vec3::splat(s))
}

/// Tops of the chimneys, for smoke (js/orchard.js `chimneys`).
pub fn chimneys() -> Vec<Vec3> {
    COTTAGES.iter().map(|&(x, z, s)| cottage(x, z, s).point(CHIMNEY)).collect()
}
/// The chimney of the Cottage model, in its own space.
pub const CHIMNEY: Vec3 = vec3(-0.73, 2.98, -0.23);

pub fn spawn(b: &mut Build) {
    stone_path(&mut b.common);
    flowers(&mut b.common);
    mushrooms(&mut b.common);
    brow(&mut b.common);
    compass(b);
    meadow(b);
    buildings(b);
    lantern_house(b);
}

/// A trail of warm stones winding towards the door in the wishing tree.
fn stone_path(o: &mut Ornaments) {
    let mut dice = Dice::new(1);
    for i in 0..27 {
        let n = i as f32;
        let z = -3.3 - n * 0.66;
        let x = path_x(z) + (n * 4.0).sin() * 0.32;
        let size = vec3(dice.range(0.58, 0.83), 0.122, dice.range(0.31, 0.43));
        let tint = if i % 2 == 1 { 0x887b66 } else { 0xa4927c };
        o.add(Form::Ball, tint, on_ground(x, z) - Vec3::Y * 0.07, size, vec3(0.0, n.cos() * 0.32, 0.0), false);
    }
}

/// Flowers and mushrooms keep off the causeways, the puzzle lane and the stone path.
fn on_a_path(x: f32, z: f32) -> bool {
    on_garden_path(x, z) || (x > 6.7 && x < 16.5 && z.abs() < 2.0) || (z < 0.0 && (x - path_x(z)).abs() < 1.1)
}

/// Bellflowers, four to a cluster.
fn flowers(o: &mut Ornaments) {
    let mut dice = Dice::new(2);
    for i in 0..560 {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let r = dice.range(3.2, 22.0);
        let (x, z) = (cos * r, sin * r);
        if on_a_path(x, z) {
            continue;
        }
        let tint = [0xffcd62, 0xef552f, 0xfffbee, 0xa694ed, 0xffeac4][i % 5];
        for _ in 0..4 {
            let foot = on_ground(x + dice.range(-0.42, 0.42), z + dice.range(-0.42, 0.42));
            let h = dice.range(0.24, 0.53);
            o.add(Form::Stem, 0x627532, foot + Vec3::Y * (h * 0.5), vec3(0.009, h, 0.009), Vec3::ZERO, false);
            o.add(Form::Bloom, tint, foot + Vec3::Y * h, vec3(0.078, 0.061, 0.078), vec3(0.69, 0.0, dice.range(-0.6, 0.6)), true);
        }
    }
}

/// Glowing mushrooms, three to a cluster, one of them with a halo.
fn mushrooms(o: &mut Ornaments) {
    let mut dice = Dice::new(3);
    for i in 0..55 {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let r = dice.range(5.0, 21.0);
        let (x, z) = (r * cos, r * sin);
        if on_a_path(x, z) {
            continue;
        }
        for j in 0..3 {
            let foot = on_ground(x + dice.range(-0.39, 0.39), z + dice.range(-0.39, 0.39));
            let s = dice.range(0.35, 1.1);
            let tint = if i % 2 == 1 { 0xd26437 } else { 0xd3ab70 };
            o.add(Form::Post, 0xffdbb7, foot + Vec3::Y * (s * 0.23), vec3(0.069, 0.46, 0.069) * s, Vec3::ZERO, false);
            o.add(Form::Ball, tint, foot + Vec3::Y * (s * 0.43), vec3(0.148, 0.091, 0.148) * s, vec3(0.0, 0.0, 0.12), true);
            if j == 0 {
                o.lights.push(foot + Vec3::Y * (s * 0.4));
            }
        }
    }
}

/// The path over the brow of the hill.
fn brow_x(z: f32) -> f32 {
    11.8 + 0.51 * z.cos()
}

/// Broken sandstone and a split-rail fence.
fn brow(o: &mut Ornaments) {
    for i in 0..11 {
        let z = -10.9 - i as f32 * 0.55;
        let tint = if i % 2 == 1 { 0x827969 } else { 0x93826a };
        let turn = vec3(0.045, i as f32 * 0.35, -0.02);
        o.add(Form::Pearl, tint, on_ground(brow_x(z), z) - Vec3::Y * 0.09, vec3(0.54, 0.16, 0.36), turn, false);
    }
    for i in 0..6 {
        let n = i as f32;
        let foot = on_ground(13.45 + n * 0.86, -18.35 + n * 0.56);
        o.add(Form::Brick, 0x745139, foot + Vec3::Y * 0.32, vec3(0.112, 0.82, 0.116), vec3(0.0, -0.58, 0.06 * n.cos()), false);
        if i == 0 {
            continue;
        }
        let last = height(foot.x - 0.86, foot.z - 0.56);
        let turn = vec3(0.0, -0.58, (foot.y - last).atan());
        for h in [0.24, 0.54] {
            let at = vec3(foot.x - 0.43, (foot.y + last) * 0.5 + h, foot.z - 0.28);
            o.add(Form::Brick, 0x906342, at, vec3(1.12, 0.09, 0.078), turn, false);
        }
    }
}

/// The inlaid floor at the spawn point: a painted disc just above the ground.
fn compass(b: &mut Build) {
    let mut disc = Mesh::default();
    let mut point = |x: f32, z: f32| {
        disc.uv.push([x * 0.5 + 0.5, z * 0.5 + 0.5]);
        disc.vertex(vec3(x * 2.9, 0.009, z * 2.9), Vec3::Y);
    };
    point(0.0, 0.0);
    for i in 0..=96 {
        let (sin, cos) = (i as f32 / 96.0 * TAU).sin_cos();
        point(cos, -sin);
    }
    disc.indices.extend((1..=96).flat_map(|i| [0, i, i + 1]));
    let paint = b.picture("compass.png");
    let look = b.look(Look::unlit().texture(paint));
    b.still(&disc, look, Casts::No);
}

/// js/vegetation.js `meadow.geo`: a card with nine curved blades painted on it, rooted at its bottom edge. It has a row of
/// corners half way up, so that it bends.
pub fn clump() -> Mesh {
    let mut m = Mesh::default();
    for (y, up) in [(0.0, 0.0), (0.5, 0.19), (1.0, 0.38)] {
        for x in [0.0, 1.0] {
            m.vertex(vec3((x - 0.5) * 0.61, up, 0.0), Vec3::Z);
            m.uv.push([x, 1.0 - y]);
        }
    }
    m.indices.extend([0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4]);
    m
}

/// 27,000 clumps of grass, the number three.js drew on the headset, from gold to green in drifts.
fn meadow(b: &mut Build) {
    let (gold, green) = (hex(0xffdc67), hex(0x77aa45));
    let (clump, mut dice) = (clump(), Dice::new(4));
    // Four squares that meet at the spawn point.
    let mut grass = Scenery::new(24.0);
    for i in 0..27_000 {
        // An f32 would be a handspan off by the last of them.
        let angle = i as f64 * 2.4;
        let r = dice.range(2.8, 23.0);
        let (x, z) = (angle.sin() as f32 * r, angle.cos() as f32 * r);
        let k = 0.5 + 0.25 * (z * 0.7 + x * 0.93).cos() + 0.25 * (x * 0.63 - z * 0.4).sin();
        let lane = (x > 6.9 && x < 16.3 && z.abs() < 1.62) || on_garden_path(x, z);
        let bare = lane || ((x - brow_x(z)).abs() < 0.53 && z < -10.0 && z > -18.0);
        let trodden = z < 0.0 && (x - path_x(z)).abs() < 0.85;
        let size = if bare { 0.0 } else { dice.range(0.46, 1.28) * if trodden { 0.16 } else { 1.0 } };
        let tint = gold.lerp(green, k) * dice.range(0.55, 1.0);
        if bare {
            continue;
        }
        let at = Transform::new(on_ground(x, z) - Vec3::Y * 0.03, Quat::rot_y((angle * 3.7 % std::f64::consts::TAU) as f32)).scaled(Vec3::splat(size));
        grass.plant(&clump, &at, tint, Flex::Height(1.0), 0.0);
    }
    grass.spawn(b.engine, Painted::new(MeshId::NONE, b.looks.meadow));
}

/// The cottages and the causeway gates: models with their light painted in. Only the cottages cast shadows.
fn buildings(b: &mut Build) {
    let mut cottages = Mesh::default();
    for (x, z, s) in COTTAGES {
        let at = cottage(x, z, s);
        cottages.merge(b.model("Cottage"), &at, Vec3::ONE);
        b.common.lights.extend([-0.899, 0.899].map(|x| at.point(vec3(x, 0.93, 1.12))));
        b.sky_blockers.push((at.point(vec3(0.0, 1.2, 0.0)), 2.2 * s));
    }
    b.still(&cottages, b.looks.unlit, Casts::Yes);

    let mut gates = Mesh::default();
    for g in glades() {
        for back in [14.0, 26.0] {
            let at = Transform::new(on_ground(g.centre.x - g.dir.x * back, g.centre.y - g.dir.y * back), Quat::rot_y(-g.angle));
            gates.merge(b.model("Threshold"), &at, Vec3::ONE);
            // Two posts and a lintel of 6.7 m.
            for (x, y, r) in [(-2.1, 1.5, 0.6), (2.1, 1.5, 0.6), (-2.4, 3.9, 0.9), (-0.8, 3.9, 0.9), (0.8, 3.9, 0.9), (2.4, 3.9, 0.9)] {
                b.sky_blockers.push((at.point(vec3(x, y, 0.0)), r));
            }
        }
    }
    b.still(&gates, b.looks.unlit, Casts::No);
}

/// js/solids.js: a 3 m cube with a painted front on all four sides. You can climb onto its roof.
fn lantern_house(b: &mut Build) {
    let centre = vec3(LEDGE.x, 1.5, LEDGE.y);
    let mut walls = Mesh::default();
    for k in 0..4 {
        let rot = Quat::rot_y(k as f32 * FRAC_PI_2);
        walls.merge(&Mesh::plane(3.0, 3.0), &Transform::new(rot * Vec3::Z * 1.5, rot), Vec3::ONE);
    }
    let paint = b.picture("facade.png");
    let look = b.look(Look::unlit().texture(paint));
    let walls = Painted::new(b.engine.render.add_painted(&walls), look).casts(Casts::No);
    let house = b.engine.world.spawn((Transform::at(centre), walls, Ground));
    b.engine.attach_body(house, &Body::fixed(Shape::cuboid(Vec3::splat(3.0))).friction(0.8));
    b.sky_blockers.push((centre, 2.1));

    // The roof and its cornice are ornaments. Their shadow, and the walls', is that of two plain boxes.
    let mut shade = Mesh::default();
    for (up, size) in [(1.38, vec3(3.24, 0.22, 3.24)), (0.0, Vec3::splat(3.0))] {
        shade.merge(Form::Brick.mesh(), &Transform::at(centre + Vec3::Y * up).scaled(size), Vec3::ONE);
    }
    b.common.add(Form::Brick, 0x864430, centre + Vec3::Y * 1.38, vec3(3.24, 0.22, 3.24), Vec3::ZERO, false);
    b.common.add(Form::Brick, 0x864430, centre + Vec3::Y * 1.495, vec3(3.0, 0.01, 3.0), Vec3::ZERO, false);
    b.still(&shade, b.looks.unlit, Casts::Only);
}

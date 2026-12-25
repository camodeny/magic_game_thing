//! Lantern hares, falling petals, pollen, and the flash where a spell lands (js/spirits.js).
//!
//! Hares breathe in the vertex shader, so a hare that sits costs the CPU nothing. The sun sees a stand-in that holds its
//! breath: the shadow map is only drawn again while hares leap towards a spell. (What the breath would do to a hare's
//! shadow is less than the width of a texel, and its slow turning at most two.)
//!
//! Petals, pollen and the flash are one swarm. js/render.js flashes a point light; painted looks have none, so here it
//! is a soft light in the air.

use super::*;
use crate::shared::Dice;
use crate::spell::verb_rgb;
use std::f32::consts::{PI, TAU};

/// js/spirits.js: x, z, scale and facing of the hares in the training garden.
const GARDEN_HARES: [(f32, f32, f32, f32); 4] =
    [(-1.39, -3.21, 0.81, 1.0), (2.76, -4.55, 0.65, -0.7), (1.03, -13.43, 0.97, -1.2), (15.32, -13.88, 0.94, -1.92)];
/// As many petals as three.js drew on a headset.
const PETALS: usize = 86;
const POLLEN: usize = 170;
/// js/render.js `flash`.
const FLASH_SECONDS: f32 = 0.4;

/// The hare in each outer garden, by its causeway (js/glades.js `meadowHare`).
/// To be `glades::hare_homes()`, once that is there.
fn glade_hares() -> Vec<(f32, f32, f32, f32)> {
    glades().iter().map(|g| (g.centre.x + g.dir.y * 1.47 - g.dir.x * 6.0, g.centre.y - g.dir.x * 1.47 - g.dir.y * 6.0, 1.0, -g.angle)).collect()
}

pub struct Spirits {
    /// Each hare's home, and what moves when it leaps: itself and its shadow.
    hares: Vec<(Vec3, [Entity; 2])>,
    leaping: bool,
    motes: LookId,
    /// When the last spell landed, and where.
    flash: (f64, Vec3, Vec3),
}

pub fn spawn(b: &mut Build) -> Spirits {
    let hare = b.model("Hare").clone();
    let hare = b.engine.render.add_painted(&hare);
    let breathing = b.look(Look::custom(&["shaders/spirits_hare.glsl"]));
    let homes = GARDEN_HARES.into_iter().chain(glade_hares()).enumerate();
    let hares = homes.map(|(i, (x, z, s, facing))| {
        let home = on_ground(x, z);
        let near = b.group(home, 28.0);
        let at = Transform::new(home, Quat::rot_y(facing)).scaled(Vec3::splat(s));
        let body = Painted { extra: i as f32, ..Painted::new(hare, breathing).group(near) };
        let shadow = Painted::new(hare, b.looks.unlit).casts(Casts::Only).group(near);
        (home, [body, shadow].map(|p| b.engine.world.spawn((at, p))))
    });
    let hares = hares.collect();

    let mut dice = Dice::new(21);
    let seeds: Vec<[f32; 4]> =
        (0..PETALS).map(|_| [dice.range(-15.0, 15.0), dice.range(0.0, 10.0), dice.range(-23.0, 8.0), dice.range(0.3, 1.1)]).collect();
    let copy = |seed: usize, kind: f32, i: usize, tint: u32| SwarmCopy::new(seeds[seed], [kind, i as f32, 0.0, 0.0]).tint(hex(tint));
    let mut copies: Vec<SwarmCopy> = (0..PETALS).map(|i| copy(i, 0.0, i, [0xffcc58, 0xffea96, 0xffefe1][i % 3])).collect();
    copies.extend((0..POLLEN).map(|i| copy(i % PETALS, 1.0, i, 0xffde77)));
    copies.push(copy(0, 2.0, 0, 0xffffff));
    let mut hexagon = Mesh { bounds: Mesh::EVERYWHERE, ..Default::default() };
    for i in 0..6 {
        let (y, x) = (i as f32 / 6.0 * TAU).sin_cos();
        hexagon.vertex(vec3(x, y, 0.0), Vec3::Z);
    }
    hexagon.indices.extend((1..5).flat_map(|i| [0, i, i + 1]));
    let shape = Look::custom(&["shaders/spirits_motes.glsl"]).blend(Blend::Premultiplied).double_sided().uniforms(&[[0.0; 4]; 5]);
    let motes = b.look(shape);
    let swarm = b.engine.render.add_swarm(&hexagon, &copies);
    b.engine.world.spawn((Transform::default(), Painted::new(swarm, motes)));
    Spirits { hares, leaping: false, motes, flash: (f64::NEG_INFINITY, Vec3::ZERO, Vec3::ZERO) }
}

/// How far a hare goes from home towards a spell, as a share of the way.
fn leap(distance: f32, energy: f32) -> f32 {
    (3.0 / distance.max(0.1)).min(0.72) * (PI * energy).sin().max(0.0)
}

impl Area for Spirits {
    fn update(&mut self, now: &mut Now) {
        let engine = &mut *now.engine;
        let wish = now.shared.wake.point;
        let energy = now.shared.wake.energy(engine.time);
        if energy > 0.0 || self.leaping {
            self.leaping = energy > 0.0;
            for (home, parts) in &self.hares {
                let k = leap(home.distance(wish), energy);
                for e in parts {
                    if let Some(t) = engine.world.get_mut::<Transform>(*e) {
                        t.pos = home.lerp(wish, k) + Vec3::Y * (k * 0.92);
                    }
                }
            }
        }

        if let Some(c) = now.shared.released.last() {
            let [r, g, b] = verb_rgb(c.steps.last().map_or("Reveal", |s| s.verb));
            self.flash = (engine.time, c.aim.point + Vec3::Y * 0.5, vec3(r, g, b));
        }
        let (at, place, color) = self.flash;
        let flash = (1.0 - (engine.time - at) as f32 / FLASH_SECONDS).max(0.0);
        let four = |v: Vec3, w: f32| [v.x, v.y, v.z, w];
        let (head, feet) = (engine.input.head.pos, engine.input.rig.pos);
        let numbers = [four(head, 0.0), four(feet, 0.0), four(wish, energy), four(place, 1.1), four(color, flash * 0.5)];
        for (i, v) in numbers.into_iter().enumerate() {
            engine.render.set_uniform(self.motes, i, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hares_leap_and_come_home() {
        assert!(leap(5.0, 1.0) < 1e-6 && leap(5.0, 0.0) == 0.0, "from home, and back to it");
        assert!((leap(5.0, 0.5) - 0.6).abs() < 1e-6 && (leap(1.0, 0.5) - 0.72).abs() < 1e-6, "never all the way");
    }
    #[test]
    fn glade_hares_sit_by_their_causeways() {
        for ((x, z, ..), g) in glade_hares().into_iter().zip(glades()) {
            let (dx, dz) = (x - g.centre.x, z - g.centre.y);
            assert!((dx * g.dir.x + dz * g.dir.y + 6.0).abs() < 1e-4, "six metres before the middle");
            assert!(((dx * g.dir.y - dz * g.dir.x).abs() - 1.47).abs() < 1e-4, "and beside the path");
        }
    }
}

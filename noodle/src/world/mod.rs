//! The Painted Wilds: the garden world, ported from the three.js prototype (js/*.js at the root of this repo).
//! One file for each area.

use crate::shared::Shared;
use noodle::prelude::*;

pub mod terrain;
pub use terrain::{garden_height, height, smooth};

/// A spot on the map: x, and z as `y`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}
pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}
impl std::ops::Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        v2(self.x * k, self.y * k)
    }
}

/// Where the player starts: the middle of the compass floor, facing -Z (the wishing tree).
pub const SPAWN: Vec3 = Vec3::ZERO;
/// The lantern house the chest sits on (a 3 m box you can climb onto).
pub const LEDGE: V2 = v2(-6.5, -9.5);
/// Practice-yard prop spots (x, z), shared with the meadow so grass keeps clear of them.
pub const DUMMY_SPOTS: [V2; 4] = [v2(-2.0, -5.0), v2(0.0, -6.5), v2(2.2, -5.0), v2(-4.5, -7.0)];
pub const CRATE_SPOTS: [V2; 5] =
    [v2(-3.5, -3.0), v2(-4.4, -3.6), v2(-3.2, -4.1), v2(4.0, -2.5), v2(4.8, -3.3)];
pub const BARREL_SPOTS: [V2; 2] = [v2(3.3, -4.6), v2(-1.0, -8.5)];

/// One of the four outer gardens (js/terrain.js `glades`). Its causeway runs from the common along (dx, dz).
#[derive(Clone, Copy, Debug)]
pub struct Glade {
    pub name: &'static str,
    pub angle: f32,
    pub dir: V2,
    pub centre: V2,
    pub tint: u32,
}

pub const GLADE_ANGLES: [f32; 4] = [-0.16, 1.99, std::f32::consts::PI, 4.79];
pub const GLADE_NAMES: [&str; 4] = ["Starfall Court", "Bellwood", "Buttoncap Village", "Lotus Spring"];
pub const GLADE_TINTS: [u32; 4] = [0xb4acff, 0xffd579, 0xff91b4, 0x70ffdd];

pub fn glades() -> [Glade; 4] {
    std::array::from_fn(|i| {
        let a = GLADE_ANGLES[i];
        let dir = v2(a.sin(), -a.cos());
        Glade { name: GLADE_NAMES[i], angle: a, dir, centre: dir * 46.0, tint: GLADE_TINTS[i] }
    })
}

/// Windseed Ridge trailhead (js/terrain.js `ridgeX`, `ridgeZ`).
pub const RIDGE: V2 = v2(39.0, -29.0);

/// js/vegetation.js `pathX`: the warm stone trail from the common to the wishing tree's door.
pub fn path_x(z: f32) -> f32 {
    4.28 * smooth(7.0, 21.0, -z) + (z * 0.69).sin() * 0.53
}

/// js/vegetation.js `onGardenPath`: on one of the four causeways.
pub fn on_garden_path(x: f32, z: f32) -> bool {
    glades().iter().any(|g| x * g.dir.x + z * g.dir.y > 9.0 && (x * g.dir.y - z * g.dir.x).abs() < 0.86)
}

pub struct Garden;

impl Garden {
    /// Before any file has arrived: ask for them, and make what needs none.
    pub fn new(engine: &mut Engine) -> Garden {
        let ground = Shape::heights(terrain::samples(), 2 * terrain::HALF as usize + 1, 1.0);
        let land = engine.world.spawn((Transform::default(), crate::shared::Ground));
        engine.attach_body(land, &Body::fixed(ground).friction(0.7));
        engine.input.rig.pos = SPAWN;
        engine.player.on_foot = true;
        Garden
    }
    /// Every frame, after the magic.
    pub fn update(&mut self, _engine: &mut Engine, _shared: &mut Shared) {}
}

/// Is something of the garden in the way of this ray to the sky? (Trees and islands have no bodies.)
pub fn sky_blocked(_from: Vec3, _dir: Vec3) -> bool {
    false
}

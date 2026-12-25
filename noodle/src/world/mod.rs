//! The Painted Wilds: the garden world, ported from the three.js prototype (js/*.js at the root of this repo).
//!
//! | File | What | three.js |
//! |---|---|---|
//! | `terrain.rs` | the walking surface: heights, ground mesh, body | js/terrain.js |
//! | `sky.rs` | sun, shade, haze, shadows, painted dome | js/render.js, sky.js, atmosphere.js |
//! | `ornament.rs` | the small shapes everything is decorated with, and the merging of them | js/orchard.js `ornament` |
//! | `garden.rs` | **read this first**: the training garden round the spawn point | js/vegetation.js, orchard.js, glades.js |
//! | `props.rs` | things to push and throw, runestones, reset | js/bodies.js, config.js |
//! | `orchard.rs` | wishing trees, blossom, lantern strands, tree-house door | js/orchard.js |
//! | `glades.rs` | the four outer gardens and their causeways, chimney smoke | js/glades.js |
//! | `wonder.rs` | floating gardens, koi, moths, walking blossoms | js/wonder.js |
//! | `spirits.rs` | lantern hares, petals, pollen, spell flash | js/spirits.js |
//! | `tide.rs` | the Moon Tide | js/tide.js |
//! | `ridge.rs` | Windseed Ridge | js/ridge.js |
//! | `yard.rs` | murals, lectern, the Lodestone Run | js/spellbook.js, puzzles.js |
//!
//! # Writing an area
//!
//! An area is one file with a `pub fn spawn(b: &mut Build)`, called once, when `models/garden.glb` is here. If it has
//! something to do each frame, it returns a struct that implements [`Area`]; nothing in this file has to change.
//!
//! ```ignore
//! pub fn spawn(b: &mut Build) -> Koi {
//!     let near = b.group(centre, 32.0);                                 // hidden beyond 32 m of here
//!     let mut dice = Dice::new(7);                                      // the same garden every time
//!     b.common.add(Form::Post, 0x8c4a31, at, size, turn, false);        // a decoration near the common
//!     b.common.lantern(at, 0.9);                                        // with its glow
//!     b.sky_blockers.push((at, 2.0));                                   // hides the open sky from a Reveal spell
//!     let look = b.look(Look::custom(&["shaders/koi.glsl"]));           // one look for each kind of surface
//!     ...
//!     Koi { near, .. }
//! }
//! impl Area for Koi {
//!     fn update(&mut self, now: &mut Now) { .. }                        // now.engine, now.shared (news), now.sky
//! }
//! ```
//!
//! - **Never moves?** Merge it. Decorations go into [`Build::common`] if you can see them from the common, or into an
//!   [`Ornaments`] of your own if they are hidden with a group. Both take whole models too: `o.lit.add(&mesh, ..)`
//!   for baked colours, `o.toon.add(..)` for lit ones. Neither casts a shadow; what does needs a `Scenery` of its own.
//! - **Equal surfaces share a look.** [`Looks`] has the ones that more than one area uses. Things with one mesh and one
//!   look are one draw whatever their `tint`, so give a repeated moving thing one mesh.
//! - **Moves by itself?** In a shader: a swarm if it is many copies, `Look::custom` and `Mesh::data` otherwise. `now()`
//!   in GLSL is `render.clock()` in Rust. Nothing in `update` for each blade, petal or mote.
//! - **Far away?** [`Build::group`]. It costs nothing while hidden, and needs no code in `update`.
//! - **Shadows** are drawn again whenever something that casts one moves, so a thing that breathes or sways and casts
//!   costs a shadow pass each frame. The map covers 24 m around the player: groups further than that need no thought.
//! - **Colours** are three.js's: `hex(0xffc663)` as it stands, multiplied and mixed as it did, no gamma anywhere.
//!   three.js's `rand(a, b)` is `dice.range(a, b)`; roll it in the same order and `tools/compare.mjs` can
//!   make the prototype roll the same dice (its `DICE` table), so that both pictures show the same grass.
//!   JavaScript counts in f64: use it for angles like `i * 2.4` once `i` is in the thousands.
//! - **three.js to Noodle**: a texture's (0, 0) is top left, so `v` is `1 - v`. `Euler(x, y, z, "YXZ")` is [`turn`].
//!   `castShadow` is on for solid looks: say `.casts(Casts::No)` where three.js didn't.
//! - Look at it: `node tools/compare.mjs --only <your poses>` puts both games side by side.

use crate::shared::Shared;
use noodle::prelude::*;
use std::sync::OnceLock;

pub mod garden;
pub mod glades;
pub mod orchard;
pub mod ornament;
pub mod props;
pub mod ridge;
pub mod sky;
pub mod spirits;
pub mod terrain;
pub mod tide;
pub mod wonder;
pub mod yard;
pub use ornament::{Form, Ornaments, turn};
pub use sky::Sky;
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

/// A point on the ground.
pub fn on_ground(x: f32, z: f32) -> Vec3 {
    vec3(x, height(x, z), z)
}

/// Looks that more than one area uses, so that their pieces can be merged or drawn together.
#[derive(Clone, Copy)]
pub struct Looks {
    /// js/orchard.js `toon(0xffffff, 0.025)`: lit decorations.
    pub toon: LookId,
    /// js/render.js `toon(0xffffff)`, with its usual rim: lit things that aren't ornaments.
    pub enamel: LookId,
    /// js/render.js `basic(0xffffff, { vertexColors })`: models with their light painted in. Solid, so it casts shadows.
    pub unlit: LookId,
    /// The same seen from both sides: petals, wings, glowing decorations.
    pub unlit_double: LookId,
    /// js/vegetation.js `meadow.mat`: [`garden::clump`]s of grass, swaying.
    pub meadow: LookId,
}

/// Everything an area's `spawn` needs.
pub struct Build<'a> {
    pub engine: &'a mut Engine,
    pub looks: Looks,
    /// Decorations in sight of the common, from every area: merged together once all have been spawned.
    pub common: Ornaments,
    /// What hides the open sky from a spell, as balls: centre and radius.
    pub sky_blockers: Vec<(Vec3, f32)>,
    models: Models,
}

impl Build<'_> {
    /// A model of `garden.glb`: Casket, Cottage, Guardian, Hare, Lotus or Threshold.
    pub fn model(&self, name: &str) -> &Mesh {
        self.models.get(name).unwrap_or_else(|| panic!("garden.glb has no {name}"))
    }
    /// `textures/<name>`, not repeated. The same picture twice is loaded once.
    pub fn picture(&mut self, name: &str) -> TextureId {
        self.engine.render.load_texture(&format!("textures/{name}"), Wrap::Clamp)
    }
    pub fn look(&mut self, look: Look) -> LookId {
        self.engine.render.add_look(look)
    }
    /// Things that are only drawn within `range` metres of a spot.
    pub fn group(&mut self, centre: Vec3, range: f32) -> GroupId {
        self.engine.render.add_group(Group { shown: true, near: Some((centre, range)) })
    }
    /// Spawn a mesh that stands still, its vertices already in the world.
    pub fn still(&mut self, mesh: &Mesh, look: LookId, casts: Casts) -> Entity {
        let mesh = self.engine.render.add_painted(mesh);
        self.engine.world.spawn((Transform::default(), Painted::new(mesh, look).casts(casts)))
    }
}

/// What an area sees each frame, after the magic has run and before physics.
pub struct Now<'a> {
    pub engine: &'a mut Engine,
    pub shared: &'a mut Shared,
    pub sky: &'a mut Sky,
}

/// A part of the garden that does something each frame.
pub trait Area {
    /// Before the magic runs, for those who want to know what it changes.
    fn before_magic(&mut self, _: &Engine) {}
    fn update(&mut self, now: &mut Now);
}
/// What `spawn` returns in an area that doesn't.
impl Area for () {
    fn update(&mut self, _: &mut Now) {}
}

const MODELS: &str = "models/garden.glb";

pub struct Garden {
    looks: Looks,
    sky: Sky,
    /// Empty until the models are here.
    areas: Vec<Box<dyn Area>>,
}

impl Garden {
    /// Before any file has arrived: ask for them, and make what needs none.
    pub fn new(engine: &mut Engine) -> Garden {
        engine.assets.load(MODELS);
        let clump = engine.render.load_texture("textures/meadow_clump.png", Wrap::Clamp);
        let looks = Looks {
            toon: engine.render.add_look(Look::toon(0.025)),
            enamel: engine.render.add_look(Look::toon(0.32)),
            unlit: engine.render.add_look(Look::unlit()),
            unlit_double: engine.render.add_look(Look::unlit().double_sided()),
            meadow: engine.render.add_look(Look::unlit().texture(clump).cutout(0.38).swaying(Sway::MEADOW)),
        };
        terrain::spawn(engine);
        engine.input.rig.pos = SPAWN;
        engine.player.on_foot = true;
        Garden { looks, sky: Sky::new(engine), areas: vec![] }
    }

    /// Every frame, before the magic.
    pub fn before_magic(&mut self, engine: &Engine) {
        self.areas.iter_mut().for_each(|a| a.before_magic(engine));
    }

    /// Every frame, after the magic.
    pub fn update(&mut self, engine: &mut Engine, shared: &mut Shared) {
        // tools/compare.mjs holds the player's feet at a spot on the map.
        // (From 2 on, `hold` is also a moment of the Moon Tide: see tide.rs.)
        let [hold, x, z, up] = engine.knobs;
        if hold >= 1.0 {
            engine.player.on_foot = false;
            engine.input.rig = Transform::at(on_ground(x, z) + Vec3::Y * up);
        }
        if self.areas.is_empty() {
            let Some(file) = engine.assets.get(MODELS) else { return };
            // Written without converting to linear light, and three.js r128 showed them as they were.
            match Models::read(file, Colors::Screen) {
                Ok(models) => self.build(engine, models),
                Err(e) => return error!("{MODELS}: {e}"),
            }
        }
        let mut now = Now { engine, shared, sky: &mut self.sky };
        self.areas.iter_mut().for_each(|a| a.update(&mut now));
    }

    fn build(&mut self, engine: &mut Engine, models: Models) {
        // Squares of 48 m that meet at the spawn point: half of them are behind you.
        let mut b = Build { engine, looks: self.looks, common: Ornaments::new(48.0), sky_blockers: vec![], models };
        self.areas = vec![
            Box::new(garden::spawn(&mut b)),
            Box::new(props::spawn(&mut b)),
            Box::new(orchard::spawn(&mut b)),
            Box::new(glades::spawn(&mut b)),
            Box::new(wonder::spawn(&mut b)),
            Box::new(spirits::spawn(&mut b)),
            Box::new(tide::spawn(&mut b)),
            Box::new(ridge::spawn(&mut b)),
            Box::new(yard::spawn(&mut b)),
        ];
        let Build { engine, common, sky_blockers, .. } = b;
        let lights = common.spawn(engine, &self.looks, None);
        // js/vegetation.js `lightCloud`, whose opacity js/spirits.js breathes.
        let halos: Vec<_> = lights.iter().map(|&at| Glow { at, size: 1.82, color: hex(0xff873a), opacity: 0.21 }).collect();
        let halos = engine.render.add_glows(&halos, &GlowLook { pulse: 0.03 / 0.21, pulse_speed: 2.0, ..Default::default() });
        engine.world.spawn((Transform::default(), halos));
        crate::event!("garden grown: {} lights, {} sky blockers", lights.len(), sky_blockers.len());
        let _ = SKY_BLOCKERS.set(sky_blockers);
    }
}

static SKY_BLOCKERS: OnceLock<Vec<(Vec3, f32)>> = OnceLock::new();

/// Is something of the garden in the way of this ray to the sky? (Trees and islands have no bodies.)
pub fn sky_blocked(from: Vec3, dir: Vec3) -> bool {
    SKY_BLOCKERS.get().is_some_and(|b| b.iter().any(|&(at, r)| meets(from, dir, at, r)))
}

/// Does this ray (`dir` of length 1) meet this ball?
fn meets(from: Vec3, dir: Vec3, at: Vec3, r: f32) -> bool {
    let to = at - from;
    let along = to.dot(dir);
    let miss = to.len2() - along * along;
    miss < r * r && along + (r * r - miss).sqrt() > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rays_meet_what_is_ahead() {
        let ball = vec3(0.0, 5.0, -5.0);
        let up = vec3(0.0, 1.0, -1.0).normalize();
        assert!(meets(Vec3::ZERO, up, ball, 1.0) && !meets(Vec3::ZERO, -up, ball, 1.0));
        assert!(!meets(Vec3::ZERO, Vec3::Y, ball, 1.0) && meets(ball, Vec3::Y, ball, 1.0));
    }
}

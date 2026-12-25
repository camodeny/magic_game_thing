//! What is carved on the runestones, the spellbook on its lectern, and the Lodestone Run (js/spellbook.js, puzzles.js).
//!
//! Everything that stands still is one draw, and what fades in and out another. Both take their pictures from
//! `textures/yard_atlas.png`: the murals' words, a white patch for what has none, and the tablet in all eight states.
//!
//! # The Lodestone Run
//!
//! An iron block too heavy to lift has to come to rest in the walled bay at the end of a lane. This game's spells know three
//! ways, and the tablet ticks off those you have found:
//! - **Gravity**: it was in an Attract field until a moment ago;
//! - **Bound together**: it is glued to something lighter, which you then moved;
//! - **Cut down to size**: it was shrunk.
//!
//! While it is heavy, it keeps an eighth of any push a spell gives it, unless a gravity well has it, and it can't be tethered
//! or possessed. Hands can't pick it up. Five seconds after it was seated it goes home for another try. If somebody shatters it,
//! a new one appears.

use super::props::{RUNESTONES, runestones};
use super::*;
use crate::event;
use crate::shared::{Dice, FIELD_RADIUS, Field, Ground, Home, Notice, Possessed, Prop, Tethered};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// js/puzzles.js `RUN`: the lane runs along +X at z = 0, between low curbs, into a bay with higher walls.
const LANE_FROM: f32 = 8.4;
const BAY_FROM: f32 = 12.6;
const BAY_TO: f32 = 14.8;
const HALF: f32 = 1.1;
const WALL: f32 = 0.4;
const LODESTONE_AT: Vec3 = vec3(9.2, 0.4, 0.0);
const POST: Vec3 = vec3(15.7, 0.8, 0.0);
/// Its mass, and the heaviest thing that spells have their full say over.
const HEAVY: f32 = 24.0;
const LIGHT: f32 = 3.0;
/// In the order of the atlas: bit i of `found` is way i.
const WAYS: [&str; 3] = ["Gravity", "Bound together", "Cut down to size"];

const ENAMEL: u32 = 0x315074;
const BRASS: u32 = 0xf6ae60;
const IRON: u32 = 0x48416a;
const RUNE: u32 = 0x83e4e7;
const STONE: u32 = 0x57456e;

/// Pixels along each side of the atlas, and the middle of its white patch.
const ATLAS: f32 = 2048.0;
const WHITE: [f32; 2] = [1792.0 / ATLAS, 300.0 / ATLAS];
/// Where the tablet is on it, for a set of ways found.
fn page(found: u8) -> [f32; 2] {
    [(found % 3) as f32 * 640.0, 600.0 + (found / 3) as f32 * 480.0]
}
/// Width over height of the spellbook's page (`BOOK` in text.rs).
const BOOK_ASPECT: f32 = 1024.0 / 1500.0;
/// How strongly the words on a mural show before anybody reveals them.
const HINT: f32 = 0.04;

// ---- what the magic is doing to it

/// All that the puzzle has to know about the spells on the lodestone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spells {
    /// An Attract field, a creation's or a prop's, reaches it.
    in_well: bool,
    /// It is tethered to a hand, or possessed.
    carried: bool,
}

/// What the magic is doing to the lodestone.
fn spells_on(engine: &mut Engine, lodestone: Entity) -> Spells {
    let at = engine.world.get::<Transform>(lodestone).map_or(Vec3::ZERO, |t| t.pos);
    let pulls = |(_, (f, t)): (Entity, (&Field, &Transform))| f.kind == "Attract" && t.pos.distance(at) < FIELD_RADIUS;
    let in_well = engine.world.query::<(&Field, &Transform)>().any(pulls);
    Spells { in_well, carried: engine.world.has::<Tethered>(lodestone) || engine.world.has::<Possessed>(lodestone) }
}

fn let_go(engine: &mut Engine, lodestone: Entity) {
    engine.world.remove::<Tethered>(lodestone);
    engine.world.remove::<Possessed>(lodestone);
}

// ---- building

/// What stands still in the yard, merged.
#[derive(Default)]
struct Solid {
    mesh: Mesh,
    /// Only what casts a shadow in three.js.
    shadow: Mesh,
}

#[derive(Clone, Copy)]
struct Paint {
    rim: f32,
    shadows: bool,
    /// A film over it that isn't lit.
    film: [f32; 4],
}
/// As js/render.js `shade` leaves things: shadows fall from it and on it.
const SHADED: Paint = Paint { rim: 0.32, shadows: true, film: [0.0; 4] };
const BARE: Paint = Paint { shadows: false, ..SHADED };

fn film(color: u32, alpha: f32) -> [f32; 4] {
    let c = hex(color);
    [c.x, c.y, c.z, alpha]
}

/// Overwrite a stream for the vertices from `first` on.
fn stream<const N: usize>(all: &mut Vec<[f32; N]>, first: usize, end: usize, value: [f32; N]) {
    all.resize(end, value);
    all[first..].fill(value);
}

impl Solid {
    fn add(&mut self, m: &Mesh, at: Transform, color: u32, paint: Paint) {
        let first = self.mesh.vertices.len();
        self.mesh.merge(m, &at, hex(color));
        let end = self.mesh.vertices.len();
        stream(&mut self.mesh.uv, first, end, WHITE);
        stream(&mut self.mesh.data[0], first, end, paint.film);
        stream(&mut self.mesh.data[1], first, end, [paint.rim, paint.shadows as u32 as f32, 0.0, 0.0]);
        if paint.shadows {
            self.shadow.merge(&Mesh { uv: vec![], ..m.clone() }, &at, Vec3::ONE);
        }
    }
    fn block(&mut self, size: Vec3, at: Transform, color: u32, paint: Paint) {
        self.add(&Mesh::unit_box(), at.scaled(size), color, paint);
    }
    /// The tablet's face, which can turn its page.
    fn tablet(&mut self, at: Transform) {
        let first = self.mesh.vertices.len();
        self.add(&Mesh::plane(1.2, 0.9), at, 0xffffff, Paint { film: film(0xffffff, 1.0), ..BARE });
        paste(&mut self.mesh.uv[first..], [0.0, 0.0, 640.0, 480.0]);
        self.mesh.data[1][first..].iter_mut().for_each(|d| d[2] = 1.0);
    }
}

/// Put a rectangle of the atlas (pixels: left, top, width, height) on a `Mesh::plane`.
fn paste(uv: &mut [[f32; 2]], [x, y, w, h]: [f32; 4]) {
    for (to, from) in uv.iter_mut().zip(Mesh::plane(1.0, 1.0).uv) {
        *to = [(x + from[0] * w) / ATLAS, (y + from[1] * h) / ATLAS];
    }
}

/// Half a cylinder with a radius of 1.2, 0.44 high, with ends but no wall along the cut.
fn half_cylinder() -> Mesh {
    let mut m = Mesh::default();
    let around = |i: u32| (-FRAC_PI_2 + i as f32 / 32.0 * PI).sin_cos();
    for y in [0.22, -0.22] {
        for i in 0..=32 {
            let (s, c) = around(i);
            m.vertex(vec3(1.2 * s, y, 1.2 * c), vec3(s, 0.0, c));
        }
    }
    m.indices.extend((0..32).flat_map(|i| [i, i + 33, i + 1, i + 33, i + 34, i + 1]));
    for y in [0.22, -0.22] {
        let up = Vec3::Y * f32::signum(y);
        let middle = m.vertex(Vec3::Y * y, up);
        for i in 0..=32 {
            let (s, c) = around(i);
            m.vertex(vec3(1.2 * s, y, 1.2 * c), up);
        }
        m.indices.extend((middle + 1..middle + 33).flat_map(|i| if y > 0.0 { [i, i + 1, middle] } else { [i + 1, i, middle] }));
    }
    m
}

/// js/spellbook.js `makeMural`. The slabs' bodies are `props`'.
fn murals(solid: &mut Solid, glass: &mut Mesh) {
    for (i, slab) in runestones().into_iter().enumerate() {
        let on = |x: f32, y: f32, z: f32| slab.compose(&Transform::xyz(x, y, z));
        solid.block(vec3(2.4, 2.8, 0.45), slab, STONE, Paint { rim: 0.09, ..SHADED });
        for (x, y, w, h) in [(-1.08, 0.0, 0.12, 2.65), (1.08, 0.0, 0.12, 2.65), (0.0, 1.25, 2.25, 0.13), (0.0, -1.25, 2.25, 0.13)] {
            solid.block(vec3(w, h, 0.08), on(x, y, 0.26), 0xab6875, Paint { rim: 0.1, ..BARE });
        }
        solid.add(&ornament::torus(0.2, 0.032, 6, 20), on(0.0, 0.97, 0.31), 0xb8ab86, Paint { rim: 0.12, ..BARE });
        let arch = Transform::new(Vec3::Y * 1.39, Quat::rot_x(-FRAC_PI_2)).scaled(vec3(1.0, 1.0, 0.62));
        solid.add(&half_cylinder(), slab.compose(&arch), STONE, Paint { rim: 0.09, ..BARE });
        let medallion = on(0.0, 0.97, 0.31).scaled(vec3(0.145 * 0.57, 0.145, 0.145));
        solid.add(&ornament::octahedron(), medallion, 0xffffff, Paint { film: film(0xffcc87, 1.0), ..BARE });
        pane(glass, &Mesh::plane(2.05, 2.4), &on(0.0, 0.0, 0.231), 0xffffff, i, Some([i as f32 * 512.0, 0.0, 512.0, 600.0]));
    }
    let lectern = Transform::xyz(BOOK_AT.x, 0.45, BOOK_AT.z);
    solid.add(&ornament::cylinder(0.08, 0.12, 0.9, 8, false), lectern, 0x7a5232, BARE);
}

/// Add something that fades with strength `fade`, plain or with a part of the atlas on it.
fn pane(glass: &mut Mesh, m: &Mesh, at: &Transform, color: u32, fade: usize, picture: Option<[f32; 4]>) {
    let first = glass.vertices.len();
    glass.merge(m, at, hex(color));
    let end = glass.vertices.len();
    stream(&mut glass.uv, first, end, WHITE);
    if let Some(rect) = picture {
        paste(&mut glass.uv[first..], rect);
    }
    stream(&mut glass.data[0], first, end, [fade as f32, 0.0, 0.0, 0.0]);
}

/// js/puzzles.js: curbs, bay, post and tablet.
fn run(b: &mut Build, solid: &mut Solid, glass: &mut Mesh) {
    let mut wall = |x0: f32, x1: f32, z0: f32, z1: f32, h: f32| {
        let (at, size) = (Transform::xyz((x0 + x1) / 2.0, h / 2.0, (z0 + z1) / 2.0), vec3(x1 - x0, h, z1 - z0));
        solid.block(size, at, ENAMEL, SHADED);
        solid.block(vec3(size.x + 0.01, 0.045, size.z + 0.01), at.compose(&Transform::xyz(0.0, h / 2.0 - 0.03, 0.0)), BRASS, Paint { rim: 0.13, ..SHADED });
        stand(b.engine, at, Shape::cuboid(size));
    };
    for (z0, z1) in [(-HALF - WALL, -HALF), (HALF, HALF + WALL)] {
        wall(LANE_FROM, BAY_FROM, z0, z1, 0.3);
        wall(BAY_FROM, BAY_TO, z0, z1, 0.6);
    }
    wall(BAY_TO, BAY_TO + WALL, -HALF - WALL, HALF + WALL, 0.6);

    let flat = |y: f32, turn: f32| Transform::new(vec3((BAY_FROM + BAY_TO) / 2.0, y, 0.0), Quat::rot_x(-FRAC_PI_2) * Quat::rot_z(turn));
    pane(glass, &Mesh::plane(BAY_TO - BAY_FROM - 0.2, HALF * 2.0 - 0.2), &flat(0.02, 0.0), RUNE, 3, None);
    // three.js `RingGeometry(0.55, 0.65, 4)`: a square frame.
    let mut frame = Mesh::default();
    for i in 0..=4 {
        let (s, c) = (i as f32 / 4.0 * TAU).sin_cos();
        for r in [0.55, 0.65] {
            frame.vertex(vec3(c * r, s * r, 0.0), Vec3::Z);
        }
    }
    frame.indices.extend((0..4).flat_map(|i| [0, 1, 3, 0, 3, 2].map(|k| i * 2 + k)));
    pane(glass, &frame, &flat(0.03, FRAC_PI_4), RUNE, 3, None);

    solid.add(&ornament::cylinder(0.16, 0.2, 1.6, 10, false), Transform::at(POST), IRON, SHADED);
    let cap = Transform::at(POST + Vec3::Y * 0.85).scaled(Vec3::splat(0.2));
    solid.add(&ornament::sphere(12, 8), cap, 0xffffff, Paint { film: film(0x90ffed, 1.0), ..SHADED });
    stand(b.engine, Transform::at(POST), Shape::cylinder(0.2, 1.6));

    let tablet = Transform::new(vec3(7.6, 1.25, -2.1), Quat::rot_y(-0.5));
    solid.block(vec3(1.32, 1.02, 0.12), tablet, BRASS, Paint { rim: 0.13, ..SHADED });
    solid.tablet(tablet.compose(&Transform::xyz(0.0, 0.0, 0.065)));
}

/// Something that is never pushed.
fn stand(engine: &mut Engine, at: Transform, shape: Shape) {
    let e = engine.world.spawn((at, Ground));
    engine.attach_body(e, &Body::fixed(shape).friction(0.7));
}

const BOOK_AT: Vec3 = vec3(-2.15, 1.28, -2.35);

/// Up on the lectern, leaning back towards the eyes of somebody in the middle of the common.
fn book_pose() -> Transform {
    let to = (Vec3::Y * 1.92 - BOOK_AT).normalize();
    let height = 0.78;
    Transform::new(BOOK_AT, Quat::rot_y(to.x.atan2(to.z)) * Quat::rot_x(-to.y.asin())).scaled(vec3(height * BOOK_ASPECT, height, 1.0))
}

/// js/bodies.js `contact`: a soft dark spot on the ground under a thing this wide and this far above it.
fn footprint(foot: Vec3, wide: f32, above: f32) -> (Transform, f32) {
    let flat = Transform::new(foot + Vec3::Y * 0.025, Quat::rot_x(-FRAC_PI_2));
    (flat.scaled(Vec3::splat((wide * 3.7 + above * 0.3).max(0.8))), 0.55 * (1.0 - above / 2.0).max(0.0))
}
const FOOTPRINT: &str = "
VARYING highp vec2 vCorner;
flat VARYING mediump vec4 vColor;
#ifdef VERTEX
void main() { vCorner = aPos.xy * 2.0; vColor = iTint; gl_Position = project(place(aPos)); }
#else
void main() { color = vec4(fogged(vColor.rgb), vColor.a * softDot(length(vCorner))); }
#endif
";

// ---- playing

pub struct Yard {
    dice: Dice,
    solid: LookId,
    glass: LookId,
    wave: Painted,
    board: Option<Entity>,
    /// When each mural was revealed.
    revealed: [Option<f64>; 3],
    lodestone: Entity,
    looks: Painted,
    /// The spot under it.
    footprint: Entity,
    /// How it moved before the magic ran.
    vel: Vec3,
    found: u8,
    /// How long it has lain still in the bay.
    seated: f32,
    solved: Option<(f64, Vec3)>,
    /// When a gravity well last had it.
    well: f64,
    /// When we last said that it is too heavy.
    told: f64,
    /// When it was found to be gone.
    lost: Option<f64>,
    glow: f32,
}

pub fn spawn(b: &mut Build) -> Yard {
    let (mut solid, mut glass) = (Solid::default(), Mesh::default());
    murals(&mut solid, &mut glass);
    run(b, &mut solid, &mut glass);

    let atlas = b.picture("yard_atlas.png");
    let yard = Look::custom(&["shaders/yard.glsl"]);
    let solid_look = b.look(yard.clone().texture(atlas).uniforms(&[[0.0; 4]]));
    let glass_look = b.look(yard.clone().define("GLASS").texture(atlas).blend(Blend::Alpha).double_sided().uniforms(&[[HINT, HINT, HINT, 0.35]]));
    let wave = b.look(yard.define("WAVE").blend(Blend::Add).double_sided());
    b.still(&solid.mesh, solid_look, Casts::No);
    b.still(&solid.shadow, b.looks.enamel, Casts::Only);
    b.still(&glass, glass_look, Casts::No);
    let wave = Painted::new(b.engine.render.add_painted(&Mesh::quad()), wave);

    // A block with a band of runes that shows some of the iron through it.
    let mut block = Solid::default();
    block.block(Vec3::splat(0.8), Transform::default(), IRON, SHADED);
    block.block(vec3(0.82, 0.1, 0.82), Transform::default(), IRON, Paint { film: film(RUNE, 0.6), ..SHADED });
    let looks = Painted::new(b.engine.render.add_painted(&block.mesh), solid_look).casts(Casts::Yes);
    let lodestone = spawn_lodestone(b.engine, looks);
    let spot = Painted::new(b.engine.render.add_painted(&Mesh::plane(1.0, 1.0)), b.look(Look::custom_text(FOOTPRINT).blend(Blend::Alpha)));
    let spot = |foot: Vec3, wide: f32| {
        let (at, dark) = footprint(foot, wide, 0.0);
        (at, spot.tint(hex(0x293d25)).alpha(dark))
    };
    b.engine.world.spawn(spot(vec3(POST.x, height(POST.x, POST.z), POST.z), 0.24));
    let footprint = b.engine.world.spawn(spot(vec3(LODESTONE_AT.x, 0.0, 0.0), 0.45));
    Yard {
        footprint,
        dice: Dice::new(23),
        solid: solid_look,
        glass: glass_look,
        wave,
        board: None,
        revealed: [None; 3],
        lodestone,
        looks,
        vel: Vec3::ZERO,
        found: 0,
        seated: 0.0,
        solved: None,
        well: f64::NEG_INFINITY,
        told: f64::NEG_INFINITY,
        lost: None,
        glow: 0.35,
    }
}

fn spawn_lodestone(engine: &mut Engine, looks: Painted) -> Entity {
    let at = Transform::at(LODESTONE_AT);
    let e = engine.world.spawn((at, looks, Name("Lodestone".into()), Prop, Home(at, HEAVY)));
    engine.attach_body(e, &Body::dynamic(Shape::cuboid(Vec3::splat(0.8))).mass(HEAVY).friction(0.7).bounce(0.1));
    e
}

/// Back to the start of the lane, as it was.
fn send_home(engine: &mut Engine, e: Entity) {
    crate::direct::free(engine, e);
    let Some(&Rigid(id)) = engine.world.get::<Rigid>(e) else { return };
    let scale = engine.world.get::<Transform>(e).map_or(1.0, |t| t.scale.x);
    if scale != 1.0 {
        engine.resize(e, Vec3::splat(1.0 / scale));
    }
    engine.physics.unweld_all(id);
    engine.physics.set_kind(id, BodyKind::Dynamic);
    engine.physics.set_mass(id, HEAVY);
    engine.teleport(e, LODESTONE_AT, Quat::IDENTITY);
    let b = engine.physics.body_mut(id);
    (b.vel, b.ang, b.friction, b.restitution, b.gravity) = (Vec3::ZERO, Vec3::ZERO, 0.7, 0.1, 1.0);
}

fn in_bay(p: Vec3) -> bool {
    p.x > BAY_FROM && p.x < BAY_TO && p.z.abs() < HALF && p.y < 0.7
}

/// How much of a push from a spell something this heavy takes.
fn share(mass: f32) -> f32 {
    (LIGHT / mass.max(0.01)).min(1.0)
}

/// js/puzzles.js `heavyStep`: what is left of a change of speed that spells made. Falls are not softened.
fn heavy(before: Vec3, after: Vec3, share: f32) -> Vec3 {
    let push = after - before;
    after + vec3(push.x, push.y.max(0.0), push.z) * (share - 1.0)
}

impl Area for Yard {
    fn before_magic(&mut self, engine: &Engine) {
        self.vel = engine.body(self.lodestone).map_or(Vec3::ZERO, |b| b.vel);
    }

    fn update(&mut self, now: &mut Now) {
        self.reveal(now);
        if let (None, Some(book)) = (self.board, now.shared.book) {
            let render = &mut now.engine.render;
            let page = render.add_painted(&Mesh::plane(1.0, 1.0));
            let look = render.add_look(Look::sheet(book));
            self.board = Some(now.engine.world.spawn((book_pose(), Painted::new(page, look))));
        }
        if now.shared.reset {
            send_home(now.engine, self.lodestone);
            (self.solved, self.seated, self.well) = (None, 0.0, f64::NEG_INFINITY);
        }
        self.puzzle(now);
        self.show(now.engine);
    }
}

impl Yard {
    /// js/spellbook.js `revealMural`: Reveal, cast at a runestone on its own, brings out its words for good.
    fn reveal(&mut self, now: &mut Now) {
        for c in &now.shared.released {
            let alone = c.steps.len() == 1 && c.steps[0].verb == "Reveal" && c.aim.weave.is_none();
            let Some(i) = c.aim.runestone.filter(|i| alone && *i < 3) else { continue };
            if self.revealed[i].is_some() {
                continue;
            }
            self.revealed[i] = Some(now.engine.time);
            let foot = vec3(RUNESTONES[i].x, 0.0, RUNESTONES[i].y);
            sparks(now.engine, &mut self.dice, foot - foot.normalize() * 1.4 + Vec3::Y * 1.6, hex(0xf5e15a), 50, 2.5, 1.2);
            event!("mural {i} revealed");
        }
    }

    fn puzzle(&mut self, now: &mut Now) {
        let engine = &mut *now.engine;
        let time = engine.time;
        let e = self.lodestone;
        if !engine.world.contains(e) {
            // Shattered. Another one appears.
            if time - *self.lost.get_or_insert(time) > 2.0 {
                self.lodestone = spawn_lodestone(engine, self.looks);
                (self.lost, self.solved, self.seated) = (None, None, 0.0);
            }
            return;
        }
        let Some(&Rigid(id)) = engine.world.get::<Rigid>(e) else { return };

        // Heavy.
        let spells = spells_on(engine, e);
        let share = share(engine.physics.body(id).mass());
        if spells.in_well {
            self.well = time;
        } else {
            if spells.carried && share < 0.5 {
                let_go(engine, e);
                if time - self.told > 3.0 {
                    self.told = time;
                    now.shared.notices.push(Notice::new("Too heavy to lift", "Change how it moves instead", hex(0xc9cde0)));
                    event!("lodestone too heavy to lift");
                }
            }
            let vel = engine.physics.body(id).vel;
            let left = heavy(self.vel, vel, share);
            // Only when there is something to change: it would never sleep otherwise.
            if left != vel {
                engine.physics.body_mut(id).vel = left;
            }
        }

        let b = engine.physics.body(id);
        let (pos, speed) = (b.pos, b.vel.len());
        if let Some((at, _)) = self.solved {
            if time - at > 5.0 {
                send_home(engine, e);
                (self.solved, self.seated) = (None, 0.0);
                event!("lodestone reset");
            }
        } else {
            self.seated = if in_bay(pos) && speed < 0.6 { self.seated + engine.dt } else { 0.0 };
            if self.seated > 0.6 {
                self.solve(now, pos);
            }
        }
        let engine = &mut *now.engine;
        let glow = if self.solved.is_some() {
            0.9
        } else if in_bay(pos) {
            0.55
        } else {
            0.3 + 0.05 * (engine.time * 2.0).sin() as f32
        };
        self.glow += (glow - self.glow) * (engine.dt * 4.0).min(1.0);
    }

    /// Which way was used, judged from its state as it settles.
    fn way(&self, engine: &Engine) -> Option<usize> {
        let id = engine.world.get::<Rigid>(self.lodestone)?.0;
        if engine.time - self.well < 8.0 {
            Some(0)
        } else if engine.physics.joints().iter().any(|j| j.a == id || j.b == id) {
            Some(1)
        } else {
            engine.world.get::<Transform>(self.lodestone).is_some_and(|t| t.scale.x < 0.8).then_some(2)
        }
    }

    fn solve(&mut self, now: &mut Now, at: Vec3) {
        let way = self.way(now.engine);
        let before = self.found;
        self.found |= way.map_or(0, |w| 1 << w);
        self.solved = Some((now.engine.time, at));
        let (name, n) = (way.map_or("Something new", |w| WAYS[w]), self.found.count_ones());
        let new = if self.found != before { " - new way" } else { "" };
        sparks(now.engine, &mut self.dice, at, hex(RUNE), 60, 4.0, 1.0);
        now.shared.notices.push(Notice::new("Lodestone seated", format!("{name}{new} - {n} of {} found", WAYS.len()), hex(RUNE)));
        event!("lodestone seated: {name} ({n} of {} ways found)", WAYS.len());
    }

    fn show(&mut self, engine: &mut Engine) {
        let time = engine.time;
        let words = self.revealed.map(|r| r.map_or(HINT, |at| (HINT + (time - at) as f32 / 1.2).min(1.0)));
        engine.render.set_uniform(self.glass, 0, [words[0], words[1], words[2], self.glow]);
        let [x, y] = page(self.found);
        engine.render.set_uniform(self.solid, 0, [x / ATLAS, y / ATLAS, 0.0, 0.0]);

        let under = engine.body(self.lodestone).map(|b| (b.pos, b.shape.world_half(&Mat3::from_quat(b.rot)).y));
        let (to, dark) = under.map_or((Transform::default(), 0.0), |(pos, half)| {
            let ground = height(pos.x, pos.z);
            footprint(vec3(pos.x, ground, pos.z), 0.45 * half / 0.4, (pos.y - half - ground).max(0.0))
        });
        *engine.world.get_mut::<Transform>(self.footprint).unwrap() = to;
        let spot = engine.world.get_mut::<Painted>(self.footprint).unwrap();
        (spot.tint[3], spot.shown) = (dark, dark > 0.0);

        let Some((at, place)) = self.solved else { return };
        let since = (time - at) as f32;
        for (i, half_steps) in [0.0, 4.0, 7.0, 12.0f32].into_iter().enumerate() {
            let due = i as f32 * 0.12;
            if (due..due + engine.dt).contains(&since) {
                let f = 523.0 * 2f32.powf(half_steps / 12.0);
                engine.tone(place, f, f, 0.6, 0.1, 0.0);
            }
        }
        let k = since / 0.8;
        if k < 1.0 {
            let size = 0.1 + (1.0 - (1.0 - k).powf(1.7)) * 2.2;
            let flat = Transform::new(vec3(place.x, 0.125, place.z), Quat::rot_x(-FRAC_PI_2)).scaled(Vec3::splat(size));
            engine.render.paint(Painted { extra: k, ..self.wave }, &flat);
        }
    }
}

/// js/effects.js `burst`.
fn sparks(engine: &mut Engine, dice: &mut Dice, at: Vec3, color: Vec3, count: u32, speed: f32, seconds: f32) {
    for _ in 0..count {
        let vel = dice.unit() * (speed * dice.range(0.3, 1.0)) + Vec3::Y * 0.2;
        let spark = Spark::new(at, vel, seconds * dice.range(0.6, 1.3), 0.03 * dice.range(0.6, 1.4), color);
        engine.particles.spark(&Spark { drag: 2.2, ..spark });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noodle::trial::Trial;

    /// The whole garden, and a test in place of the magic.
    struct Play {
        shared: Shared,
        garden: Garden,
        magic: fn(&mut Engine, Entity),
        said: Vec<String>,
    }
    impl Game for Play {
        fn new(engine: &mut Engine) -> Play {
            let file = std::fs::read(format!("{}/assets/models/garden.glb", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let mut garden = Garden::new(engine);
            garden.build(engine, Models::read(&file, Colors::Screen).unwrap());
            Play { shared: Shared::default(), garden, magic: |_, _| (), said: vec![] }
        }
        fn update(&mut self, engine: &mut Engine) {
            self.shared.begin_frame();
            self.garden.before_magic(engine);
            if let Some(e) = find(engine, "Lodestone") {
                (self.magic)(engine, e);
            }
            self.garden.update(engine, &mut self.shared);
            self.said.extend(self.shared.notices.iter().map(|n| format!("{}: {}", n.title, n.sub)));
        }
    }
    fn find(engine: &mut Engine, name: &str) -> Option<Entity> {
        engine.world.query::<(&Name,)>().find(|(_, (n,))| n.0 == name).map(|(e, _)| e)
    }
    fn body<'a>(engine: &'a mut Engine, name: &str) -> &'a mut BodyState {
        let e = find(engine, name).unwrap();
        engine.body_mut(e).unwrap()
    }
    /// Drag something towards a place on the ground, as a tether does.
    fn drag(engine: &mut Engine, name: &str, x: f32) {
        let b = body(engine, name);
        b.vel = (vec3(x, 0.9, 0.0) - b.pos) * 4.0;
    }

    #[test]
    fn a_push_does_little_to_it_and_none_of_it_when_it_falls() {
        assert_eq!(heavy(Vec3::ZERO, vec3(8.0, 8.0, 0.0), share(HEAVY)), vec3(1.0, 1.0, 0.0));
        assert_eq!(heavy(Vec3::ZERO, vec3(0.0, -8.0, 0.0), share(HEAVY)), vec3(0.0, -8.0, 0.0));
        assert_eq!(share(LIGHT), 1.0);

        let mut t = Trial::<Play>::new();
        t.run(1.0);
        assert!(body(t.engine(), "Lodestone").pos.distance(LODESTONE_AT) < 0.02);
        t.run(2.0);
        let e = find(t.engine(), "Lodestone").unwrap();
        assert!(t.engine().body(e).unwrap().asleep, "it sleeps when nothing happens");
        // As hard as Force > Push, once.
        body(t.engine(), "Lodestone").vel = Vec3::ZERO;
        t.game().magic = |engine, e| engine.body_mut(e).unwrap().vel.x += 5.0;
        t.step();
        t.game().magic = |_, _| ();
        t.run(2.0);
        let x = body(t.engine(), "Lodestone").pos.x;
        assert!(x < 9.4, "a push took it to {x}");
        assert!(t.game().said.is_empty());
    }

    #[test]
    fn bound_together_and_moved_into_the_bay() {
        let mut t = Trial::<Play>::new();
        t.run(0.5);
        let casket = find(t.engine(), "Casket0").unwrap();
        t.engine().teleport(casket, vec3(10.2, 0.5, 0.0), Quat::IDENTITY);
        let (a, b) = {
            let e = find(t.engine(), "Lodestone").unwrap();
            (t.engine().world.get::<Rigid>(e).unwrap().0, t.engine().world.get::<Rigid>(casket).unwrap().0)
        };
        t.engine().physics.weld(a, b);
        t.game().magic = |engine, _| drag(engine, "Casket0", 14.2);
        t.run(5.0);
        t.game().magic = |_, _| ();
        t.run(3.0);
        let said = t.game().said.join("|");
        assert_eq!(said, "Lodestone seated: Bound together - new way - 1 of 3 found", "it is at {:?}", body(t.engine(), "Lodestone").pos);
        t.run(5.0);
        assert!(body(t.engine(), "Lodestone").pos.distance(LODESTONE_AT) < 0.05, "home for another try");
        assert!(t.engine().physics.joints().is_empty());
    }

    #[test]
    fn shrunk_until_a_push_is_enough() {
        let mut t = Trial::<Play>::new();
        t.run(0.5);
        let e = find(t.engine(), "Lodestone").unwrap();
        let id = t.engine().world.get::<Rigid>(e).unwrap().0;
        for _ in 0..2 {
            t.engine().resize(e, Vec3::splat(1.0 / 1.4));
            let mass = t.engine().physics.body(id).mass();
            t.engine().physics.set_mass(id, mass / 1.4f32.powi(3));
        }
        for _ in 0..4 {
            t.game().magic = |engine, e| {
                let b = engine.body_mut(e).unwrap();
                if b.pos.x < 12.8 {
                    b.vel += vec3(5.0, 1.0, 0.0);
                }
            };
            t.step();
            t.game().magic = |_, _| ();
            t.run(1.5);
        }
        t.run(1.0);
        assert!(t.game().said.join("|").contains("Cut down to size - new way"), "it is at {:?}", body(t.engine(), "Lodestone").pos);
        t.run(5.0);
        let b = body(t.engine(), "Lodestone");
        assert!((b.mass() - HEAVY).abs() < 1e-3 && b.pos.distance(LODESTONE_AT) < 0.05);
        assert_eq!(t.engine().world.get::<Transform>(e).unwrap().scale, Vec3::ONE);
    }

    #[test]
    fn a_new_one_comes_when_it_is_shattered() {
        let mut t = Trial::<Play>::new();
        t.run(0.2);
        let e = find(t.engine(), "Lodestone").unwrap();
        t.engine().despawn(e);
        t.run(1.0);
        assert!(find(t.engine(), "Lodestone").is_none());
        t.run(1.5);
        assert!(find(t.engine(), "Lodestone").is_some_and(|n| n != e));
    }

    #[test]
    fn the_atlas_has_a_page_for_every_set_of_ways() {
        let pages: Vec<_> = (0..8).map(page).collect();
        assert!(pages.iter().all(|p| p[0] + 640.0 <= ATLAS && p[1] + 480.0 <= ATLAS));
        assert_eq!((pages[0], pages[7]), ([0.0, 600.0], [640.0, 1560.0]));
    }
}

//! Creations: what a finished spell becomes in the world, and how it lives.
//!
//! A [`Weave`] has a root entity that stands for it (`AimHit::weave`) and a body for each copy. Most are kinematic and go
//! where the spell takes them, so hard ones push props and carry the player; soft ones are ghosts that only the aim
//! feels. Loose stones are real bodies with weight and momentum. One with an Influence field pulls on the props around it.

use crate::direct;
use crate::event;
use crate::fx::{Burst, FIZZLE, Fx, glowing, shade, stroke_edges, verb_color};
use crate::player::{go_home, name};
use crate::shared::*;
use crate::spell::{self, ApplyCtx, MAX_LIVE, Outcome, Step, WeaveState};
use crate::text::Words;
use crate::world::height;
use noodle::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Component: a body that belongs to a creation, and that creation's root.
#[derive(Clone, Copy, Debug)]
pub struct WeavePart(pub Entity);
/// Component: a loose stone. It is a [`Prop`] as well.
#[derive(Clone, Copy, Debug)]
pub struct WeaveStone;

#[derive(Debug)]
pub struct Weave {
    pub root: Entity,
    pub state: WeaveState,
    pub history: Vec<WeaveState>,
    yaw: f32,
    pub origin: Vec3,
    /// How far Lift has taken it so far.
    pub height: f32,
    pub age: f32,
    /// Where the player's feet were when it was bound to them. A platform keeps to this height, plus Lift.
    floor: f32,
    origin_body: Option<Entity>,
    /// Where it is, or is on its way to.
    pub goal: Transform,
    /// One for each copy, unless they are loose.
    pub parts: Vec<Entity>,
    /// A small target in the middle.
    hub: Option<Entity>,
    pub stones: Vec<Entity>,
}

#[derive(Default)]
pub struct Weaves {
    pub list: Vec<Weave>,
    serial: u32,
    tick: f32,
}

/// The shapes creations are made of, each in the unit box of its copy.
pub struct Forms {
    ball: MeshId,
    cube: MeshId,
    ring: MeshId,
    gem: MeshId,
    /// A gold sun on top of a slab and on the front of a wall, and a hoop round lights and water.
    slab_trim: MeshId,
    wall_trim: MeshId,
    hoop: MeshId,
    leaves: MeshId,
    field: MeshId,
}

const TRIM: Vec3 = vec3(1.0, 0.902, 0.635);
/// The bright line along the edges of slabs, walls and beams.
const SEAM: [f32; 4] = [1.0, 0.914, 0.678, 0.85];
const LEAF: Vec3 = vec3(0.31, 0.616, 0.404);

pub fn field_color(kind: &str) -> Vec3 {
    match kind {
        "Attract" => vec3(0.6, 0.45, 1.0),
        "Repel" => vec3(1.0, 0.62, 0.35),
        "Slow" => vec3(0.55, 0.85, 1.0),
        _ => vec3(1.0, 0.95, 0.45),
    }
}

fn boxy(shape: &str) -> bool {
    matches!(shape, "Plane" | "Wall" | "Line")
}

/// 1 m from tip to tip.
fn octahedron() -> Mesh {
    let mut m = Mesh::default();
    for (x, y, z) in [(1.0, 1.0, 1.0), (-1.0, 1.0, 1.0), (1.0, -1.0, 1.0), (-1.0, -1.0, 1.0)] {
        for turn in [1.0, -1.0] {
            let [a, b, c] = [vec3(x * turn, 0.0, 0.0), vec3(0.0, y, 0.0), vec3(0.0, 0.0, z * turn)].map(|p| m.vertex(p * 0.5, p));
            m.indices.extend(if x * y > 0.0 { [a, b, c] } else { [a, c, b] });
        }
    }
    m.flat_shaded()
}

impl Forms {
    pub fn new(engine: &mut Engine) -> Forms {
        let gem = octahedron();
        // js/twin.js `sunInlay`: a ring with eight rays, and a stud in each corner. It faces +Z.
        let mut sun = Mesh::default();
        sun.merge(&Mesh::torus(0.278, 0.018, 8, 40), &Transform::default().scaled(vec3(1.0, 1.0, 0.1)), Vec3::ONE);
        for k in 0..8 {
            let a = k as f32 * TAU / 8.0;
            let at = Transform { pos: vec3(0.17 * a.sin(), 0.17 * a.cos(), 0.008), rot: Quat::rot_z(-a), scale: vec3(0.067, 0.205, 0.024) };
            sun.merge(&gem, &at, Vec3::ONE);
        }
        for (x, y) in [(-0.43, -0.43), (0.43, -0.43), (-0.43, 0.43), (0.43, 0.43)] {
            sun.merge(&gem, &Transform::xyz(x, y, 0.0).scaled(vec3(0.09, 0.09, 0.12)), Vec3::ONE);
        }
        let placed = |m: &Mesh, t: Transform| {
            let mut out = Mesh::default();
            out.merge(m, &t, Vec3::ONE);
            out
        };
        let slab = placed(&sun, Transform::new(vec3(0.0, 0.505, 0.0), Quat::rot_x(-FRAC_PI_2)));
        let wall = placed(&sun, Transform::xyz(0.0, 0.0, 0.505));
        let ring = Mesh::torus(0.48, 0.03, 10, 48);
        let hoop = placed(&ring, Transform { rot: Quat::rot_x(1.0 + FRAC_PI_2), scale: Vec3::splat(1.25), ..Default::default() });
        let mut leaves = Mesh::default();
        for k in 0..5 {
            let (s, c) = (k as f32 / 5.0 * TAU).sin_cos();
            let rot = Quat::rot_x(0.9 * c) * Quat::rot_z(-0.9 * s);
            leaves.merge(&gem, &Transform { pos: vec3(0.48 * s, 0.29, 0.48 * c), rot, scale: vec3(0.42, 1.0, 0.42) }, Vec3::ONE);
        }
        let field = placed(&Mesh::torus(0.9925, 0.0075, 6, 96), Transform::new(Vec3::ZERO, Quat::rot_x(FRAC_PI_2)));
        // The stone's grain goes on straight from the front, and on every side of a box.
        let mut ball = placed(&Mesh::icosphere(2), Transform::default().scaled(Vec3::splat(0.5)));
        ball.uv = ball.vertices.iter().map(|v| [v.pos.x + 0.5, 0.5 - v.pos.y]).collect();
        let mut cube = Mesh::unit_box();
        cube.uv = (0..cube.vertices.len()).map(|i| [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]][i % 4]).collect();
        let r = &mut engine.render;
        Forms {
            ball: r.add_painted(&ball),
            cube: r.add_painted(&cube),
            ring: r.add_painted(&ring),
            gem: r.add_painted(&gem),
            slab_trim: r.add_painted(&slab),
            wall_trim: r.add_painted(&wall),
            hoop: r.add_painted(&hoop),
            leaves: r.add_painted(&leaves),
            field: r.add_painted(&field),
        }
    }
}

/// How a copy looks.
fn paint(s: &WeaveState, forms: &Forms, fx: &Fx) -> Painted {
    let mesh = if boxy(s.shape) {
        forms.cube
    } else if s.shape == "Ring" {
        forms.ring
    } else {
        forms.ball
    };
    let color = shade(s.rgb());
    if s.hard() {
        let grainy = s.material == Some("Stone") && !s.frozen && s.shape != "Ring";
        return Painted::new(mesh, if grainy { fx.stone } else { fx.solid }).tint(color);
    }
    Painted::new(mesh, fx.ghost).tint(color).alpha(if s.material == Some("Light") { 0.95 } else { 0.73 })
}

/// Its solid shape.
fn solid(s: &WeaveState) -> Shape {
    let d = s.dims();
    if boxy(s.shape) {
        Shape::cuboid(d)
    } else if (d.y - d.x).abs() < 1e-4 {
        Shape::Sphere(d.x * 0.5)
    } else {
        Shape::ellipsoid(d)
    }
}

/// Which way the player looks, along the ground.
fn ahead(engine: &Engine) -> Vec3 {
    let f = engine.input.head.forward().flat();
    if f.len2() > 1e-6 { f.normalize() } else { -Vec3::Z }
}

fn middle(points: &[Transform]) -> Vec3 {
    points.iter().fold(Vec3::ZERO, |sum, p| sum + p.pos) / points.len().max(1) as f32
}

fn body_pose(engine: &Engine, e: Entity) -> Option<Transform> {
    engine.body(e).map(|b| Transform::new(b.pos, b.rot))
}

/// The nearest prop that isn't a woven stone.
fn nearest_prop(engine: &mut Engine, at: Vec3) -> Option<Entity> {
    let props: Vec<(Entity, Vec3)> = engine.world.query::<(&Prop, &Transform)>().map(|(e, (_, t))| (e, t.pos)).collect();
    let props = props.into_iter().filter(|(e, _)| !engine.world.has::<WeaveStone>(*e));
    props.min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at))).map(|p| p.0)
}

/// The middle of a prop's top, however it lies.
fn top(b: &BodyState) -> Vec3 {
    b.pos + Vec3::Y * b.shape.world_half(&Mat3::from_quat(b.rot)).y
}

impl Weaves {
    pub fn get(&self, root: Entity) -> Option<&Weave> {
        self.list.iter().find(|w| w.root == root)
    }

    pub fn update(&mut self, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx, forms: &Forms, words: &mut Words) {
        for cast in shared.released.clone() {
            words.place_panel(engine, cast.hand_pos + Vec3::Y * 0.2);
            self.release(&cast, engine, shared, fx, forms);
        }
        for w in &mut self.list {
            w.animate(engine);
        }
        self.clean_up(engine);
        self.pull_props(engine);
        self.sparkle(engine, fx);
    }

    /// A spell has been cast: work out what it does.
    fn release(&mut self, cast: &CastReleased, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx, forms: &Forms) {
        let found = cast.aim.weave.and_then(|e| self.list.iter().position(|w| w.root == e));
        let existing = found.map(|i| &self.list[i]);
        let ctx = ApplyCtx {
            aim_dir: cast.aim.dir,
            view_flat: ahead(engine),
            target_body: cast.aim.body,
            origin_body: existing.and_then(|w| w.origin_body).filter(|e| engine.world.contains(*e)),
            seek_available: nearest_prop(engine, Vec3::ZERO).is_some(),
        };
        let outcome = spell::resolve(&cast.steps, existing.map(|w| (&w.state, w.history.as_slice())), &ctx);
        let color = verb_color(cast.steps.last().map_or("Reveal", |s| s.verb));
        let broken = verb_color("Break");
        match outcome {
            Outcome::Fail(why) => {
                fx.burst(engine, Burst::new(cast.hand_pos, vec3(0.6, 0.63, 0.7), 26).speed(2.2).life(0.6));
                engine.haptic(cast.side, 0.8, 0.12);
                event!("fizzle: {why}");
                shared.notices.push(Notice::new("Fizzle", why, FIZZLE));
            }
            Outcome::Reveal(form) => reveal(form, cast, existing, engine, shared, fx),
            Outcome::Remove { shatter } => {
                let w = self.list.remove(found.unwrap());
                let spell = if shatter { "Shatter" } else { "Dispel" };
                if shatter {
                    let color = shade(w.state.rgb());
                    for p in w.stones.iter().filter_map(|s| body_pose(engine, *s)).collect::<Vec<_>>() {
                        fx.burst(engine, Burst::new(p.pos, color, 38).speed(3.0).life(0.8).size(0.03));
                    }
                    fx.burst(engine, Burst::new(w.goal.pos, color, 60).speed(3.5).life(0.9).size(0.035));
                }
                event!("{} creation {}", spell.to_lowercase(), name(w.root));
                w.despawn(engine);
                shared.notices.push(Notice::new(spell, "", broken));
            }
            Outcome::Undone => {
                self.list.remove(found.unwrap()).despawn(engine);
                shared.notices.push(Notice::new("Weave undone", "", broken));
                event!("weave undone");
            }
            Outcome::Direct => shared.direct.push(DirectCast { steps: cast.steps.clone(), aim: cast.aim, side: cast.side }),
            Outcome::Commit { state, history, created } => {
                if created && self.list.len() >= MAX_LIVE {
                    shared.notices.push(Notice::new("Six creations", "Dispel one first", color));
                    event!("fizzle: too many creations");
                    return;
                }
                let i = found.filter(|_| !created).unwrap_or_else(|| {
                    self.serial += 1;
                    self.list.push(Weave::new(cast, &state, self.serial, engine));
                    self.list.len() - 1
                });
                let w = &mut self.list[i];
                w.rebuild(state, history, &cast.steps, engine, fx, forms);
                let (summary, color, at) = (w.state.summary(), shade(w.state.rgb()), w.goal.pos);
                shared.notices.push(Notice::new(summary, "Aim at the creation to edit it", color));
                fx.burst(engine, Burst::new(at, color, 25).speed(1.3).life(0.6).size(0.02).radius(0.3));
                engine.haptic(cast.side, 0.65, 0.045);
                event!("{} creation {}", if created { "made" } else { "edited" }, name(self.list[i].root));
            }
        }
    }

    /// Creations end when they drift too far off, or when the prop they were bound to is gone.
    fn clean_up(&mut self, engine: &mut Engine) {
        let player = engine.input.rig.pos;
        for i in (0..self.list.len()).rev() {
            let w = &self.list[i];
            let far = |p: Vec3| p.distance(player) > 90.0;
            let lost = w.state.body.is_some_and(|b| !engine.world.contains(b));
            let gone = |s: &Entity| body_pose(engine, *s).is_none_or(|p| far(p.pos));
            if lost || far(w.goal.pos) || w.stones.iter().any(gone) {
                event!("creation {} drifted away", name(w.root));
                self.list.remove(i).despawn(engine);
            }
        }
    }

    /// Everything with a [`Field`], creation or prop, works on the props around it.
    fn pull_props(&self, engine: &mut Engine) {
        let fields: Vec<(Entity, Vec3, &str)> =
            engine.world.query::<(&Field, &Transform)>().map(|(e, (f, t))| (e, t.pos, f.kind)).collect();
        if fields.is_empty() {
            return;
        }
        let props: Vec<(Entity, Rigid)> = engine.world.query::<(&Prop, &Rigid)>().map(|(e, (_, r))| (e, *r)).collect();
        let tethered = engine.world.query::<(&Tethered,)>().next().map(|t| t.0);
        let dt = engine.dt;
        for (source, centre, kind) in fields {
            let weave = self.get(source);
            for (e, rigid) in &props {
                // It leaves alone itself, its own stones and the prop it rides on.
                let own = *e == source || weave.is_some_and(|w| w.state.body == Some(*e) || w.stones.contains(e));
                let b = engine.physics.body(rigid.0);
                let delta = centre - b.pos;
                let dist = delta.len();
                let reached = (1e-3..=FIELD_RADIUS).contains(&dist);
                if own || !reached || b.kind != BodyKind::Dynamic || b.is_held() || Some(*e) == tethered {
                    continue;
                }
                // Nothing to slow or speed up in what lies still.
                if b.asleep && matches!(kind, "Slow" | "Accelerate") {
                    continue;
                }
                let k = dt * (1.0 - dist / FIELD_RADIUS);
                let dir = delta / dist;
                let vel = &mut engine.physics.body_mut(rigid.0).vel;
                match kind {
                    "Slow" => *vel *= (-5.0 * k).exp(),
                    "Accelerate" => *vel = (*vel * (2.0 * k).exp()).clamp_len(12.0),
                    "Attract" => {
                        // A gentle swirl, and drag near the core, so that props orbit instead of shooting through.
                        *vel += (dir * 26.0 + dir.cross(Vec3::Y) * 6.0 + Vec3::Y * 9.0) * k;
                        if dist < 0.8 {
                            *vel *= (-4.0 * dt).exp();
                        }
                    }
                    _ => *vel -= (dir * 26.0 - Vec3::Y * 6.0) * k,
                }
            }
        }
    }

    fn sparkle(&mut self, engine: &mut Engine, fx: &mut Fx) {
        self.tick += engine.dt;
        if self.tick <= 0.06 {
            return;
        }
        self.tick = 0.0;
        for w in &self.list {
            if let Some(kind) = w.state.field {
                let b = Burst::new(w.goal.pos, field_color(kind), 3).life(0.9).size(0.016).speed(0.6).radius(FIELD_RADIUS * 0.6);
                fx.burst(engine, if kind == "Attract" { b.inward() } else { b });
            }
            if w.state.material == Some("Fire") {
                let b = Burst::new(w.goal.pos + Vec3::Y * 0.2, vec3(1.0, 0.55, 0.2), 2);
                fx.burst(engine, b.rise(0.8).life(0.6).size(0.02));
            }
        }
    }

    /// End everything that magic made or spelled, and put the player back at the start. The garden sends its own props home.
    pub fn reset(&mut self, engine: &mut Engine, shared: &mut Shared) {
        self.list.drain(..).for_each(|w| w.despawn(engine));
        let props: Vec<Entity> = engine.world.query::<(&Prop,)>().map(|p| p.0).collect();
        for e in props {
            // What has no home was made by a spell: copies and shards.
            if engine.world.has::<Home>(e) {
                direct::free(engine, e);
            } else {
                engine.despawn(e);
            }
        }
        go_home(engine);
        shared.reset = true;
        shared.notices.push(Notice::new("Meadow reset", "", Vec3::ONE));
        event!("meadow reset");
    }

    // ---- drawing

    /// The trimmings: gold inlays, leaves, flames, halos and the ring of a field. Bodies draw themselves.
    pub fn draw(&self, engine: &mut Engine, fx: &Fx, forms: &Forms) {
        let now = engine.time as f32;
        for w in &self.list {
            let s = &w.state;
            let trim = |mesh: MeshId| {
                Painted::new(mesh, fx.plain).tint(if s.frozen { vec3(0.898, 1.0, 1.0) } else { TRIM }).casts(Casts::No)
            };
            for (i, e) in w.parts.iter().enumerate() {
                let Some(at) = engine.world.get::<Transform>(*e).copied() else { continue };
                let r = &mut engine.render;
                match (s.shape, s.material) {
                    ("Plane", _) => r.paint(trim(forms.slab_trim), &at),
                    ("Wall", _) => r.paint(trim(forms.wall_trim), &at),
                    ("Sphere", Some("Plant")) => r.paint(Painted::new(forms.leaves, fx.solid).tint(LEAF), &at),
                    ("Sphere", Some("Fire")) => {
                        let k = 1.0 + 0.12 * (now * 11.0 + i as f32).sin() + 0.06 * (now * 23.0).sin();
                        let wide = 0.73 / k.sqrt();
                        let put = |pos: Vec3, lean: f32, size: Vec3| {
                            Transform { pos: at.point(pos), rot: at.rot * Quat::rot_z(lean), scale: at.scale * size }
                        };
                        let flame = Painted { mesh: forms.gem, ..paint(s, forms, fx) };
                        r.paint(flame, &put(vec3(0.0, 0.43, 0.0), -0.2, vec3(wide, 1.65 * k, wide)));
                        r.paint(trim(forms.gem), &put(vec3(0.0, 0.1, 0.35), 0.0, vec3(0.42, 0.89 * k, 0.45)));
                    }
                    ("Sphere", Some("Light" | "Water")) => r.paint(trim(forms.hoop), &at),
                    _ => {}
                }
                if boxy(s.shape) {
                    stroke_edges(r, &at, SEAM);
                }
                if s.shape == "Sphere" && !s.hard() {
                    let halo = Painted::new(fx.quad, fx.halo).tint(shade(s.rgb())).alpha(0.34);
                    r.paint(halo, &Transform::at(at.pos).scaled(Vec3::splat(0.505 * s.size)));
                }
            }
            // The root moves with physics, and so do these.
            let middle = w.hub.and_then(|h| engine.world.get::<Transform>(h)).map_or(w.goal, |t| Transform::new(t.pos, t.rot));
            if w.hub.is_some() {
                engine.render.paint(trim(forms.gem), &middle.scaled(vec3(0.16, 0.25, 0.16)));
            }
            if let Some(kind) = s.field {
                let size = FIELD_RADIUS * 0.5 * (1.0 + 0.03 * (now * 3.0).sin());
                let ring = Transform::at(middle.pos).scaled(vec3(size, 0.6, size));
                engine.render.paint(glowing(forms.field, fx, field_color(kind)), &ring);
            }
        }
    }
}

impl Weave {
    /// Nothing yet, in the right place.
    fn new(cast: &CastReleased, state: &WeaveState, serial: u32, engine: &mut Engine) -> Weave {
        let aim = &cast.aim;
        let at = if let Some(p) = aim.body.and_then(|b| body_pose(engine, b)) {
            p.pos + Vec3::Y * 0.8
        } else if aim.point.distance(aim.origin) > 8.0 {
            aim.origin + aim.dir * 3.0
        } else {
            aim.point + aim.normal * if state.loose_stone() { 0.72 + 0.27 * state.size } else { 0.38 }
        };
        let f = ahead(engine);
        Weave {
            root: engine.world.spawn((Transform::at(at), Name(format!("Creation{serial}")))),
            state: WeaveState::default(),
            history: vec![],
            yaw: (-f.x).atan2(-f.z),
            origin: at,
            height: 0.0,
            age: 0.0,
            floor: engine.input.rig.pos.y,
            origin_body: aim.body,
            goal: Transform::at(at),
            parts: vec![],
            hub: None,
            stones: vec![],
        }
    }

    fn drop_bodies(&mut self, engine: &mut Engine) {
        for e in self.parts.drain(..).chain(self.stones.drain(..)).chain(self.hub.take()) {
            engine.despawn(e);
        }
    }
    fn despawn(mut self, engine: &mut Engine) {
        self.drop_bodies(engine);
        engine.world.despawn(self.root);
    }

    /// Take on a new state: its old bodies go and new ones take their place.
    fn rebuild(&mut self, mut state: WeaveState, history: Vec<WeaveState>, steps: &[Step], engine: &mut Engine, fx: &Fx, forms: &Forms) {
        let prior = self.state.clone();
        // The stones there were, and how they were moving.
        let stones: Vec<(Transform, Vec3, Vec3)> =
            self.stones.iter().filter_map(|s| engine.body(*s)).map(|b| (Transform::new(b.pos, b.rot), b.vel, b.ang)).collect();
        let loose = state.loose_stone();
        if state.anchor == Some("Self") && prior.anchor != Some("Self") {
            self.floor = engine.input.rig.pos.y;
        }
        if !stones.is_empty() {
            self.origin = middle(&stones.iter().map(|s| s.0).collect::<Vec<_>>());
            if !loose {
                // Pushes and lifts that the stones already took are spent.
                state.velocity = state.velocity.filter(|v| Some(*v) != prior.velocity);
                state.lift = (state.lift - prior.lift).max(0.0);
            }
        } else if loose && !self.parts.is_empty() {
            self.origin = self.goal.pos;
        } else if prior.anchor.is_some() && state.anchor.is_none() {
            // Unbound, it stays where it was.
            self.origin = self.goal.pos - Vec3::Y * self.height;
        }
        if loose {
            self.height = 0.0;
        }
        // A slab cast at the ground rests on it.
        if state.shape == "Plane" && state.anchor.is_none() && self.origin_body.is_none() && self.height == 0.0 {
            let ground = height(self.origin.x, self.origin.z);
            if self.origin.y - ground < 0.6 {
                self.origin.y = ground + state.dims().y * 0.5 + 0.06;
            }
        }
        self.drop_bodies(engine);
        (self.state, self.history) = (state, history);
        self.goal = Transform::new(self.origin + Vec3::Y * self.height, Quat::rot_y(self.yaw));
        engine.world.insert(self.root, self.goal);
        match self.state.field {
            Some(kind) => engine.world.insert(self.root, Field { kind, left: f32::INFINITY }),
            None => engine.world.remove::<Field>(self.root),
        }
        if loose {
            self.drop_stones(&stones, &prior, steps, engine, fx, forms);
        } else {
            self.make_parts(engine, fx, forms);
        }
    }

    /// Real stones: gravity, collisions, momentum. The same number of them carry on as they were.
    fn drop_stones(&mut self, old: &[(Transform, Vec3, Vec3)], prior: &WeaveState, steps: &[Step], engine: &mut Engine, fx: &Fx, forms: &Forms) {
        let s = &self.state;
        let d = s.dims();
        let cast = |forms: &[&str]| steps.iter().any(|x| x.verb == "Force" && forms.contains(&x.form));
        let keep = old.len() == s.copies as usize;
        let layout = layout(s, 0.0, self.yaw);
        for (i, spot) in layout.iter().enumerate() {
            let (mut at, mut vel, mut ang) =
                if keep { old[i] } else { (Transform::at(self.goal.point(*spot)), Vec3::ZERO, Vec3::ZERO) };
            if keep {
                // Grown on the ground, it needs more room under it.
                at.pos.y += (d.y - prior.dims().y).max(0.0) * 0.5;
            }
            // A force is one blow, not something to repeat with every later edit.
            if let Some(v) = s.velocity.filter(|_| cast(&["Push", "Pull"])) {
                vel = v;
            }
            if s.lift > prior.lift && cast(&["Lift"]) {
                vel.y = (2.0 * 9.8 * (s.lift - prior.lift)).sqrt();
            }
            if cast(&["Spin"]) {
                ang.y = s.spin * 3.0;
            }
            let e = engine.world.spawn((
                at.scaled(d),
                paint(s, forms, fx),
                Name("WovenStone".into()),
                Prop,
                WeaveStone,
                WeavePart(self.root),
                Grabbable::default(),
            ));
            let body = Body { angular: ang, ..Body::dynamic(solid(s)).mass(8.0 * s.size.powi(3)).bounce(0.18).velocity(vel) };
            engine.attach_body(e, &body);
            self.stones.push(e);
        }
    }

    /// Bodies that go where the spell takes them. Soft ones are only felt by the aim.
    fn make_parts(&mut self, engine: &mut Engine, fx: &Fx, forms: &Forms) {
        let s = &self.state;
        // What follows the player would carry them off if it also took them along.
        let footing = if s.anchor == Some("Self") { Footing::Holds } else { Footing::Carries };
        let mut body = Body::kinematic(solid(s));
        body.sensor = !s.hard();
        for spot in layout(s, self.age, self.yaw) {
            let at = Transform { pos: self.goal.point(spot), rot: self.goal.rot, scale: s.dims() };
            let e = engine.world.spawn((at, paint(s, forms, fx), WeavePart(self.root)));
            engine.attach_body(e, &body);
            engine.body_mut(e).unwrap().footing = footing;
            self.parts.push(e);
        }
        if s.copies > 1 || s.motion == Some("Orbit") || s.shape == "Ring" {
            let e = engine.world.spawn((self.goal, WeavePart(self.root)));
            engine.attach_body(e, &Body::kinematic(Shape::Sphere(0.1)).sensor());
            self.hub = Some(e);
        }
    }

    /// Work out where it should be by the end of this frame, and send its bodies there.
    fn animate(&mut self, engine: &mut Engine) {
        let dt = engine.dt;
        self.age += dt;
        let t = self.age;
        if !self.stones.is_empty() {
            let at: Vec<Transform> = self.stones.iter().filter_map(|s| body_pose(engine, *s)).collect();
            if !at.is_empty() {
                self.origin = middle(&at);
                self.goal = Transform::at(self.origin);
                engine.world.insert(self.root, self.goal);
            }
            return;
        }
        let s = &self.state;
        let d = s.dims();
        let head = engine.input.head.pos;
        if let Some(v) = s.velocity {
            self.origin += v * dt;
        }
        if s.anchor == Some("Self") {
            self.origin = if s.shape == "Plane" { vec3(head.x, self.floor - d.y * 0.5, head.z) } else { head + s.offset };
        } else if let Some(b) = s.body.and_then(|b| engine.body(b)) {
            self.origin = top(b) + Vec3::Y * (d.y * 0.5 + 0.12);
        } else if s.anchor == Some("Ground") {
            self.origin.y = height(self.origin.x, self.origin.z) + d.y * 0.5;
        }
        if s.anchor.is_none() && matches!(s.motion, Some("Follow" | "Seek")) {
            let prey = if s.motion == Some("Seek") { nearest_prop(engine, self.origin) } else { None };
            let to = prey.and_then(|e| engine.body(e)).map_or(head + ahead(engine) * 2.0, |b| top(b) + Vec3::Y * 0.3);
            self.origin = self.origin.lerp(to, 1.0 - (-dt * 2.0).exp());
        }
        // On a slow frame a tall lift could step past the knees of whoever stands on it.
        self.height += ((s.lift - self.height) * (1.0 - (-dt * 1.9).exp())).clamp(-0.5, 0.5);
        let mut pos = self.origin + Vec3::Y * self.height;
        match s.motion {
            Some("Wander") => pos += vec3(1.86 * (t * 0.5).sin(), 0.32 * (t * 1.45).cos(), 1.47 * (t * 0.39).sin()),
            Some("Repeat") => pos.y += 0.42 * (1.0 - (t * 2.0).cos()),
            _ => {}
        }
        self.goal = Transform::new(pos, Quat::rot_y(self.yaw + s.spin * t));
        let goal = self.goal;
        engine.world.insert(self.root, goal);
        let spots = layout(s, t, self.yaw).into_iter().zip(&self.parts);
        for (spot, e) in spots.chain(self.hub.as_ref().map(|h| (Vec3::ZERO, h))) {
            let to = goal.point(spot);
            let Some(id) = engine.world.get::<Rigid>(*e).map(|r| r.0) else { continue };
            if engine.physics.body(id).pos.distance(to) > 1.5 {
                // The player it follows has teleported. Sweeping after them would plough up the garden.
                engine.teleport(*e, to, goal.rot);
            }
            engine.physics.move_to(id, to, goal.rot);
        }
    }
}

/// Where each copy sits around the root at time `t`, before the root's own turn, which began at `yaw`.
fn layout(s: &WeaveState, t: f32, yaw: f32) -> Vec<Vec3> {
    let d = s.dims();
    let n = s.copies.max(1) as usize;
    let spacing = (d.x.max(d.z) + 0.22) * if s.compact { 0.65 } else { 1.0 };
    let radius = (0.86 * s.radius).max(spacing / (2.0 * (PI / n.max(2) as f32).sin()));
    let path = s.path.as_ref().filter(|p| p.len() > 1 && n > 1).map(|p| {
        // The drawn stroke four times as large, the way it was drawn, with the copies spread evenly along it.
        let turn = Quat::rot_y(-yaw);
        let centre = *p.last().unwrap() * 0.5;
        let points: Vec<Vec3> = p.iter().map(|q| turn * ((*q - centre) * 4.0)).collect();
        (0..n).map(|i| along(&points, i as f32 / (n - 1) as f32)).collect::<Vec<_>>()
    });
    let place = |i: usize| {
        let a = TAU * i as f32 / n as f32 + if s.motion == Some("Orbit") { t * 0.85 } else { 0.0 };
        if s.motion == Some("Orbit") || (s.layout == "Ring" && n > 1) {
            let tilt: f32 = if s.shape == "Plane" { 0.0 } else { 0.96 };
            vec3(a.cos(), a.sin() * tilt.sin(), a.sin() * tilt.cos()) * radius
        } else if let Some(p) = &path {
            p[i]
        } else if s.layout == "Scatter" {
            let k = i as f32;
            vec3((k * 2.4).cos() * spacing * k.sqrt(), 0.23 * (k * 4.0).sin(), (k * 2.4).sin() * spacing * k.sqrt())
        } else {
            vec3((i as f32 - (n as f32 - 1.0) / 2.0) * spacing, 0.0, 0.0)
        }
    };
    (0..n).map(place).collect()
}

/// The point this share of the way along a line.
fn along(points: &[Vec3], share: f32) -> Vec3 {
    let length: f32 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = length * share;
    for w in points.windows(2) {
        let l = w[0].distance(w[1]);
        if l >= left && l > 0.0 {
            return w[0].lerp(w[1], left / l);
        }
        left -= l;
    }
    *points.last().unwrap()
}

fn reveal(form: &str, cast: &CastReleased, w: Option<&Weave>, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx) {
    let color = verb_color("Reveal");
    fx.burst(engine, Burst::new(cast.aim.point, color, 30).speed(1.0).life(1.0).rise(0.6));
    let prop = cast.aim.body.and_then(|e| engine.body(e).map(|b| (e, b.mass(), b.vel.len())));
    let (title, sub): (String, String) = if let Some(w) = w {
        let s = &w.state;
        match form {
            "Memory" => {
                let trail: Vec<&str> = w.history.iter().chain([s]).filter_map(|x| x.last).collect();
                ("Memory".into(), trail[trail.len().saturating_sub(5)..].join(" > "))
            }
            "Connections" => {
                let ties = [s.motion, s.field, s.compact.then_some("Together")];
                (s.anchor.unwrap_or("Unbound").into(), ties.into_iter().flatten().collect::<Vec<_>>().join("  -  "))
            }
            _ => (s.summary(), format!("{}  -  {:.2}x size", if s.hard() { "Hard" } else { "Soft" }, s.size)),
        }
    } else if let Some(i) = cast.aim.runestone {
        let (a, b) = (spell::RECIPES[i * 2], spell::RECIPES[i * 2 + 1]);
        (format!("{}  -  {}", a.0, b.0), format!("{}   |   {}", a.1, b.1))
    } else if let Some((e, mass, speed)) = prop {
        let name = engine.world.get::<Name>(e).map_or("Prop", |n| n.0.trim_end_matches(char::is_numeric));
        (name.into(), format!("{mass:.1} kg  -  {speed:.1} m/s"))
    } else if cast.aim.open_sky && form == "Hidden" {
        // The sky answers.
        let head = engine.input.head.pos;
        for k in 0..14 {
            let (s, c) = (k as f32 / 14.0 * TAU).sin_cos();
            let d = &mut fx.dice;
            let at = head + vec3(c * d.range(3.0, 14.0), d.range(6.0, 14.0), s * d.range(3.0, 14.0));
            fx.burst(engine, Burst::new(at, vec3(0.75, 0.85, 1.0), 16).speed(0.6).life(3.0).rise(-1.6).size(0.05).radius(1.5));
        }
        ("Starfall".into(), "The sky remembers every spell cast beneath it".into())
    } else {
        ("Nothing hidden here".into(), "Reveal a creation, a prop, a runestone or the open sky".into())
    };
    event!("reveal {form}: {title} | {sub}");
    shared.notices.push(Notice::new(title, sub, color));
}

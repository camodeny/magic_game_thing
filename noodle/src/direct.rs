//! Casts without a creation in them act on what they are aimed at.
//!
//! On a prop each verb has a meaning of its own: Force throws it, Bind tethers, pins or glues it, Transform reshapes it,
//! Divide copies it, Animate possesses it, Influence gives it a field (thrown, it is a moving gravity well) and Break
//! shatters it or sets it free. On the world, Force › Pull is a grapple, Force › Lift a leap and Force › Push a shockwave.
//!
//! What a spell leaves on a prop is a component on it (`shared.rs`), which anyone may read or take off.

use crate::event;
use crate::fx::{Burst, FIZZLE, Fx, verb_color};
use crate::player::grapple;
use crate::shared::*;
use crate::spell::Step;
use crate::weave::field_color;
use crate::world::height;
use noodle::prelude::*;

const EFFECT_SECONDS: f32 = 20.0;
/// How far a shockwave or a gathering reaches.
const REACH: f32 = 5.0;

/// Is this prop glued to another?
pub fn glued(engine: &Engine, e: Entity) -> bool {
    let Some(id) = engine.world.get::<Rigid>(e).map(|r| r.0) else { return false };
    engine.physics.joints().iter().any(|j| j.a == id || j.b == id)
}

/// Take every spell off a prop: tether, pin, possession, field and glue. Returns how many bonds of glue were cut.
pub fn free(engine: &mut Engine, e: Entity) -> usize {
    engine.world.remove::<Tethered>(e);
    engine.world.remove::<Possessed>(e);
    engine.world.remove::<Field>(e);
    loosen(engine, e);
    engine.world.get::<Rigid>(e).map(|r| r.0).map_or(0, |id| engine.physics.unweld_all(id))
}

/// Unpin a prop.
fn loosen(engine: &mut Engine, e: Entity) {
    if engine.world.has::<Pinned>(e) {
        engine.world.remove::<Pinned>(e);
        if let Some(r) = engine.world.get::<Rigid>(e).copied() {
            engine.physics.set_kind(r.0, BodyKind::Dynamic);
        }
    }
}

/// Hold a prop where it is. Its body turns kinematic, so it makes a stepping stone.
fn pin(engine: &mut Engine, e: Entity, seconds: f32) {
    if let Some(r) = engine.world.get::<Rigid>(e).copied() {
        engine.physics.set_kind(r.0, BodyKind::Kinematic);
        let b = engine.physics.body_mut(r.0);
        (b.vel, b.ang) = (Vec3::ZERO, Vec3::ZERO);
        engine.world.insert(e, Pinned { left: seconds, falling: None });
    }
}

/// Every prop, with its body.
fn props(engine: &mut Engine) -> Vec<(Entity, BodyId)> {
    engine.world.query::<(&Prop, &Rigid)>().map(|(e, (_, r))| (e, r.0)).collect()
}

/// Do something to the speed of every loose prop near a place, given the way to it. Returns how many there were.
fn stir(engine: &mut Engine, at: Vec3, except: Option<Entity>, mut f: impl FnMut(Vec3, &mut Vec3) -> bool) -> usize {
    let mut n = 0;
    for (e, id) in props(engine) {
        let b = engine.physics.body(id);
        let to = b.pos - at;
        // What is pinned stays put.
        if Some(e) == except || to.len() > REACH || b.kind != BodyKind::Dynamic || b.is_held() {
            continue;
        }
        let mut vel = b.vel;
        if f(to, &mut vel) {
            engine.physics.body_mut(id).vel = vel;
            n += 1;
        }
    }
    n
}

fn shockwave(engine: &mut Engine, at: Vec3, strength: f32, except: Option<Entity>) -> usize {
    stir(engine, at, except, |to, vel| {
        let dir = if to.len2() > 1e-8 { to.normalize() } else { Vec3::Y };
        *vel += (dir + Vec3::Y * 0.6) * (strength * (1.0 - to.len() / REACH));
        true
    })
}

fn implode(engine: &mut Engine, at: Vec3, except: Option<Entity>) -> usize {
    stir(engine, at, except, |to, vel| {
        let far = to.len() >= 0.3;
        if far {
            *vel = to * -1.6 + Vec3::Y * 2.5;
        }
        far
    })
}

/// How fast to go up to rise this many metres.
fn leap_speed(metres: f32) -> f32 {
    (2.0 * 9.8 * metres).sqrt()
}

#[derive(Default)]
pub struct Direct {
    tick: f32,
}

impl Direct {
    pub fn update(&mut self, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx) {
        for cast in shared.direct.clone() {
            act(&cast, engine, shared, fx);
        }
        wear_off(engine);
        steer_tethered(engine);
        steer_possessed(engine);

        self.tick += engine.dt;
        if self.tick < 0.07 {
            return;
        }
        self.tick = 0.0;
        let fields: Vec<(Vec3, &str)> =
            engine.world.query::<(&Field, &Prop, &Transform)>().map(|(_, (f, _, t))| (t.pos, f.kind)).collect();
        for (at, kind) in fields {
            let b = Burst::new(at, field_color(kind), 3).life(0.8).size(0.015).speed(0.5).radius(FIELD_RADIUS * 0.5);
            fx.burst(engine, if kind == "Attract" { b.inward() } else { b });
        }
    }
}

fn act(cast: &DirectCast, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx) {
    let color = verb_color(cast.steps.last().map_or("Force", |s| s.verb));
    let at = cast.aim.body.and_then(|e| engine.body(e)).map(|b| b.pos);
    let done: Result<Vec<String>, &str> = cast
        .steps
        .iter()
        .map(|step| match cast.aim.body {
            Some(e) => on_prop(step, e, cast, engine, fx),
            None => on_world(step, cast, engine, fx),
        })
        .collect();
    let names: Vec<&str> = cast.steps.iter().map(|s| s.form).collect();
    match done {
        Ok(notes) => {
            if let Some(at) = at {
                fx.burst(engine, Burst::new(at, color, 24).speed(1.6).life(0.6));
            }
            engine.haptic(cast.side, 0.7, 0.05);
            event!("direct {}: {}", names.join("."), notes.join(", "));
            shared.notices.push(Notice::new(names.join(" > "), notes.join("  -  "), color));
        }
        Err(why) => {
            engine.haptic(cast.side, 0.8, 0.12);
            event!("fizzle: {why}");
            shared.notices.push(Notice::new("Fizzle", why, FIZZLE));
        }
    }
}

fn on_world(step: &Step, cast: &DirectCast, engine: &mut Engine, fx: &mut Fx) -> Result<String, &'static str> {
    let color = verb_color(step.verb);
    let (at, p) = (cast.aim.point, &step.params);
    Ok(match (step.verb, step.form) {
        ("Force", "Pull") if cast.aim.hit => {
            let to = landing(engine, at, cast.aim.normal);
            grapple(engine, to);
            fx.burst(engine, Burst::new(at, color, 30).speed(1.5).life(0.7));
            event!("grapple to ({:.1}, {:.1}, {:.1})", to.x, to.y, to.z);
            "Grapple".into()
        }
        ("Force", "Lift") => {
            let h = p.lift.unwrap_or(2.5).max(0.5);
            engine.player.leap(h);
            event!("leap {h:.1}");
            format!("Leap {h:.1} m")
        }
        ("Force", "Push") | ("Divide", "Scatter") => {
            let n = shockwave(engine, at, p.speed.unwrap_or(5.0), None);
            fx.burst(engine, Burst::new(at, color, 40).speed(4.0).life(0.5));
            format!("Shockwave  -  {n} props")
        }
        ("Force", "Compress") | ("Influence", "Attract") => {
            let n = implode(engine, at, None);
            fx.burst(engine, Burst::new(at, color, 40).speed(1.2).life(0.8).radius(2.5).inward());
            format!("Gathered {n} props")
        }
        ("Force", "Pull") => return Err("Aim at the ground, a rock or a tree to grapple"),
        ("Break", _) => return Err("Aim at a prop or a creation"),
        _ => return Err("Aim at a prop, or begin with Create"),
    })
}

/// Where a grapple lands: on top of what it hit, over ledges up to 6 m higher, or hanging just off a wall that is taller.
fn landing(engine: &Engine, at: Vec3, normal: Vec3) -> Vec3 {
    if normal.y > 0.6 {
        return at + Vec3::Y * 0.02;
    }
    let out = if normal.flat().len2() > 1e-6 { normal.flat().normalize() } else { Vec3::ZERO };
    let firm = |b: &BodyState| b.kind != BodyKind::Dynamic && !b.is_sensor() && !b.is_held();
    for inset in [0.35, 0.7, 1.2] {
        let above = at - out * inset + Vec3::Y * 6.0;
        if let Some(h) = engine.physics.raycast_where(above, -Vec3::Y, 8.0, firm)
            && h.normal.y > 0.6
            && h.point.y > at.y - 0.3
        {
            return h.point + Vec3::Y * 0.02;
        }
    }
    let off = at + normal * 0.45 - Vec3::Y * 1.2;
    vec3(off.x, off.y.max(height(off.x, off.z) + 0.02), off.z)
}

fn on_prop(step: &Step, e: Entity, cast: &DirectCast, engine: &mut Engine, fx: &mut Fx) -> Result<String, &'static str> {
    const GONE: &str = "It slipped away";
    let id = engine.world.get::<Rigid>(e).ok_or(GONE)?.0;
    let p = &step.params;
    // A throw or a tug works on what is pinned too: it comes loose.
    if matches!(step.form, "Lift" | "Push" | "Pull" | "Self" | "Ground") {
        loosen(engine, e);
    }
    let head = engine.input.head.pos;
    let b = engine.physics.body_mut(id);
    let (at, rot, mass) = (b.pos, b.rot, b.mass());
    Ok(match (step.verb, step.form) {
        ("Force", "Lift") => {
            let h = p.lift.unwrap_or(2.0).max(0.3);
            b.vel.y = leap_speed(h);
            format!("Lift {h:.1} m")
        }
        ("Force", "Push") => {
            let s = p.speed.unwrap_or(5.0);
            b.vel += cast.aim.dir * s + Vec3::Y * (s * 0.25);
            format!("Push {s:.1} m/s")
        }
        ("Force", "Pull") => {
            let s = p.speed.unwrap_or(5.0);
            b.vel = (head - at).normalize() * s + Vec3::Y * 2.5;
            format!("Pull {s:.1} m/s")
        }
        ("Force", "Spin") => {
            let s = p.spin.unwrap_or(4.0) * 2.0;
            b.ang = Vec3::Y * s;
            format!("Spin {s:.1} rad/s")
        }
        ("Force", _) => format!("Gathered {}", implode(engine, at, Some(e))),
        ("Bind", "Self") => {
            let old: Vec<Entity> = engine.world.query::<(&Tethered,)>().map(|t| t.0).collect();
            old.into_iter().for_each(|o| engine.world.remove::<Tethered>(o));
            engine.world.insert(e, Tethered(cast.side));
            "Tethered  -  pull the trigger to throw".into()
        }
        ("Bind", "Ground") => {
            b.vel = vec3(0.0, -14.0, 0.0);
            engine.world.insert(e, Pinned { left: EFFECT_SECONDS * 0.5, falling: Some(2.0) });
            "Bound to the ground".into()
        }
        ("Bind", "Target") => {
            pin(engine, e, EFFECT_SECONDS);
            "Pinned in the air".into()
        }
        ("Bind", _) => {
            let joined = |engine: &Engine, o: BodyId| engine.physics.joints().iter().any(|j| (j.a, j.b) == (id, o) || (j.b, j.a) == (id, o));
            let near = props(engine)
                .into_iter()
                .filter(|(o, body)| *o != e && !joined(engine, *body))
                .map(|(_, body)| (body, engine.physics.body(body).pos.distance(at)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((other, far)) = near.filter(|n| n.1 < 2.5) else { return Err("Nothing near enough to bind together") };
            engine.physics.weld(id, other);
            format!("Glued ({far:.1} m)")
        }
        ("Transform", "Grow" | "Shrink") => {
            let k = p.scale.unwrap_or(if step.form == "Grow" { 1.4 } else { 1.0 / 1.4 });
            let old = engine.world.get::<Transform>(e).ok_or(GONE)?.scale;
            let new = (old * k).max(Vec3::splat(0.08)).min(Vec3::splat(3.0));
            let by = vec3(new.x / old.x, new.y / old.y, new.z / old.z);
            grow(engine, e, id, by);
            engine.physics.set_mass(id, mass * by.x.powi(3));
            format!("{:.1}x size", by.x)
        }
        ("Transform", "Harden") => {
            b.restitution = 0.0;
            engine.physics.set_mass(id, mass * 4.0);
            "Heavy as iron".into()
        }
        ("Transform", "Soften") => {
            b.restitution = 0.95;
            engine.physics.set_mass(id, mass * 0.5);
            "Bouncy".into()
        }
        ("Transform", _) => {
            pin(engine, e, 6.0);
            fx.burst(engine, Burst::new(at, vec3(0.65, 0.95, 1.0), 30).speed(0.8).life(1.0));
            "Frozen for 6 s".into()
        }
        ("Divide", "Duplicate" | "Split") => {
            let split = step.form == "Split";
            let copies = if split { 1 } else { step.count.clamp(2, 8) - 1 };
            if split {
                grow(engine, e, id, Vec3::splat(0.5f32.cbrt()));
            }
            for i in 0..copies {
                let side = if i % 2 == 0 { 0.5 } else { -0.5 };
                let off = vec3((i as f32 + 1.0) * side, 0.4 + 0.2 * i as f32, 0.0);
                let to = at + Quat::rot_y(fx.dice.range(0.0, std::f32::consts::TAU)) * off;
                spawn_copy(engine, e, "Copy", 1.0, Transform::new(to, rot), mass, Vec3::Y * 1.5);
            }
            if split { "Split in two".into() } else { format!("{} copies", copies + 1) }
        }
        ("Divide", _) => format!("Scattered {}", shockwave(engine, at, p.speed.unwrap_or(5.0), Some(e))),
        ("Animate", motion) => {
            loosen(engine, e);
            engine.world.insert(e, Possessed { motion, left: EFFECT_SECONDS, age: 0.0, home: at });
            format!("{motion} for {EFFECT_SECONDS:.0} s")
        }
        ("Influence", kind) => {
            engine.world.insert(e, Field { kind, left: EFFECT_SECONDS });
            if kind == "Attract" { "A gravity well  -  throw it!".into() } else { format!("{kind} field") }
        }
        ("Break", "Shatter") => {
            fx.burst(engine, Burst::new(at, vec3(0.85, 0.7, 0.5), 50).speed(3.5).life(0.8).size(0.03));
            for _ in 0..4 {
                let to = Transform::at(at + fx.dice.unit() * 0.15);
                let vel = fx.dice.unit() * 3.0 + Vec3::Y * 2.0;
                spawn_copy(engine, e, "Shard", 0.4, to, 0.3, vel);
            }
            engine.despawn(e);
            "Shattered".into()
        }
        ("Break", "Dispel" | "Sever") => {
            let cut = free(engine, e);
            if step.form == "Sever" { format!("{cut} bonds cut") } else { "Freed of spells".into() }
        }
        ("Break", _) => return Err("Undo works on creations"),
        _ => return Err("Cast Reveal on its own"),
    })
}

/// Resize a prop, making room under it if it lies loose on the ground.
fn grow(engine: &mut Engine, e: Entity, id: BodyId, by: Vec3) {
    let half = |engine: &Engine| {
        let b = engine.physics.body(id);
        b.shape.world_half(&Mat3::from_quat(b.rot)).y
    };
    let was = half(engine);
    engine.resize(e, by);
    let more = half(engine) - was;
    let b = engine.physics.body(id);
    if more > 0.0 && b.kind == BodyKind::Dynamic && !b.is_held() && !glued(engine, e) {
        let (pos, rot) = (b.pos + Vec3::Y * more, b.rot);
        engine.teleport(e, pos, rot);
    }
}

/// A new prop that looks and feels like this one, `size` times as big.
fn spawn_copy(engine: &mut Engine, like: Entity, called: &str, size: f32, at: Transform, mass: f32, vel: Vec3) {
    let Some(shape) = engine.body(like).map(|b| b.shape.scaled(Vec3::splat(size))) else { return };
    let scale = engine.world.get::<Transform>(like).map_or(Vec3::ONE, |t| t.scale);
    let e = engine.world.spawn((at.scaled(scale * size), Prop, Name(called.into()), Grabbable::default()));
    if let Some(p) = engine.world.get::<Painted>(like).copied() {
        engine.world.insert(e, p);
    }
    engine.attach_body(e, &Body::dynamic(shape).mass(mass).friction(0.7).bounce(0.15).velocity(vel));
}

/// Spells on props run out.
fn wear_off(engine: &mut Engine) {
    let dt = engine.dt;
    let pinned: Vec<(Entity, Pinned)> = engine.world.query::<(&Pinned,)>().map(|(e, (p,))| (e, *p)).collect();
    for (e, mut p) in pinned {
        if let Some(left) = p.falling {
            // It was sent down fast: once it no longer goes that way, it has landed.
            let landed = left <= 0.0 || engine.body(e).is_none_or(|b| b.vel.y > -2.0);
            if landed {
                pin(engine, e, p.left);
                continue;
            }
            p.falling = Some(left - dt);
        } else {
            p.left -= dt;
            if p.left <= 0.0 {
                loosen(engine, e);
                continue;
            }
        }
        engine.world.insert(e, p);
    }
    let mut over = Vec::new();
    for (e, (f,)) in engine.world.query::<(&mut Field,)>() {
        f.left -= dt;
        over.extend((f.left <= 0.0).then_some(e));
    }
    over.drain(..).for_each(|e| engine.world.remove::<Field>(e));
    for (e, (p,)) in engine.world.query::<(&mut Possessed,)>() {
        (p.left, p.age) = (p.left - dt, p.age + dt);
        over.extend((p.left <= 0.0).then_some(e));
    }
    over.drain(..).for_each(|e| engine.world.remove::<Possessed>(e));
}

/// The tethered prop flies to a spot 2.4 m along the aim.
fn steer_tethered(engine: &mut Engine) {
    let Some((e, side)) = engine.world.query::<(&Tethered,)>().next().map(|(e, (t,))| (e, t.0)) else { return };
    let hand = engine.input.hand(side);
    let ray = if engine.input.flat || !hand.tracked { engine.input.head } else { hand.aim };
    let goal = ray.pos + ray.forward() * 2.4;
    let dt = engine.dt;
    let Some(b) = engine.body_mut(e).filter(|b| !b.is_held()) else {
        // Somebody took it.
        return engine.world.remove::<Tethered>(e);
    };
    // The feel of 90 steps a second, at any rate.
    let want = ((goal - b.pos) * 22.5f32.min(0.9 / dt)).clamp_len(25.0);
    b.vel = b.vel.lerp(want, 1.0 - 0.5f32.powf(dt * 90.0));
    b.ang *= 0.9f32.powf(dt * 90.0);
}

/// Possessed props make for where they want to be, holding themselves up against gravity.
fn steer_possessed(engine: &mut Engine) {
    let list: Vec<(Entity, Possessed)> = engine.world.query::<(&Possessed,)>().map(|(e, (p,))| (e, *p)).collect();
    if list.is_empty() {
        return;
    }
    let (dt, head) = (engine.dt, engine.input.head);
    let ahead = if head.forward().flat().len2() > 1e-6 { head.forward().flat().normalize() } else { -Vec3::Z };
    let others: Vec<Vec3> = props(engine)
        .into_iter()
        .filter(|(e, _)| !engine.world.has::<Possessed>(*e))
        .map(|(_, id)| engine.physics.body(id).pos)
        .collect();
    let up = -engine.physics.gravity * dt;
    for (e, p) in list {
        let Some(b) = engine.body_mut(e).filter(|b| !b.is_held()) else { continue };
        let (t, home) = (p.age, p.home);
        let goal = match p.motion {
            "Orbit" => head.pos + vec3((t * 1.2).cos() * 2.0, -0.3 + 0.3 * (t * 2.0).sin(), (t * 1.2).sin() * 2.0),
            "Follow" => head.pos + ahead * 1.6 - Vec3::Y * 0.4,
            "Seek" => {
                let near = others.iter().min_by(|x, y| x.distance(b.pos).total_cmp(&y.distance(b.pos)));
                near.map_or(home, |p| *p + Vec3::Y * 0.3)
            }
            "Wander" => home + vec3((t * 0.5).sin() * 3.0, 1.2 + 0.4 * (t * 1.3).sin(), (t * 0.37).cos() * 3.0),
            _ => home + Vec3::Y * (0.6 + 0.6 * (t * 3.0).sin().abs()),
        };
        b.vel = b.vel.lerp((goal - b.pos) * 3.0, (dt * 6.0).min(1.0)) + up;
    }
}

//! What you can push, grab and cast at in the practice yard: owls, caskets, lotus crocks and the golden chest on the
//! lantern house; the bodies of the runestones; and putting it all back (js/bodies.js, config.js, spellbook.js).

use super::*;
use crate::shared::{Ground, Home, Prop, Runestone};

pub struct Props;

/// js/bodies.js: how a prop slides, bounces and slows down.
fn prop_body(shape: Shape, mass: f32) -> Body {
    Body::dynamic(shape).mass(mass).friction(0.7).bounce(0.15).drag(0.05, 0.4)
}

/// Turned so that +Z faces the common (js/bodies.js `lookAt(0, y, 0)`).
fn facing_common(at: Vec3) -> Quat {
    Quat::rot_y((-at.x).atan2(-at.z))
}

/// js/spellbook.js: x and z of the three slabs.
pub const RUNESTONES: [V2; 3] = [v2(5.5, -8.5), v2(-9.5, 3.0), v2(2.5, 10.5)];

/// The middles of the runestones, each 2.4 x 2.8 x 0.45 m, facing the common.
pub fn runestones() -> [Transform; 3] {
    RUNESTONES.map(|s| {
        let at = vec3(s.x, 1.4, s.y);
        Transform::new(at, facing_common(at))
    })
}

pub fn spawn(b: &mut Build) -> Props {
    // js/bodies.js `paintedProp`: the colours in the models are dark, to be lit.
    let look = b.look(Look::lambert().color(Vec3::splat(1.43)));
    let [owl, casket, lotus] = ["Guardian", "Casket", "Lotus"].map(|m| {
        let model = b.model(m).clone();
        b.engine.render.add_painted(&model)
    });
    let mut put = |name: String, mesh: MeshId, pos: Vec3, scale: f32, shape: Shape, mass: f32, tint: u32| {
        let at = Transform::new(pos, facing_common(pos)).scaled(Vec3::splat(scale));
        let looks = Painted::new(mesh, look).tint(hex(tint));
        let e = b.engine.world.spawn((at, looks, Name(name), Prop, Home(at, mass), Grabbable::default()));
        b.engine.attach_body(e, &prop_body(shape.scaled(at.scale), mass));
    };
    // The shapes are the models' own bounds, as js/bodies.js `colliderDesc` measures them.
    let up = |s: V2, h: f32| on_ground(s.x, s.y) + Vec3::Y * h;
    for (i, &s) in DUMMY_SPOTS.iter().enumerate() {
        put(format!("Owl{i}"), owl, up(s, 0.85), 1.0, Shape::Capsule { half: 0.532, radius: 0.318 }, 6.0, 0xffffff);
    }
    let casket_shape = Shape::cuboid(vec3(1.0, 1.02, 1.015));
    for (i, &s) in CRATE_SPOTS.iter().enumerate() {
        put(format!("Casket{i}"), casket, up(s, 0.31), 0.6, casket_shape.clone(), 3.0, 0xffffff);
    }
    for (i, &s) in BARREL_SPOTS.iter().enumerate() {
        put(format!("Lotus{i}"), lotus, up(s, 0.4), 1.0, Shape::cylinder(0.345, 0.58), 4.0, 0xffffff);
    }
    put("Chest".into(), casket, vec3(LEDGE.x, 3.25, LEDGE.y), 0.5, casket_shape, 3.0, 0xe0b13a);

    // What is carved on them is `yard`'s.
    for (i, at) in runestones().into_iter().enumerate() {
        let e = b.engine.world.spawn((at, Runestone(i), Ground, Name(format!("Runestone{i}"))));
        b.engine.attach_body(e, &Body::fixed(Shape::cuboid(vec3(2.4, 2.8, 0.45))).friction(0.8));
    }
    Props
}

impl Area for Props {
    fn update(&mut self, now: &mut Now) {
        if now.shared.reset {
            reset(now.engine);
        }
    }
}

/// js/input.js `resetYard`: every prop goes home as it was made, whatever spells did to it, and so does the player.
fn reset(engine: &mut Engine) {
    let props: Vec<_> = engine.world.query::<(&Prop, &Home, &Transform)>().map(|(e, (_, h, t))| (e, *h, t.scale)).collect();
    for (e, Home(at, mass), scale) in props {
        engine.teleport(e, at.pos, at.rot);
        if scale != at.scale {
            engine.resize(e, vec3(at.scale.x / scale.x, at.scale.y / scale.y, at.scale.z / scale.z));
        }
        let Some(&Rigid(id)) = engine.world.get::<Rigid>(e) else { continue };
        engine.physics.unweld_all(id);
        engine.physics.set_kind(id, BodyKind::Dynamic);
        engine.physics.set_mass(id, mass);
        let fresh = prop_body(Shape::Sphere(1.0), mass);
        let b = engine.physics.body_mut(id);
        (b.vel, b.ang, b.gravity) = (Vec3::ZERO, Vec3::ZERO, 1.0);
        (b.friction, b.restitution, b.drag, b.spin_drag) = (fresh.friction, fresh.restitution, fresh.drag, fresh.spin_drag);
    }
    engine.player.halt();
    engine.input.rig = Transform::at(on_ground(SPAWN.x, SPAWN.z));
}

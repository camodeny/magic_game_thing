//! TEST ONLY: boxes for props, slabs for runestones and a plain lawn, until the garden has its own. To drop it, delete
//! this file and the lines in `lib.rs` that mention `stand_in`; the tests find props by name (`Owl1`, `Casket0`).
//! The page turns it on with `noodle.state.knobs[3] = 1`.

use crate::shared::*;
use crate::world::*;
use noodle::prelude::*;

pub fn spawn(engine: &mut Engine) {
    let look = engine.render.add_look(Look::toon(0.3));
    let cube = engine.render.add_painted(&Mesh::unit_box());
    let mut put = |name: String, spot: V2, up: f32, size: Vec3, shape: Shape, mass: f32, color: u32| {
        let at = vec3(spot.x, height(spot.x, spot.y) + up, spot.y);
        let t = Transform::new(at, Quat::rot_y((-at.x).atan2(-at.z))).scaled(size);
        let e = engine.world.spawn((t, Painted::new(cube, look).tint(hex(color)), Name(name), Prop, Home(t, mass), Grabbable::default()));
        engine.attach_body(e, &Body::dynamic(shape).mass(mass).friction(0.7).bounce(0.15));
    };
    for (i, p) in DUMMY_SPOTS.into_iter().enumerate() {
        put(format!("Owl{i}"), p, 0.86, vec3(0.6, 1.7, 0.6), Shape::Capsule { radius: 0.31, half: 0.55 }, 6.0, 0x6a4a9a);
    }
    for (i, p) in CRATE_SPOTS.into_iter().enumerate() {
        put(format!("Casket{i}"), p, 0.31, vec3(0.6, 0.612, 0.609), Shape::cuboid(vec3(0.6, 0.612, 0.609)), 3.0, 0x7a2a3a);
    }
    for (i, p) in BARREL_SPOTS.into_iter().enumerate() {
        put(format!("Lotus{i}"), p, 0.4, vec3(0.69, 0.58, 0.69), Shape::cylinder(0.345, 0.58), 4.0, 0x2a9a8a);
    }
    for (i, (x, z)) in [(5.5, -8.5), (-9.5, 3.0), (2.5, 10.5)].into_iter().enumerate() {
        let size = vec3(2.4, 2.8, 0.45);
        let t = Transform::new(vec3(x, 1.4, z), Quat::rot_y((-x as f32).atan2(-z))).scaled(size);
        let e = engine.world.spawn((t, Painted::new(cube, look).tint(hex(0x6a4a62)), Runestone(i), Ground));
        engine.attach_body(e, &Body::fixed(Shape::cuboid(size)));
    }
    lawn(engine);
}

fn lawn(engine: &mut Engine) {
    let (n, half) = (121u32, 60.0);
    let mut m = Mesh::default();
    for i in 0..n * n {
        let (x, z) = ((i % n) as f32 - half, (i / n) as f32 - half);
        let v = m.vertex(vec3(x, height(x, z), z), Vec3::Y);
        let k = 0.5 + 0.5 * (x * 0.9).sin() * (z * 0.7).cos();
        m.vertices[v as usize].color = pack_shade(hex(0x6f8f3e).lerp(hex(0x8fae5a), k), 1.0);
    }
    for i in (0..n * (n - 1)).filter(|i| i % n < n - 1) {
        m.indices.extend([i, i + n, i + 1, i + 1, i + n, i + n + 1]);
    }
    let mesh = engine.render.add_painted(&m.smooth_shaded());
    let look = engine.render.add_look(Look::lambert());
    engine.world.spawn((Transform::default(), Painted::new(mesh, look).casts(Casts::No)));
}

/// Send the props home, as the garden will.
pub fn reset(engine: &mut Engine) {
    let homes: Vec<(Entity, Home)> = engine.world.query::<(&Home,)>().map(|(e, (h,))| (e, *h)).collect();
    for (e, Home(at, mass)) in homes {
        let was = engine.world.get::<Transform>(e).unwrap().scale;
        engine.resize(e, vec3(at.scale.x / was.x, at.scale.y / was.y, at.scale.z / was.z));
        engine.teleport(e, at.pos, at.rot);
        let id = engine.world.get::<Rigid>(e).unwrap().0;
        engine.physics.set_mass(id, mass);
        let b = engine.physics.body_mut(id);
        (b.vel, b.ang, b.restitution) = (Vec3::ZERO, Vec3::ZERO, 0.15);
    }
}

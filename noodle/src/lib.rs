//! Rune Rings: weave spells from verbs and forms by moving a hand through floating rings.
//!
//! So far only the rules of the magic (`spell`) and an empty meadow with a few boxes to throw.

pub mod spell;

use anvil::prelude::*;

anvil::game!(RuneRings);

struct RuneRings;

impl Game for RuneRings {
    fn new(engine: &mut Engine) -> Self {
        engine.render.env = Environment {
            sun_dir: vec3(0.4, 1.0, 0.3).normalize(),
            sun_color: vec3(2.6, 2.4, 2.1),
            sky: srgb(0.52, 0.7, 0.92),
            shadows: true,
            ..Default::default()
        };
        let size = vec3(40.0, 1.0, 40.0);
        let grass = Model { fixed: true, ..Model::new(engine.render.cube, Material::rgb(0.42, 0.6, 0.32).metal(0.0, 0.9)) };
        engine.spawn_solid(Transform::xyz(0.0, -0.5, 0.0).scaled(size), grass, &Body::fixed(Shape::cuboid(size)));
        for i in 0..5 {
            let size = Vec3::splat(0.25 + 0.05 * i as f32);
            let at = Transform::xyz(i as f32 * 0.6 - 1.2, size.y * 0.5, -1.5).scaled(size);
            let look = Model::new(engine.render.cube, Material::rgb(0.8, 0.55 - 0.06 * i as f32, 0.3));
            let e = engine.spawn_solid(at, look, &Body::dynamic(Shape::cuboid(size)).mass(3.0).friction(0.7).bounce(0.15));
            engine.world.insert(e, Grabbable::default());
        }
        engine.input.rig.pos = vec3(0.0, 0.0, 1.0);
        engine.player.on_foot = true;
        RuneRings
    }

    fn update(&mut self, _: &mut Engine) {}
}

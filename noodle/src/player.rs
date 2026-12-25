//! The player's body. The engine makes it stand, fall, leap, fly and ride (`noodle::player`); this adds the grapple's pace,
//! a way back from under the world, and news of what they stand on.

use crate::event;
use crate::weave::WeavePart;
use crate::world::{SPAWN, height};
use noodle::prelude::*;

#[derive(Default)]
pub struct Motion {
    /// The creation under their feet.
    riding: Option<Entity>,
    flying: bool,
}

/// Zip along a line to a spot.
pub fn grapple(engine: &mut Engine, to: Vec3) {
    let far = to.distance(engine.feet());
    engine.player.glide_to(to, 0.35 + far * 0.025);
}

/// Back to the start, standing still.
pub fn go_home(engine: &mut Engine) {
    engine.input.rig = Transform::at(vec3(SPAWN.x, height(SPAWN.x, SPAWN.z), SPAWN.z));
    engine.player.halt();
}

/// An entity as it is written in the log.
pub fn name(e: Entity) -> String {
    format!("{}v{}", e.index, e.generation)
}

impl Motion {
    pub fn update(&mut self, engine: &mut Engine) {
        // Gently in a headset.
        engine.walk_speed = if engine.input.flat { 2.5 } else { 2.0 };
        if engine.input.rig.pos.y < -40.0 {
            go_home(engine);
            event!("fell off the map");
        }
    }

    pub fn after_physics(&mut self, engine: &mut Engine) {
        let feet = engine.feet();
        let flying = engine.player.gliding();
        if self.flying && !flying {
            event!("grapple landed at ({:.1}, {:.1}, {:.1})", feet.x, feet.y, feet.z);
        }
        self.flying = flying;

        let under = engine.player.standing_on.and_then(|id| engine.physics.get(id)?.entity);
        let riding = under.and_then(|e| engine.world.get::<WeavePart>(e)).map(|p| p.0);
        if riding != self.riding {
            match riding {
                Some(e) => event!("standing on creation {} at ({:.1}, {:.1}, {:.1})", name(e), feet.x, feet.y, feet.z),
                None => event!("stepped off creation"),
            }
        }
        self.riding = riding;
    }
}

//! Rune Rings: weave spells from verbs and forms by moving a hand through floating rings, in a painted garden.

pub mod shared;
pub mod spell;
pub mod world;

use noodle::prelude::*;
use shared::Shared;
use world::Garden;

noodle::game!(RuneRings);

struct RuneRings {
    shared: Shared,
    garden: Garden,
}

impl Game for RuneRings {
    fn new(engine: &mut Engine) -> Self {
        RuneRings { shared: Shared::default(), garden: Garden::new(engine) }
    }

    fn update(&mut self, engine: &mut Engine) {
        self.shared.begin_frame();
        self.garden.before_magic(engine);
        // The magic goes here.
        self.shared.note_wake(engine.time);
        self.garden.update(engine, &mut self.shared);
    }
}

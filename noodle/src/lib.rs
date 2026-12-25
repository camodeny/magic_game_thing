//! Rune Rings: weave spells from verbs and forms by moving a hand through floating rings, in a painted garden.

pub mod cast;
pub mod direct;
pub mod fx;
pub mod player;
pub mod shared;
pub mod spell;
pub mod stand_in;
pub mod text;
pub mod weave;
pub mod world;

use noodle::prelude::*;
use shared::Shared;
use world::Garden;

noodle::game!(RuneRings);

pub struct RuneRings {
    pub shared: Shared,
    pub cast: cast::Cast,
    pub weaves: weave::Weaves,
    pub words: text::Words,
    direct: direct::Direct,
    motion: player::Motion,
    fx: fx::Fx,
    forms: weave::Forms,
    garden: Garden,
    /// Test only: see `stand_in.rs`.
    pub stand_ins: bool,
}

impl Game for RuneRings {
    fn new(engine: &mut Engine) -> Self {
        // The game draws its own.
        engine.show_hands = false;
        engine.show_lasers = false;
        let mut shared = Shared::default();
        RuneRings {
            cast: Default::default(),
            weaves: Default::default(),
            words: text::Words::new(engine, &mut shared),
            direct: Default::default(),
            motion: Default::default(),
            fx: fx::Fx::new(engine),
            forms: weave::Forms::new(engine),
            garden: Garden::new(engine),
            stand_ins: false,
            shared,
        }
    }

    fn update(&mut self, engine: &mut Engine) {
        let shared = &mut self.shared;
        shared.begin_frame();
        if engine.knobs[3] == 1.0 && !self.stand_ins {
            stand_in::spawn(engine);
            self.stand_ins = true;
        }
        self.motion.update(engine);
        self.cast.update(engine, shared, &mut self.fx, &mut self.words);
        self.weaves.update(engine, shared, &mut self.fx, &self.forms, &mut self.words);
        self.direct.update(engine, shared, &mut self.fx);
        if !self.cast.active() && Side::BOTH.iter().any(|s| engine.input.hand(*s).menu.just_pressed) {
            self.weaves.reset(engine, shared);
        }
        if shared.reset && self.stand_ins {
            stand_in::reset(engine);
        }
        shared.note_wake(engine.time);
        self.garden.update(engine, shared);
        // The garden has news too.
        self.words.update(engine, shared, self.cast.active());
    }

    fn after_physics(&mut self, engine: &mut Engine) {
        self.motion.after_physics(engine);
        self.fx.draw_hands(engine);
        self.weaves.draw(engine, &self.fx, &self.forms);
        self.cast.draw(engine, &self.fx, &self.words);
        self.words.draw(engine);
    }
}

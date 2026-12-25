//! What the magic and the garden know about each other: marks on things, and news of the frame.
//!
//! The magic (`cast`, `weave`, `direct`, `player`, `text`, `fx`) runs first each frame and leaves news in [`Shared`];
//! the garden (`world`) reads it. Everything in `Shared` but `wake` and `book` is gone by the next frame.

use crate::spell::Step;
use noodle::prelude::*;

/// Component: something movable in the garden. Spells and fields push these around.
#[derive(Clone, Copy, Debug)]
pub struct Prop;
/// Component: where a prop lives, and its mass, so that a reset can send it home. Copies made by magic have none.
#[derive(Clone, Copy, Debug)]
pub struct Home(pub Transform, pub f32);
/// Component: a standing stone that shows recipes when you Reveal it.
#[derive(Clone, Copy, Debug)]
pub struct Runestone(pub usize);
/// Component: something to stand on and grapple to.
#[derive(Clone, Copy, Debug)]
pub struct Ground;

/// How far a [`Field`] reaches, in metres.
pub const FIELD_RADIUS: f32 = 4.5;

/// Component: carries an Influence field, centred on its `Transform`. A creation has it on its root entity, a prop on
/// itself. Take it off to end the field.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// A form of Influence: `Attract`, `Repel`, `Slow` or `Accelerate`.
    pub kind: &'static str,
    /// Seconds left. Endless on a creation.
    pub left: f32,
}
/// Component: a prop floating at the end of this hand's aim until a trigger throws it. There is one at most. Take it off
/// to let go.
#[derive(Clone, Copy, Debug)]
pub struct Tethered(pub Side);
/// Component: a prop spelled to stay where it is. Its body is kinematic, so it can be stood on. `direct::free` lets go.
#[derive(Clone, Copy, Debug)]
pub struct Pinned {
    /// Seconds left.
    pub left: f32,
    /// Seconds it may still fall before it counts as landed, for a prop being bound to the ground.
    pub falling: Option<f32>,
}
/// Component: a prop that an Animate form moves about. Take it off to stop it.
#[derive(Clone, Copy, Debug)]
pub struct Possessed {
    pub motion: &'static str,
    pub left: f32,
    pub age: f32,
    pub home: Vec3,
}

/// A short message: above the casting hand in VR, and on screen on the desktop.
#[derive(Clone, Debug)]
pub struct Notice {
    pub title: String,
    pub sub: String,
    /// A screen colour.
    pub color: Vec3,
    /// Stays until replaced (while weaving) instead of fading after a few seconds.
    pub sticky: bool,
}

impl Notice {
    pub fn new(title: impl Into<String>, sub: impl Into<String>, color: Vec3) -> Notice {
        Notice { title: title.into(), sub: sub.into(), color, sticky: false }
    }
}

/// What the aim found when a spell was released.
#[derive(Clone, Copy, Debug, Default)]
pub struct AimHit {
    pub origin: Vec3,
    pub dir: Vec3,
    pub point: Vec3,
    pub normal: Vec3,
    pub hit: bool,
    /// The prop under the aim.
    pub body: Option<Entity>,
    /// The creation under the aim.
    pub weave: Option<Entity>,
    pub runestone: Option<usize>,
    pub open_sky: bool,
}

/// A finished cast: each verb and form, where it was aimed, and the hand that cast it.
#[derive(Clone, Debug)]
pub struct CastReleased {
    pub steps: Vec<Step>,
    pub aim: AimHit,
    pub side: Side,
    pub hand_pos: Vec3,
}

/// A cast with no creation in it: it acts on the prop or the place it was aimed at.
#[derive(Clone, Debug)]
pub struct DirectCast {
    pub steps: Vec<Step>,
    pub aim: AimHit,
    pub side: Side,
}

/// Where the last spell landed, so that scenery can answer it: hares lope toward it, bells swing, seed heads shed.
#[derive(Clone, Copy, Debug)]
pub struct GardenWake {
    pub point: Vec3,
    /// `Engine::time` of the cast.
    pub at: f64,
}

impl GardenWake {
    /// 1 when the spell lands, 0 three seconds later.
    pub fn energy(&self, now: f64) -> f32 {
        (1.0 - (now - self.at) as f32 / 3.0).max(0.0)
    }
}

pub struct Shared {
    pub notices: Vec<Notice>,
    pub released: Vec<CastReleased>,
    pub direct: Vec<DirectCast>,
    /// Someone asked for the garden to be put back as it was.
    pub reset: bool,
    pub wake: GardenWake,
    /// The spellbook's pages, for the lectern and the desktop.
    pub book: Option<TextureId>,
}

impl Default for Shared {
    fn default() -> Shared {
        let wake = GardenWake { point: Vec3::ZERO, at: f64::NEG_INFINITY };
        Shared { notices: vec![], released: vec![], direct: vec![], reset: false, wake, book: None }
    }
}

impl Shared {
    pub(crate) fn begin_frame(&mut self) {
        self.notices.clear();
        self.released.clear();
        self.direct.clear();
        self.reset = false;
    }
    /// After the magic has run: note where its last spell landed.
    pub(crate) fn note_wake(&mut self, now: f64) {
        let aims = self.released.iter().map(|c| c.aim).chain(self.direct.iter().map(|c| c.aim));
        if let Some(a) = aims.filter(|a| a.hit).last() {
            self.wake = GardenWake { point: a.point, at: now };
        }
    }
}

/// Dice that fall the same way every run, so the garden always grows the same. Give each area its own seed.
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// 0 to 1.
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    /// Any direction, all as likely.
    pub fn unit(&mut self) -> Vec3 {
        loop {
            let v = vec3(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            if (1e-4..=1.0).contains(&v.len2()) {
                return v.normalize();
            }
        }
    }
}

/// Log something that happened in play. Scripted tests look for `rune event:`.
#[macro_export]
macro_rules! event {
    ($($t:tt)*) => { noodle::info!("rune event: {}", format!($($t)*)) };
}

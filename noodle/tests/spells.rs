//! Real gestures, real physics, no browser: a pretend headset casts spells and the tests measure what became of them.
//! `cargo test`. What it looks like is `tools/vrtest.mjs`'s business.

use noodle::prelude::*;
use noodle::trial::Trial;
use runerings::shared::*;
use runerings::spell::{FORM_SLOTS, VERBS, WeaveState, forms, slot_dir, verb_dir};
use runerings::weave::Weave;
use runerings::world::height;
use runerings::{RuneRings, direct};

const L: usize = 0;
const R: usize = 1;
/// Where the casting hand starts, in the play space.
const HAND: Vec3 = vec3(0.2, 1.3, -0.4);

struct Play {
    t: Trial<RuneRings>,
    /// Everything the game said, title and subtitle.
    said: Vec<(String, String)>,
}

impl Play {
    fn new() -> Play {
        let mut t = Trial::<RuneRings>::new();
        // The garden grows, props and all, when its models arrive.
        t.give("models/garden.glb", &std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/models/garden.glb")).unwrap());
        let mut p = Play { t, said: vec![] };
        p.t.hands[R].pose = Transform::at(HAND);
        p.t.hands[L].pose = Transform::xyz(-0.25, 1.3, -0.35);
        p.wait(1.0);
        p
    }
    fn wait(&mut self, seconds: f32) {
        for _ in 0..((seconds as f64 * self.t.hz).round() as usize).max(1) {
            self.t.step();
            self.said.extend(self.t.game().shared.notices.iter().map(|n| (n.title.clone(), n.sub.clone())));
        }
    }
    fn e(&mut self) -> &mut Engine {
        self.t.engine()
    }
    /// Point the other hand at a place in the world.
    fn aim(&mut self, at: Vec3) {
        let rig = self.e().input.rig;
        let from = self.t.hands[L].pose.pos;
        let dir = rig.rot.conj() * (at - rig.point(from)).normalize();
        self.t.hands[L].pose.rot = Quat::from_to(-Vec3::Z, dir);
    }
    fn aim_at(&mut self, e: Entity) {
        let at = self.pos(e);
        self.aim(at);
    }
    /// Move the casting hand, as a person would.
    fn reach(&mut self, by: Vec3, seconds: f32) {
        let n = (seconds * 72.0) as usize;
        for _ in 0..n {
            self.t.hands[R].pose.pos += by / n as f32;
            self.wait(0.0);
        }
    }
    fn open(&mut self) {
        self.t.hands[R].pose = Transform::at(HAND);
        self.wait(0.0);
        self.t.hands[R].trigger = 1.0;
        self.wait(0.2);
    }
    fn weave(&mut self, pairs: &str) {
        for pair in pairs.split_whitespace() {
            let (verb, form) = pair.split_once('.').unwrap();
            let v = VERBS.iter().position(|x| *x == verb).unwrap();
            self.reach(verb_dir(v, false).normalize() * 0.15, 0.12);
            self.wait(0.25);
            let slot = FORM_SLOTS[forms(verb).iter().position(|x| *x == form).unwrap()];
            self.reach(slot_dir(slot) * 0.15, 0.12);
            self.wait(0.25);
        }
    }
    fn release(&mut self) {
        self.t.hands[R].trigger = 0.0;
        self.wait(0.0);
    }
    fn cast(&mut self, pairs: &str) {
        self.said.clear();
        self.open();
        self.weave(pairs);
        self.release();
    }
    /// Cast with the last form set by squeezing the grip and moving the hand.
    fn cast_adjusted(&mut self, pairs: &str, by: Vec3, seconds: f32) {
        self.open();
        self.weave(pairs);
        self.t.hands[R].squeeze = 1.0;
        self.wait(0.05);
        self.reach(by, seconds);
        self.t.hands[R].squeeze = 0.0;
        self.wait(0.05);
        self.release();
    }
    fn find(&mut self, name: &str) -> Entity {
        let found = self.e().world.query::<(&Name,)>().find(|(_, (n,))| n.0 == name).map(|n| n.0);
        found.unwrap_or_else(|| panic!("no {name}"))
    }
    fn count(&mut self, name: &str) -> usize {
        self.e().world.query::<(&Name,)>().filter(|(_, (n,))| n.0 == name).count()
    }
    fn pos(&mut self, e: Entity) -> Vec3 {
        self.e().body(e).unwrap().pos
    }
    fn vel(&mut self, e: Entity) -> Vec3 {
        self.e().body(e).unwrap().vel
    }
    fn put(&mut self, e: Entity, at: Vec3) {
        self.e().teleport(e, at, Quat::IDENTITY);
        let b = self.e().body_mut(e).unwrap();
        (b.vel, b.ang) = (Vec3::ZERO, Vec3::ZERO);
    }
    /// Clear the lawn of everything but these.
    fn alone(&mut self, keep: &[Entity]) {
        let all: Vec<Entity> = self.e().world.query::<(&Prop,)>().map(|p| p.0).collect();
        all.into_iter().filter(|e| !keep.contains(e)).for_each(|e| self.e().despawn(e));
    }
    fn last<T>(&self, f: impl FnOnce(&Weave) -> T) -> T {
        f(self.t.game().weaves.list.last().expect("a creation"))
    }
    fn state(&self) -> WeaveState {
        self.last(|w| w.state.clone())
    }
    fn creations(&self) -> usize {
        self.t.game().weaves.list.len()
    }
    /// Where the creation's bodies really are.
    fn parts(&mut self) -> Vec<Vec3> {
        let list: Vec<Entity> = self.last(|w| w.parts.iter().chain(&w.stones).copied().collect());
        list.into_iter().map(|e| self.pos(e)).collect()
    }
    fn feet(&mut self) -> Vec3 {
        self.e().feet()
    }
    fn on_creation(&mut self) -> bool {
        let e = self.e();
        let under = e.player.standing_on.and_then(|id| e.physics.get(id)?.entity);
        under.is_some_and(|x| e.world.has::<runerings::weave::WeavePart>(x))
    }
    fn heard(&self, what: &str) -> bool {
        self.said.iter().any(|(a, b)| a.contains(what) || b.contains(what))
    }
}

fn near(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() <= by, "{a} should be within {by} of {b}");
}
fn close(a: Vec3, b: Vec3, by: f32) {
    assert!(a.distance(b) <= by, "{a:?} should be within {by} of {b:?}");
}

/// Bare lawn ahead and to the left, clear of props and stones.
const LAWN: Vec3 = vec3(-1.0, 0.0, -2.5);

// ---- the rings

#[test]
fn every_rune_can_be_reached_by_hand() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    for verb in VERBS {
        for form in forms(verb) {
            p.open();
            p.weave(&format!("{verb}.{form}"));
            {
                let g = p.t.game();
                let c = g.cast.casting.as_ref().expect("still casting");
                assert_eq!((c.verbs.as_slice(), c.steps[0].form), (&[verb][..], *form));
            }
            // Backing out into a verb without a form drops the spell.
            p.reach(verb_dir(1, false).normalize() * 0.15, 0.12);
            p.release();
            assert!(p.heard("Incomplete weave cancelled"));
        }
    }
    assert_eq!(p.creations(), 0);
}

#[test]
fn the_rings_stay_with_a_moving_player() {
    let mut p = Play::new();
    p.open();
    // Walking and turning with the trigger held isn't a gesture.
    p.t.hands[L].stick = [0.0, 1.0];
    p.wait(1.0);
    p.t.hands[L].stick = [0.0, 0.0];
    p.t.hands[R].stick = [1.0, 0.0];
    p.wait(0.2);
    p.t.hands[R].stick = [0.0, 0.0];
    assert!(p.feet().z < -1.8);
    assert!(p.t.game().cast.casting.as_ref().unwrap().verbs.is_empty());
    p.weave("Create.Light");
    assert_eq!(p.t.game().cast.casting.as_ref().unwrap().steps.len(), 1);
}

#[test]
fn a_hand_out_of_sight_waits() {
    let mut p = Play::new();
    p.aim(LAWN);
    p.open();
    p.weave("Create.Stone");
    // Gone for half a second, trigger and all.
    p.t.hands[R].tracked = false;
    p.wait(0.5);
    p.t.hands[R].tracked = true;
    p.wait(0.1);
    assert_eq!((p.creations(), p.t.game().cast.active()), (0, true));
    p.release();
    assert_eq!(p.creations(), 1);
    // For good: the spell is dropped, and the hand works again afterwards.
    p.open();
    p.t.hands[R].tracked = false;
    p.wait(2.0);
    assert!(!p.t.game().cast.active());
    p.t.hands[R] = noodle::trial::TrialHand { tracked: true, trigger: 0.0, ..p.t.hands[R] };
    p.wait(0.1);
    assert!(p.e().can_grab[R]);
}

#[test]
fn duplicate_counts_while_the_hand_is_still() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.open();
    p.weave("Create.Light Divide.Duplicate");
    p.wait(0.62 * 3.0 - 0.1);
    let n = p.t.game().cast.casting.as_ref().unwrap().steps[1].count;
    assert_eq!(n, 5);
    // Going on to another verb locks it.
    p.weave("Animate.Orbit");
    p.release();
    assert_eq!((p.state().copies, p.parts().len()), (5, 5));
    p.cast("Divide.Duplicate");
    p.open();
    p.weave("Create.Light Divide.Duplicate");
    p.wait(6.0);
    p.release();
    assert_eq!(p.state().copies, 8, "eight at most");
}

#[test]
fn the_desktop_casts_with_the_mouse() {
    let mut p = Play::new();
    p.t.flat = true;
    p.t.head.rot = Quat::rot_x(-0.45);
    p.wait(0.2);
    p.t.hands[R].trigger = 1.0;
    p.wait(0.3);
    assert!(p.e().input.take_mouse);
    let drag = |p: &mut Play, d: Vec3| {
        for _ in 0..10 {
            p.t.mouse = [d.x * 28.0, -d.y * 28.0];
            p.wait(0.0);
        }
        p.wait(0.3);
    };
    for (verb, slot) in [("Create", 0), ("Shape", 0), ("Bind", 0)] {
        let v = VERBS.iter().position(|x| *x == verb).unwrap();
        drag(&mut p, verb_dir(v, true).normalize());
        drag(&mut p, slot_dir(slot));
    }
    p.release();
    p.wait(0.1);
    assert!(!p.e().input.take_mouse);
    let s = p.state();
    assert_eq!((s.material, s.shape, s.anchor), (Some("Stone"), "Plane", Some("Self")));
}

// ---- grips

#[test]
fn a_grip_that_sets_a_spell_never_grabs() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    // Within reach of the casting hand all along.
    p.put(crate_, vec3(0.2, 1.3, -0.5));
    p.e().physics.gravity = Vec3::ZERO;
    p.aim(vec3(-3.0, 0.0, -3.0));
    p.open();
    p.weave("Force.Lift");
    for _ in 0..3 {
        p.t.hands[R].squeeze = 1.0;
        p.wait(0.2);
        assert_eq!(p.e().held(Side::Right), None);
        p.t.hands[R].squeeze = 0.0;
        p.wait(0.1);
    }
    // The trigger goes first and the grip stays down: still nothing.
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.1);
    p.release();
    p.wait(0.5);
    assert_eq!(p.e().held(Side::Right), None);
    // Headsets lose hands. That isn't letting go.
    p.t.hands[R].tracked = false;
    p.wait(0.3);
    p.t.hands[R].tracked = true;
    p.wait(0.3);
    assert_eq!(p.e().held(Side::Right), None);
    // Let go, squeeze again: now it is a grab.
    p.t.hands[R].squeeze = 0.0;
    p.wait(0.1);
    p.put(crate_, HAND);
    p.t.hands[R].pose = Transform::at(HAND);
    p.wait(0.1);
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.1);
    assert_eq!(p.e().held(Side::Right), Some(crate_));
    // A full hand opens no rings.
    p.t.hands[R].trigger = 1.0;
    p.wait(0.1);
    assert!(!p.t.game().cast.active());
}

#[test]
fn the_other_hand_may_grab_while_one_casts() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.open();
    p.aim_at(crate_);
    p.t.hands[L].squeeze = 1.0;
    p.wait(0.2);
    assert_eq!(p.e().held(Side::Left), Some(crate_));
}

#[test]
fn grips_set_how_strong() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    // Spread the hands 0.25 m: 1 + 0.25 x 2.4.
    p.open();
    p.weave("Create.Stone Shape.Plane");
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.05);
    let (from, to) = (p.t.hands[R].pose.pos, p.t.hands[L].pose.pos);
    p.reach((from - to).normalize() * 0.25, 0.4);
    p.t.hands[R].squeeze = 0.0;
    p.wait(0.05);
    p.release();
    near(p.state().size, 1.6, 0.02);
    // Bring them closer.
    p.open();
    p.weave("Transform.Shrink");
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.05);
    let by = (to - p.t.hands[R].pose.pos).normalize() * 0.1;
    p.reach(by, 0.3);
    p.t.hands[R].squeeze = 0.0;
    p.wait(0.05);
    p.release();
    near(p.state().size, 1.6 * 0.76, 0.03);
    // Raise and lower.
    p.cast_adjusted("Force.Lift", Vec3::Y * 0.3, 0.4);
    near(p.state().lift, 3.0, 0.02);
    p.wait(4.0);
    near(p.last(|w| w.height), 3.0, 0.02);
    let slab = p.parts()[0];
    p.aim(slab);
    p.cast_adjusted("Force.Lift", Vec3::Y * -0.2, 0.4);
    near(p.state().lift, 1.0, 0.02);
    // Twist: half a radian at two and a half times.
    p.wait(3.0);
    let slab = p.parts()[0];
    p.aim(slab);
    p.open();
    p.weave("Force.Spin");
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.05);
    for i in 1..=20 {
        p.t.hands[R].pose.rot = Quat::axis_angle(-Vec3::Z, 0.025 * i as f32);
        p.wait(0.0);
    }
    p.t.hands[R].squeeze = 0.0;
    p.wait(0.05);
    p.release();
    near(p.state().spin, 1.25, 0.02);
    // Flick at 2 m/s.
    p.cast_adjusted("Force.Push", vec3(0.0, 0.0, -0.4), 0.2);
    near(p.state().velocity.unwrap().len(), 5.0, 0.3);
}

#[test]
fn copies_follow_a_drawn_line() {
    let mut p = Play::new();
    p.alone(&[]);
    // Facing to the side: the line lies the way it was drawn, not turned with the player.
    p.t.head.rot = Quat::rot_y(1.2);
    p.wait(0.1);
    p.aim(LAWN);
    p.open();
    // The runes face the head, which has turned.
    let turn = p.t.head.rot;
    let runes = [("Create", 1), ("Divide", 0), ("Shape", 2)];
    for (verb, slot) in runes {
        let v = VERBS.iter().position(|x| *x == verb).unwrap();
        p.reach(turn * verb_dir(v, false).normalize() * 0.15, 0.12);
        p.wait(0.25);
        let slot = if verb == "Shape" { 4 } else { slot };
        p.reach(turn * slot_dir(slot) * 0.15, 0.12);
        p.wait(0.25);
    }
    p.t.hands[R].squeeze = 1.0;
    p.wait(0.05);
    p.reach(vec3(0.5, 0.0, 0.0), 0.5);
    p.t.hands[R].squeeze = 0.0;
    p.wait(0.05);
    p.release();
    p.wait(0.1);
    let at = p.parts();
    assert_eq!(at.len(), 2);
    let line = at[1] - at[0];
    near(line.len(), 2.0, 0.15);
    assert!(line.normalize().dot(Vec3::X) > 0.99, "{line:?}");
}

// ---- creations

#[test]
fn a_platform_lifts_and_carries_its_player() {
    let mut p = Play::new();
    p.aim(vec3(-0.2, 0.0, -2.3));
    p.cast("Create.Stone Shape.Plane Bind.Self");
    p.wait(0.5);
    assert!(p.heard("Stone  -  Plane  -  Self"));
    let slab = p.parts()[0];
    let feet = p.feet();
    close(slab, vec3(feet.x, feet.y - 0.105, feet.z), 0.03);
    assert!(p.on_creation());
    // Aim down at it and raise the hand by 0.3 m.
    p.aim(feet);
    p.cast_adjusted("Force.Lift", Vec3::Y * 0.3, 0.4);
    // It takes them up smoothly, on their feet all the way.
    let mut last = p.feet().y;
    for _ in 0..4 * 72 {
        p.wait(0.0);
        let y = p.feet().y;
        assert!(y >= last - 1e-3 && p.on_creation(), "fell off at {y}");
        last = y;
    }
    near(last, 3.0, 0.02);
    // And flies with them.
    p.t.hands[L].stick = [0.0, 1.0];
    p.wait(2.0);
    p.t.hands[L].stick = [0.0, 0.0];
    p.wait(0.2);
    let feet = p.feet();
    near(feet.z, -4.0, 0.2);
    near(feet.y, 3.0, 0.02);
    let slab = p.parts()[0];
    near(slab.z, feet.z, 0.05);
    // Down again.
    p.aim(feet);
    p.cast_adjusted("Force.Lift", Vec3::Y * -0.2, 0.4);
    p.wait(4.0);
    near(p.feet().y, 1.0, 0.03);
    assert!(p.on_creation());
    // Dispelled, it drops them.
    let feet = p.feet();
    p.aim(feet);
    p.cast("Break.Dispel");
    p.wait(1.0);
    let feet = p.feet();
    near(feet.y, height(feet.x, feet.z), 0.02);
}

#[test]
fn tall_lifts_keep_their_rider_on_slow_frames() {
    for hz in [120.0, 72.0, 25.0] {
        let mut p = Play::new();
        p.aim(LAWN);
        p.cast("Create.Stone Shape.Plane Bind.Self");
        p.wait(0.3);
        let feet = p.feet();
        p.aim(feet);
        p.open();
        p.weave("Force.Lift");
        p.t.hands[R].squeeze = 1.0;
        p.wait(0.05);
        p.reach(Vec3::Y * 1.2, 0.5);
        p.t.hands[R].squeeze = 0.0;
        p.wait(0.05);
        p.t.hz = hz;
        p.release();
        p.wait(5.0);
        near(p.feet().y, 12.0, 0.05);
    }
}

#[test]
fn a_platform_that_isnt_bound_takes_a_rider_along() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Stone Shape.Plane");
    p.wait(0.1);
    let slab = p.parts()[0];
    near(slab.y, height(slab.x, slab.z) + 0.165, 0.01);
    // Step on it.
    p.e().input.rig.pos = slab + Vec3::Y * 0.2;
    p.wait(0.5);
    assert!(p.on_creation());
    let feet = p.feet();
    p.aim(feet + vec3(0.3, 0.0, 0.3));
    p.cast("Force.Lift");
    p.wait(3.0);
    near(p.feet().y - feet.y, 1.2, 0.03);
    // Aimed east, pushed east, with its rider.
    let feet = p.feet();
    p.aim(feet + vec3(0.8, -0.05, 0.0));
    p.cast("Force.Push");
    let dir = p.state().velocity.unwrap();
    near(dir.len(), 3.0, 0.01);
    let from = p.feet();
    p.wait(0.5);
    let went = p.feet() - from;
    near(went.flat().len(), dir.flat().len() * 0.5, 0.1);
    assert!(p.on_creation());
}

#[test]
fn materials_are_hard_or_soft() {
    for (pairs, hard) in [
        ("Create.Stone Bind.Ground", true),
        ("Create.Light", false),
        ("Create.Water", false),
        ("Create.Fire", false),
        ("Create.Plant", false),
        ("Create.Plant Transform.Harden", true),
        ("Create.Stone Transform.Soften", false),
        ("Create.Water Transform.Freeze", true),
    ] {
        let mut p = Play::new();
        let crate_ = p.find("Casket0");
        p.alone(&[crate_]);
        p.aim(LAWN);
        p.cast(&format!("{pairs} Shape.Plane"));
        p.wait(0.2);
        assert_eq!(p.state().hard(), hard, "{pairs}");
        let at = p.parts()[0];
        p.put(crate_, at + Vec3::Y * 1.0);
        p.wait(2.0);
        let y = p.pos(crate_).y - at.y;
        // On top of the slab, or down on the grass through it.
        if hard { near(y, 0.105 + 0.306, 0.02) } else { assert!(y < 0.3, "{pairs}: {y}") }
    }
}

#[test]
fn shapes_have_their_sizes() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Plant");
    p.wait(0.1);
    let half = |p: &mut Play| {
        let e = p.last(|w| w.parts[0]);
        p.e().body(e).unwrap().shape.world_half(&Mat3::from_quat(Quat::IDENTITY)) * 2.0
    };
    for (pair, size) in [
        ("Shape.Sphere", vec3(0.54, 0.54, 0.54)),
        ("Shape.Plane", vec3(1.85, 0.21, 1.85)),
        ("Shape.Wall", vec3(2.0, 1.65, 0.24)),
        ("Shape.Line", vec3(2.0, 0.16, 0.16)),
        ("Shape.Ring", vec3(1.2, 1.2, 1.2)),
        ("Transform.Grow", vec3(1.68, 1.68, 1.68)),
        ("Transform.Shrink", vec3(1.2, 1.2, 1.2)),
        ("Force.Compress", vec3(1.2, 0.54, 1.2)),
    ] {
        let at = p.last(|w| w.goal.pos);
        p.aim(at);
        p.cast(pair);
        p.wait(0.1);
        // Squashed balls are many-sided, and a little short for it.
        close(half(&mut p), size, if pair == "Force.Compress" { 0.07 } else { 0.01 });
    }
    assert_eq!(p.creations(), 1);
}

#[test]
fn copies_are_split_scattered_and_packed() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Water Divide.Split");
    p.wait(0.1);
    let at = p.parts();
    let d = 0.54 * 0.5f32.cbrt();
    assert_eq!(at.len(), 2);
    near(at[0].distance(at[1]), d + 0.22, 0.01);
    p.aim(at[0]);
    p.cast("Bind.Together");
    p.wait(0.1);
    let at = p.parts();
    near(at[0].distance(at[1]), (d + 0.22) * 0.65, 0.01);
    p.aim(at[0]);
    p.cast("Divide.Split Divide.Scatter");
    p.wait(0.1);
    let at = p.parts();
    assert_eq!(at.len(), 4);
    // Scattered: each further out than the last.
    let mid = p.last(|w| w.goal.pos);
    assert!(at.windows(2).all(|w| w[1].distance(mid) > w[0].distance(mid)));
    p.aim(at[0]);
    p.cast("Shape.Ring");
    p.wait(0.1);
    let mid = p.last(|w| w.goal.pos);
    let out: Vec<f32> = p.parts().iter().map(|a| a.distance(mid)).collect();
    out.iter().for_each(|o| near(*o, out[0], 1e-3));
    p.aim(mid);
    p.cast("Divide.Split");
    p.wait(0.1);
    p.aim(mid);
    p.cast("Divide.Split");
    assert!(p.heard("Eight pieces maximum") && p.parts().len() == 8);
}

#[test]
fn loose_stones_are_real() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Stone");
    p.wait(2.0);
    let stone = p.parts()[0];
    near(stone.y, height(stone.x, stone.z) + 0.27, 0.02);
    // Lifted by a blow that takes it 1.2 m up.
    p.aim(stone);
    p.cast("Force.Lift");
    let (mut top, floor) = (0.0f32, stone.y);
    for _ in 0..90 {
        p.wait(0.0);
        top = top.max(p.parts()[0].y - floor);
    }
    near(top, 1.2, 0.06);
    p.wait(1.0);
    // Pushed once at 3 m/s; a later edit of something else doesn't push it again.
    let stone = p.parts()[0];
    p.aim(stone);
    p.cast("Force.Push");
    let e = p.last(|w| w.stones[0]);
    // Some of it goes into the ground, because the aim points down.
    assert!((1.7..3.1).contains(&p.vel(e).len()), "{:?}", p.vel(e));
    p.wait(4.0);
    let slow = p.vel(e).len();
    let stone = p.parts()[0];
    p.aim(stone);
    p.cast("Transform.Grow");
    let e = p.last(|w| w.stones[0]);
    let grown = p.vel(e).len();
    assert!(grown < slow + 0.3, "{slow} then {grown}");
    let mass = p.e().body(e).unwrap().mass();
    near(mass, 8.0 * 1.4f32.powi(3), 0.01);
    // It rolls into things.
    p.wait(1.0);
    p.cast("Break.Dispel");
}

#[test]
fn the_same_push_twice_pushes_twice() {
    let mut p = Play::new();
    p.alone(&[]);
    p.e().physics.gravity = Vec3::ZERO;
    p.aim(LAWN);
    p.cast("Create.Stone");
    let e = p.last(|w| w.stones[0]);
    let at = p.pos(e);
    p.aim(at);
    p.cast("Force.Push");
    let e = p.last(|w| w.stones[0]);
    let first = p.vel(e);
    p.put(e, at);
    p.cast("Force.Push");
    let e = p.last(|w| w.stones[0]);
    close(p.vel(e), first, 0.05);
    // Taking the last push back doesn't repeat the one before it.
    p.put(e, at);
    p.cast("Break.Undo");
    let e = p.last(|w| w.stones[0]);
    near(p.vel(e).len(), 0.0, 0.05);
}

#[test]
fn stones_that_are_tamed_forget_their_pushes() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Stone Force.Push");
    p.wait(8.0);
    let at = p.parts()[0];
    p.aim(at);
    p.cast("Animate.Repeat");
    let caught = p.parts()[0];
    p.wait(3.0);
    let now = p.parts()[0];
    println!("aimed at {at:?}, caught at {caught:?}, now {now:?}");
    assert!(now.flat().distance(caught.flat()) < 0.01, "it bobs where it was caught");
}

#[test]
fn bindings_hold() {
    let mut p = Play::new();
    let owl = p.find("Owl1");
    p.alone(&[owl]);
    // Target: it rides the prop, wherever that goes.
    p.aim_at(owl);
    p.cast("Create.Light Bind.Target");
    p.put(owl, vec3(2.0, 0.86, -3.0));
    p.wait(0.2);
    let (light, at) = (p.parts()[0], p.pos(owl));
    close(light, at + Vec3::Y * (0.86 + 0.15 + 0.12), 0.05);
    p.aim_at(owl);
    p.cast("Break.Shatter");
    p.wait(0.1);
    assert_eq!(p.creations(), 0, "it goes with its prop");
    // Self: it keeps in front of the eyes.
    p.aim(LAWN);
    p.cast("Create.Light Bind.Self");
    p.t.hands[L].stick = [0.0, 1.0];
    p.wait(1.0);
    p.t.hands[L].stick = [0.0, 0.0];
    p.wait(0.1);
    let head = p.e().input.head.pos;
    close(p.parts()[0], head + vec3(0.0, 0.0, -2.25), 0.05);
    // Sever: it stays.
    let at = p.parts()[0];
    p.aim(at);
    p.cast("Break.Sever");
    p.t.hands[L].stick = [0.0, -1.0];
    p.wait(1.0);
    p.t.hands[L].stick = [0.0, 0.0];
    close(p.parts()[0], at, 0.05);
    // Ground: it hugs the lawn.
    p.aim(at);
    p.cast("Bind.Ground");
    p.wait(0.5);
    let at = p.parts()[0];
    near(at.y, height(at.x, at.z) + 0.15, 0.01);
}

#[test]
fn a_teleport_brings_the_platform_at_once() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Stone Shape.Plane Bind.Self");
    p.wait(0.3);
    p.e().input.rig.pos.x += 9.0;
    p.wait(0.05);
    let feet = p.feet();
    close(p.parts()[0].flat(), feet.flat(), 0.05);
}

#[test]
fn motions_move() {
    let mut p = Play::new();
    let owl = p.find("Owl1");
    p.alone(&[owl]);
    p.put(owl, vec3(6.0, 0.86, -6.0));
    p.wait(0.2);
    p.aim(LAWN);
    p.cast("Create.Light Animate.Orbit");
    p.wait(0.1);
    let (mid, a) = (p.last(|w| w.goal.pos), p.parts()[0]);
    p.wait(1.0);
    let b = p.parts()[0];
    near(a.distance(mid), 0.86, 0.01);
    near(b.distance(mid), 0.86, 0.01);
    let angle = (a - mid).normalize().dot((b - mid).normalize()).acos();
    near(angle, 0.85, 0.03);
    // The middle of an orbit can be aimed at.
    p.aim(mid);
    p.cast("Animate.Follow");
    p.wait(5.0);
    let ahead = p.e().input.head.pos + vec3(0.0, 0.0, -2.0);
    close(p.parts()[0], ahead, 0.05);
    p.aim(ahead);
    p.cast("Animate.Seek");
    p.wait(6.0);
    let prey = p.pos(owl) + Vec3::Y * (0.86 + 0.3);
    close(p.parts()[0], prey, 0.05);
    p.aim(prey);
    p.cast("Animate.Repeat");
    let mut span = (f32::MAX, f32::MIN);
    for _ in 0..4 * 72 {
        p.wait(0.0);
        let y = p.parts()[0].y;
        span = (span.0.min(y), span.1.max(y));
    }
    near(span.1 - span.0, 0.84, 0.02);
    p.aim(LAWN);
    p.cast("Create.Light Animate.Wander");
    let at = p.parts()[0];
    let mut far = 0.0f32;
    for _ in 0..8 * 72 {
        p.wait(0.0);
        far = far.max(p.parts()[0].distance(at));
    }
    assert!((1.0..5.0).contains(&far), "wandered {far}");
}

#[test]
fn spinning_things_spin() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Plant Shape.Wall Force.Spin");
    p.wait(1.0);
    let e = p.last(|w| w.parts[0]);
    near(p.e().body(e).unwrap().ang.y, 1.0, 0.02);
}

#[test]
fn fields_work_on_props() {
    let start = vec3(-1.0, 1.4, -4.0);
    // How a floating crate 2 m from the field moves.
    let run = |form: &str, vel: Vec3| {
        let mut p = Play::new();
        let crate_ = p.find("Casket0");
        p.alone(&[crate_]);
        p.aim(LAWN);
        p.cast(&format!("Create.Light Influence.{form}"));
        let e = p.last(|w| w.root);
        let well = p.e().world.get::<Transform>(e).unwrap().pos;
        assert_eq!(p.e().world.get::<Field>(e).unwrap().kind, form);
        p.e().physics.gravity = Vec3::ZERO;
        p.put(crate_, start);
        p.e().body_mut(crate_).unwrap().vel = vel;
        let before = start.distance(well);
        p.wait(0.5);
        (before, p.pos(crate_).distance(well), p.vel(crate_).len())
    };
    let (before, after, _) = run("Attract", Vec3::ZERO);
    assert!(after < before - 0.5, "{before} to {after}");
    let (before, after, _) = run("Repel", Vec3::ZERO);
    assert!(after > before + 0.5, "{before} to {after}");
    let (_, _, speed) = run("Slow", Vec3::X);
    assert!(speed < 0.6, "{speed}");
    let (_, _, speed) = run("Accelerate", Vec3::X);
    assert!(speed > 1.2, "{speed}");
}

#[test]
fn a_gravity_well_holds_props_up() {
    let mut p = Play::new();
    p.aim(vec3(0.0, 0.5, -6.0));
    p.cast("Create.Light Influence.Attract Animate.Wander");
    let owls: Vec<Entity> = (0..3).map(|i| p.find(&format!("Owl{i}"))).collect();
    p.wait(5.0);
    let well = p.last(|w| w.goal.pos);
    let caught = owls.iter().filter(|o| p.pos(**o).distance(well) < 2.5).count();
    assert!(caught >= 1, "nothing was drawn in");
    // Nothing was thrown into the sky or through the ground.
    for o in owls {
        let at = p.pos(o);
        assert!(at.y > height(at.x, at.z) - 0.2 && at.y < 6.0, "{at:?}");
    }
}

#[test]
fn edits_undo_and_break() {
    let mut p = Play::new();
    p.alone(&[]);
    p.aim(LAWN);
    p.cast("Create.Water Shape.Line Transform.Freeze Transform.Grow");
    p.wait(0.1);
    let mid = p.last(|w| w.goal.pos);
    assert!(p.state().hard() && p.heard("Ice  -  Line"));
    p.aim(mid);
    p.cast("Reveal.Memory");
    assert!(p.heard("Water > Line > Freeze > Grow"));
    p.cast("Break.Undo");
    near(p.state().size, 1.0, 1e-5);
    p.wait(0.1);
    p.cast("Reveal.Properties");
    assert!(p.heard("Hard  -  1.00x size"));
    p.cast("Bind.Ground Influence.Slow");
    p.wait(0.3);
    let mid = p.last(|w| w.goal.pos);
    p.aim(mid);
    p.cast("Reveal.Connections");
    assert!(p.heard("Ground") && p.heard("Slow"));
    // One bad pair spoils the whole cast and changes nothing.
    let before = p.state();
    p.cast("Transform.Grow Break.Dispel");
    assert!(p.heard("Fizzle") && p.state() == before);
    p.cast("Break.Sever");
    let s = p.state();
    assert_eq!((s.anchor, s.field), (None, None));
    let root = p.last(|w| w.root);
    assert!(!p.e().world.has::<Field>(root));
    let bodies = p.e().physics.count().0;
    p.wait(0.1);
    p.cast("Break.Shatter");
    assert_eq!(p.creations(), 0);
    p.wait(0.1);
    assert_eq!(p.e().physics.count().0, bodies - 1, "its body went with it");
    // Undone past its first pair, a creation is gone.
    p.aim(LAWN);
    p.cast("Create.Fire");
    p.wait(0.1);
    let mid = p.last(|w| w.goal.pos);
    p.aim(mid);
    p.cast("Break.Undo");
    assert!(p.heard("Weave undone") && p.creations() == 0);
}

#[test]
fn six_at_once() {
    let mut p = Play::new();
    p.alone(&[]);
    for i in 0..7 {
        p.aim(vec3(-3.0 + i as f32, 0.0, -3.0));
        p.cast("Create.Light");
        p.wait(0.05);
    }
    assert!(p.creations() == 6 && p.heard("Six creations"));
}

#[test]
fn creations_push_props() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    p.aim(LAWN);
    p.cast("Create.Stone Shape.Wall");
    p.wait(0.1);
    let wall = p.parts()[0];
    p.put(crate_, vec3(wall.x, 0.31, wall.z - 0.8));
    p.aim(wall);
    p.cast("Force.Push");
    p.wait(1.0);
    assert!(p.pos(crate_).z < wall.z - 2.0, "{:?}", p.pos(crate_));
}

// ---- on props

#[test]
fn forces_on_a_prop() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    let home = p.pos(crate_);
    p.aim_at(crate_);
    p.cast("Force.Lift");
    let mut top = 0.0f32;
    for _ in 0..100 {
        p.wait(0.0);
        top = top.max(p.pos(crate_).y - home.y);
    }
    near(top, 2.0, 0.08);
    p.wait(1.0);
    p.put(crate_, home);
    p.wait(0.3);
    p.aim_at(crate_);
    p.cast("Force.Push");
    let v = p.vel(crate_);
    assert!(v.dot((home - p.feet()).flat().normalize()) > 3.0, "{v:?}");
    p.wait(2.0);
    p.put(crate_, home);
    p.wait(0.3);
    p.aim_at(crate_);
    p.cast("Force.Pull");
    let v = p.vel(crate_);
    assert!(v.dot((p.feet() - home).flat().normalize()) > 2.5, "{v:?}");
    p.put(crate_, home);
    p.wait(0.3);
    p.aim_at(crate_);
    p.cast("Force.Spin");
    near(p.e().body(crate_).unwrap().ang.y, 8.0, 1.5);
}

#[test]
fn gathering_and_scattering() {
    let mut p = Play::new();
    let all: Vec<Entity> = (0..3).map(|i| p.find(&format!("Casket{i}"))).collect();
    p.alone(&all);
    let spread = |p: &mut Play| {
        let at: Vec<Vec3> = all.iter().map(|e| p.pos(*e)).collect();
        at[0].distance(at[1]) + at[0].distance(at[2])
    };
    let before = spread(&mut p);
    p.aim_at(all[0]);
    p.cast("Force.Compress");
    assert!(p.heard("Gathered 2"));
    p.wait(0.5);
    let gathered = spread(&mut p);
    assert!(gathered < before - 0.3, "{before} to {gathered}");
    p.wait(1.0);
    p.aim_at(all[0]);
    p.cast("Divide.Scatter");
    p.wait(1.0);
    assert!(p.heard("Scattered 2") && spread(&mut p) > gathered + 0.5);
}

#[test]
fn a_tether_and_a_throw() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    p.aim_at(crate_);
    p.cast("Bind.Self");
    // It floats 2.4 m along the casting hand's aim.
    p.t.hands[R].pose = Transform::at(HAND);
    p.wait(1.5);
    let rig = p.e().input.rig;
    close(p.pos(crate_), rig.point(HAND) + vec3(0.0, 0.0, -2.4), 0.1);
    assert!(p.e().world.get::<Tethered>(crate_).is_some());
    // Swing it to the left and let go: it flies on, and no rings open.
    for i in 0..18 {
        p.t.hands[R].pose.rot = Quat::rot_y(0.05 * i as f32);
        p.wait(0.0);
    }
    p.t.hands[R].trigger = 1.0;
    p.wait(0.1);
    assert!(!p.t.game().cast.active() && p.heard("Thrown"));
    assert!(p.vel(crate_).x < -2.0, "{:?}", p.vel(crate_));
    p.t.hands[R].trigger = 0.0;
    p.wait(1.5);
    assert!(p.pos(crate_).x < -2.0);
}

#[test]
fn a_pinned_prop_is_a_stepping_stone() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    p.e().physics.gravity = Vec3::ZERO;
    p.put(crate_, vec3(0.0, 1.0, -2.0));
    p.e().body_mut(crate_).unwrap().vel = vec3(0.1, 0.0, 0.0);
    p.aim_at(crate_);
    p.cast("Bind.Target");
    p.e().physics.gravity = vec3(0.0, -9.81, 0.0);
    let at = p.pos(crate_);
    p.wait(1.0);
    close(p.pos(crate_), at, 1e-4);
    // Drop onto it, and stand there.
    p.e().input.rig.pos = at + Vec3::Y * 0.8;
    p.wait(1.0);
    near(p.feet().y, at.y + 0.306, 0.01);
    assert!(p.e().player.grounded);
    // A shockwave doesn't move it, and neither does a well.
    p.aim(at + vec3(0.0, -1.2, -1.5));
    p.cast("Force.Push");
    p.wait(0.5);
    close(p.pos(crate_), at, 1e-4);
    near(p.feet().y, at.y + 0.306, 0.01);
    // Twenty seconds, then it falls, and so does the player.
    p.wait(20.0);
    assert!(p.pos(crate_).y < 0.4 && p.feet().y < 0.7);
    assert!(!p.e().world.has::<Pinned>(crate_));
}

#[test]
fn grounded_frozen_and_freed() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    let home = p.pos(crate_);
    p.put(crate_, home + Vec3::Y * 3.0);
    p.e().physics.gravity = Vec3::ZERO;
    p.aim_at(crate_);
    p.cast("Bind.Ground");
    p.wait(1.0);
    p.e().physics.gravity = vec3(0.0, -9.81, 0.0);
    near(p.pos(crate_).y, home.y, 0.12);
    assert_eq!(p.e().body(crate_).unwrap().kind, BodyKind::Kinematic);
    p.aim_at(crate_);
    p.cast("Break.Dispel");
    assert_eq!(p.e().body(crate_).unwrap().kind, BodyKind::Dynamic);
    p.wait(1.0);
    p.aim_at(crate_);
    p.cast("Transform.Freeze");
    assert_eq!(p.e().body(crate_).unwrap().kind, BodyKind::Kinematic);
    p.wait(6.1);
    assert_eq!(p.e().body(crate_).unwrap().kind, BodyKind::Dynamic);
    // A push shakes a pin loose.
    p.aim_at(crate_);
    p.cast("Bind.Target");
    p.cast("Force.Lift");
    let b = p.e().body(crate_).unwrap();
    assert!(b.kind == BodyKind::Dynamic && b.vel.y > 5.0);
}

#[test]
fn glue_holds_until_severed() {
    let mut p = Play::new();
    let (a, b) = (p.find("Casket0"), p.find("Casket1"));
    p.alone(&[a, b]);
    let apart = p.pos(a).distance(p.pos(b));
    p.aim_at(a);
    p.cast("Bind.Together");
    assert!(direct::glued(p.e(), a) && direct::glued(p.e(), b));
    p.aim_at(a);
    p.cast("Force.Lift");
    // The blow lands on one end: that end flies up and the other swings along with it.
    let mut middle = 0.0f32;
    for _ in 0..72 {
        p.wait(0.0);
        near(p.pos(a).distance(p.pos(b)), apart, 0.03);
        middle = middle.max((p.pos(a).y + p.pos(b).y) * 0.5);
    }
    assert!(middle > 0.8, "{middle}");
    p.wait(1.5);
    p.aim_at(a);
    p.cast("Break.Sever");
    assert!(p.heard("1 bonds cut") && !direct::glued(p.e(), b));
}

#[test]
fn props_change_shape() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    let half = |p: &mut Play| p.e().body(crate_).unwrap().shape.world_half(&Mat3::from_quat(Quat::IDENTITY)).x;
    p.aim_at(crate_);
    p.cast("Transform.Grow");
    p.wait(1.0);
    near(half(&mut p), 0.3 * 1.4, 0.01);
    near(p.e().body(crate_).unwrap().mass(), 3.0 * 1.4f32.powi(3), 0.01);
    let at = p.pos(crate_);
    near(at.y, height(at.x, at.z) + 0.43, 0.03);
    p.aim_at(crate_);
    p.cast("Transform.Shrink");
    near(half(&mut p), 0.3, 0.01);
    p.wait(0.3);
    p.aim_at(crate_);
    p.cast("Transform.Harden");
    near(p.e().body(crate_).unwrap().mass(), 12.0, 0.05);
    p.cast("Transform.Soften");
    near(p.e().body(crate_).unwrap().mass(), 6.0, 0.05);
    // Bouncy: dropped from 2 m it comes most of the way back.
    p.put(crate_, vec3(0.0, 2.3, -3.0));
    let mut top = 0.0f32;
    for i in 0..110 {
        p.wait(0.0);
        if i > 55 {
            top = top.max(p.pos(crate_).y);
        }
    }
    assert!(top > 1.4, "{top}");
}

#[test]
fn copies_halves_and_shards() {
    let mut p = Play::new();
    let crate_ = p.find("Casket0");
    p.alone(&[crate_]);
    p.aim_at(crate_);
    p.open();
    p.weave("Divide.Duplicate");
    p.wait(0.62);
    p.release();
    assert_eq!(p.count("Copy"), 2);
    p.wait(2.0);
    let copies: Vec<Entity> = p.e().world.query::<(&Name,)>().filter(|(_, (n,))| n.0 == "Copy").map(|n| n.0).collect();
    for c in &copies {
        let at = p.pos(*c);
        assert!(at.y > height(at.x, at.z) + 0.2 && at.distance(p.pos(crate_)) < 4.0, "{at:?}");
        near(p.e().body(*c).unwrap().mass(), 3.0, 1e-3);
    }
    p.alone(&[crate_]);
    p.aim_at(crate_);
    p.cast("Divide.Split");
    assert_eq!(p.count("Copy"), 1);
    let k = p.e().world.get::<Transform>(crate_).unwrap().scale.x;
    near(k, 0.6 * 0.5f32.cbrt(), 1e-3);
    p.wait(1.0);
    p.alone(&[crate_]);
    p.aim_at(crate_);
    p.cast("Break.Shatter");
    assert_eq!((p.count("Casket0"), p.count("Shard")), (0, 4));
}

#[test]
fn possessed_props() {
    let mut p = Play::new();
    let (crate_, owl) = (p.find("Casket0"), p.find("Owl2"));
    p.alone(&[crate_, owl]);
    let home = p.pos(crate_);
    for (form, seconds) in [("Follow", 4.0), ("Orbit", 5.0), ("Seek", 5.0), ("Wander", 3.0), ("Repeat", 2.0)] {
        direct::free(p.e(), crate_);
        p.put(crate_, home);
        p.wait(0.3);
        p.aim_at(crate_);
        p.cast(&format!("Animate.{form}"));
        p.wait(seconds);
        let (at, head) = (p.pos(crate_), p.e().input.head.pos);
        match form {
            "Follow" => close(at, head + vec3(0.0, -0.4, -1.6), 0.15),
            "Orbit" => near(at.flat().distance(head.flat()), 2.0, 0.6),
            "Seek" => close(at, p.pos(owl) + Vec3::Y * 0.3, 1.0),
            "Wander" => assert!(at.y > home.y + 0.6 && at.distance(home) < 4.6, "{at:?}"),
            _ => assert!(at.y > home.y + 0.3 && at.flat().distance(home.flat()) < 0.5, "{at:?}"),
        }
    }
    p.wait(20.0);
    assert!(!p.e().world.has::<Possessed>(crate_));
    let at = p.pos(crate_);
    near(at.y, height(at.x, at.z) + 0.31, 0.1);
}

#[test]
fn a_prop_with_a_field_lifts_others() {
    let mut p = Play::new();
    let (a, b) = (p.find("Casket0"), p.find("Casket1"));
    p.alone(&[a, b]);
    p.aim_at(a);
    p.cast("Bind.Target");
    p.cast("Influence.Attract");
    assert!(p.e().world.has::<Pinned>(a) && p.e().world.has::<Field>(a));
    // Pinned things hold still, so it can be hung in the air over the other.
    let under = p.pos(b);
    p.put(a, under + vec3(0.3, 2.0, 0.0));
    let before = p.pos(b).distance(p.pos(a));
    p.wait(1.5);
    let (after, risen) = (p.pos(b).distance(p.pos(a)), p.pos(b).y - under.y);
    assert!(after < before - 0.5 && risen > 0.5, "{before} to {after}, up {risen}");
    p.wait(20.0);
    assert!(!p.e().world.has::<Field>(a), "it runs out");
}

// ---- on the world

#[test]
fn leaps_and_grapples() {
    let mut p = Play::new();
    p.aim(vec3(-6.0, 6.0, -6.0));
    p.cast("Force.Lift");
    let mut top = 0.0f32;
    for _ in 0..110 {
        p.wait(0.0);
        top = top.max(p.feet().y);
    }
    near(top, 2.5, 0.08);
    p.wait(1.0);
    p.cast_adjusted("Force.Lift", Vec3::Y * 0.5, 0.4);
    let mut top = 0.0f32;
    for _ in 0..150 {
        p.wait(0.0);
        top = top.max(p.feet().y);
    }
    near(top, 5.0, 0.1);
    p.wait(1.0);
    // To the ground, feet first.
    let to = vec3(-5.0, height(-5.0, -1.0), -1.0);
    p.aim(to);
    p.cast("Force.Pull");
    assert!(p.e().player.gliding());
    p.wait(1.2);
    close(p.feet(), to, 0.1);
    // At the side of a runestone: over its edge and onto the top.
    p.aim(vec3(-9.4, 1.2, 2.9));
    p.cast("Force.Pull");
    p.wait(1.5);
    let feet = p.feet();
    near(feet.y, 2.8, 0.03);
    assert!(feet.flat().distance(vec3(-9.5, 0.0, 3.0)) < 0.6 && p.e().player.grounded);
}

#[test]
fn shockwaves_and_gatherings() {
    let mut p = Play::new();
    let crates: Vec<Entity> = (0..3).map(|i| p.find(&format!("Casket{i}"))).collect();
    p.alone(&crates);
    let mid = vec3(-2.7, 0.0, -3.5);
    let out = |p: &mut Play| crates.iter().map(|e| p.pos(*e).flat().distance(mid)).sum::<f32>();
    // Between them, on the grass.
    let before = out(&mut p);
    p.aim(mid);
    p.cast("Force.Push");
    p.wait(1.0);
    let blown = out(&mut p);
    assert!(p.heard("Shockwave  -  3 props") && blown > before + 1.0, "{before} to {blown}");
    p.wait(1.0);
    p.aim(mid);
    p.cast("Influence.Attract");
    p.wait(0.6);
    assert!(p.heard("Gathered 3 props") && out(&mut p) < blown - 0.5);
}

#[test]
fn the_world_answers() {
    let mut p = Play::new();
    p.aim(vec3(5.3, 1.4, -8.2));
    p.cast("Reveal.Properties");
    assert!(p.heard("Flying platform  -  Wandering gravity well"));
    p.aim(vec3(0.0, 40.0, 5.0));
    p.cast("Reveal.Hidden");
    assert!(p.heard("Starfall") && p.e().particles.len() > 200);
    let owl = p.find("Owl1");
    p.aim_at(owl);
    p.cast("Reveal.Properties");
    assert!(p.heard("Owl") && p.heard("6.0 kg"));
    for (pairs, why) in [("Bind.Self", "Aim at a prop, or begin with Create"), ("Break.Shatter", "Aim at a prop or a creation")] {
        p.aim(LAWN);
        p.cast(pairs);
        assert!(p.heard("Fizzle") && p.heard(why), "{pairs}");
    }
}

#[test]
fn falling_off_the_map_leads_home() {
    let mut p = Play::new();
    p.e().input.rig.pos = vec3(130.0, 0.0, 0.0);
    let mut low = 0.0f32;
    for _ in 0..8 * 72 {
        p.wait(0.0);
        low = low.min(p.feet().y);
    }
    assert!(low < -35.0);
    close(p.feet(), Vec3::ZERO, 0.02);
    assert!(p.e().player.grounded);
}

#[test]
fn reset_puts_everything_back() {
    let mut p = Play::new();
    let names = ["Casket0", "Casket1", "Owl1", "Owl2", "Lotus0"];
    let list: Vec<Entity> = names.iter().map(|n| p.find(n)).collect();
    let homes: Vec<Vec3> = list.iter().map(|e| p.pos(*e)).collect();
    for (e, spell) in list.iter().zip(["Transform.Grow", "Influence.Repel", "Animate.Orbit", "Bind.Target", "Divide.Duplicate"]) {
        p.aim_at(*e);
        p.cast(spell);
    }
    p.aim_at(list[4]);
    p.cast("Bind.Self");
    p.aim(LAWN);
    p.cast("Create.Stone Divide.Duplicate");
    p.wait(1.0);
    p.t.hands[L].menu = true;
    p.wait(0.1);
    p.t.hands[L].menu = false;
    assert!(p.heard("Meadow reset"));
    p.wait(1.0);
    assert_eq!((p.creations(), p.count("Copy"), p.count("WovenStone")), (0, 0, 0));
    for (e, home) in list.iter().zip(homes) {
        close(p.pos(*e), home, 0.05);
        let w = &p.e().world;
        assert!(!w.has::<Pinned>(*e) && !w.has::<Possessed>(*e) && !w.has::<Field>(*e) && !w.has::<Tethered>(*e));
        assert_eq!(p.e().body(*e).unwrap().kind, BodyKind::Dynamic);
    }
    close(p.feet(), Vec3::ZERO, 0.02);
}

#[test]
fn the_spellbook_opens() {
    let mut p = Play::new();
    for open in [true, false] {
        p.t.hands[L].secondary = true;
        p.wait(0.1);
        p.t.hands[L].secondary = false;
        p.wait(0.1);
        assert_eq!(p.t.game().words.book_open, open);
    }
}

/// Hundreds of careless spells: nothing may crash, pile up or fly off to nowhere.
#[test]
fn careless_magic() {
    let mut d = Dice::new(5);
    let mut p = Play::new();
    let home = p.e().physics.count().0;
    for round in 0..250 {
        let to = vec3(d.range(-8.0, 8.0), d.range(-0.5, 3.0), d.range(-9.0, 6.0));
        // Half the time at something: a creation or a prop.
        let mut things: Vec<Vec3> = p.t.game().weaves.list.iter().map(|w| w.goal.pos).collect();
        things.extend(p.e().world.query::<(&Prop, &Transform)>().map(|(_, (_, t))| t.pos));
        let pick = (d.roll() * things.len() as f32) as usize;
        let at = if d.roll() < 0.6 { things.get(pick).copied().unwrap_or(to) } else { to };
        p.aim(at);
        let mut pairs = String::new();
        for i in 0..1 + (d.roll() * 4.0) as usize {
            let verb = if i == 0 && d.roll() < 0.4 { "Create" } else { VERBS[(d.roll() * 10.0) as usize % 10] };
            let list = forms(verb);
            pairs += &format!("{verb}.{} ", list[(d.roll() * list.len() as f32) as usize % list.len()]);
        }
        if d.roll() < 0.4 {
            p.cast_adjusted(&pairs, d.unit() * 0.3, 0.2);
        } else {
            p.cast(&pairs);
        }
        p.t.hands[L].stick = [d.range(-1.0, 1.0), d.range(-1.0, 1.0)];
        p.wait(d.range(0.05, 1.5));
        if round % 60 == 59 {
            p.t.hands[L].menu = true;
            p.wait(0.05);
            p.t.hands[L].menu = false;
            p.wait(0.05);
            let left = p.e().physics.count().0;
            assert!(left <= home, "{left} bodies after a reset, {home} at the start");
        }
        assert!(p.creations() <= 6 && p.e().input.rig.pos.is_finite(), "{pairs}");
        let engine = p.e();
        for (_, (t,)) in engine.world.query::<(&Transform,)>() {
            assert!(t.pos.is_finite() && t.pos.len() < 1000.0, "{pairs}: {t:?}");
        }
    }
}

// ---- the whole garden

impl Play {
    fn stand(&mut self, x: f32, z: f32) {
        self.e().input.rig = Transform::at(vec3(x, height(x, z), z));
        self.wait(0.3);
    }
}

#[test]
fn the_lodestone_is_too_heavy_to_carry() {
    let mut p = Play::new();
    p.stand(7.0, 0.0);
    let stone = p.find("Lodestone");
    let home = p.pos(stone);
    p.aim_at(stone);
    p.cast("Bind.Self");
    p.wait(1.0);
    assert!(p.heard("Too heavy to lift") && !p.e().world.has::<Tethered>(stone));
    p.cast("Animate.Orbit");
    p.wait(2.0);
    p.aim_at(stone);
    p.cast("Force.Push");
    p.wait(2.0);
    assert!(p.pos(stone).distance(home) < 1.5, "hardly moved");
}

#[test]
fn the_lodestone_follows_a_gravity_well() {
    let mut p = Play::new();
    p.stand(11.0, 3.0);
    let well = p.find("Casket0");
    p.put(well, vec3(11.4, 0.4, 0.0));
    p.wait(0.5);
    p.aim_at(well);
    p.cast("Influence.Attract");
    p.wait(0.2);
    p.aim_at(well);
    p.cast("Bind.Self");
    for i in 0..8 {
        let x = 11.0 + i as f32 * 0.5;
        p.stand(x.min(14.3), 2.3);
        p.aim(vec3(x + 0.4, 0.9, 0.0));
        p.wait(1.0);
    }
    // Throw the well away, and the stone settles in its seat.
    p.aim(vec3(20.0, 6.0, -8.0));
    p.wait(0.1);
    p.t.hands[R].trigger = 1.0;
    p.wait(0.2);
    p.t.hands[R].trigger = 0.0;
    p.wait(4.0);
    assert!(p.heard("Gravity"), "{:?}", p.said);
}

#[test]
fn the_lodestone_can_be_shrunk_and_pushed() {
    let mut p = Play::new();
    p.stand(6.6, 0.0);
    let stone = p.find("Lodestone");
    for _ in 0..2 {
        p.aim_at(stone);
        p.cast("Transform.Shrink");
        p.wait(0.5);
    }
    for _ in 0..6 {
        if p.pos(stone).x > 12.7 {
            break;
        }
        p.aim_at(stone);
        p.cast("Force.Push");
        p.wait(2.0);
    }
    assert!(p.heard("Cut down to size"), "{:?}", p.said);
}

#[test]
fn a_spell_wakes_the_garden() {
    let mut p = Play::new();
    p.aim(vec3(1.0, 0.0, -3.0));
    p.cast("Force.Push");
    let wake = p.t.game().shared.wake;
    let now = p.e().time;
    assert!(wake.energy(now) > 0.9 && wake.point.distance(vec3(1.0, 0.0, -3.0)) < 0.5, "{wake:?}");
}

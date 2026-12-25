//! The rune rings: opening them, picking verbs and forms by moving the hand, adjusting a form with the grip, counting
//! copies, aiming with the other hand, and letting go to cast.
//!
//! In VR the hand moves through two crossed rings that float where the trigger was pulled. On the desktop the mouse moves
//! a cursor over the same rings drawn flat, while the view holds still.

use crate::event;
use crate::fx::{Burst, Fx, LINE, glowing, pale, verb_color};
use crate::shared::*;
use crate::spell::{self, FORM_SLOTS, RING_SCALE, SLOT_R, Step, VERBS, forms, verb_dir};
use crate::text::Words;
use crate::weave::WeavePart;
use crate::world::{height, sky_blocked};
use noodle::prelude::*;
use std::f32::consts::TAU;

/// Seconds after a pick during which the rings follow the hand, so that one movement picks one rune.
const LOCK: f32 = 0.17;
/// Pause before the rings fade in.
const RING_DELAY: f32 = 0.18;
/// Metres the desktop cursor moves for each pixel of the mouse.
const CURSOR_PER_PX: f32 = 0.00055;
/// How far in front of the eyes the desktop's rings float.
const DESKTOP_DEPTH: f32 = 0.45;
/// How long the rings wait for a hand that the headset has lost sight of.
const PATIENCE: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Verb,
    Form,
}

/// A squeeze that sets the last form's strength: how things were when it began.
#[derive(Debug)]
struct Grip {
    origin: Vec3,
    last: Vec3,
    span: f32,
    rot: Quat,
    points: Vec<Vec3>,
    speed: f32,
    text: String,
}

/// A cast in progress. Places are in the play space in VR and in the head's space on the desktop, so walking, turning or
/// riding a platform doesn't count as moving the hand.
#[derive(Debug)]
pub struct Casting {
    pub side: Side,
    pub desktop: bool,
    /// The middle of the rings.
    anchor: Vec3,
    hand: Vec3,
    pub level: Level,
    pub verbs: Vec<&'static str>,
    pub steps: Vec<Step>,
    lock: f32,
    /// Seconds since these runes came up, and since Duplicate was picked.
    age: f32,
    counted: f32,
    grip: Option<Grip>,
    pub hover: Option<usize>,
    pub aim: AimHit,
    /// The hand that aims, or the eyes.
    aims: Option<Side>,
    /// Where the last sparks fell.
    trail: Vec3,
    unseen: f32,
}

#[derive(Default)]
pub struct Cast {
    pub casting: Option<Casting>,
    /// The desktop's cursor in head space: right and up, in metres.
    cursor: Vec3,
    /// Hands that have to let go of the grip before they may grab again, because it was adjusting a spell.
    locked: [bool; 2],
}

fn other(side: Side) -> Side {
    if side == Side::Left { Side::Right } else { Side::Left }
}

impl Casting {
    pub fn color(&self) -> Vec3 {
        self.verbs.last().map_or(Vec3::ONE, |v| verb_color(v))
    }
    /// The spell so far.
    pub fn path_text(&self) -> String {
        let word = |s: &Step| if s.form == "Duplicate" { format!("Duplicate x{}", s.count) } else { s.form.to_string() };
        let mut words: Vec<String> = self.steps.iter().map(word).collect();
        if self.level == Level::Form {
            words.extend(self.verbs.last().map(|v| format!("{v} ...")));
        }
        words[words.len().saturating_sub(4)..].join(" > ")
    }
    fn counting(&self) -> bool {
        self.level == Level::Verb && self.steps.last().is_some_and(|s| s.form == "Duplicate") && self.grip.is_none()
    }
    /// Where the rings' space sits in the world.
    fn space(&self, engine: &Engine) -> Transform {
        if self.desktop { engine.input.head } else { engine.input.rig }
    }
    /// How the head is turned in that space. The rings always face it.
    fn face(&self, engine: &Engine) -> Quat {
        if self.desktop { Quat::IDENTITY } else { engine.input.rig.relative(&engine.input.head).rot }
    }
    /// The ray that aims the spell.
    fn aim_ray(&self, engine: &Engine) -> Transform {
        self.aims.map_or(engine.input.head, |s| engine.input.hand(s).aim)
    }
    /// A message that stays up while weaving.
    fn say(&self, shared: &mut Shared, title: String, sub: &str) {
        shared.notices.push(Notice { sticky: true, ..Notice::new(title, sub, self.color()) });
    }
}

impl Cast {
    pub fn active(&self) -> bool {
        self.casting.is_some()
    }

    pub fn update(&mut self, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx, words: &mut Words) {
        // Putting the headset on or taking it off drops the spell.
        if self.casting.as_ref().is_some_and(|c| c.desktop != engine.input.flat) {
            self.casting = None;
        }
        let began = self.casting.is_none();
        if began {
            self.start(engine, shared);
        }
        if let Some(mut c) = self.casting.take()
            && self.weave(&mut c, engine, shared, fx, words, began)
        {
            self.casting = Some(c);
        }
        engine.input.take_mouse = self.casting.as_ref().is_some_and(|c| c.desktop);
        self.free_grips(engine);
    }

    fn start(&mut self, engine: &mut Engine, shared: &mut Shared) {
        self.cursor = Vec3::ZERO;
        for side in Side::BOTH {
            let hand = *engine.input.hand(side);
            if !hand.trigger.just_pressed {
                continue;
            }
            // A trigger throws what is tethered instead of casting.
            let tethered = engine.world.query::<(&Tethered,)>().next().map(|t| t.0);
            if let Some(e) = tethered {
                engine.world.remove::<Tethered>(e);
                shared.notices.push(Notice::new("Thrown", "", verb_color("Bind")));
                engine.haptic(side, 0.6, 0.04);
                event!("tether released");
                return;
            }
            if engine.held(side).is_some() {
                continue;
            }
            let desktop = engine.input.flat;
            let at = if desktop { vec3(0.0, 0.0, -DESKTOP_DEPTH) } else { engine.input.rig.relative(&hand.grip).pos };
            self.casting = Some(Casting {
                side,
                desktop,
                anchor: at,
                hand: at,
                level: Level::Verb,
                verbs: vec![],
                steps: vec![],
                lock: 0.0,
                age: 0.0,
                counted: 0.0,
                grip: None,
                hover: None,
                aim: AimHit::default(),
                aims: None,
                trail: at,
                unseen: 0.0,
            });
            engine.can_grab[side as usize] = false;
            self.locked[side as usize] = true;
            engine.haptic(side, 0.2, 0.015);
            event!("cast opened ({side:?})");
            return;
        }
    }

    /// One frame of a cast. False once it is over.
    fn weave(&mut self, c: &mut Casting, engine: &mut Engine, shared: &mut Shared, fx: &mut Fx, words: &mut Words, began: bool) -> bool {
        let dt = engine.dt;
        let hand = *engine.input.hand(c.side);
        if !hand.tracked {
            // A hand out of sight says nothing, so it can't have let go either.
            c.unseen += dt;
            if c.unseen > PATIENCE {
                event!("cast cancelled (hand lost)");
            }
            return c.unseen <= PATIENCE;
        }
        c.unseen = 0.0;
        c.age += if began { 0.0 } else { dt };

        let space = c.space(engine);
        let face = c.face(engine);
        let at = if c.desktop {
            let m = engine.input.mouse;
            // The movement that came with the click belongs to the view.
            if !began {
                self.cursor.x = (self.cursor.x + m.dx * CURSOR_PER_PX).clamp(-0.3, 0.3);
                self.cursor.y = (self.cursor.y - m.dy * CURSOR_PER_PX).clamp(-0.3, 0.3);
            }
            vec3(self.cursor.x, self.cursor.y, -DESKTOP_DEPTH)
        } else {
            space.relative(&hand.grip).pos
        };
        c.hand = at;

        // The other hand aims, or this one if the other isn't there; on the desktop, the eyes do.
        c.aims = (!c.desktop).then(|| if engine.input.hand(other(c.side)).tracked { other(c.side) } else { c.side });
        c.aim = aim(engine, &c.aim_ray(engine));

        if c.lock > 0.0 {
            c.lock -= dt;
            c.anchor = at;
        }
        self.adjust(c, engine, shared, &hand, at);

        // Duplicate counts up while the hand holds still.
        if c.counting() {
            c.counted += dt;
            let n = (2 + (c.counted / 0.62) as u32).min(spell::MAX_COPIES);
            let last = c.steps.last_mut().unwrap();
            if n > last.count {
                last.count = n;
                engine.haptic(c.side, 0.38, 0.028);
                let sub = if n == spell::MAX_COPIES { "Release or add a verb" } else { "Hold still to add copies" };
                c.say(shared, c.path_text(), sub);
            }
        }

        let local = face.conj() * (at - c.anchor) / RING_SCALE;
        c.hover = match c.level {
            Level::Verb => spell::hover_verb(local, c.desktop),
            Level::Form => spell::hover_slot(local),
        };
        if c.lock <= 0.0
            && c.grip.is_none()
            && let Some(word) = pick(c, local)
        {
            c.anchor = at;
            if c.desktop {
                // The next runes come up in the middle of the screen.
                self.cursor = Vec3::ZERO;
                c.anchor = vec3(0.0, 0.0, -DESKTOP_DEPTH);
                c.hand = c.anchor;
            }
            (c.lock, c.age, c.counted) = (LOCK, 0.0, 0.0);
            engine.haptic(c.side, 0.45, 0.025);
            let burst = Burst::new(space.point(at), c.color(), 14).speed(0.9).life(0.45).size(0.008);
            fx.burst(engine, burst);
            let sub = match c.level {
                Level::Form => "",
                Level::Verb if word == "Duplicate" => "Hold still to add copies",
                Level::Verb if spell::adjustable(word) => "Squeeze grip to adjust  -  release to cast",
                Level::Verb => "Release or choose another verb",
            };
            c.say(shared, c.path_text(), sub);
            event!("picked {word}");
        }

        let world = space.point(c.hand);
        words.place_panel(engine, world + Vec3::Y * 0.2);
        // Sparks trail behind the hand.
        if c.hand.distance(c.trail) > 0.015 {
            fx.burst(engine, Burst::new(world, c.color(), 2).speed(0.08).life(0.5).size(0.006).rise(0.05));
            c.trail = c.hand;
        }

        if hand.trigger.pressed {
            return true;
        }
        self.cursor = Vec3::ZERO;
        if c.verbs.is_empty() {
            return false;
        }
        if c.steps.len() != c.verbs.len() {
            shared.notices.push(Notice::new("Choose a form for each verb", "Incomplete weave cancelled", c.color()));
            event!("cast cancelled (incomplete)");
            return false;
        }
        let pairs: Vec<String> = c.steps.iter().map(|s| format!("{}.{}", s.verb, s.form)).collect();
        event!("cast released: {} -> {}", pairs.join(" "), describe(&c.aim));
        shared.released.push(CastReleased { steps: std::mem::take(&mut c.steps), aim: c.aim, side: c.side, hand_pos: world });
        false
    }

    /// While the trigger is held, the grip sets the strength of the form picked last.
    fn adjust(&mut self, c: &mut Casting, engine: &mut Engine, shared: &mut Shared, hand: &Hand, at: Vec3) {
        let Some(form) = c.steps.last().map(|s| s.form).filter(|f| c.level == Level::Verb && spell::adjustable(f)) else { return };
        if !hand.squeeze.pressed {
            if c.grip.take().is_some() {
                (c.lock, c.anchor) = (LOCK, at);
                c.say(shared, c.path_text(), "Release or choose another verb");
            }
            return;
        }
        let head = engine.input.head;
        let away = engine.input.hand(other(c.side));
        // How far apart the hands are.
        let span = if c.desktop {
            0.45 + at.x
        } else if away.tracked {
            away.grip.pos.distance(hand.grip.pos)
        } else {
            0.45
        };
        if c.grip.is_none() {
            engine.haptic(c.side, 0.32, 0.025);
        }
        let g = c.grip.get_or_insert_with(|| Grip {
            origin: at,
            last: at,
            span,
            rot: hand.grip.rot,
            points: vec![Vec3::ZERO],
            speed: 0.0,
            text: String::new(),
        });
        c.anchor = at;
        let p = &mut c.steps.last_mut().unwrap().params;
        let text = match form {
            "Spin" => {
                let twist = if c.desktop {
                    (g.origin.x - at.x) * 14.0
                } else {
                    let turn = hand.grip.rot * g.rot.conj();
                    let a = 2.0 * vec3(turn.x, turn.y, turn.z).dot(head.forward()).atan2(turn.w);
                    // The short way round, however the two rotations happen to be written.
                    (a + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI
                };
                let spin = (twist * 2.5).clamp(-4.0, 4.0);
                p.spin = Some(spin);
                format!("{spin:.1} rad/s")
            }
            "Push" | "Pull" => {
                g.speed = g.speed.max(at.distance(g.last) / engine.dt.max(0.01));
                let speed = (g.speed * 2.5).clamp(0.5, 8.0);
                p.speed = Some(speed);
                format!("{speed:.1} m/s")
            }
            "Line" => {
                let turn = if c.desktop { head.rot } else { engine.input.rig.rot };
                let point = turn * (at - g.origin);
                if g.points.len() < 64 && g.points.last().is_some_and(|l| l.distance(point) > 0.025) {
                    g.points.push(point);
                }
                if g.points.len() > 1 {
                    p.path = Some(g.points.clone());
                }
                format!("Path  -  {} points", g.points.len())
            }
            "Lift" => {
                let lift = ((at.y - g.origin.y) * 10.0).clamp(-12.0, 12.0);
                p.lift = Some(lift);
                format!("{lift:+.1} m")
            }
            _ => {
                let scale = (1.0 + (span - g.span) * if c.desktop { 4.0 } else { 2.4 }).clamp(0.3, 2.6);
                p.scale = Some(scale);
                format!("{scale:.1}x")
            }
        };
        g.last = at;
        if g.text != text {
            g.text = text.clone();
            c.say(shared, format!("{form}  -  {text}"), "Release grip to keep weaving");
        }
    }

    /// Give the grip back to a hand once it has cast and let go, so the squeeze that set a spell never picks anything up.
    fn free_grips(&mut self, engine: &mut Engine) {
        for side in Side::BOTH {
            let i = side as usize;
            let casts = self.casting.as_ref().is_some_and(|c| c.side == side);
            let hand = engine.input.hand(side);
            if self.locked[i] && !casts && hand.tracked && !hand.squeeze.pressed {
                self.locked[i] = false;
                engine.can_grab[i] = true;
            }
        }
    }

    // ---- drawing

    /// The rings and the aim, once the player is where they will be drawn.
    pub fn draw(&self, engine: &mut Engine, fx: &Fx, words: &Words) {
        let Some(c) = &self.casting else { return };
        let space = c.space(engine);
        let rings = Transform { pos: space.point(c.anchor), rot: space.rot * c.face(engine), scale: Vec3::splat(RING_SCALE) };
        let now = engine.time as f32;
        let vis = ((c.age - RING_DELAY) / 0.12).clamp(0.0, 1.0);
        let color = c.color();
        let ray = c.aim_ray(engine);
        let r = &mut engine.render;
        if vis > 0.0 {
            let slots: Vec<(Vec3, &str, Vec3, bool)> = match c.level {
                Level::Verb => (0..VERBS.len()).map(|i| (verb_dir(i, c.desktop), VERBS[i], verb_color(VERBS[i]), c.hover == Some(i))).collect(),
                Level::Form => {
                    let list = forms(c.verbs.last().unwrap()).iter().enumerate();
                    list.map(|(k, f)| (spell::slot_dir(FORM_SLOTS[k]), *f, color, c.hover == Some(FORM_SLOTS[k]))).collect()
                }
            };
            for (i, (dir, word, tint, hovered)) in slots.into_iter().enumerate() {
                let pulse = 1.0 + 0.08 * (now * 5.0 + i as f32).sin();
                let size = 0.012 * vis * pulse * if hovered { 1.7 } else { 1.0 };
                let put = |at: Vec3, size: f32| Transform { pos: rings.point(at), rot: rings.rot, scale: Vec3::splat(size * RING_SCALE) };
                r.paint(glowing(fx.ball, fx, tint).order(10), &put(dir * SLOT_R, size));
                if let Some(p) = words.label(word) {
                    let at = dir * SLOT_R + Vec3::Y * (1.9 * size);
                    r.paint(p.tint(pale(tint, 0.35)).order(11), &put(at, 1.5 * size));
                }
            }
            let line = 0.35 * vis;
            let hoop = |r: &mut Renderer, f: &dyn Fn(f32, f32) -> Vec3, color: Vec3| {
                let points: Vec<Vec3> = (0..=64)
                    .map(|k| {
                        let (s, c) = (k as f32 / 64.0 * TAU).sin_cos();
                        rings.point(f(s, c) * SLOT_R)
                    })
                    .collect();
                r.stroke(&points, LINE, [color.x, color.y, color.z, line]);
            };
            match c.level {
                Level::Verb if c.desktop => hoop(r, &|s, c| vec3(s * 1.27, c * 0.97, 0.0), vec3(0.95, 0.8, 0.5)),
                Level::Verb => {
                    hoop(r, &|s, c| vec3(s * 1.27, c * 0.97, s * -0.72), vec3(0.95, 0.8, 0.5));
                    hoop(r, &|s, c| vec3(s * 1.27, c * 0.97, s * 0.57), vec3(0.95, 0.78, 0.46));
                }
                Level::Form => hoop(r, &|s, c| vec3(s, c, 0.0), color),
            }
        }
        let dot = |r: &mut Renderer, at: Vec3, radius: f32, color: Vec3| {
            r.paint(Painted::new(fx.ball, fx.plain).tint(color).casts(Casts::No), &Transform::at(at).scaled(Vec3::splat(radius)));
        };
        if c.counting() && vis > 0.0 {
            // One bead for each copy.
            for k in 0..c.steps.last().unwrap().count {
                dot(r, rings.point(vec3((k as f32 - 3.5) * 0.015, 0.03, 0.0)), 0.004, vec3(1.0, 0.9, 0.6));
            }
        }
        dot(r, rings.pos, 0.004, color);
        if c.desktop {
            dot(r, space.point(c.hand), 0.006, Vec3::ONE);
        }

        // Where the spell will land.
        if c.verbs.is_empty() {
            return;
        }
        let a = &c.aim;
        let rgba = |alpha: f32| [color.x, color.y, color.z, alpha];
        if !c.desktop {
            r.stroke(&[ray.pos, a.point], LINE, rgba(0.8));
        }
        let at = Transform::new(a.point + a.normal * 0.02, Quat::from_to(Vec3::Z, a.normal));
        r.stroke_circle(&at, 0.12, 0.004, rgba(1.0));
        r.stroke_circle(&at, 0.06, 0.004, rgba(0.6));
    }
}

/// Has the hand moved into a rune? Then the spell grows by its word.
fn pick(c: &mut Casting, local: Vec3) -> Option<&'static str> {
    match c.level {
        Level::Verb => {
            let verb = VERBS[spell::pick_verb(local, c.desktop)?];
            c.verbs.push(verb);
            c.level = Level::Form;
            Some(verb)
        }
        Level::Form => {
            let verb = *c.verbs.last()?;
            let form = forms(verb)[spell::pick_form(local, verb)?];
            c.steps.push(Step::new(verb, form));
            c.level = Level::Verb;
            Some(form)
        }
    }
}

fn describe(a: &AimHit) -> String {
    if a.weave.is_some() {
        "creation".into()
    } else if a.body.is_some() {
        "prop".into()
    } else if let Some(i) = a.runestone {
        format!("runestone {i}")
    } else if a.open_sky {
        "sky".into()
    } else if a.hit {
        format!("ground ({:.1}, {:.1}, {:.1})", a.point.x, a.point.y, a.point.z)
    } else {
        "nothing".into()
    }
}

/// What is at the end of this ray? Things in a hand are looked past, and so are the garden's own sensors.
pub fn aim(engine: &Engine, ray: &Transform) -> AimHit {
    let (from, dir) = (ray.pos, ray.forward());
    let world = &engine.world;
    let mut a = AimHit { origin: from, dir, normal: Vec3::Y, ..Default::default() };
    let seen = |b: &BodyState| !b.is_held() && (!b.is_sensor() || b.entity.is_some_and(|e| world.has::<WeavePart>(e)));
    if let Some(h) = engine.physics.raycast_where(from, dir, 70.0, seen) {
        (a.hit, a.point, a.normal) = (true, h.point, h.normal);
        if let Some(e) = h.entity {
            a.weave = world.get::<WeavePart>(e).map(|p| p.0);
            a.body = Some(e).filter(|e| a.weave.is_none() && world.has::<Prop>(*e));
            a.runestone = world.get::<Runestone>(e).map(|r| r.0);
        }
        return a;
    }
    a.open_sky = dir.y > 0.1 && !sky_blocked(from, dir);
    a.point = from + dir * 14.0;
    if dir.y < -0.01 {
        let t = (from.y - height(from.x, from.z)) / -dir.y;
        if t > 0.0 && t < 70.0 {
            a.point = from + dir * t;
        }
    }
    a
}

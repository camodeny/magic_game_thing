//! Words: a label for every rune, the message panel, the spellbook, and what a desktop player sees on the screen. All are
//! drawn once onto textures, the panel again whenever it has something new to say.

use crate::fx::{pale, shade, verb_color};
use crate::shared::*;
use crate::spell::{RECIPES, VERBS, forms};
use noodle::prelude::*;

/// The letters the game was laid out with, or the nearest a headset has.
const FONT: &str = "'Fira Mono', 'Roboto Mono', ui-monospace, Menlo, monospace";
const CREAM: Vec3 = vec3(1.0, 0.95, 0.81);
/// Seconds that a message stays.
const STAYS: f32 = 2.8;

const PANEL: [f32; 2] = [1024.0, 232.0];
const PANEL_WIDTH: f32 = 0.44;
const BOOK: [f32; 2] = [1024.0, 1500.0];
const BOOK_WIDTH: f32 = 0.62;
const HINTS: [&str; 2] = [
    "Click to capture mouse  -  Hold LMB: open the rings, drag into a rune, then a form  -  RMB while casting: adjust  -  Release: cast",
    "WASD move  -  Space float  -  Arrows turn while casting  -  RMB grab  -  B spellbook  -  Tab reset meadow",
];

pub struct Words {
    labels: Labels,
    label: Painted,
    /// 1 m square.
    card: MeshId,
    panel: TextureId,
    panel_look: LookId,
    /// The same, for the screen: always in front.
    toast_look: LookId,
    book_look: LookId,
    page_look: LookId,
    hints_look: LookId,
    /// Where the panel floats, in the play space, so that it comes along on a platform.
    panel_at: Transform,
    left: f32,
    sticky: bool,
    pub book_open: bool,
    book_at: Transform,
}

/// The size at which this line fits, `size` or smaller.
fn fitting(text: &str, size: f32, width: f32) -> f32 {
    size.min(size * width / text_width(&format!("{size}px {FONT}"), text).max(1.0))
}

fn upright(look: Vec3) -> Quat {
    Quat::from_to(Vec3::Z, if look.flat().len2() > 1e-6 { look.flat().normalize() } else { Vec3::Z })
}

impl Words {
    pub fn new(engine: &mut Engine, shared: &mut Shared) -> Words {
        let r = &mut engine.render;
        let mut all: Vec<&str> = VERBS.to_vec();
        for f in VERBS.iter().flat_map(|v| forms(v)) {
            if !all.contains(f) {
                all.push(f);
            }
        }
        let labels = Labels::new(r, &all, 256, 64, |c, word| {
            let size = fitting(word, 42.0, 224.0);
            let font = format!("{size}px {FONT}");
            let w = text_width(&font, word) + 28.0;
            // A dark pill keeps it readable against the meadow.
            c.fill("rgba(18, 33, 28, 0.78)").round_rect(128.0 - w * 0.5, 5.0, w, 54.0, 26.0);
            c.font(&font).fill("#fff").text(word, 128.0, 33.0, Align::Center);
        });
        let label = Painted::new(r.add_painted(&Mesh::plane(labels.aspect, 1.0)), r.add_look(Look::sheet(labels.texture)));
        let panel = r.add_canvas(&Canvas::new(PANEL[0] as u32, PANEL[1] as u32));
        let book = r.add_canvas(&draw_book());
        let hints = r.add_canvas(&draw_hints());
        shared.book = Some(book);
        Words {
            labels,
            label,
            card: r.add_painted(&Mesh::plane(1.0, 1.0)),
            panel,
            panel_look: r.add_look(Look::sheet(panel)),
            toast_look: r.add_look(Look::sheet(panel).on_top()),
            book_look: r.add_look(Look::sheet(book)),
            page_look: r.add_look(Look::sheet(book).on_top()),
            hints_look: r.add_look(Look::sheet(hints).on_top()),
            panel_at: Transform::at(vec3(0.0, -100.0, 0.0)),
            left: 0.0,
            sticky: false,
            book_open: false,
            book_at: Transform::default(),
        }
    }

    /// A rune's name on a card 1 m tall.
    pub fn label(&self, word: &str) -> Option<Painted> {
        Some(self.label.uv(self.labels.uv(word)?))
    }

    /// Float the panel here (in the world), facing the player.
    pub fn place_panel(&mut self, engine: &Engine, at: Vec3) {
        let t = Transform::new(at, upright(engine.input.head.pos - at));
        self.panel_at = engine.input.rig.relative(&t);
    }

    /// After everything that may have something to say.
    pub fn update(&mut self, engine: &mut Engine, shared: &Shared, casting: bool) {
        if !self.sticky {
            self.left -= engine.dt;
        }
        if let Some(n) = shared.notices.last() {
            engine.render.set_canvas(self.panel, &draw_panel(n, engine.input.flat));
            (self.left, self.sticky) = (STAYS, n.sticky);
            // News from the garden may come long after the last cast, far from where the panel was.
            let head = engine.input.head;
            let far = engine.input.rig.compose(&self.panel_at).pos.distance(head.pos) > 1.5;
            if far && !casting {
                let ahead = head.rot * vec3(0.0, -0.12, -0.75);
                self.place_panel(engine, head.pos + ahead);
            }
        }
        // A spell that was dropped halfway leaves nothing up.
        if self.sticky && !casting {
            (self.sticky, self.left) = (false, self.left.min(0.6));
        }
        let turns_page = Side::BOTH.iter().any(|s| engine.input.hand(*s).secondary.just_pressed);
        if turns_page && !casting {
            self.book_open = !self.book_open;
            // Called up in front of the player, a little below their eyes.
            let head = engine.input.head;
            let ahead = head.forward().flat();
            let ahead = if ahead.len2() > 1e-6 { ahead.normalize() } else { -Vec3::Z };
            self.book_at = Transform::new(head.pos + ahead * 0.8 - Vec3::Y * 0.12, upright(-ahead));
        }
    }

    pub fn draw(&self, engine: &mut Engine) {
        let (head, rig) = (engine.input.head, engine.input.rig);
        let r = &mut engine.render;
        let card = |look: LookId| Painted::new(self.card, look);
        if !engine.input.flat {
            if self.left > 0.0 {
                let size = vec3(PANEL_WIDTH, PANEL_WIDTH * PANEL[1] / PANEL[0], 1.0);
                r.paint(card(self.panel_look).order(12), &rig.compose(&self.panel_at.scaled(size)));
            }
            if self.book_open {
                let size = vec3(BOOK_WIDTH, BOOK_WIDTH * BOOK[1] / BOOK[0], 1.0);
                r.paint(card(self.book_look).order(9), &self.book_at.scaled(size));
            }
            return;
        }
        // The desktop's screen, as a sheet of glass before the eyes: 720 units high, and as wide as the window.
        const FAR: f32 = 0.2;
        let unit = 2.0 * FAR * (37.5f32).to_radians().tan() / 720.0;
        let half = 360.0 * noodle::host::view_width() / noodle::host::view_height();
        let mut put = |look: LookId, x: f32, y: f32, w: f32, h: f32| {
            let at = Transform::at(vec3(x * unit, y * unit, -FAR)).scaled(vec3(w * unit, h * unit, 1.0));
            r.paint(card(look).order(1000), &head.compose(&at));
        };
        put(self.hints_look, -half + 10.0 + 460.0, -360.0 + 8.0 + 18.0, 920.0, 36.0);
        if self.left > 0.0 {
            let k = 26.0 / 62.0;
            put(self.toast_look, 0.0, -360.0 + 70.0 + PANEL[1] * k * 0.5, PANEL[0] * k, PANEL[1] * k);
        }
        if self.book_open {
            let h = 720.0 * 0.86;
            let w = h * BOOK[0] / BOOK[1];
            put(self.page_look, half - 16.0 - w * 0.5, 360.0 - 16.0 - h * 0.5, w, h);
        }
    }
}

fn draw_panel(n: &Notice, snug: bool) -> Canvas {
    let mut c = Canvas::new(PANEL[0] as u32, PANEL[1] as u32);
    let room = PANEL[0] - 72.0;
    let title = fitting(&n.title, 62.0, room);
    // A long line under the title is broken into as many smaller ones as it takes.
    let one = fitting(&n.sub, 40.0, room);
    let lines = if one >= 28.0 { 1.0 } else { (26.0 * 1.12 / one).ceil() };
    let sub = if lines == 1.0 { one } else { (108.0 / (lines * 1.18)).min(26.0) };
    let fonts = [title, sub].map(|s| format!("{s}px {FONT}"));
    let mut width = PANEL[0] - 16.0;
    if snug {
        let widest = text_width(&fonts[0], &n.title).max(text_width(&fonts[1], &n.sub));
        width = width.min(widest + 104.0);
    }
    c.fill("rgba(23, 41, 33, 0.88)").round_rect((PANEL[0] - width) * 0.5, 8.0, width, 216.0, 40.0);
    let tall = if n.sub.is_empty() { 0.0 } else { lines * sub * 1.2 };
    let top = (PANEL[1] - title * 1.2 - tall) * 0.5;
    c.font(&fonts[0]).fill(&css(pale(n.color, 0.4), 1.0)).text(&n.title, 512.0, top + title * 0.6, Align::Center);
    c.font(&fonts[1]).fill(&css(CREAM, 1.0)).paragraph(&n.sub, 512.0, top + title * 1.2, room, sub * 1.2, Align::Center);
    c
}

fn draw_hints() -> Canvas {
    let mut c = Canvas::new(1840, 72);
    c.fill("rgba(255, 255, 255, 0.85)");
    // Something dark behind the letters, for bright meadows.
    c.set("shadowColor", "rgba(0, 0, 0, 0.8)").set("shadowBlur", "4");
    for (i, line) in HINTS.iter().enumerate() {
        let size = fitting(line, 26.0, 1830.0);
        c.font(&format!("{size}px {FONT}")).text(line, 4.0, 18.0 + 34.0 * i as f32, Align::Left);
    }
    c
}

/// The spellbook's page. It also stands on the lectern in the yard.
fn draw_book() -> Canvas {
    let (gold, ink) = (vec3(1.0, 0.85, 0.52), vec3(1.0, 0.95, 0.83));
    let (left, width) = (61.0, 902.0);
    let mut c = Canvas::new(BOOK[0] as u32, BOOK[1] as u32);
    c.fill("rgb(20, 56, 46)").round_rect(22.0, 22.0, BOOK[0] - 44.0, BOOK[1] - 44.0, 26.0);
    c.line("rgb(230, 189, 120)", 3.0).round_rect_line(23.5, 23.5, BOOK[0] - 47.0, BOOK[1] - 47.0, 25.0);
    let mut y = 61.0;
    let mut write = |c: &mut Canvas, text: &str, size: f32, color: Vec3, above: f32| {
        c.font(&format!("{size}px {FONT}")).fill(&css(color, 1.0));
        y = c.paragraph(text, left, y + above, width, size * 1.2, Align::Left) + 8.0;
        y
    };
    write(&mut c, "Rune Rings: spell weaving", 50.0, gold, 0.0);
    write(&mut c, "Choose a verb, then a form. Keep weaving pairs or release to cast.", 28.0, ink, 0.0);
    write(&mut c, "Aim at a creation to edit it. Pause on Duplicate to count copies.", 28.0, ink, 0.0);
    for (i, verb) in VERBS.iter().enumerate() {
        let below = write(&mut c, verb, 32.0, verb_color(verb), if i == 0 { 18.0 } else { 4.0 });
        c.font(&format!("28px {FONT}")).fill(&css(ink, 1.0));
        c.text(&forms(verb).join(", "), left + 230.0, below - 8.0 - 19.0, Align::Left);
    }
    write(&mut c, "Recipes", 38.0, gold, 18.0);
    for (name, how) in RECIPES {
        write(&mut c, &format!("{name}: {how}"), 23.0, ink, 0.0);
    }
    let grip = "Grip while a form is chosen (trigger still held) to set its strength: spread hands, twist, flick, raise or draw.";
    write(&mut c, grip, 24.0, shade([0.75, 0.9, 0.85]), 18.0);
    c
}

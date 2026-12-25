//! Sparks and bursts, and the looks and small meshes that the magic shares.

use crate::shared::Dice;
use noodle::prelude::*;

/// A cloud of small additive glows that drift, slow down and shrink.
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub pos: Vec3,
    /// A screen colour.
    pub color: Vec3,
    pub count: u32,
    pub speed: f32,
    pub life: f32,
    pub size: f32,
    /// Added to every spark's upward speed (m/s).
    pub rise: f32,
    /// Start anywhere in a ball this big.
    pub radius: f32,
    /// Start on the surface of that ball and fly to its middle, as into a gravity well.
    pub inward: bool,
}

impl Burst {
    pub fn new(pos: Vec3, color: Vec3, count: u32) -> Burst {
        Burst { pos, color, count, speed: 1.2, life: 0.7, size: 0.018, rise: 0.2, radius: 0.0, inward: false }
    }
    pub fn speed(mut self, s: f32) -> Burst {
        self.speed = s;
        self
    }
    pub fn life(mut self, l: f32) -> Burst {
        self.life = l;
        self
    }
    pub fn size(mut self, s: f32) -> Burst {
        self.size = s;
        self
    }
    pub fn rise(mut self, r: f32) -> Burst {
        self.rise = r;
        self
    }
    pub fn radius(mut self, r: f32) -> Burst {
        self.radius = r;
        self
    }
    pub fn inward(mut self) -> Burst {
        self.inward = true;
        self
    }
}

pub struct Fx {
    pub dice: Dice,
    /// Radius 1.
    pub ball: MeshId,
    /// A square from -1 to 1.
    pub quad: MeshId,
    /// Lit like the rest of the painted garden.
    pub solid: LookId,
    /// The same with a grain, for meshes with texture coordinates.
    pub stone: LookId,
    /// The colour as it is.
    pub plain: LookId,
    /// See-through.
    pub ghost: LookId,
    /// Light with some body to it, see [`glowing`].
    pub light: LookId,
    /// A soft round light facing the eye, as big as its scale.
    pub halo: LookId,
    /// The hands: a handle and a ring.
    handle: MeshId,
    ring: MeshId,
}

/// Light added in a linear-light engine, which is how the rings were tuned, stays its own colour over a bright sky. Added
/// to screen colours it would burn out to white. So it covers some of what is behind it instead.
pub fn glowing(mesh: MeshId, fx: &Fx, color: Vec3) -> Painted {
    Painted::new(mesh, fx.light).tint(color * 0.8).alpha(0.7)
}

const HALO: &str = "
VARYING highp vec2 vCorner;
flat VARYING mediump vec4 vColor;
#ifdef VERTEX
void main() {
  vCorner = aPos.xy;
  vColor = iTint;
  gl_Position = project(facing(place(vec3(0.0)), aPos.xy, length(vec3(iRow0.x, iRow1.x, iRow2.x))));
}
#else
precision mediump float;
void main() { color = vec4(vColor.rgb, vColor.a * softDot(length(vCorner))); }
#endif
";

impl Fx {
    pub fn new(engine: &mut Engine) -> Fx {
        let r = &mut engine.render;
        let mut dice = Dice::new(77);
        let grain = r.add_canvas(&draw_grain(&mut dice));
        Fx {
            dice,
            ball: r.add_painted(&Mesh::icosphere(2)),
            quad: r.add_painted(&Mesh::quad()),
            solid: r.add_look(Look::toon(0.32)),
            stone: r.add_look(Look::toon(0.32).texture(grain)),
            plain: r.add_look(Look::unlit()),
            ghost: r.add_look(Look::unlit().blend(Blend::Alpha)),
            light: r.add_look(Look::unlit().blend(Blend::Premultiplied).no_fog()),
            halo: r.add_look(Look { blend: Blend::Add, double_sided: true, ..Look::custom_text(HALO) }),
            handle: r.add_mesh(&Mesh::capsule(0.022, 0.09, 16)),
            ring: r.add_mesh(&Mesh::torus(0.0425, 0.0075, 12, 32)),
        }
    }

    pub fn burst(&mut self, engine: &mut Engine, b: Burst) {
        let d = &mut self.dice;
        for _ in 0..b.count {
            let dir = d.unit();
            let life = b.life * d.range(0.6, 1.3);
            let size = b.size * d.range(0.6, 1.4);
            let (at, vel) = if b.inward {
                (b.pos + dir * b.radius, dir * (-1.1 * b.radius / life) + dir.cross(Vec3::Y) * b.speed)
            } else {
                (b.pos + d.unit() * (b.radius * d.roll().sqrt()), dir * (b.speed * d.range(0.3, 1.0)) + Vec3::Y * b.rise)
            };
            let drag = if b.inward { 0.0 } else { 2.2 };
            engine.particles.spark(&Spark { drag, ..Spark::new(at, vel, life, size, b.color) });
        }
    }

    /// The controllers, their pointing rays, and a box round whatever a hand could pick up.
    pub fn draw_hands(&self, engine: &mut Engine) {
        for side in Side::BOTH {
            let hand = *engine.input.hand(side);
            if !hand.tracked {
                continue;
            }
            let color = if side == Side::Left { Material::rgb(0.14, 0.31, 0.6) } else { Material::rgb(0.88, 0.38, 0.27) };
            let material = Material { roughness: 0.5, ..color };
            let part = |pos: Vec3, pitch: f32| {
                let part = Transform::new(pos, Quat::rot_x(pitch)).scaled(Vec3::splat(1.0 - 0.15 * hand.squeeze.value));
                hand.grip.compose(&part)
            };
            engine.render.draw(self.handle, &part(vec3(0.0, 0.0, 0.02), -1.2), &material);
            engine.render.draw(self.ring, &part(vec3(0.0, 0.03, -0.04), 0.4 + std::f32::consts::FRAC_PI_2), &material);

            let focus = *engine.focus(side);
            if focus.holding.is_some() {
                continue;
            }
            const HOT: [f32; 4] = [1.0, 0.85, 0.2, 1.0];
            if let Some(b) = focus.hover.and_then(|e| engine.body(e)) {
                let size = b.shape.world_half(&Mat3::from_quat(b.rot)) * 2.1;
                let at = Transform::at(b.pos).scaled(size);
                stroke_edges(&mut engine.render, &at, HOT);
            }
            // The arc of a teleport takes the place of the right hand's ray.
            let teleports = side == Side::Right && engine.player.teleport && hand.stick_y > 0.3;
            if !engine.input.flat && !teleports {
                let from = hand.aim.pos;
                let to = focus.ray_hit.map_or(from + hand.aim.forward() * 2.0, |h| h.0);
                let color = if focus.hover.is_some() { HOT } else { [1.0, 1.0, 1.0, 0.35] };
                engine.render.stroke(&[from, to], LINE, color);
            }
        }
    }
}

/// js/solids.js `stoneMat`: specks and fine seams on pale stone.
fn draw_grain(d: &mut Dice) -> Canvas {
    let mut c = Canvas::new(256, 256);
    c.fill("#e8e6df").rect(0.0, 0.0, 256.0, 256.0);
    for color in ["rgba(86, 83, 72, 0.055)", "rgba(255, 255, 245, 0.1)"] {
        c.fill(color);
        for _ in 0..1500 {
            c.rect(d.range(0.0, 256.0), d.range(0.0, 256.0), d.range(0.5, 3.0), d.range(0.5, 2.0));
        }
    }
    for _ in 0..16 {
        let (x, y) = (d.range(0.0, 256.0), d.range(0.0, 256.0));
        c.line("rgba(65, 68, 61, 0.14)", d.range(0.5, 1.3)).call("beginPath", &[]).call("moveTo", &[x, y]);
        c.call("lineTo", &[x + d.range(-12.0, 12.0), y + d.range(8.0, 24.0)]);
        c.call("lineTo", &[x + d.range(-16.0, 16.0), y + d.range(24.0, 40.0)]).call("stroke", &[]);
    }
    c
}

/// How thick lines are, in metres. Far ones are kept from getting thinner than a pixel and a half.
pub const LINE: f32 = 0.0015;

/// Lines along the edges of a unit box placed like this.
pub fn stroke_edges(render: &mut Renderer, at: &Transform, color: [f32; 4]) {
    let corner = |i: u32| {
        let s = |bit: u32| if i & bit != 0 { 0.5 } else { -0.5 };
        at.point(vec3(s(1), s(2), s(4)))
    };
    for i in 0..8u32 {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                render.stroke(&[corner(i), corner(i | bit)], 0.004, color);
            }
        }
    }
}

/// Lean a colour towards warm white, for words.
pub fn pale(c: Vec3, k: f32) -> Vec3 {
    c.lerp(vec3(1.0, 0.95, 0.76), k)
}

/// The colours in `spell` are arrays.
pub fn shade(c: [f32; 3]) -> Vec3 {
    vec3(c[0], c[1], c[2])
}
pub fn verb_color(verb: &str) -> Vec3 {
    shade(crate::spell::verb_rgb(verb))
}

/// The colour of a spell that comes to nothing.
pub const FIZZLE: Vec3 = vec3(0.72, 0.74, 0.84);

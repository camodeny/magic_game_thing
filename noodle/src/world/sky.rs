//! Daylight (js/render.js, atmosphere.js, sky.js): warm sun from the west, blue skylight in the shade, the painted
//! valley round the horizon, and fog that melts the far garden into it. Noodle's `PaintSky` starts out as just this
//! daylight, so only the sun, the shadows and the dome are set here.

use noodle::prelude::*;

/// js/atmosphere.js `sunOffset`: the sun shines from here towards the player.
pub const SUN_FROM: Vec3 = vec3(-27.0, 24.0, 17.0);

pub struct Sky {
    dome: SkyDome,
    look: LookId,
}

impl Sky {
    pub fn new(engine: &mut Engine) -> Sky {
        let render = &mut engine.render;
        render.env.sun_dir = SUN_FROM.normalize();
        // js/render.js: a box of 48 m. Its 2,048 texels are what a desktop got, and Forge on the headset.
        render.shadows = Shadows { size: 2048, half: 24.0, depth: 78.0, nudge: 0.03, ..Default::default() };
        let dome = SkyDome {
            turn_offset: 0.655,
            event_tint: vec3(1.08, 0.97, 0.84),
            event_light: vec3(0.08, 0.034, 0.01),
            ..SkyDome::new(render.load_texture("textures/valley.jpg", Wrap::Clamp))
        };
        let look = render.add_look(dome.look());
        render.dome = Some(look);
        Sky { dome, look }
    }
    /// How far the Moon Tide has warmed the sky, 0 to 1 (js/sky.js `tideLight`).
    pub fn set_tide(&mut self, engine: &mut Engine, amount: f32) {
        if self.dome.event != amount * 0.8 {
            self.dome.event = amount * 0.8;
            engine.render.look_mut(self.look).uniforms = self.dome.uniforms().to_vec();
        }
    }
}

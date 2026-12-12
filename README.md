# magic_game_thing

Rune Rings: a WebXR prototype of a radial "verb" magic system for VR.

Hold the trigger and drag your hand into a rune to pick a verb (Force, Bind, Shape, Reveal, Create, Break), drag again to pick its form, or drag down into **Chain** to add another verb (up to three). Release to cast; your other hand aims. Combos are hidden: some fizzle, and blank stone slabs in the yard show recipes when hit with Reveal.

Play it at https://camodeny.github.io/magic_game_thing/ in the Quest browser and press **Enter VR**. On desktop, select **Enter yard** to play with a mouse. Use **Menu** or **Esc** to return to the launch screen. **Controls & settings** includes the casting guide, sound, ring visibility, and yard reset.

Tick **Two-ring test** on the launch panel (or add `?rings=2` to the address) to try the two-ring test: two upright verb rings cross like an X seen from above, sharing the top and bottom slots, and the second ring's four own slots are placeholders (VR only).

## Code layout

There is no build step. `index.html` loads three.js r128 from a CDN, imports and initialises the [Rapier](https://rapier.rs) physics engine (`@dimforge/rapier3d-compat`, WebAssembly) from jsDelivr, then adds the game scripts in `js/` in order. They are plain (non-module) scripts sharing one global scope, so code that runs while a file loads can only use what earlier files declare.

| File               | What it holds                                                             |
| ------------------ | ------------------------------------------------------------------------- |
| `js/config.js`     | Verbs and colours, ring layout, practice-yard layout                      |
| `js/atmosphere.js` | Shared daylight palette, sun direction, sky shading for the sky and lake  |
| `js/render.js`     | Renderer, scene, sun and shadows, toon shading                            |
| `js/sky.js`        | Daylight sky and drifting painted clouds                                  |
| `js/terrain.js`    | Terrain height function, ground mesh, height sampling                     |
| `js/physics.js`    | Rapier world, terrain heightfield, player collider, stepping, ray queries |
| `js/landmarks.js`  | Lake and shore, observatory, gateway arch, plaza, stepping stones         |
| `js/sanctuary.js`  | Floating ruins, waterfall, flock and yard pennants                        |
| `js/vegetation.js` | Wind, grass, trees, boulders, flowers, per-frame scenery update           |
| `js/solids.js`     | Solids to stand on (box colliders that follow their meshes), the ledge    |
| `js/effects.js`    | Particles and timed effects                                               |
| `js/audio.js`      | Synthesized, spatialized sound                                            |
| `js/bodies.js`     | Rapier rigid bodies for props, spell states, Shape reshaping, creations   |
| `js/spellbook.js`  | Rune glyphs, spellbook, hidden murals                                     |
| `js/spells.js`     | The spell table: what every verb and combo does                           |
| `js/properties.js` | Property states (friction, polarity, heat), fire, and the 3-change budget |
| `js/puzzles.js`    | Puzzle areas (the Lodestone Run), heavy and fixed bodies                  |
| `js/input.js`      | Tether and grapple, controllers, mouse and keyboard                       |
| `js/casting.js`    | The rune rings and casting flow                                           |
| `js/main.js`       | Page buttons and the frame loop                                           |

Spells never call Rapier directly. They read `b.mesh.position`, write `b.vel` and `b.av`, and set the spell timers (`hold`, `float`, `tether`, `wellT`) and flags (`stuck`, `mass`, `fixed`, property states). `updateBodies` in `js/bodies.js` copies those into Rapier before each step and reads the results back.

Change the daylight palette in `js/atmosphere.js` to keep fog, sunlight, sky, and water in sync. Landscape materials live in `js/terrain.js` and `js/landmarks.js`, with no dependency on the spell table.

Format with `npx prettier --write .`.

Every spell is a placeholder for playtesting the feel of the rings.

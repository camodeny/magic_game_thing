# Rune Rings on Noodle

A VR spell-weaving game in a painted garden, for the Quest browser. It runs on [Noodle](https://github.com/camodeny/noodle), which lives in
its own repo. The first version, on three.js, is at the root of this repo and is what the live page serves.

## Running it

`Cargo.toml` says where the engine is. Use that same copy's `noodle` command, from this folder:

```sh
../../engine/noodle web .            # play it with live updates; add ?emulate to the address for a pretend Quest 3
../../engine/noodle web . --https    # play it on a headset on the same Wi-Fi
../../engine/noodle build-web .      # a page any web host can serve, in dist/
cargo test                           # the rules, the garden, and spells cast by a pretend headset
node tools/vrtest.mjs <url> <out>    # casts in an emulated headset, and takes pictures
node tools/compare.mjs               # this garden next to the three.js one
```

## Casting

Two upright rings cross like an X seen from above. Reveal sits at the crown and Break at the base, and both
rings share them. Ten verbs sit around the rings:

| Ring 1 (right side swings away from you) | Ring 2 (right side swings toward you) | Shared |
|---|---|---|
| Create, Shape, Transform, Divide | Force, Bind, Animate, Influence | Reveal, Break |

1. **Hold the trigger.** The rings open where your hand is.
2. **Move your hand into a verb rune.** In VR the depth of the motion counts, so you can tell the two rings apart.
3. **Move into one of that verb's forms.** They appear on a flat ring.
4. **Keep going** to weave more verb › form pairs into the same spell, or **release the trigger to cast**.
5. **Your other hand aims.** On the desktop, the crosshair aims.

Aim at a creation and cast pairs to **edit** it. A pair that fails ("fizzles") discards the whole cast.
Six creations can be alive at once.

Pause on **Duplicate** and the count rises from 2 to 8. You feel a haptic tick for each copy. Move on to the
next verb to lock the count.

**Grip adjusts the last form.** After choosing Grow, Shrink, Plane, Compress, Orbit, Spin, Push, Pull, Line or
Lift, squeeze grip with the trigger still held and move the casting hand:

| Form | How to adjust it |
|---|---|
| Grow, Shrink, Plane, Compress, Orbit | Spread or close your hands |
| Spin | Twist your wrist |
| Push, Pull | Flick |
| Lift | Raise or lower your hand. Lowering it brings a platform down |
| Line | Draw a path; the copies follow it |

Release grip to keep weaving.

### What the verbs do

**On a creation** (start with Create, or aim at an existing creation):

| Verb | Forms |
|---|---|
| Create | **Stone** is hard and walkable. A loose stone sphere is a real rolling body. **Light** glows, **Water** and **Fire** are soft, and **Plant** grows leaves |
| Shape | **Plane** (slab), **Sphere**, **Wall**, **Ring**, **Line**. With several copies, Ring and Line arrange them |
| Transform | **Grow** and **Shrink** change size. **Harden** makes it walkable and **Soften** makes it ghostly. **Freeze** turns it to ice: hard and still |
| Divide | **Duplicate** (count 2–8), **Split** (doubles the pieces at a smaller size), **Scatter** |
| Force | **Lift** raises it, by 1.2 m or as adjusted. **Push** and **Pull** set it drifting along your aim. **Spin**, **Compress** |
| Bind | **Self**: it follows you. A Plane bound to you becomes a platform under your feet. **Target**: it rides the prop it was cast on. **Ground**: it hugs the meadow. **Together**: copies pack tight |
| Animate | **Orbit**, **Follow**, **Seek** (the nearest prop), **Wander**, **Repeat** (bob) |
| Influence | A field with a 4.5 m reach. **Attract** makes a gravity well, **Repel** pushes things away, **Slow** and **Accelerate** change their speed |
| Reveal (on its own) | **Properties** and **Connections** describe it. **Memory** lists its last edits. **Hidden** works too |
| Break | **Undo** steps back one edit. **Dispel** and **Shatter** must be cast on their own, and remove it (Shatter in a burst). **Sever** strips its bindings, motion and field |

**Without a creation**, the verbs act directly on what you aim at.

On a prop (crate, barrel, pebble):

| Verb | What it does to the prop |
|---|---|
| Force | **Lift**, **Push** and **Pull** launch it (Pull sends it toward you). **Spin** spins it. **Compress** gathers nearby props to it |
| Bind | **Self** tethers it to your aim; pull either trigger to throw it. **Target** pins it in the air for 20 s, which makes a stepping stone. **Ground** slams it down and pins it there. **Together** glues it to the nearest prop |
| Transform | **Grow** and **Shrink** change its size and mass. **Harden** makes it heavy, **Soften** makes it bouncy, and **Freeze** holds it for 6 s |
| Divide | **Duplicate** makes the counted number of copies. **Split** halves it. **Scatter** blasts the props around it outward |
| Animate | For 20 s the prop orbits you, follows you, seeks other props, wanders or bounces |
| Influence | The prop carries a field for 20 s. **Attract on a prop you then throw is a moving gravity well** |
| Break | **Shatter** breaks it into shards. **Dispel** and **Sever** free it of spells and joints |

At the world:

| Spell | Effect |
|---|---|
| Force › Pull at a rock, tree or the ground | **Grapple**: you zip there and mantle onto ledges up to 6 m above where you hit |
| Force › Lift | A leap |
| Force › Push | A shockwave |
| Force › Compress or Influence › Attract | Gathers the props near the aim point |
| Reveal at a runestone | Shows two recipes |
| Reveal › Hidden into open sky | Calls a starfall |

### Recipes

| Recipe | Spell |
|---|---|
| Flying platform | Create › Stone, Shape › Plane, Bind › Self. Then look down and cast Force › Lift on it. Squeeze grip and raise your hand to go higher, or lower it to come down. Walk and the platform flies with you |
| Wandering gravity well | Create › Light, Influence › Attract, Animate › Wander |
| Rolling boulders | Create › Stone, Transform › Grow, Divide › Duplicate (hold for the count) |
| Orbiting lanterns | Create › Light, Divide › Duplicate, Animate › Orbit, Bind › Self |
| Ice bridge | Create › Water, Shape › Line, Transform › Freeze, Transform › Grow |
| Grapple | Force › Pull at the lookout rock east of the glade |

Floating islands hang over the meadow. Ride a platform up to them.

## Controls

| Action | VR (Quest Touch) | Desktop simulator |
|---|---|---|
| Cast | Hold **trigger**, move the hand through the runes, release | Click to capture the mouse. Hold **LMB**, drag the mouse into runes, release |
| Aim | The other hand's pointer | The crosshair. Mouse-look pauses while casting; the arrow keys still turn |
| Adjust the last form | **Grip** on the casting hand while the trigger is held | **RMB** while LMB is held |
| Grab or throw a prop | **Grip** (near or by ray) | **RMB** |
| Move or turn | Left stick moves, right stick snap-turns, right stick forward teleports | **WASD**. **Space** floats you up, gravity brings you down |
| Spellbook | **B / Y** | **B** (or **R / G**, the simulated B and Y) |
| Reset the meadow | **Menu** | **Tab** |

A hand that is casting never grabs: its grip sets the spell. Your other hand grabs as usual.

## Code

| Where | What |
|---|---|
| `src/spell.rs` | the verbs and forms, the rings' geometry, the rules of weaving |
| `src/cast.rs` | opening the rings, picking by hand, grip adjustments, aiming |
| `src/weave.rs` | creations and how they live |
| `src/direct.rs` | spells on props and on the world |
| `src/player.rs`, `text.rs`, `fx.rs` | the player's body, words, sparks and hands |
| `src/shared.rs` | what the magic and the garden know of each other |
| `src/world/` | the garden; `mod.rs` says how to write an area |

## Limits

It has not run on a real headset yet. Light spells glow but don't light the ground, and hands cast no shadow.

# sprite-stack-engine

A prototype GPU renderer for sprite-stacked objects, in Rust with `wgpu`. It loads the objects the
[sprite-stack-object skill](https://github.com/andthattoo/sprite-stack-object-skill) makes (slice sheets, moving parts,
walk frames, blinking lamps) and draws a city of 10,000 of them with the skill's lighting, outline and lamp halos.

On top of the renderer there is now a first playable scene, the field: a windy meadow at dusk where a swordsman
walks a path through a torii to a shrine and fights the bandits waiting there. It is a prototype to judge the feel
by, not a game: one scene, no sound, no menus, no health bar.

![walking through the grass](docs/field-1.png)
![a hit in the shrine yard](docs/field-3.png)

(Also docs/field-2.png, a slash on the path, and docs/field-4.png, at the shrine. All four are 640 x 360 pictures
drawn off-screen with a stand-in player at the keys, saved at twice their size.)

## Run it

```
cargo run --release -- --scene field    # the playable field
cargo run --release                     # a window with the city
```

The `assets` folder is in the repository. To rebuild it (the skill's example page is not in this repository; it
comes with the sprite-stack-object skill):

```
node tools/export.js path/to/sprite-stack-viewer.html art/field-objects.html   # objects: the city's five, then the field's ten
node tools/make-sprites.js                                                      # flat sprites: assets/sprites
```

`tools/export.js` with no pages exports only the skill's example page (the city's objects), which is not enough for
the field. `node tools/make-sprites.js out/x --contact` also writes enlarged contact sheets to look at.

Field keys: WASD or arrows run (as seen on screen), J or the left mouse button slashes, Space or Shift dashes, Q/E turn
the camera, R starts again (so does dying, after three seconds), 1-4 pixel size, 0 zoom out, L lighting, O outline,
Esc quit. The title bar shows the player's health and how many bandits are left.

City window keys: WASD or arrows move, Q/E turn, 1-4 pixel size, 0 zoom out, Space auto camera, L lighting, O outline, Esc quit.
The title bar shows objects in view, slices drawn and frame times.

```
cargo run --release -- --bench                  # no window: timings for a 960 x 540 picture
cargo run --release -- --bench --fit            # the whole city in one picture, every object in view
cargo run --release -- --compare                # draw each object like the skill's viewer and count differing pixels
cargo run --release -- --bench --scene field    # a stand-in player walks the field and fights; timings at the end
cargo run --release -- --bench --scene fight-test   # a scripted fight in a small arena, with PASS/FAIL checks
cargo run --release -- --help                   # every flag, and the other test scenes (sway-test, sprite-test)
```

`--bench --scene field --size 640x360 --frames N --shot f.png --shot-scale 2` saves frame N of that walk; the frame
numbers of its hits and stops are printed at the end of a run.

## The field

- **Scenery** (`art/field-objects.html`, drawn with the skill): grass, pampas, maple, pine, rock, stone lantern,
  torii, shrine, fence, banner, three paints each. `src/field.rs` places about 34,000 of them by rule from a seed:
  grass in drifts with clearings, pampas in clumps, trees by kind, a fenced yard.
- **Ground**: painted by the light shader from the world position (grass floor, bare earth, a path, the yard). The
  same noise is computed in Rust, so tufts are planted where grass is painted.
- **Wind**: swaying objects are bent by moving their slices sideways by whole pixels, more the higher the slice, with
  gusts that roll across the field. Fighters push grass aside and press it down.
- **Scale**: an object can be drawn at any size (`Object::scale`). The buildings and trees were drawn small, so the
  field draws them at about twice their size next to the 30 px characters; their pixels are therefore twice as big
  as the characters' pixels.
- **Characters and effects** (`tools/make-sprites.js`): flat sprites in 8 directions, drawn into the same picture and
  depth buffer as the slices, so they go behind and in front of things without sorting. Slash arcs, sparks, blood,
  dust and falling petals are CPU particles.
- **The fight** (`src/game.rs`, `src/collide.rs`): a fixed 120 Hz step; circles and boxes that cannot be walked
  through; a slash that hits what is in its arc; knockback, hit flash, hit-stop and screen shake.

## How it draws

- **One quad per slice.** Every slice of every object in view is one instance in a single draw call. Slices are trimmed
  to the rectangle their pixels cover and packed into one atlas.
- **No sorting.** A slice's depth is how far it is raised. At any one screen pixel, the slice raised further is the one
  nearer the camera, so the depth buffer gets overlaps right between slices, parts and objects alike.
- **The same pixels as the skill.** The fragment shader finds the slice pixel under a screen pixel exactly as the
  skill's JavaScript does (un-squash, un-rotate, floor), and the picture is drawn at one screen pixel per slice pixel,
  then stretched over the window.
- **Lighting is one full-screen pass.** The slice pass also writes each pixel's height. The light pass reads the heights
  around a pixel for walls, shade and lit edges, draws the outline, and adds the lamp halos. A 1/8-size mask of where
  lamps are keeps the halo loop off pixels no lamp can reach.
- **Animation is data.** `tools/export.js` samples the skill's motion functions (`turn`, `move`, `lift`, `bob`) 120 times
  a second over the object's loop. Walk frames pick a sheet by time; blinking lamps are switched in the shader.

## What was measured

On an RTX 5080 (Vulkan), release build, off-screen, 10,104 objects in the city. "Frame" is building the slice list on
one CPU core, uploading it, and waiting for the GPU to finish.

| Picture | Objects in view | Slices drawn | Frame | GPU part |
| --- | --- | --- | --- | --- |
| 960 x 540 | 374 | 14,000 | 0.5 ms | 0.2 ms |
| 1920 x 1080 | 1,330 | 50,000 | 1.3 ms | 0.65 ms |
| 5504 x 3620 (whole city) | 10,104 | 375,000 | 9.2 ms | 5.5 ms |

A city of 100,000 objects with a 1920 x 1080 picture takes 1.6 ms a frame: objects out of view cost only the check that
skips them.

`--compare` against the skill's own renderer, 15 pictures: no pixel differs by more than 2 levels out of 255; 250 of
904,000 pixels differ at all (rounding in the halo).

The field, 34,057 objects, with the stand-in player walking and fighting:

| Picture | Objects in view | Slices drawn | Frame | GPU part |
| --- | --- | --- | --- | --- |
| 960 x 540 | 3,900 | 56,000 | 1.1 ms | 0.18 ms |
| 1920 x 1080 | 16,900 | 237,000 | 3.7 ms | 0.48 ms |

Most of the field's frame is the CPU walking all 34,000 objects to find the ones in view and writing their slices;
there is no grid to skip the far ones yet. The game step itself takes 0.003 ms.

The `--compare` figures above were for the city's five objects. With the field's ten there are 45 pictures, and
still no pixel differs by more than 2 levels (swaying objects are compared standing still, since the skill's viewer
has no wind).

## Not done yet

- The field has never been played by a person: no visible window was opened while it was built. Everything about
  its feel (run speed, slash timing, hit-stop, shake, knockback, wind, how dangerous the bandits are) was set from
  still pictures and numbers. The key and mouse mapping was checked by reading the code and by running the window
  hidden, not by pressing keys.
- The bandits are easy: one that is hit is staggered until the next hit lands, they walk straight at the player
  with no path-finding, and there are only four. There is no sound, no health bar (the title bar has the number), no
  win or lose screen: dying or R starts the scene again.
- A character directly behind another, or behind a tree, the torii or the shrine, is hidden; nothing fades or
  outlines them. Tall grass hides feet and legs.
- Characters are lit as one flat height and their pixels are half the size of the scaled scenery's.
- The slash arc is one picture turned to the facing; it keeps playing during hit-stop. Particles do not collide with
  objects. Dead bodies lie where they fall and can overlap a lantern.
- Bent grass only shifts sideways and sinks; shadows do not follow the bend exactly.
- Only tested on one machine (Windows, Vulkan). Nothing here is known to work in a browser yet, though `wgpu` can target one.
- The slice list is rebuilt for every object in view every frame. Objects that did not move could keep theirs.
- Drawing the top slice first was meant to let the GPU skip hidden pixels; it made no measurable difference.
- Shadows fall on the ground only, not on roofs. Objects that overlap in the world cut into each other.
- The streets and the meadow are drawn by the ground shader; there is no tile map.

# sprite-stack-engine

A prototype GPU renderer for sprite-stacked objects, in Rust with `wgpu`. It loads the objects the
[sprite-stack-object skill](https://github.com/andthattoo/sprite-stack-object-skill) makes (slice sheets, moving parts,
walk frames, blinking lamps) and draws a city of 10,000 of them with the skill's lighting, outline and lamp halos.

It is a renderer and a demo, not a game engine yet: no input mapping, audio, physics or scenes.

## Run it

```
node tools/export.js          # once: writes assets/ from the skill's viewer page
cargo run --release           # a window with the city
```

Window keys: WASD or arrows move, Q/E turn, 1-4 pixel size, 0 zoom out, Space auto camera, L lighting, O outline, Esc quit.
The title bar shows objects in view, slices drawn and frame times.

```
cargo run --release -- --bench                  # no window: timings for a 960 x 540 picture
cargo run --release -- --bench --fit            # the whole city in one picture, every object in view
cargo run --release -- --compare                # draw each object like the skill's viewer and count differing pixels
cargo run --release -- --help
```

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

## Not done yet

- Only tested on one machine (Windows, Vulkan). Nothing here is known to work in a browser yet, though `wgpu` can target one.
- The slice list is rebuilt for every object in view every frame. Objects that did not move could keep theirs.
- Drawing the top slice first was meant to let the GPU skip hidden pixels; it made no measurable difference.
- Shadows fall on the ground only, not on roofs. Objects that overlap in the world cut into each other.
- The streets are drawn by the ground shader for this demo; there is no tile map.

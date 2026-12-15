# Last Bend · The Night Mail

Take a telegram, pick up a mailbag at Salt Wash, ring the chapel bell and signal the night train. Five letters are scattered on both sides of the trail. Each one refills your horse’s stamina. Jump the boulders or ride around them.

Open **out/Last Bend.html** directly in a WebGPU browser with hardware acceleration, or run `node tools/serve-web.js 8731` and open [the local game](http://127.0.0.1:8731/west/). The standalone file contains the same WASM, artwork and synthesized soundtrack as the static build. Audio starts on the first input.

| Control | Action |
| --- | --- |
| WASD or arrows | Ride in any direction, including diagonals |
| Shift | Hold to gallop |
| Space | Jump |
| E or Enter | Interact at a stop |
| C | Switch between the sunset and raised three-quarter cameras |
| Esc / R | Pause or resume / restart |
| M / F | Mute / fullscreen in the browser |

Your horse slows at a stop when riding east. Release and press right again to ride past it. You can turn around to collect letters before signaling the train.

## Build from the repository root

Use Node.js, Python 3 with Pillow and NumPy, Rust with the `wasm32-unknown-unknown` target, and the wasm-bindgen CLI matching Cargo.lock. Set the PYTHON environment variable to choose a Python interpreter.

```sh
node tools/build-west.js
```

This generates horizontal slice sheets in `out/west`, the embedded pack in `target/west.pack`, the static browser build in `web/west`, and the standalone HTML file in `out`. Deploy the contents of `web/west` on HTTPS with the WASM MIME type `application/wasm`. Repackage after browser-only changes with `node tools/build-west.js --package-only`.

## Check the route

After generating the art, run the native test ride. It checks all four stops, all five letters and the train sequence. Leave off `--bench --size 640x360` to play the native version with a minimal HUD and no browser audio.

```sh
cargo run --release --example west -- --assets out/west --bench --size 640x360
```

The example owns movement, collision, objectives and camera state in Rust. The mounted rider turns as a single animated volume of 48 horizontal layers, with 12 poses each for idle and running. Buildings, the train and vegetation are stacks too. Birds, motes and smoke use the engine's particle and sprite passes. The distant western landscape, clouds, light pools and projected shadows are drawn by `src/shaders/frontier.wgsl`.

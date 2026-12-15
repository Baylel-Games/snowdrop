# Aegean Rally

![Taking a crest on the Bozburun coast](preview.png)

A playable Susuki WebGPU example with 26 cars and 10 point-to-point stages. The game streams road tiles and directional car sprites into a shared atlas. Try night driving with **L**, or switch between three rivals and a solo time trial with **V** in the garage.

The [Viraj starter game](../viraj/) includes the Rust source, driving physics, art generators and tests.

## Run locally

Use Node.js 20 or newer and a browser with WebGPU. From the repository root, run

```sh
node examples/aegean_rally/play.js
```

Open [the garage](http://127.0.0.1:8784/?stage=3) and press **Enter** to race. To use another port, append its number to the command. Press **Ctrl+C** in the terminal to stop the server.

The complete browser release ships in this folder, including WebAssembly, the garage, all stage and car sprites, engine sounds, copilot calls and ten music tracks. Once cloned, it runs offline. The server listens on the loopback interface and reads the game files directly from this directory. No Rust build, package installation or separate asset download is required.

To check all 75 runtime files against the SHA-256 hashes in `files.json`, run

```sh
node examples/aegean_rally/play.js --check
```

You can also serve this folder from a static HTTPS host. Keep the `music/` and `race/` subdirectories intact and serve `.wasm` files as `application/wasm`.

## Controls

| Key | Garage | Stage |
| --- | --- | --- |
| A / D | Select car | Steer |
| W / S | Select stage | Accelerate / brake, then reverse |
| B | Change car class | |
| Enter | Start stage | Confirm menu selection |
| Space | | Handbrake |
| E | | Hold at a service point to repair |
| R | | Recover at a complete stop |
| Esc | | Pause |

Tap **W** during the countdown and aim for the yellow rev band at **GO** for a launch boost. Follow the numbered gates to the finish.

## Audio

The mixer shows the shortcuts in the second column. The number keys adjust each channel in steps of five percentage points. You can also drag the faders in the garage or pause menu.

| Channel | Mixer shortcut | Lower / raise |
| --- | --- | --- |
| Engine | **I** cycles Low (54%), Off and Full | **1 / 2** |
| Music | **J** toggles music | **3 / 4** |
| Copilot | **N** toggles spoken calls | **5 / 6** |

On the results screen **N** advances to the next stage when available. **K** toggles stage effects and **M** mutes all sound.

The [sound credits](engine-credits.txt) list the original engine recordings, authors, sources, edits and licences, including eight CC BY 3.0 recordings and one CC0 idle sample. It also lists all ten tracks made with Suno by `arda_sem` and the voices used for the co-driver. The engine sample licences cover only those recordings. Keep the credits with the audio when distributing a build.

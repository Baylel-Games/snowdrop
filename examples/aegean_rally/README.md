# Aegean Rally

![Taking a crest on the Bozburun coast](preview.png)

A playable Susuki WebGPU example with 26 cars and 10 point-to-point stages. The game streams road tiles and directional car sprites into a shared atlas. Try night driving with **L**, or switch between three rivals and a solo time trial with **V** in the garage.

## Run locally

Use Node.js 20 or newer and a browser with WebGPU. From the repository root, run

```sh
node examples/aegean_rally/play.js
```

Open [the garage](http://127.0.0.1:8784/?stage=3) and press **Enter** to race. To use another port, append its number to the command. Press **Ctrl+C** in the terminal to stop the server.

This example runs the compiled browser release. The launcher checks the local cache and any existing `out/viraj-web/` build first. It fetches missing files from the hosted game and checks their SHA-256 hashes against `files.json` before serving them. The initial garage download is about 18 MB. The stage, cars and music load on demand.

To prepare all stages, cars and audio for offline play, run the following command once while connected. The complete static build takes about 211 MB in `out/aegean-rally-web/`. Start the same local server above to play offline.

```sh
node examples/aegean_rally/play.js --download
```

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
| 1 / 2, 3 / 4, 5 / 6 | Adjust engine, music and copilot | Adjust the same channels |

Tap **W** during the countdown and aim for the yellow rev band at **GO** for a launch boost. Follow the numbered gates to the finish.

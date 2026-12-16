# In-game cutscenes

## Start a sequence

Keep an optional [Sequence](../src/cinematic.rs) in the game. Return its
mutable reference from `Play::sequence` until `Play::finish_sequence` removes
it. Games without a sequence use the existing defaults. The window and
`--bench` both advance the clock. A sequence started in the game update
draws at time zero, then dispatches cues on the next step.

Build tracks once when the shot starts. The easing on each key determines
how the value approaches it. Times are in seconds.

```rust
use susuki::cinematic::{Ease, Sequence, Track};

let clock = Sequence::new(3.0).cue(1.1, "chime");
let turn = Track::new(0.0)
    .at(1.1, 0.75, Ease::Smooth)
    .at(1.8, 0.75, Ease::Hold)
    .at(3.0, 0.0, Ease::Smooth);
// In Play::direct, use frame.camera.angle += turn.sample(frame.time).
```

## Direct a frame

`Play::direct` receives a fresh frame with the current gameplay camera.
Rotation is in radians, tilt in degrees and shake in art pixels.

- `frame.actor(scene, i)` hides the original stack and returns an editable copy.
  Resolve the index each frame if your game reorders objects. Repeated edits
  use the same copy. Its animation keeps the scene's time and phase.
  Change its transform, paint or shadow. Set `actor.frame = Some(i)` to hold
  a body frame and its moving parts together. Set it to `None` to resume.
- `frame.spawn(object)` adds a temporary stack animated on sequence time.
  Both kinds of actors are culled at their drawn position.
- `frame.hide(i)` hides an original.
- `frame.hide_world = true` hides all original stacks, flat sprites and particles.
  The ground and lights remain visible. Individual bindings apply to stacks.

The copies disappear after drawing. They leave collision, the spatial index
and game state untouched. Moving a copy does not move an attached light.

## Control playback and hand off

The default policy stops gameplay and input, hides the HUD and keeps ambient
motion running. Configure `gameplay`, `input`, `hud` and `ambient` independently.
Space or gamepad secondary requests a skip with input locked. With gameplay
and input enabled, call `skip()` from the game. Set `skippable = false` to
ignore skips. The game can always request `cancel()`. After a lock, release
held controls to use them again. New inputs work immediately.

`pause(true)` stops the sequence clock. `seek(t)` moves past cues at or before
t. Rewinding allows later cues to fire again. The runner sends crossed cues
to `Play::cue` in time order, including simultaneous events in authored order.
Skip and cancel discard pending cues.

`Play::finish_sequence` runs once before the next gameplay picture. Apply
persistent changes for `Completed` and `Skipped` there so both reach the same
destination. For `Cancelled`, restore any state your callbacks changed.
Seeking and cancellation do not undo gameplay changes or saves.

## Optional soundtrack

Use `Sequence::new(3.0).with_score(include_bytes!("intro.pcm"))` and return
true from `Play::has_sound`. Supply raw stereo PCM16 little-endian at 44.1 kHz.
The runner follows the clock, resynchronizes after a seek, and releases the
score on every exit. Music and weather remain independent. The browser needs
a user gesture to enable sound. The bench can record the mix with `--wav`.
The score follows `Play::pace` during recording, changing speed and pitch together.

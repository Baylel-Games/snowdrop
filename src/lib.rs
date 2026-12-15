//! A GPU renderer for sprite-stacked objects, with what a small game needs round it.
//!
//! - `assets`: loads the folder `tools/export.js` and `tools/make-sprites.js` write, and packs the atlas.
//! - `scene`: objects, flat sprites, wind, pushers and the camera; turns what is in view into instances.
//! - `render`: draws the instances: slices, lamps, lighting, effects, and the blit to a window.
//! - `effects`: CPU particles. `sprites`: flat sprite sheets.
//! - `collide`: circles and boxes that cannot be walked through, and arc queries for a swing.
//! - `files`: reads from the disk, or from one pack in memory (what a browser build carries).
//! - `level`: a scene's still objects, ground and wind as a JSON file, with named places and walls for a game.
//! - `save`: native game-state storage: versioned JSON, safe replacement and backup recovery.
//! - `pad`: gamepads.
//! - `ui`: rectangles, bars, text and menus in the picture's own pixels.
//! - `app`: a window, an off-screen benchmark and the picture comparison, to run a scene with.
//!
//! The engine knows no game. `src/main.rs` is its own viewer (the city and two test scenes); `examples/field` is
//! a small game built on it.

pub mod app;
pub mod assets;
pub mod collide;
pub mod effects;
pub mod files;
pub mod level;
pub mod pad;
pub mod render;
#[cfg(not(target_arch = "wasm32"))]
#[doc = include_str!("../docs/native-saves.md")]
pub mod save;
pub mod scene;
pub mod sprites;
pub mod ui;

//! A small game built on the engine: a swordsman in a windy meadow at dusk, a path through a torii to a shrine,
//! and bandits waiting there.
//!
//!   cargo run --release --example field                               play it
//!   cargo run --release --example field -- --bench                    a stand-in player walks it and fights, off-screen
//!   cargo run --release --example field -- --bench --scene fight-test a scripted fight with PASS/FAIL checks
//!
//! `field.rs` plants the meadow, `arena.rs` builds the fight test's yard, `game.rs` is the fight itself. The
//! engine gives the drawing, the wind, the sprites, the particles and the collisions.

mod arena;
mod field;
mod game;

use game::{Auto, Game, Input, Script};
use sprite_stack_engine::app::{self, Args, Keys, Play, Setup};
use sprite_stack_engine::assets::Assets;
use sprite_stack_engine::level::Level;
use sprite_stack_engine::scene::Scene;

/// The level the field plays unless told otherwise.
const LEVEL: &str = "levels/field.json";

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const HELP: &str = "\
field [options]

  (no mode)         open a window with the field: WASD or arrows run, J or the left mouse button slashes, Space or
                    Shift dashes, Q/E turn the camera, R starts again (so does dying, after three seconds)
  --scene NAME      field (default): a windy meadow at dusk with a path through a torii to a shrine and bandits
                    waiting there. With --bench a stand-in player walks it and fights.
                    fight-test: a small arena with a swordsman to play and a bandit to fight. With --bench a
                    script plays it (run at a wall, dash, slash out of and in range, kill, be hit) and prints
                    PASS or FAIL lines; the exit code is 1 if any check fails
  --level FILE      field: play this level file (default levels/field.json; if that is missing the field is planted by rule)
  --save-level FILE field: plant the field by rule and write it as a level file
";

/// Who plays when nobody is at the keys: the fight test's script, which checks what happens, or the field's
/// stand-in player, which only plays.
enum Pilot {
    Test(Script),
    Auto(Auto),
}

/// The game as the engine's window and benchmark run it.
struct Fight {
    game: Game,
    pilot: Pilot,
}

impl Play for Fight {
    fn update(&mut self, scene: &mut Scene, _assets: &Assets, keys: &Keys, cam_angle: f32, dt: f32) {
        self.game.update(scene, &Input { mv: keys.mv, slash: keys.primary, dash: keys.secondary }, cam_angle, dt);
    }

    fn auto(&mut self, scene: &mut Scene, assets: &Assets, cam_angle: f32, dt: f32) {
        match &mut self.pilot {
            Pilot::Test(script) => script.frame(&mut self.game, scene, assets, cam_angle, dt),
            Pilot::Auto(auto) => auto.frame(&mut self.game, scene, cam_angle, dt),
        }
    }

    fn done(&self) -> bool {
        match &self.pilot {
            Pilot::Test(script) => script.done(),
            Pilot::Auto(auto) => auto.done(),
        }
    }

    fn report(&self, cut: bool) -> bool {
        match &self.pilot {
            Pilot::Test(script) => script.report(cut),
            Pilot::Auto(auto) => {
                auto.report(cut);
                true
            }
        }
    }

    fn focus(&self) -> [f32; 2] {
        self.game.focus()
    }

    /// Three seconds after the player has died.
    fn lost(&self) -> bool {
        self.game.actors.get(self.game.player).is_some_and(|p| !p.alive() && p.state_time > 3.0)
    }

    /// There is no health bar yet: the title says how the fight stands.
    fn status(&self) -> String {
        let health = self.game.actors.get(self.game.player).map_or(0.0, |p| p.health);
        let foes = self.game.actors.iter().filter(|a| a.alive() && a.team != 0).count();
        format!("health {health:.0}, {foes} bandits left")
    }

    fn stats(&self) -> String {
        let g = &self.game;
        format!("{} actors, {} solid shapes, {} ticks stepped and {} skipped by hit-stop", g.actors.len(), g.world.colliders.len(), g.ticks, g.frozen)
    }
}

fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    match args.scene.as_deref().unwrap_or("field") {
        "field" => {
            // The field is a level file. `--save-level FILE` plants it afresh by rule (field.rs) and writes it;
            // `--level FILE` plays another; with neither it plays levels/field.json, or plants one if that is gone.
            let file = args.level.clone().unwrap_or_else(|| std::path::PathBuf::from(LEVEL));
            let (mut scene, stage) = if let Some(out) = &args.save_level {
                let (scene, stage) = field::build(assets, 7)?;
                field::to_level(&scene, &stage, assets).save(out)?;
                println!("level written to {}", out.display());
                (scene, stage)
            } else if args.level.is_some() || sprite_stack_engine::files::is_file(&file) {
                field::from_level(&Level::load(&file)?, assets)?
            } else {
                field::build(assets, 7)?
            };
            let (game, auto) = Game::field(assets, &mut scene, stage)?;
            let play: Box<dyn Play> = Box::new(Fight { game, pilot: Pilot::Auto(auto) });
            Ok(Setup { play: Some(play), keep_in: true, scale: 3.0, tilt: 30.0, ..Setup::new(scene) })
        }
        "fight-test" => {
            let (mut scene, arena) = arena::build(assets, 7)?;
            let (game, dummy) = Game::fight_test(assets, &mut scene, &arena)?;
            let play: Box<dyn Play> = Box::new(Fight { game, pilot: Pilot::Test(Script::new(&arena, dummy)) });
            Ok(Setup { play: Some(play), ..Setup::new(scene) })
        }
        other => Err(format!("unknown scene {other}: there are field and fight-test")),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let help = format!("{HELP}{}", app::OPTIONS);
    app::main("field", &help, &|_| true, &make);
}

/// In a browser: the assets and the level come in one pack, which tools/build-web.ps1 writes before it builds this.
#[cfg(target_arch = "wasm32")]
fn main() {
    app::web("field", include_bytes!("../../web/field.pack"), &make);
}

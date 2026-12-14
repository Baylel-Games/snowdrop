//! Prototype GPU renderer for sprite-stacked objects.
//!
//!   sprite-stack-engine                 a window with the city demo
//!   sprite-stack-engine --bench         no window: draws frames off-screen and prints timings
//!   sprite-stack-engine --compare       no window: draws each object like the skill's viewer and counts differing pixels
//!   sprite-stack-engine --scene field   a window with the playable field: WASD, J or the mouse to slash, Space to dash
//!
//! The `assets` folder this program loads is in the repository. The README says how to rebuild it: `tools/export.js`
//! with the skill's example page and art/field-objects.html (with no pages it writes the city's objects only, which is
//! not enough for the field), then `tools/make-sprites.js`.

mod assets;
mod collide;
mod effects;
mod field;
mod game;
mod render;
mod scene;
mod sprites;

use assets::Assets;
use game::{Auto, Game, Input, Script};
use render::{Globals, Instance, Renderer, SpriteInstance, MAX_PUSHERS, PASSES};
use scene::{Camera, Options, Scene};
use std::{collections::HashSet, path::PathBuf, sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

const SQUASH: f32 = 0.75;
const HELP: &str = "\
sprite-stack-engine [options]

  (no mode)         open a window with the city demo
  --bench           draw frames off-screen and print timings
  --compare         draw each object as the skill's viewer does, save out/<id>-<n>.png and count differing pixels

  --scene NAME      city (default), sway-test: a field of swaying cars with a walker pushing through them,
                    sprite-test: the city with flat sprite characters, effects, flashes and a shake,
                    fight-test: a small arena with a swordsman to play and bandits to fight. With --bench a
                    script plays it (run at a wall, dash, slash out of and in range, kill, be hit) and prints
                    PASS or FAIL lines; the exit code is 1 if any check fails,
                    or field: the playable scene, a windy meadow at dusk with a path through a torii to a shrine
                    and bandits waiting there. With --bench a stand-in player walks it and fights
  --script          window, fight-test or field: let the script or the stand-in player play instead of the keys
  --count N         objects in the scene (default 10000 in the city, 4000 in the sway test, 2500 in the sprite test)
  --sprites DIR     folder holding sprites.json (default: <assets>/sprites if it exists; the sprite test falls
                    back to stand-in sheets it draws into out/sprites)
  --sway-object ID  sway-test: the object the field is made of (default car)
  --turn DEG        any test scene with --bench: turn the camera, which otherwise looks straight on
  --look X,Y        the same: move the camera this many world px from the middle of the test (in the field: from
                    where it would be, and past the world's edge if asked, which the game's camera never shows)
  --particles N     sprite-test: keep about N more spark particles in the air, to time many of them
  --no-shake        sprite-test: keep the camera steady when a hit lands
  --size WxH        low-res picture size for --bench (default 960x540)
  --fit             --bench: make the picture big enough to hold the whole city, so every object is in view
  --frames N        frames to draw (in a window: quit after N frames). --bench draws 300 by default; with
                    fight-test or field it runs until the script or the stand-in player is through (at most 3000),
                    and --frames N stops it early: the fight test then reports only the checks it got to
  --shot FILE       save the last frame as a PNG
  --shot-frame N    --bench: save frame N (counted from 1) instead of the last one, and keep going
  --shot-scale N    make every pixel of that PNG N x N pixels (default 1)
  --scale N         window: screen pixels per picture pixel (default 2; 3 in the field)
  --no-vsync        window: do not wait for the display
  --hidden          window: keep it invisible (for testing the window path)
  --bottom-up       emit slices bottom first instead of top first
  --no-light        skip lighting and halos
  --assets DIR      folder written by tools/export.js and tools/make-sprites.js (default assets)

Window keys: WASD or arrows move, Q/E turn, 1-4 pixel size, 0 zoom out, Space auto camera, L lighting, O outline, Esc quit.
In the field and the fight test: WASD or arrows run (as seen on screen, however the camera is turned), J or the left
mouse button slashes, Space or Shift dashes, Q/E turn the camera, which follows the player, R starts again (so does
dying, after three seconds). 1-4, 0, L, O and Esc as above.";

struct Args {
    bench: bool,
    compare: bool,
    fit: bool,
    hidden: bool,
    vsync: bool,
    top_first: bool,
    lit: bool,
    scene: Kind,
    sway_object: String,
    sprites: Option<PathBuf>,
    shot_scale: u32,
    look: [f32; 2],
    particles: usize,
    shake: bool,
    count: Option<usize>,
    turn: f32,
    frames: Option<usize>,
    size: (u32, u32),
    scale: Option<f32>,
    shot: Option<PathBuf>,
    shot_frame: Option<usize>,
    script: bool,
    assets: PathBuf,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    City,
    SwayTest,
    SpriteTest,
    FightTest,
    Field,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        bench: false,
        compare: false,
        fit: false,
        hidden: false,
        vsync: true,
        top_first: true,
        lit: true,
        scene: Kind::City,
        sway_object: "car".to_string(),
        sprites: None,
        shot_scale: 1,
        look: [0.0, 0.0],
        particles: 0,
        shake: true,
        count: None,
        turn: 0.0,
        frames: None,
        size: (960, 540),
        scale: None,
        shot: None,
        shot_frame: None,
        script: false,
        assets: PathBuf::from("assets"),
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--bench" => a.bench = true,
            "--compare" => a.compare = true,
            "--fit" => a.fit = true,
            "--hidden" => a.hidden = true,
            "--no-vsync" => a.vsync = false,
            "--bottom-up" => a.top_first = false,
            "--no-light" => a.lit = false,
            "--no-shake" => a.shake = false,
            "--script" => a.script = true,
            "--shot-frame" => a.shot_frame = Some(value("--shot-frame")?.parse().map_err(|_| "--shot-frame needs a number")?),
            "--particles" => a.particles = value("--particles")?.parse().map_err(|_| "--particles needs a number")?,
            "--count" => a.count = Some(value("--count")?.parse().map_err(|_| "--count needs a number")?),
            "--sway-object" => a.sway_object = value("--sway-object")?,
            "--turn" => a.turn = value("--turn")?.parse().map_err(|_| "--turn needs a number of degrees")?,
            "--scene" => {
                a.scene = match value("--scene")?.as_str() {
                    "city" => Kind::City,
                    "sway-test" => Kind::SwayTest,
                    "sprite-test" => Kind::SpriteTest,
                    "fight-test" => Kind::FightTest,
                    "field" => Kind::Field,
                    other => return Err(format!("unknown scene {other}: there are city, sway-test, sprite-test, fight-test and field")),
                }
            }
            "--frames" => a.frames = Some(value("--frames")?.parse().map_err(|_| "--frames needs a number")?),
            "--scale" => a.scale = Some(value("--scale")?.parse().map_err(|_| "--scale needs a number")?),
            "--shot" => a.shot = Some(PathBuf::from(value("--shot")?)),
            "--shot-scale" => a.shot_scale = value("--shot-scale")?.parse::<u32>().map_err(|_| "--shot-scale needs a number")?.clamp(1, 16),
            "--look" => {
                let v = value("--look")?;
                let (x, y) = v.split_once(',').ok_or("--look needs X,Y, for example 40,-20")?;
                a.look = [x.parse().map_err(|_| "--look needs X,Y")?, y.parse().map_err(|_| "--look needs X,Y")?];
            }
            "--sprites" => a.sprites = Some(PathBuf::from(value("--sprites")?)),
            "--assets" => a.assets = PathBuf::from(value("--assets")?),
            "--size" => {
                let v = value("--size")?;
                let (w, h) = v.split_once('x').ok_or("--size needs WxH, for example 960x540")?;
                a.size = (w.parse().map_err(|_| "--size needs WxH")?, h.parse().map_err(|_| "--size needs WxH")?);
            }
            "--help" | "-h" => return Err(HELP.to_string()),
            other => return Err(format!("unknown option {other}\n\n{HELP}")),
        }
    }
    Ok(a)
}

/// Who plays a game when nobody is at the keys: the fight test's script, which checks what happens, or the field's
/// stand-in player, which only plays.
enum Pilot {
    Test(Script),
    Auto(Auto),
}

impl Pilot {
    fn frame(&mut self, game: &mut Game, scene: &mut Scene, assets: &Assets, cam_angle: f32, dt: f32) {
        match self {
            Pilot::Test(script) => script.frame(game, scene, assets, cam_angle, dt),
            Pilot::Auto(auto) => auto.frame(game, scene, cam_angle, dt),
        }
    }

    fn done(&self) -> bool {
        match self {
            Pilot::Test(script) => script.done(),
            Pilot::Auto(auto) => auto.done(),
        }
    }

    /// Prints what happened; false when a check failed. `cut`: the run was stopped by --frames, not by the pilot.
    fn report(&self, cut: bool) -> bool {
        match self {
            Pilot::Test(script) => script.report(cut),
            Pilot::Auto(auto) => {
                auto.report(cut);
                true
            }
        }
    }
}

/// A game and the pilot that can play it.
type Fight = (Game, Pilot);

/// The scene the arguments ask for and, for the fight test and the field, the game that runs in it.
fn make_stage(args: &Args, assets: &Assets) -> Result<(Scene, Option<Fight>), String> {
    if args.scene == Kind::FightTest {
        let (mut scene, arena) = Scene::fight_test(assets, 7)?;
        let (game, dummy) = Game::fight_test(assets, &mut scene, &arena)?;
        return Ok((scene, Some((game, Pilot::Test(Script::new(&arena, dummy))))));
    }
    if args.scene == Kind::Field {
        let (mut scene, stage) = Scene::field(assets, 7)?;
        let (game, auto) = Game::field(assets, &mut scene, stage)?;
        return Ok((scene, Some((game, Pilot::Auto(auto)))));
    }
    Ok((make_scene(args, assets)?, None))
}

/// A camera middle on whole px: a game's camera glides after the player, and between whole px every object would
/// snap to the picture's pixels at a different moment and the scene would shimmer.
fn whole(c: [f32; 2]) -> [f32; 2] {
    [c[0].round(), c[1].round()]
}

/// Moves a camera's middle toward `to`: nine tenths of the way in a quarter of a second.
fn follow(center: &mut [f32; 2], to: [f32; 2], dt: f32) {
    let k = 1.0 - (-9.0 * dt).exp();
    center[0] += (to[0] - center[0]) * k;
    center[1] += (to[1] - center[1]) * k;
}

/// A camera middle moved, if need be, to where its picture shows nothing past the world's edge. Where the world is
/// narrower than the picture it is the middle of the world. `view` is the picture's size in px.
fn keep_in(center: [f32; 2], view: [f32; 2], angle: f32, world: [f32; 2]) -> [f32; 2] {
    let (c, s) = (angle.cos().abs(), angle.sin().abs());
    // half the ground the picture shows, along the world's x and y
    let (hw, hh) = (view[0] * 0.5, view[1] * 0.5 / SQUASH);
    let half = [hw * c + hh * s, hw * s + hh * c];
    [0, 1].map(|k| if world[k] > 2.0 * half[k] { center[k].clamp(half[k], world[k] - half[k]) } else { world[k] * 0.5 })
}

fn make_scene(args: &Args, assets: &Assets) -> Result<Scene, String> {
    match args.scene {
        Kind::FightTest => Scene::fight_test(assets, 7).map(|(scene, _)| scene),
        Kind::Field => Scene::field(assets, 7).map(|(scene, _)| scene),
        Kind::City => Scene::city(assets, args.count.unwrap_or(10_000), 7),
        Kind::SwayTest => Scene::sway_test(assets, &args.sway_object, args.count.unwrap_or(4000), 7),
        Kind::SpriteTest => {
            let mut scene = Scene::sprite_test(assets, args.count.unwrap_or(2500), 7)?;
            if let (Some(spark), true) = (assets.sprites.sheet("spark"), args.particles > 0) {
                // a fountain of sparks over the stage; a spark lives 0.425 s on average
                let shape = effects::Burst { scatter: 90.0, ..scene.effects.preset(spark) };
                let pos = [scene.focus[0], scene.focus[1] + 100.0];
                scene.effects.emitters.push(effects::Emitter { kind: spark, pos, height: 20.0, rate: args.particles as f32 / 0.425, left: f32::INFINITY, shape, owed: 0.0 });
            }
            Ok(scene)
        }
    }
}

fn globals(assets: &Assets, scene: &Scene, cam: &Camera, lit: bool, outline: bool) -> Globals {
    let light = 315f32.to_radians();
    let mut blink = [[0f32; 4]; 128];
    for (n, b) in assets.blinks.iter().enumerate() {
        blink[n * 2] = [b.off[0] as f32, b.off[1] as f32, b.off[2] as f32, b.on];
        blink[n * 2 + 1] = [b.period, b.phase, 0.0, 0.0];
    }
    let (pitch, block) = scene.streets.as_ref().map_or(([1.0, 1.0], [0.0, 0.0]), |s| (s.pitch, s.block));
    let (ground, ground2) = match &scene.meadow {
        Some(m) => ([2.0, m.swing, m.swing_len, m.half], [m.yard[0], m.yard[1], m.yard_r, 0.0]),
        None => ([scene.streets.is_some() as u32 as f32, pitch[0], pitch[1], 0.0], [block[0], block[1], 0.0, 0.0]),
    };
    let bg = assets.background;
    let wind = &scene.wind;
    let len = (wind.dir[0] * wind.dir[0] + wind.dir[1] * wind.dir[1]).sqrt().max(1e-6);
    let mut pushers = [[0f32; 4]; MAX_PUSHERS];
    for (to, p) in pushers.iter_mut().zip(&scene.pushers) {
        *to = [p.pos[0], p.pos[1], p.radius.max(1e-3), p.strength];
    }
    Globals {
        view: [cam.view[0], cam.view[1], cam.squash, 0.0],
        cam: [cam.center[0], cam.center[1], cam.angle.cos(), cam.angle.sin()],
        shake: [cam.shake[0].round(), cam.shake[1].round(), 0.0, 0.0],
        light: [light.sin(), -light.cos(), outline as u32 as f32, lit as u32 as f32],
        ground,
        ground2,
        bg: [bg[0] as f32, bg[1] as f32, bg[2] as f32, 255.0],
        world: [scene.world[0], scene.world[1], 0.0, 0.0],
        wind: [wind.dir[0] / len, wind.dir[1] / len, wind.strength.clamp(0.0, 1.0), scene.time],
        wind2: [wind.gust_len, wind.gust_speed, scene.pushers.len().min(MAX_PUSHERS) as f32, 0.0],
        pushers,
        blink,
    }
}

/// The camera's slow tour of the city: a wide loop round the middle while turning.
fn tour(scene: &Scene, t: f32) -> ([f32; 2], f32) {
    let (w, h) = (scene.world[0], scene.world[1]);
    ([w * 0.5 + (t * 0.05).cos() * w * 0.3, h * 0.5 + (t * 0.037).sin() * h * 0.3], t * 0.1)
}

fn headless(assets: &Assets, size: (u32, u32)) -> Result<Renderer, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let (adapter, device, queue) = pollster::block_on(render::open_gpu(&instance, None))?;
    let info = adapter.get_info();
    println!("adapter: {} ({:?})", info.name, info.backend);
    Renderer::new(&adapter, device, queue, assets, None, size)
}

fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len().max(1) as f32
}

fn bench(args: &Args, assets: &Assets) -> Result<(), String> {
    let (mut scene, mut fight) = make_stage(args, assets)?;
    let mut renderer = headless(assets, args.size)?;
    if args.fit {
        let want = (scene.world[0].ceil() as u32 + 64, (scene.world[1] * SQUASH).ceil() as u32 + 320);
        renderer.resize(want);
        if renderer.size() != want {
            println!("note: the whole city needs {} x {}, this adapter stops at {}", want.0, want.1, renderer.max_size);
        }
    }
    let (w, h) = renderer.size();
    let opts = Options { spacing: 1.0, top_first: args.top_first };
    // the fight test runs until its script is through, unless told how long
    let frames = args.frames.unwrap_or(if fight.is_some() { 3000 } else { 300 });
    let warm = 20.min(frames / 2);
    let mut follower = scene.focus;
    let mut played = Vec::new();
    let mut instances: Vec<Instance> = Vec::new();
    let (mut solid, mut effects): (Vec<SpriteInstance>, Vec<SpriteInstance>) = (Vec::new(), Vec::new());
    let (mut build, mut send, mut total, mut seen, mut drawn) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut flat, mut particles) = (Vec::new(), Vec::new());
    let mut passes = [0f32; PASSES];
    let mut pass_frames = 0;

    for n in 0..frames {
        scene.update(1.0 / 60.0);
        if let Some((game, script)) = &mut fight {
            let t = Instant::now();
            script.frame(game, &mut scene, assets, args.turn.to_radians(), 1.0 / 60.0);
            played.push(t.elapsed().as_secs_f32() * 1e3);
            follow(&mut follower, game.focus(), 1.0 / 60.0);
            if args.scene == Kind::Field {
                follower = keep_in(follower, [w as f32, h as f32], args.turn.to_radians(), scene.world);
            }
        }
        let (center, angle) = if args.fit {
            ([scene.world[0] * 0.5, scene.world[1] * 0.5 - 100.0], 0.0)
        } else if fight.is_some() {
            (whole([follower[0] + args.look[0], follower[1] + args.look[1]]), args.turn.to_radians())
        } else if args.scene != Kind::City {
            // a still camera, so pictures saved at different times show only what the test moves
            ([scene.focus[0] + args.look[0], scene.focus[1] + args.look[1]], args.turn.to_radians())
        } else {
            tour(&scene, scene.time * 4.0)
        };
        let cam = Camera { center, angle, view: [w as f32, h as f32], squash: SQUASH, shake: if args.shake { scene.shake.offset } else { [0.0, 0.0] } };
        let t0 = Instant::now();
        let in_view = scene.emit(assets, &cam, &opts, &mut instances);
        let flat_seen = scene.emit_sprites(assets, &cam, &mut solid, &mut effects);
        let t1 = Instant::now();
        renderer.draw(&globals(assets, &scene, &cam, args.lit, true), &instances, &solid, &effects, None);
        let t_sent = Instant::now();
        renderer.wait();
        let t2 = Instant::now();
        if let (Some(path), true) = (&args.shot, args.shot_frame == Some(n + 1)) {
            save_shot(path, &renderer.read_picture(), w, h, args.shot_scale)?;
            println!("saved {} (frame {})", path.display(), n + 1);
        }
        let over = args.frames.is_none() && fight.as_ref().is_some_and(|(_, script)| script.done());
        if n < warm && !over {
            continue;
        }
        build.push((t1 - t0).as_secs_f32() * 1e3);
        send.push((t_sent - t1).as_secs_f32() * 1e3);
        total.push((t2 - t0).as_secs_f32() * 1e3);
        seen.push(in_view as f32);
        drawn.push(instances.len() as f32);
        flat.push(flat_seen.0 as f32);
        particles.push(flat_seen.1 as f32);
        if let Some(p) = renderer.pass_times() {
            for i in 0..PASSES {
                passes[i] += p[i];
            }
            pass_frames += 1;
        }
        if over {
            break;
        }
    }
    let mut sorted = total.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let pick = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
    println!("scene: {} objects, {} slices stored, atlas {} x {}", scene.objects.len(), assets.slice_count, assets::ATLAS_W, assets.atlas_h);
    println!("picture: {w} x {h} px, slices {} first, lighting {}", if args.top_first { "top" } else { "bottom" }, if args.lit { "on" } else { "off" });
    println!("in view: {:.0} objects, {:.0} slices drawn per frame", mean(&seen), mean(&drawn));
    if !scene.sprites.is_empty() || mean(&particles) > 0.0 {
        println!(
            "flat sprites: {} sheets, {} sprites ({:.0} in view), {:.0} particles in view per frame, {} alive at the end",
            assets.sprites.sheets.len(), scene.sprites.len(), mean(&flat), mean(&particles), scene.effects.particles.len()
        );
    }
    if let Some((game, _)) = &fight {
        println!("game: {} actors, {} solid shapes, {} ticks stepped and {} skipped by hit-stop; game step (CPU):  {:.3} ms a frame",
            game.actors.len(), game.world.colliders.len(), game.ticks, game.frozen, mean(&played));
    }
    println!("build slice list (CPU):  {:.3} ms", mean(&build));
    println!("upload and submit (CPU):  {:.3} ms", mean(&send));
    println!("whole frame, CPU then GPU, waiting for the GPU to finish:  mean {:.3} ms, median {:.3} ms, worst 1% {:.3} ms  ({:.0} frames a second)",
        mean(&total), pick(0.5), pick(0.99), 1e3 / mean(&total));
    if pass_frames > 0 {
        let p = passes.map(|v| v / pass_frames as f32);
        let fx = if p[4] > 0.0 { format!(", effects {:.3} ms", p[4]) } else { String::new() };
        println!("GPU passes:  slices {:.3} ms, lamps {:.3} ms, spread {:.3} ms, light {:.3} ms{fx}  (sum {:.3} ms)", p[0], p[1], p[2], p[3], p.iter().sum::<f32>());
    } else {
        println!("GPU passes: this adapter has no timestamp queries");
    }
    if let (Some(path), None) = (&args.shot, args.shot_frame) {
        save_shot(path, &renderer.read_picture(), w, h, args.shot_scale)?;
        println!("saved {}", path.display());
    }
    if let Some((_, script)) = &fight {
        if !script.report(args.frames.is_some()) {
            return Err("the fight test failed".to_string());
        }
    }
    Ok(())
}

/// Saves a picture with every pixel made `scale` x `scale` pixels, so small things can be looked at.
fn save_shot(path: &std::path::Path, rgba: &[u8], w: u32, h: u32, scale: u32) -> Result<(), String> {
    if scale <= 1 {
        return render::write_png(path, rgba, w, h);
    }
    let mut big = Vec::with_capacity((w * h * scale * scale * 4) as usize);
    for y in 0..h * scale {
        for x in 0..w * scale {
            let i = ((y / scale * w + x / scale) * 4) as usize;
            big.extend_from_slice(&rgba[i..i + 4]);
        }
    }
    render::write_png(path, &big, w * scale, h * scale)
}

fn compare(args: &Args, assets: &Assets) -> Result<(), String> {
    let mut renderer = headless(assets, (64, 64))?;
    let opts = Options { spacing: 1.0, top_first: args.top_first };
    let mut instances = Vec::new();
    println!("{:<12} {:>5} {:>6} {:>9} {:>12} {:>12}", "object", "turn", "time", "pixels", "not equal", "off by > 2");
    let (mut worst, mut sum) = (0usize, 0usize);
    for def in &assets.defs {
        let v = def.view;
        renderer.resize((v, v));
        for (n, r) in assets.refs.iter().enumerate() {
            // camera at the world's origin, so the object lands on the viewer's pixel
            let pos = [def.pos[0] - v as f32 * 0.5, (def.pos[1] - v as f32 * 0.5) / SQUASH];
            let index = assets.def(&def.id).unwrap();
            let scene = Scene::single(index, pos, r.turn.to_radians(), r.t);
            let cam = Camera { center: [0.0, 0.0], angle: 0.0, view: [v as f32, v as f32], squash: SQUASH, shake: [0.0, 0.0] };
            scene.emit(assets, &cam, &opts, &mut instances);
            renderer.draw(&globals(assets, &scene, &cam, true, true), &instances, &[], &[], None);
            let got = renderer.read_picture();
            render::write_png(&PathBuf::from(format!("out/{}-{n}.png", def.id)), &got, v, v)?;
            let (want, rw, rh) = assets::read_png(&args.assets.join(format!("ref/{}-{n}.png", def.id)))?;
            if (rw, rh) != (v, v) {
                return Err(format!("ref/{}-{n}.png is {rw} x {rh}, expected {v} x {v}", def.id));
            }
            let (mut any, mut far) = (0, 0);
            for (a, b) in got.chunks(4).zip(want.chunks(4)) {
                let d = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap();
                any += (d > 0) as usize;
                far += (d > 2) as usize;
            }
            println!("{:<12} {:>5} {:>6} {:>9} {:>12} {:>12}", def.id, r.turn, r.t, v * v, any, far);
            worst = worst.max(far);
            sum += far;
        }
    }
    println!("pictures saved in out/. {sum} pixels in all differ by more than 2 levels (most in one picture: {worst}).");
    Ok(())
}

struct Demo {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    scene: Scene,
    /// The fight test's game; `None` in every other scene, where the keys move the camera.
    game: Option<Game>,
    /// Plays the game instead of the keys (`--script`).
    script: Option<Pilot>,
    /// Slash, dash and start again were pressed since the last frame.
    pressed: [bool; 3],
    instances: Vec<Instance>,
    solid: Vec<SpriteInstance>,
    effects: Vec<SpriteInstance>,
    keys: HashSet<KeyCode>,
    center: [f32; 2],
    angle: f32,
    auto: bool,
    lit: bool,
    outline: bool,
    scale: f32,
    last: Instant,
    frame: usize,
    /// Since the title was last written: frames, build ms.
    tally: (usize, f32, Instant),
    gpu_ms: f32,
}

struct App {
    args: Args,
    assets: Assets,
    demo: Option<Demo>,
    error: Option<String>,
}

impl App {
    fn open(&self, event_loop: &ActiveEventLoop) -> Result<Demo, String> {
        let attrs = Window::default_attributes()
            .with_title("sprite-stack-engine")
            .with_inner_size(winit::dpi::PhysicalSize::new(1600, 900))
            .with_visible(!self.args.hidden);
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let (adapter, device, queue) = pollster::block_on(render::open_gpu(&instance, Some(&surface)))?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("the adapter cannot draw to this window")?;
        // slice colours are stored as plain bytes, so the window must not apply a second gamma curve
        let formats = surface.get_capabilities(&adapter).formats;
        config.format = formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).unwrap_or(config.format);
        config.present_mode = if self.args.vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        surface.configure(&device, &config);
        let info = adapter.get_info();
        println!("adapter: {} ({:?}), window format {:?}", info.name, info.backend, config.format);
        let renderer = Renderer::new(&adapter, device, queue, &self.assets, Some(config.format), (64, 64))?;
        let (scene, fight) = make_stage(&self.args, &self.assets)?;
        let (game, script) = fight.map_or((None, None), |(game, script)| (Some(game), self.args.script.then_some(script)));
        let now = Instant::now();
        Ok(Demo {
            window,
            surface,
            config,
            renderer,
            center: scene.focus,
            scene,
            game,
            script,
            pressed: [false; 3],
            instances: Vec::new(),
            solid: Vec::new(),
            effects: Vec::new(),
            keys: HashSet::new(),
            angle: 0.0,
            auto: self.args.scene == Kind::City,
            lit: self.args.lit,
            outline: true,
            scale: self.args.scale.unwrap_or(if self.args.scene == Kind::Field { 3.0 } else { 2.0 }).max(0.1),
            last: now,
            frame: 0,
            tally: (0, 0.0, now),
            gpu_ms: 0.0,
        })
    }
}

impl Demo {
    fn frame(&mut self, assets: &Assets, args: &Args) {
        let top_first = args.top_first;
        let now = Instant::now();
        // the script counts frames of 1/60 s, however fast the window really draws them
        let dt = if self.script.is_some() { 1.0 / 60.0 } else { (now - self.last).as_secs_f32().min(0.1) };
        self.last = now;
        self.scene.update(dt);

        let held = |k: KeyCode| self.keys.contains(&k) as i32 as f32;
        let (mx, my) = (
            held(KeyCode::KeyD) + held(KeyCode::ArrowRight) - held(KeyCode::KeyA) - held(KeyCode::ArrowLeft),
            held(KeyCode::KeyS) + held(KeyCode::ArrowDown) - held(KeyCode::KeyW) - held(KeyCode::ArrowUp),
        );
        let spin = held(KeyCode::KeyE) - held(KeyCode::KeyQ);
        if mx != 0.0 || my != 0.0 || spin != 0.0 {
            self.auto = false;
        }
        let [slash, dash, again] = std::mem::take(&mut self.pressed);
        // start again: when asked, and three seconds after the player has died
        let lost = self.game.as_ref().is_some_and(|g| g.actors.get(g.player).is_some_and(|p| !p.alive() && p.state_time > 3.0));
        if self.game.is_some() && self.script.is_none() && (again || lost) {
            if let Ok((scene, Some((game, _)))) = make_stage(args, assets) {
                (self.scene, self.game) = (scene, Some(game));
            }
        }
        if let Some(game) = &mut self.game {
            // the keys drive the player, as seen on screen, and the camera goes after them
            self.angle += spin * 1.5 * dt;
            match &mut self.script {
                Some(script) => script.frame(game, &mut self.scene, assets, self.angle, dt),
                None => game.update(&mut self.scene, &Input { mv: [mx, my], slash, dash }, self.angle, dt),
            }
            follow(&mut self.center, game.focus(), dt);
        } else if self.auto {
            (self.center, self.angle) = tour(&self.scene, self.scene.time);
        } else {
            // keys move the camera along the screen, whatever way the world is turned
            let (c, s) = (self.angle.cos(), self.angle.sin());
            let step = 360.0 * dt / self.scale.min(2.0);
            self.center[0] += (mx * c + my / SQUASH * s) * step;
            self.center[1] += (-mx * s + my / SQUASH * c) * step;
            self.angle += spin * dt;
        }

        // The picture is the largest that fits the window at a whole `scale` screen px to the px, drawn in the
        // middle of it: stretched over the whole window, some columns of px would come out narrower than others.
        self.renderer.resize((((self.config.width as f32 / self.scale).floor() as u32).max(1), ((self.config.height as f32 / self.scale).floor() as u32).max(1)));
        let (w, h) = self.renderer.size();
        let on_screen = [(w as f32 * self.scale).min(self.config.width as f32), (h as f32 * self.scale).min(self.config.height as f32)];
        let corner = [((self.config.width as f32 - on_screen[0]) * 0.5).floor(), ((self.config.height as f32 - on_screen[1]) * 0.5).floor()];
        self.renderer.blit_area = Some([corner[0], corner[1], on_screen[0], on_screen[1]]);
        if args.scene == Kind::Field {
            // the field's camera never looks past the edge of the world
            self.center = keep_in(self.center, [w as f32, h as f32], self.angle, self.scene.world);
        }
        let center = if self.game.is_some() { whole(self.center) } else { self.center };
        let cam = Camera { center, angle: self.angle, view: [w as f32, h as f32], squash: SQUASH, shake: self.scene.shake.offset };
        let t0 = Instant::now();
        let seen = self.scene.emit(assets, &cam, &Options { spacing: 1.0, top_first }, &mut self.instances);
        self.scene.emit_sprites(assets, &cam, &mut self.solid, &mut self.effects);
        let build = t0.elapsed().as_secs_f32() * 1e3;

        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.renderer.device, &self.config);
                return;
            }
            _ => return,
        };
        let view = texture.texture.create_view(&Default::default());
        self.renderer.draw(&globals(assets, &self.scene, &cam, self.lit, self.outline), &self.instances, &self.solid, &self.effects, Some((&view, self.scale < 1.0)));
        self.renderer.queue.present(texture);
        self.frame += 1;
        if self.frame % 30 == 0 {
            if let Some(p) = self.renderer.pass_times() {
                self.gpu_ms = p.iter().sum();
            }
        }

        self.tally.0 += 1;
        self.tally.1 += build;
        let since = self.tally.2.elapsed().as_secs_f32();
        if since >= 0.5 {
            let n = self.tally.0 as f32;
            // there is no health bar yet: the title says how the fight stands
            let fight = self.game.as_ref().map_or(String::new(), |g| {
                let health = g.actors.get(g.player).map_or(0.0, |p| p.health);
                let foes = g.actors.iter().filter(|a| a.alive() && a.team != 0).count();
                format!("health {health:.0}, {foes} bandits left | ")
            });
            self.window.set_title(&format!(
                "sprite-stack-engine | {fight}{} objects, {} in view, {} slices | build {:.2} ms, GPU {:.2} ms | {:.0} fps | {} x {} px",
                self.scene.objects.len(), seen, self.instances.len(), self.tally.1 / n, self.gpu_ms, n / since, w, h
            ));
            self.tally = (0, 0.0, Instant::now());
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.demo.is_none() {
            match self.open(event_loop) {
                Ok(d) => self.demo = Some(d),
                Err(e) => {
                    self.error = Some(e);
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(demo) = &mut self.demo else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => demo.pressed[0] = true,
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                demo.config.width = size.width;
                demo.config.height = size.height;
                demo.surface.configure(&demo.renderer.device, &demo.config);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return };
                if event.state == ElementState::Released {
                    demo.keys.remove(&code);
                    return;
                }
                if !demo.keys.insert(code) {
                    return;
                }
                match code {
                    KeyCode::Escape => event_loop.exit(),
                    KeyCode::KeyJ => demo.pressed[0] = true,
                    KeyCode::KeyR => demo.pressed[2] = true,
                    KeyCode::Space | KeyCode::ShiftLeft | KeyCode::ShiftRight if demo.game.is_some() => demo.pressed[1] = true,
                    KeyCode::Space => demo.auto = !demo.auto,
                    KeyCode::KeyL => demo.lit = !demo.lit,
                    KeyCode::KeyO => demo.outline = !demo.outline,
                    KeyCode::Digit1 => demo.scale = 1.0,
                    KeyCode::Digit2 => demo.scale = 2.0,
                    KeyCode::Digit3 => demo.scale = 3.0,
                    KeyCode::Digit4 => demo.scale = 4.0,
                    KeyCode::Digit0 => demo.scale = 0.5,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if event_loop.exiting() {
            return;
        }
        let Some(demo) = &mut self.demo else { return };
        demo.frame(&self.assets, &self.args);
        if self.args.frames.is_some_and(|n| demo.frame >= n) {
            if let Some(path) = &self.args.shot {
                let (w, h) = demo.renderer.size();
                self.error = save_shot(path, &demo.renderer.read_picture(), w, h, self.args.shot_scale).err();
            }
            println!("drew {} frames in the window", demo.frame);
            if demo.script.as_ref().is_some_and(|script| !script.report(true)) {
                self.error = Some("the fight test failed".to_string());
            }
            event_loop.exit();
        }
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    // The sprite and fight tests must run before there is any sprite art: with no folder named and none in the assets, it
    // draws stand-in sheets into out/sprites (never into assets) and loads those.
    let mut sprites = args.sprites.clone();
    if matches!(args.scene, Kind::SpriteTest | Kind::FightTest | Kind::Field) && sprites.is_none() && !args.assets.join("sprites/sprites.json").is_file() {
        let dir = PathBuf::from("out/sprites");
        sprites::write_placeholders(&dir)?;
        println!("no sprite art yet: using stand-in sheets drawn into {}", dir.display());
        sprites = Some(dir);
    }
    let assets = assets::load(&args.assets, sprites.as_deref())?;
    if args.compare {
        return compare(&args, &assets);
    }
    if args.bench {
        return bench(&args, &assets);
    }
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App { args, assets, demo: None, error: None };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

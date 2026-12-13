//! Prototype GPU renderer for sprite-stacked objects.
//!
//!   sprite-stack-engine                 a window with the city demo
//!   sprite-stack-engine --bench         no window: draws frames off-screen and prints timings
//!   sprite-stack-engine --compare       no window: draws each object like the skill's viewer and counts differing pixels
//!
//! Run `node tools/export.js` once first; it writes the `assets` folder this program loads.

mod assets;
mod render;
mod scene;

use assets::Assets;
use render::{Globals, Instance, Renderer, MAX_PUSHERS};
use scene::{Camera, Options, Scene};
use std::{collections::HashSet, path::PathBuf, sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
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

  --scene NAME      city (default), or sway-test: a field of swaying cars with a walker pushing through them
  --count N         objects in the scene (default 10000 in the city, 4000 in the sway test)
  --sway-object ID  sway-test: the object the field is made of (default car)
  --turn DEG        sway-test with --bench: turn the camera, which otherwise looks straight on
  --size WxH        low-res picture size for --bench (default 960x540)
  --fit             --bench: make the picture big enough to hold the whole city, so every object is in view
  --frames N        frames to draw (default 300; in a window: quit after N frames)
  --shot FILE       save the last frame as a PNG
  --scale N         window: screen pixels per picture pixel (default 2)
  --no-vsync        window: do not wait for the display
  --hidden          window: keep it invisible (for testing the window path)
  --bottom-up       emit slices bottom first instead of top first
  --no-light        skip lighting and halos
  --assets DIR      folder written by tools/export.js (default assets)

Window keys: WASD or arrows move, Q/E turn, 1-4 pixel size, 0 zoom out, Space auto camera, L lighting, O outline, Esc quit.";

struct Args {
    bench: bool,
    compare: bool,
    fit: bool,
    hidden: bool,
    vsync: bool,
    top_first: bool,
    lit: bool,
    sway_test: bool,
    sway_object: String,
    count: Option<usize>,
    turn: f32,
    frames: Option<usize>,
    size: (u32, u32),
    scale: f32,
    shot: Option<PathBuf>,
    assets: PathBuf,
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
        sway_test: false,
        sway_object: "car".to_string(),
        count: None,
        turn: 0.0,
        frames: None,
        size: (960, 540),
        scale: 2.0,
        shot: None,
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
            "--count" => a.count = Some(value("--count")?.parse().map_err(|_| "--count needs a number")?),
            "--sway-object" => a.sway_object = value("--sway-object")?,
            "--turn" => a.turn = value("--turn")?.parse().map_err(|_| "--turn needs a number of degrees")?,
            "--scene" => {
                a.sway_test = match value("--scene")?.as_str() {
                    "city" => false,
                    "sway-test" => true,
                    other => return Err(format!("unknown scene {other}: there are city and sway-test")),
                }
            }
            "--frames" => a.frames = Some(value("--frames")?.parse().map_err(|_| "--frames needs a number")?),
            "--scale" => a.scale = value("--scale")?.parse().map_err(|_| "--scale needs a number")?,
            "--shot" => a.shot = Some(PathBuf::from(value("--shot")?)),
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

fn make_scene(args: &Args, assets: &Assets) -> Result<Scene, String> {
    if args.sway_test {
        Scene::sway_test(assets, &args.sway_object, args.count.unwrap_or(4000), 7)
    } else {
        Scene::city(assets, args.count.unwrap_or(10_000), 7)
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
        light: [light.sin(), -light.cos(), outline as u32 as f32, lit as u32 as f32],
        ground: [scene.streets.is_some() as u32 as f32, pitch[0], pitch[1], 0.0],
        ground2: [block[0], block[1], 0.0, 0.0],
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
    let mut scene = make_scene(args, assets)?;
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
    let frames = args.frames.unwrap_or(300);
    let warm = 20.min(frames / 2);
    let mut instances: Vec<Instance> = Vec::new();
    let (mut build, mut send, mut total, mut seen, mut drawn) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut passes = [0f32; 4];
    let mut pass_frames = 0;

    for n in 0..frames {
        scene.update(1.0 / 60.0);
        let (center, angle) = if args.fit {
            ([scene.world[0] * 0.5, scene.world[1] * 0.5 - 100.0], 0.0)
        } else if args.sway_test {
            // a still camera, so pictures saved at different times show only the wind and the pusher moving
            ([scene.world[0] * 0.5, scene.world[1] * 0.5], args.turn.to_radians())
        } else {
            tour(&scene, scene.time * 4.0)
        };
        let cam = Camera { center, angle, view: [w as f32, h as f32], squash: SQUASH };
        let t0 = Instant::now();
        let in_view = scene.emit(assets, &cam, &opts, &mut instances);
        let t1 = Instant::now();
        renderer.draw(&globals(assets, &scene, &cam, args.lit, true), &instances, None);
        let t_sent = Instant::now();
        renderer.wait();
        let t2 = Instant::now();
        if n < warm {
            continue;
        }
        build.push((t1 - t0).as_secs_f32() * 1e3);
        send.push((t_sent - t1).as_secs_f32() * 1e3);
        total.push((t2 - t0).as_secs_f32() * 1e3);
        seen.push(in_view as f32);
        drawn.push(instances.len() as f32);
        if let Some(p) = renderer.pass_times() {
            for i in 0..4 {
                passes[i] += p[i];
            }
            pass_frames += 1;
        }
    }
    let mut sorted = total.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let pick = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
    println!("scene: {} objects, {} slices stored, atlas {} x {}", scene.objects.len(), assets.slice_count, assets::ATLAS_W, assets.atlas_h);
    println!("picture: {w} x {h} px, slices {} first, lighting {}", if args.top_first { "top" } else { "bottom" }, if args.lit { "on" } else { "off" });
    println!("in view: {:.0} objects, {:.0} slices drawn per frame", mean(&seen), mean(&drawn));
    println!("build slice list (CPU):  {:.3} ms", mean(&build));
    println!("upload and submit (CPU):  {:.3} ms", mean(&send));
    println!("whole frame, CPU then GPU, waiting for the GPU to finish:  mean {:.3} ms, median {:.3} ms, worst 1% {:.3} ms  ({:.0} frames a second)",
        mean(&total), pick(0.5), pick(0.99), 1e3 / mean(&total));
    if pass_frames > 0 {
        let p = passes.map(|v| v / pass_frames as f32);
        println!("GPU passes:  slices {:.3} ms, lamps {:.3} ms, spread {:.3} ms, light {:.3} ms  (sum {:.3} ms)", p[0], p[1], p[2], p[3], p.iter().sum::<f32>());
    } else {
        println!("GPU passes: this adapter has no timestamp queries");
    }
    if let Some(path) = &args.shot {
        render::write_png(path, &renderer.read_picture(), w, h)?;
        println!("saved {}", path.display());
    }
    Ok(())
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
            let cam = Camera { center: [0.0, 0.0], angle: 0.0, view: [v as f32, v as f32], squash: SQUASH };
            scene.emit(assets, &cam, &opts, &mut instances);
            renderer.draw(&globals(assets, &scene, &cam, true, true), &instances, None);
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
    instances: Vec<Instance>,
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
        let scene = make_scene(&self.args, &self.assets)?;
        let now = Instant::now();
        Ok(Demo {
            window,
            surface,
            config,
            renderer,
            center: [scene.world[0] * 0.5, scene.world[1] * 0.5],
            scene,
            instances: Vec::new(),
            keys: HashSet::new(),
            angle: 0.0,
            auto: !self.args.sway_test,
            lit: self.args.lit,
            outline: true,
            scale: self.args.scale.max(0.1),
            last: now,
            frame: 0,
            tally: (0, 0.0, now),
            gpu_ms: 0.0,
        })
    }
}

impl Demo {
    fn frame(&mut self, assets: &Assets, top_first: bool) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.1);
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
        if self.auto {
            (self.center, self.angle) = tour(&self.scene, self.scene.time);
        } else {
            // keys move the camera along the screen, whatever way the world is turned
            let (c, s) = (self.angle.cos(), self.angle.sin());
            let step = 360.0 * dt / self.scale.min(2.0);
            self.center[0] += (mx * c + my / SQUASH * s) * step;
            self.center[1] += (-mx * s + my / SQUASH * c) * step;
            self.angle += spin * dt;
        }

        self.renderer.resize(((self.config.width as f32 / self.scale).ceil() as u32, (self.config.height as f32 / self.scale).ceil() as u32));
        let (w, h) = self.renderer.size();
        let cam = Camera { center: self.center, angle: self.angle, view: [w as f32, h as f32], squash: SQUASH };
        let t0 = Instant::now();
        let seen = self.scene.emit(assets, &cam, &Options { spacing: 1.0, top_first }, &mut self.instances);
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
        self.renderer.draw(&globals(assets, &self.scene, &cam, self.lit, self.outline), &self.instances, Some((&view, self.scale < 1.0)));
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
            self.window.set_title(&format!(
                "sprite-stack-engine | {} objects, {} in view, {} slices | build {:.2} ms, GPU {:.2} ms | {:.0} fps | {} x {} px",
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
        demo.frame(&self.assets, self.args.top_first);
        if self.args.frames.is_some_and(|n| demo.frame >= n) {
            if let Some(path) = &self.args.shot {
                let (w, h) = demo.renderer.size();
                self.error = render::write_png(path, &demo.renderer.read_picture(), w, h).err();
            }
            println!("drew {} frames in the window", demo.frame);
            event_loop.exit();
        }
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let assets = assets::load(&args.assets)?;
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

//! A drive along a coast road at sunset, seen from low down and almost from the side: a striped sun going down over
//! the sea, a neon grid plain, palms and lamps sliding by. The road has no end: the scenery ahead is the scenery
//! that was left behind, moved forward.
//!
//!   cargo run --release --example drive
//!
//! Left and right brake and speed up, up and down change lane. The day runs from sunset into night and back.

use snowdrop::app::{self, Args, Ask, Keys, Play, Setup};
use snowdrop::assets::Assets;
use snowdrop::effects::Effects;
use snowdrop::scene::{facing, Coast, Light, Motion, Object, Rng, Scene, Sky, Wind};
use snowdrop::ui::{self, Ui, UiInput};

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const HELP: &str = "\
drive: a coast road at sunset

  cargo run --release --example drive [-- options]

Left/right (A/D) brake and speed up, up/down (W/S) change lane, T/G tilt the camera, Esc quit.
--day X holds the sunset at X (0 the sun high, 1 night).

";

/// Degrees above the ground the camera looks from: nearly a side view.
const TILT: f32 = 14.0;
/// The road's middle and half its width; three lanes.
const ROAD: f32 = 1000.0;
const HALF: f32 = 84.0;
const LANE: f32 = 52.0;
/// The scenery repeats after this many px.
const PERIOD: f32 = 1920.0;
/// Seconds from the sun high to night; then it comes back as slowly.
const SUNSET: f32 = 150.0;

/// A thing by the road, and the light it throws if it is a lamp.
struct Prop {
    object: usize,
    light: Option<([f32; 2], [f32; 3])>,
}

struct Drive {
    car: usize,
    speed: f32,
    props: Vec<Prop>,
    /// Other cars: their object and speed.
    traffic: Vec<(usize, f32)>,
    rng: Rng,
    /// Where the car is.
    at: [f32; 2],
    /// Held by --day.
    held: Option<f32>,
    clock: f32,
}

fn grade(set: f32) -> Sky {
    let dusk = Sky { mul: [1.08, 0.84, 1.02], add: [26.0, 4.0, 32.0], dark: 0.5 };
    let night = Sky { mul: [0.46, 0.40, 0.84], add: [14.0, 4.0, 40.0], dark: 1.0 };
    let f = ((set - 0.35) / 0.6).clamp(0.0, 1.0);
    let mix = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * f);
    Sky { mul: mix(dusk.mul, night.mul), add: mix(dusk.add, night.add), dark: dusk.dark + (night.dark - dusk.dark) * f }
}

impl Drive {
    /// The camera's y: it puts the road in the lower third of the picture and the horizon above the middle.
    fn cam_y() -> f32 {
        ROAD - 50.0 / app::tilted(TILT).0
    }

    fn step(&mut self, scene: &mut Scene, steer: [f32; 2], dt: f32) {
        self.clock += dt;
        let want = 170.0 + steer[0] * 110.0;
        self.speed += (want - self.speed) * (1.0 - (-1.5 * dt).exp());
        // nobody drives through the car in front: close behind one in the same lane, the car is held to its speed
        let me = scene.objects[self.car].pos;
        for (object, speed) in &self.traffic {
            let o = scene.objects[*object].pos;
            if (o[1] - me[1]).abs() < 22.0 && o[0] - me[0] > 0.0 && o[0] - me[0] < 58.0 {
                self.speed = self.speed.min(*speed - 4.0);
            }
        }
        let slide = steer[1] * 70.0;
        let car = &mut scene.objects[self.car];
        car.pos[0] += self.speed * dt;
        car.pos[1] = (car.pos[1] + slide * dt).clamp(ROAD - HALF + 16.0, ROAD + HALF - 16.0);
        car.turn = facing([self.speed.max(1.0), slide * 0.6]);
        let at = car.pos;
        self.at = at;

        // the others keep to their lanes; one left far behind comes round again ahead, and the other way about
        for (object, speed) in &mut self.traffic {
            let o = &mut scene.objects[*object];
            o.pos[0] += *speed * dt;
            let gap = o.pos[0] - at[0];
            if gap < -520.0 || gap > 900.0 {
                o.pos[0] = at[0] + if gap < 0.0 { 560.0 + self.rng.f() * 300.0 } else { -480.0 };
                o.pos[1] = ROAD + (self.rng.below(3) as f32 - 1.0) * LANE;
                *speed = 95.0 + self.rng.f() * 70.0;
            }
        }
        // the roadside goes round and round
        scene.lights.clear();
        for prop in &self.props {
            let o = &mut scene.objects[prop.object];
            o.pos[0] += ((at[0] - o.pos[0]) / PERIOD).round() * PERIOD;
            if let Some((off, colour)) = prop.light {
                scene.lights.push(Light { pos: [o.pos[0] + off[0], o.pos[1] + off[1]], radius: 120.0, colour, strength: 0.9 });
            }
        }
        // headlights ahead of the car, tail lights behind
        scene.lights.push(Light { pos: [at[0] + 70.0, at[1]], radius: 80.0, colour: [1.0, 0.94, 0.78], strength: 0.85 });
        scene.lights.push(Light { pos: [at[0] - 34.0, at[1]], radius: 30.0, colour: [1.0, 0.25, 0.3], strength: 0.8 });

        // the sun goes down and comes back
        let turn = (self.clock / SUNSET).rem_euclid(2.0);
        let set = self.held.unwrap_or(if turn < 1.0 { turn } else { 2.0 - turn });
        if let Some(coast) = &mut scene.coast {
            coast.set = set;
            coast.scroll = at[0];
        }
        scene.grade = Some(grade(set));
    }
}

impl Play for Drive {
    fn update(&mut self, scene: &mut Scene, _assets: &Assets, keys: &Keys, _cam_angle: f32, dt: f32) {
        self.step(scene, keys.mv, dt);
    }

    /// With nobody at the keys the car cruises and drifts from lane to lane.
    fn auto(&mut self, scene: &mut Scene, _assets: &Assets, _cam_angle: f32, dt: f32) {
        let want = ROAD + (self.clock * 0.35).sin().signum() * LANE * ((self.clock * 0.35).sin().abs() > 0.4) as u32 as f32;
        let y = scene.objects[self.car].pos[1];
        self.step(scene, [0.15, ((want - y) / 20.0).clamp(-1.0, 1.0)], dt);
    }

    fn done(&self) -> bool {
        false
    }

    fn report(&self, _cut: bool) -> bool {
        true
    }

    fn focus(&self) -> [f32; 2] {
        [self.at[0] + 40.0, Drive::cam_y()]
    }

    fn ui(&mut self, ui: &mut Ui, _input: &UiInput) -> Ask {
        let text = format!("{:.0} KM/H", self.speed * 0.6);
        ui.label(6.0, ui.size[1] - 13.0, 1.0, ui::GOLD, &text);
        Ask::Nothing
    }

    fn status(&self) -> String {
        format!("{:.0} km/h", self.speed * 0.6)
    }
}

fn make(args: &Args, assets: &Assets) -> Result<Setup, String> {
    // the scene's own art, or what the engine's other scenes have if it is not there yet
    let find = |ids: &[&str]| ids.iter().find_map(|id| assets.def(id)).ok_or_else(|| format!("the drive needs an object called {}", ids[0]));
    let (coupe, palm, lamp, sign, bust, rail) = (find(&["coupe", "car"])?, find(&["palm", "pine"])?, find(&["streetlamp", "lantern"])?, find(&["neon-sign", "banner"])?, find(&["bust", "rock"])?, find(&["rail", "fence"])?);
    let mut rng = Rng(11);
    let paints = |def: usize| assets.defs[def].paints.len().max(1);
    let thing = |def: usize, paint: usize, pos: [f32; 2], turn: f32| Object { def, paint: paint % paints(def), pos, turn, alt: 0.0, phase: 0.0, motion: Motion::Free, sway: None, flash: 0.0, solid: None, scale: 1.0 };
    let mut objects = Vec::new();
    let mut props = Vec::new();
    let (far, near) = (ROAD - HALF, ROAD + HALF);
    let mut put = |objects: &mut Vec<Object>, o: Object, light: Option<([f32; 2], [f32; 3])>| {
        objects.push(o);
        props.push(Prop { object: objects.len() - 1, light });
    };
    let n = (PERIOD / 240.0) as usize;
    for k in 0..n {
        let x = k as f32 * 240.0;
        // palms both sides of the road, a second row further off, and big dark ones close to the viewer
        put(&mut objects, Object { phase: rng.f() * 5.0, ..thing(palm, 1 + k % 2, [x + 40.0, far - 46.0 - rng.f() * 14.0], rng.f() * 6.28) }, None);
        put(&mut objects, Object { phase: rng.f() * 5.0, ..thing(palm, 2 - k % 2, [x + 160.0, far - 170.0 - rng.f() * 60.0], rng.f() * 6.28) }, None);
        if k % 2 == 0 {
            put(&mut objects, Object { phase: rng.f() * 5.0, ..thing(palm, 0, [x + 100.0, near + 150.0 + rng.f() * 40.0], rng.f() * 6.28) }, None);
        }
        // lamps on the far kerb, their arms over the road
        if k % 2 == 1 {
            let pink = k % 4 == 1;
            let colour = if pink { [1.0, 0.45, 0.8] } else { [0.45, 0.95, 1.0] };
            put(&mut objects, thing(lamp, if pink { 0 } else { 1 }, [x, far - 12.0], 0.0), Some(([0.0, 40.0], colour)));
        }
    }
    for (k, x) in [300.0f32, 1020.0, 1500.0].into_iter().enumerate() {
        put(&mut objects, thing(sign, k, [x, far - 96.0], 0.0), Some(([0.0, 30.0], [[1.0, 0.4, 0.8], [0.4, 0.95, 1.0], [1.0, 0.8, 0.4]][k])));
    }
    for (k, x) in [660.0f32, 1740.0].into_iter().enumerate() {
        put(&mut objects, thing(bust, k, [x, far - 70.0], 0.0), None);
    }
    for k in 0..(PERIOD / 32.0) as usize {
        if k % 15 < 12 {
            put(&mut objects, thing(rail, 0, [k as f32 * 32.0, far - 4.0], 0.0), None);
        }
    }
    let ahead = facing([1.0, 0.0]);
    let mut traffic = Vec::new();
    for (k, gap) in [-260.0f32, 240.0, 520.0, 760.0].into_iter().enumerate() {
        objects.push(thing(coupe, 1 + k, [gap, ROAD + (k as f32 % 3.0 - 1.0) * LANE], ahead));
        traffic.push((objects.len() - 1, 100.0 + k as f32 * 18.0));
    }
    objects.push(thing(coupe, 0, [0.0, ROAD + LANE], ahead));
    let car = objects.len() - 1;

    let mut scene = Scene::new(objects, [4096.0, 2048.0], None, Effects::new(&assets.sprites));
    let squash = app::tilted(TILT).0;
    let cam_y = Drive::cam_y();
    scene.coast = Some(Coast { road: ROAD, half: HALF, shore: cam_y - 26.0 / squash, horizon: cam_y - 40.0 / squash, set: 0.0, scroll: 0.0 });
    scene.wind = Wind { dir: [-1.0, 0.2], strength: 0.5, gust_len: 300.0, gust_speed: 160.0 };
    scene.focus = [40.0, cam_y];
    let mut drive = Drive { car, speed: 170.0, props, traffic, rng, held: args.day, clock: 0.0, at: [0.0, ROAD + LANE] };
    drive.step(&mut scene, [0.0, 0.0], 0.0);
    Ok(Setup { play: Some(Box::new(drive)), scale: 3.0, tilt: TILT, ..Setup::new(scene) })
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let help = format!("{HELP}{}", app::OPTIONS);
    app::main("drive", &help, &|_| false, &make);
}

/// In a browser: the assets come in one pack, which tools/build-web.js writes before it builds this.
#[cfg(target_arch = "wasm32")]
fn main() {
    app::web("drive", include_bytes!("../../target/web-assets.pack"), &make);
}

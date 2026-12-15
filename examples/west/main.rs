//! Last Bend — a sunset courier ride.
//! Build with node tools/build-west.js. Native: cargo run --release --example west -- --assets out/west
mod valley;
use snowdrop::app::{self, Args, Ask, Keys, Play, Setup};
use snowdrop::assets::Assets;
use snowdrop::collide::World;
use snowdrop::scene::{Frontier, Motion, Object, Pusher, Scene, Sky, Sprite};
use snowdrop::ui::{Ui, UiInput};
use std::f32::consts::PI;

const START: f32 = 450.;
const STOPS: [f32; 4] = [1100., 3000., 4800., 7500.];
const LETTERS: [(f32, f32); 5] = [
    (1570., 936.),
    (2550., 1072.),
    (3610., 936.),
    (5200., 1082.),
    (6550., 938.),
];
const BARRIERS: [(f32, f32); 11] = [
    (1830., 992.),
    (2260., 1074.),
    (2710., 946.),
    (3330., 1020.),
    (3975., 966.),
    (4450., 1056.),
    (5500., 968.),
    (5860., 1040.),
    (6160., 959.),
    (6680., 1055.),
    (7110., 999.),
];

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    // The browser holds only presentation, sound and virtual buttons. All movement and scoring live here.
    #[wasm_bindgen(js_name=westFrame)]
    fn west_frame(
        time: f32,
        elapsed: f32,
        x: f32,
        y: f32,
        speed: f32,
        lift: f32,
        dusk: f32,
        stop: usize,
        remaining: f32,
        letters: u32,
        stamina: f32,
        paused: bool,
        outro: f32,
        cue: u32,
        near_rock: bool,
    ) -> u32;
}

struct Ride {
    valley: valley::Valley,
    world: World,
    bearing: f32,
    higher: bool,
    overhead: f32,
    braking: bool,
    pace: f32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    dir: f32,
    lead: f32,
    time: f32,
    elapsed: f32,
    steps: f32,
    stamina: f32,
    spent: bool,
    air: f32,
    lift: f32,
    stumble: f32,
    dusk: f32,
    stamp: usize,
    letters: u32,
    outro: f32,
    cue: u32,
    paused: bool,
    buttons: u32,
    rider: usize,
    idle: usize,
    run: usize,
    bird: usize,
    dust: usize,
    ember: usize,
    trail: Vec<(f32, f32, f32)>,
    trail_step: f32,
}
impl Ride {
    fn remaining(&self) -> f32 {
        STOPS.get(self.stamp).copied().unwrap_or(self.x) - self.x
    }
    fn near(&self) -> bool {
        self.stamp < 4 && self.remaining().hypot(920. - self.y) <= 116.
    }
    fn rock(&self) -> bool {
        BARRIERS.iter().any(|&(x, y)| {
            ((x - self.x) * self.dir > 14.) && (x - self.x).abs() < 152. && (self.y - y).abs() < 46.
        })
    }
    fn walk(&mut self, scene: &mut Scene, keys: &Keys, dt: f32) {
        self.time = scene.time;
        if self.buttons & 512 != 0 {
            self.higher = !self.higher;
        }
        let goal = (self.higher && self.stamp < 4) as u8 as f32;
        self.overhead += (goal - self.overhead) * (1. - (-6.5 * dt).exp());
        if self.stamp == 4 {
            self.outro += dt;
            self.vx = 0.;
            self.vy = 0.;
            self.pace = 0.;
            if self.outro >= 4.8 && self.outro - dt < 4.8 {
                self.cue = 7;
            }
            return;
        }
        let held = |bit| (self.buttons & bit != 0) as i32 as f32;
        let mx = (keys.mv[0] + held(2u32) - held(1u32)).clamp(-1., 1.);
        let my = (keys.mv[1] + held(8u32) - held(4u32)).clamp(-1., 1.);
        let length = mx.hypot(my).max(1.);
        let (dx, dy) = (mx / length, my / length);
        if self.elapsed > 0. || dx.abs() + dy.abs() > 0.05 {
            self.elapsed += dt;
        }
        self.stumble = (self.stumble - dt).max(0.);
        if (keys.primary || self.buttons & 32 != 0) && self.near() {
            self.braking = false;
            self.cue = [1, 2, 3, 4][self.stamp];
            self.stamp += 1;
            if self.stamp == 4 {
                self.air = 0.;
                self.lift = 0.;
                self.vx = 0.;
                self.vy = 0.;
                self.pace = 0.;
                return;
            }
        }
        if (keys.secondary || self.buttons & 16 != 0) && self.air <= 0. && self.stumble <= 0. {
            self.air = 0.72;
            self.cue = 5;
        }
        self.air = (self.air - dt).max(0.);
        self.lift = 41. * (self.air * PI / 0.72).sin();
        if self.spent && self.stamina > 0.29 {
            self.spent = false;
        }
        if dx <= 0. || !self.near() {
            self.braking = false;
        }
        let fast = (keys.sprint || self.buttons & 64 != 0)
            && dx.hypot(dy) > 0.1
            && !self.spent
            && !self.braking;
        let speed = if fast { 238. } else { 162. };
        self.stamina = (self.stamina + if fast { -dt * 0.16 } else { dt * 0.115 }).clamp(0., 1.);
        if self.stamina == 0. {
            self.spent = true;
        }
        if dx.abs() > 0.1 {
            self.dir = dx.signum();
        }
        let look = self.dir * (85. - self.overhead * 38.);
        self.lead += (look - self.lead) * (1. - (-dt * 3.).exp());
        let speed = speed * if self.stumble > 0. { 0.25 } else { 1. };
        self.vx += (speed * dx - self.vx) * (1. - (-dt * if dx == 0. { 14. } else { 8. }).exp());
        self.vy += (speed * dy - self.vy) * (1. - (-dt * 12.).exp());
        if self.braking {
            self.vx = 0.;
        }
        let prev = [self.x, self.y];
        let next = self.world.move_circle(
            prev,
            [self.vx * dt, self.vy * dt],
            14.,
            [self.lift, self.lift + 60.],
        );
        self.x = next.pos[0].clamp(135., 8050.);
        self.y = next.pos[1].clamp(697., 1300.);
        // Briefly rein in at a delivery point. Release D to ride past it without delivering.
        if self.near() && prev[0] < STOPS[self.stamp] && self.remaining() <= 0. {
            self.braking = true;
            self.x = STOPS[self.stamp];
            self.vx = 0.;
        }
        let dist = (self.x - prev[0]).hypot(self.y - prev[1]);
        self.pace = dist / dt.max(0.001);
        if self.pace > 9. {
            let desired = (self.y - prev[1]).atan2(self.x - prev[0]);
            let delta = (desired - self.bearing + PI).rem_euclid(2. * PI) - PI;
            self.bearing += delta.clamp(-dt * 10., dt * 10.);
        }
        self.steps += dist / 96.;
        self.trail_step += dist;
        if self.trail_step > 6. && self.air == 0. {
            self.trail.push((
                self.time,
                self.x - 17. * self.bearing.cos(),
                self.y - 17. * self.bearing.sin(),
            ));
            self.trail_step = 0.;
        }
        if self.lift < 15. && self.stumble <= 0. {
            for &(x, y) in &BARRIERS {
                if (self.x - x).abs() < 30.
                    && (self.y - y).abs() < 35.
                    && ((prev[0] - x).abs() >= 30. || (prev[1] - y).abs() >= 35.)
                {
                    self.vx *= 0.19;
                    self.stumble = 0.62;
                    self.stamina = (self.stamina - 0.16).max(0.);
                    scene.shake.kick(2.4);
                    self.cue = 6;
                }
            }
        }
        for (i, &(x, y)) in LETTERS.iter().enumerate() {
            if self.letters & (1 << i) == 0 && (self.x - x).abs() < 39. && (self.y - y).abs() < 52.
            {
                self.letters |= 1 << i;
                self.stamina = 1.;
                self.cue = 8;
            }
        }
    }

    fn dust_at(&self, s: &mut Scene, x: f32, y: f32, alt: f32, size: f32, col: [u8; 4]) {
        let mut sp = Sprite::new(self.dust, 0, [x, y], 0.);
        sp.scale = size;
        sp.alt = alt;
        sp.tint = col;
        s.sprites.push(sp);
    }
    fn spark(&self, s: &mut Scene, x: f32, y: f32, z: f32, a: f32) {
        let mut sp = Sprite::new(self.ember, 0, [x, y], 0.);
        sp.tint = [255, 171, 58, (a * 230.) as u8];
        sp.alt = z;
        s.sprites.push(sp);
    }
    fn dress(&mut self, s: &mut Scene) {
        let t = self.time;
        let set = ((self.x - 900.) / 7000.).clamp(0., 1.);
        self.dusk = set;
        s.frontier = Some(Frontier {
            overhead: self.overhead,
            road: 1000.,
            half: 130.,
            horizon: 675. - self.overhead * 342.,
            dusk: set,
            rider: [self.x, self.y],
            lift: self.lift,
        });
        s.grade = Some(Sky {
            mul: [0.94 - 0.36 * set, 0.82 - 0.23 * set, 0.82 - 0.04 * set],
            add: [1., 0., 4. + set * 7.],
            dark: 1.,
        });
        s.pushers.clear();
        s.sprites.clear();
        s.pushers.push(Pusher {
            pos: [self.x, self.y],
            radius: 40.,
            strength: 1.,
        });
        let moving = self.speed() > 9. || self.air > 0.;
        let horse = &mut s.objects[self.rider];
        horse.def = if moving { self.run } else { self.idle };
        horse.pos = [self.x, self.y];
        horse.turn = self.bearing;
        horse.alt = self.lift;
        horse.phase = if self.air > 0. {
            0.868
        } else if moving {
            self.steps
        } else {
            t
        } - t;
        for l in &mut s.lights {
            let f = t * 8.5 + l.pos[0];
            l.strength = 0.92 + 0.052 * f.sin() + 0.028 * (3.74 * f).sin();
        }
        for &(i, base) in &self.valley.wanderers {
            let phase = t * 0.69 + base;
            let o = &mut s.objects[i];
            o.pos[0] = base + 19. * phase.sin();
            o.alt = (phase * 6.).sin().abs() * 1.5;
            o.turn = 0.09 * phase.cos();
        }
        for (i, &index) in self.valley.mail.iter().enumerate() {
            let o = &mut s.objects[index];
            if self.letters & (1 << i) != 0 {
                o.pos[0] = -500.;
            } else {
                o.alt = 13. + 3. * (t * 3.).sin();
                let [x, y] = o.pos;
                for k in 0..4 {
                    let f = t * 2. + k as f32 * 1.57;
                    self.spark(
                        s,
                        x + f.cos() * 15.,
                        y,
                        23. + f.sin() * 13.,
                        0.6 + 0.4 * f.sin(),
                    );
                }
            }
        }
        // A flock crosses on a different parallax plane from the moving clouds.
        for k in 0..8 {
            let a = k as f32;
            let x = (self.x * 0.41 - t * 21. + a * 16. + 320.).rem_euclid(923.) - 448.;
            let mut bird = Sprite::new(self.bird, 0, [self.x + x, 660.], 0.);
            bird.alt = 83. + (a * 1.7).sin() * 13. + (t * 0.53 + a * 0.6).sin() * 7. + a * 3.;
            bird.time = t + a * 0.3;
            bird.scale = 0.55 + (a * 3.1).cos() * 0.13;
            s.sprites.push(bird);
        }
        // Hoof prints dissolve in drifting dust.
        self.trail.retain(|(when, _, _)| t - when < 0.86);
        for &(when, x, y) in &self.trail {
            let age = (t - when) / 0.86;
            self.dust_at(
                s,
                x - age * 31.,
                y + 6.,
                2. + age * (18. + 8. * when.sin()),
                0.25 + 0.8 * age,
                [241, 148, 74, (92. * (1. - age)) as u8],
            );
        }
        for &[x, y] in &self.valley.fires {
            if (x - self.x).abs() > 650. {
                continue;
            }
            for k in 0..12 {
                let a = k as f32;
                let b = (t * (0.44 + 0.16 * a.sin()) + a * 0.83).fract();
                self.spark(
                    s,
                    x + 9. * (a * 9. + b * 6.).sin() - b * b * 38.,
                    y + 8.,
                    14. + b * 62.,
                    1. - b,
                );
            }
            self.dust_at(s, x, y, 18., 2.55, [252, 82, 12, 100]);
            self.dust_at(s, x, y, 12., 1.62, [255, 146, 12, 121]);
        }
        for (x, y, z) in [
            (689., 766., 120.),
            (1112., 770., 92.),
            (7587., 786., 98.),
            (7453., 786., 98.),
        ] {
            if (x - self.x).abs() < 580. {
                self.smoke(s, x, y, z, false);
            }
        }
        // A softly drifting band of seed and dust just above the road.
        for k in 0..43 {
            let a = k as f32;
            let x = (self.x * 0.84 - t * (19. + a.sin() * 7.) + a * 243.).rem_euclid(966.) - 442.;
            self.spark(
                s,
                self.x + x,
                1140.,
                64. + 51. * (a * 3.79 + t * 0.42).sin(),
                0.14 + 0.11 * (t + a).sin(),
            );
        }
        if self.stamp == 4 {
            let travel = 166. * self.outro;
            let x = 6990. + travel;
            for (k, &i) in self.valley.train.iter().enumerate() {
                let o = &mut s.objects[i];
                o.pos[0] = x - match k {
                    0 => 0.,
                    1 => 120.,
                    _ => 240. + 160. * (k - 2) as f32,
                };
                o.phase = travel / 166. - t;
            }
            self.smoke(s, x + 44., 745., 83., true);
            self.dust_at(s, x + 76., 745., 62., 2., [255, 164, 50, 175]);
        }
    }
    fn speed(&self) -> f32 {
        self.pace
    }
    fn smoke(&self, s: &mut Scene, x: f32, y: f32, z: f32, train: bool) {
        for k in 0..25 {
            let v = (self.time * if train { 0.82 } else { 0.23 } + k as f32 * 0.04).fract();
            let off = if train { v * 228. } else { v * v * 87. };
            let size = if train {
                0.62 + 1.9 * v
            } else {
                0.18 + 0.93 * v
            };
            self.dust_at(
                s,
                x - off + (v * 18. + self.time).sin() * v * 10.,
                y,
                z + v * 74.,
                size,
                [
                    205,
                    151,
                    134,
                    ((1. - v) * if train { 80. } else { 51. }) as u8,
                ],
            );
        }
    }
}

impl Play for Ride {
    fn toggle_view(&mut self) {
        self.higher = !self.higher;
    }
    fn update(&mut self, s: &mut Scene, _: &Assets, keys: &Keys, _: f32, dt: f32) {
        self.walk(s, keys, dt);
        self.dress(s);
    }
    fn auto(&mut self, s: &mut Scene, a: &Assets, angle: f32, dt: f32) {
        let yy = if self.remaining().abs() < 380. {
            950.
        } else {
            LETTERS
                .iter()
                .enumerate()
                .find(|(i, (x, _))| self.letters & (1 << i) == 0 && *x > self.x - 40.)
                .map_or(1000., |(_, (_, y))| *y)
        };
        let jump = BARRIERS
            .iter()
            .any(|&(x, _)| x - self.x > 56. && x - self.x < 68.);
        self.update(
            s,
            a,
            &Keys {
                mv: [1., ((yy - self.y) / 36.).clamp(-1., 1.)],
                primary: self.near(),
                secondary: jump,
                sprint: true,
                ..Keys::default()
            },
            angle,
            dt,
        );
    }
    fn focus(&self) -> [f32; 2] {
        let train = if self.stamp == 4 {
            (self.outro * 1.2).clamp(0., 1.)
        } else {
            0.
        };
        let low = 730. + (self.y - 1000.) * 0.19;
        [
            self.x + self.lead * (1. - train) - train * 94.,
            low + (self.y - 64. - low) * self.overhead,
        ]
    }
    fn paused(&self) -> bool {
        self.paused
    }
    fn has_menu(&self) -> bool {
        true
    }
    fn ui(&mut self, _ui: &mut Ui, input: &UiInput) -> Ask {
        if input.back && self.stamp < 4 {
            self.paused = !self.paused;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.buttons = west_frame(
                self.time,
                self.elapsed,
                self.x,
                self.y,
                self.speed(),
                self.lift,
                self.dusk,
                self.stamp,
                self.remaining(),
                self.letters.count_ones(),
                self.stamina,
                self.paused,
                self.outro,
                self.cue,
                self.rock(),
            );
            if self.buttons & 128 != 0 && self.stamp < 4 {
                self.paused = !self.paused;
            }
            if self.buttons & 256 != 0 {
                return Ask::Restart;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use snowdrop::ui::{GOLD, WHITE};
            let title = [
                "TELEGRAPH OFFICE",
                "MAIL WAGON",
                "BELL HILL",
                "LAST BEND",
                "MAIL DISPATCHED",
            ][self.stamp];
            _ui.label(14., 14., 2., WHITE, title);
            let task = if self.done() {
                "R TO REPLAY"
            } else if self.paused {
                "PAUSED  /  ESC TO RESUME"
            } else if self.near() {
                "E  INTERACT"
            } else if self.rock() {
                "SPACE  JUMP"
            } else {
                "WASD  RIDE    SHIFT  GALLOP    SPACE  JUMP    C  VIEW"
            };
            _ui.label(14., _ui.size[1] - 22., 1., GOLD, task);
        }
        self.cue = 0;
        Ask::Nothing
    }
    fn done(&self) -> bool {
        self.outro > 5.
    }
    fn report(&self, cut: bool) -> bool {
        println!(
            "Last Bend: {} stops, {} letters, {:0.1}s",
            self.stamp,
            self.letters.count_ones(),
            self.elapsed
        );
        cut || (self.done() && self.letters.count_ones() == 5)
    }
}

fn make(_: &Args, a: &Assets) -> Result<Setup, String> {
    let (mut scene, valley) = valley::build(a);
    let sheet = |id| {
        a.sprites
            .sheet(id)
            .ok_or_else(|| format!("missing sprite {id}"))
    };
    let idle = a.def("mount_idle").ok_or("missing idle stack")?;
    let run = a.def("mount_run").ok_or("missing run stack")?;
    let rider = scene.objects.len();
    scene.objects.push(Object {
        def: idle,
        paint: 0,
        pos: [START, 1000.],
        turn: 0.,
        alt: 0.,
        phase: 0.,
        motion: Motion::Free,
        sway: None,
        flash: 0.,
        solid: None,
        scale: 1.08,
    });
    let world = World::from_scene(a, &scene, app::tilted(14.).1);
    let mut ride = Ride {
        world,
        bearing: 0.,
        overhead: 0.,
        higher: false,
        braking: false,
        pace: 0.,
        valley,
        x: START,
        y: 1000.,
        vx: 0.,
        vy: 0.,
        dir: 1.,
        lead: 85.,
        time: 0.,
        elapsed: 0.,
        steps: 0.,
        stamina: 1.,
        spent: false,
        air: 0.,
        lift: 0.,
        stumble: 0.,
        dusk: 0.,
        stamp: 0,
        letters: 0,
        outro: 0.,
        cue: 0,
        paused: false,
        buttons: 0,
        rider,
        idle,
        run,
        bird: sheet("bird")?,
        dust: sheet("dust")?,
        ember: sheet("ember")?,
        trail: Vec::new(),
        trail_step: 0.,
    };
    ride.dress(&mut scene);
    scene.focus = ride.focus();
    Ok(Setup {
        play: Some(Box::new(ride)),
        tilt: 14.,
        scale: 2.5,
        ..Setup::new(scene)
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    app::main("Last Bend", app::OPTIONS, &|_| true, &make);
}
#[cfg(target_arch = "wasm32")]
fn main() {
    app::web("Last Bend", include_bytes!("../../target/west.pack"), &make);
}

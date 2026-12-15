use crate::{
    contact::{Rival, Roadside},
    physics::*,
    track::*,
};
use snowdrop::{
    assets::Assets,
    effects::{Burst, Effects},
    scene::Scene,
};
use winit::keyboard::KeyCode;
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Mode {
    Garage,
    Start,
    Race,
    Pause,
    Finish,
}
use Mode::*;
pub const PIT_RADIUS: f32 = 14.;
pub const SERVICE_TIME: f32 = 2.5;
#[derive(Default)]
pub struct Service {
    pub held: bool,
    pub used: u8,
    pub elapsed: f32,
    pub repaired: f32,
}
pub struct Game {
    pub service: Service,
    pub run_id: u32,
    pub mode: Mode,
    pub selected: usize,
    pub road: Road,
    pub scene: Scene,
    pub traffic: bool,
    pub night: bool,
    pub high_beams: bool,
    pub braking: bool,
    pub turn_demo: bool,
    pub rivals: Vec<Rival>,
    pub rivals_home: usize,
    roadside: Roadside,
    pub car: Car,
    pub time: f32,
    pub best: [f32; STAGES.len()],
    pub sector: usize,
    pub progress: f32,
    pub clock: f32,
    pub camera: V,
    pub diag: bool,
    pub split: f32,
    pub recovery: f32,
    pub missed_gate: bool,
    pub stop_notice: f32,
    pub at_limit: bool,
    pub longest_jump: f32,
    takeoff: V,
    pub muted: bool,
    pub show_controls: bool,
    pub pause_row: usize,
    pub music: bool,
    pub playlist: crate::sound::Shuffle,
    pub song_progress: f32,
    pub radio_errors: usize,
    pub effects: bool,
    pub engine_level: u8,
    pub music_level: u8,
    pub navigator: bool,
    pub copilot_level: u8,
    pub mix_channel: crate::hud::Fader,
    pub mix_notice: f32,
    debt: f32,
    emit: f32,
    plume: usize,
}
// The drivable strip includes both verges. The start apron allows reversing
// and the runoff extends beyond the point where finished rivals leave.
const VERGE_LIMIT: f32 = 18.;
const START_APRON: f32 = 16.;
const FINISH_RUNOFF: f32 = 24.;

// Dissipate outward motion only. A driver can still slide along the edge,
// reverse away or come to a complete stop for manual recovery.
fn edge(car: &mut Car, normal: V, clearance: f32) -> bool {
    if clearance >= 4. {
        return false;
    }
    let outward = car.vel.dot(normal).max(0.);
    let fade = (1. - clearance.max(0.) / 4.).powi(2);
    let loss = if clearance <= 0. {
        1.
    } else {
        (24. * DT) * fade
    };
    car.vel = car.vel - normal * (outward * loss);
    if clearance < 0. {
        car.pos = car.pos + normal * clearance;
    }
    clearance < 1.5
}

fn contain_car(road: &Road, car: &mut Car) -> bool {
    let mut limit = false;
    let mut h = road.nearest(car.pos);
    if car.pos.1 < 50. && h.d.abs() > WIDTH + 0.5 {
        if let Some(shore) = road.shoreline(car.pos.0) {
            // Reserve room for the nose and the wavering waterline.
            let clearance = car.pos.1 - (shore + 3.);
            limit |= edge(car, V(0., -1.), clearance);
            if clearance < 0. {
                h = road.nearest(car.pos);
            }
        }
    }
    if h.s < 0. {
        let clearance = START_APRON + h.s + (car.pos - h.p).dot(h.dir);
        limit |= edge(car, V::dir(h.dir.angle()) * -1., clearance);
    } else if h.s > road.length {
        let clearance = FINISH_RUNOFF - (h.s - road.length) - (car.pos - h.p).dot(h.dir);
        limit |= edge(car, V::dir(h.dir.angle()), clearance);
    }
    // Use the actual displacement at bends and endpoint caps. A signed
    // lateral distance alone cannot constrain travel past the last segment.
    let delta = car.pos - h.p;
    let d = delta.len();
    if d > VERGE_LIMIT - 4. {
        limit |= edge(car, delta * (1. / d), VERGE_LIMIT - d);
    }
    limit
}

impl Game {
    pub fn new(a: &Assets) -> Self {
        let road = Road::new(false);
        let car = road.start(0.);
        Self {
            mode: Garage,
            service: Default::default(),
            run_id: 0,
            traffic: true,
            night: false,
            high_beams: true,
            braking: false,
            turn_demo: false,
            rivals: vec![],
            rivals_home: 0,
            roadside: Roadside::default(),
            selected: PAGE,
            scene: Scene::new(vec![], [5800., 4000.], None, Effects::new(&a.sprites)),
            camera: car.pos,
            car,
            road,
            time: 0.,
            best: [0.; STAGES.len()],
            sector: 0,
            progress: 0.,
            clock: 0.,
            diag: false,
            split: 0.,
            recovery: 0.,
            missed_gate: false,
            stop_notice: 0.,
            at_limit: false,
            longest_jump: 0.,
            takeoff: V::default(),
            muted: false,
            show_controls: false,
            pause_row: 0,
            music: true,
            playlist: crate::sound::Shuffle::new(),
            song_progress: 0.,
            radio_errors: 0,
            effects: true,
            engine_level: 54,
            music_level: 100,
            navigator: true,
            copilot_level: 100,
            mix_channel: crate::hud::Fader::Engine,
            mix_notice: 0.,
            debt: 0.,
            emit: 0.,
            plume: a.sprites.sheet("plume").unwrap(),
        }
    }
    pub fn copilot_gain(&self) -> f32 {
        if self.muted || !self.navigator {
            0.
        } else {
            self.copilot_level as f32 / 100.
        }
    }
    fn show_mix(&mut self, channel: crate::hud::Fader) {
        self.mix_channel = channel;
        self.mix_notice = if matches!(self.mode, Mode::Race | Mode::Start) {
            1.45
        } else {
            0.
        };
    }
    pub fn spec(&self) -> &'static Spec {
        &CARS[self.selected]
    }
    /// Join the solo stage just before the switchbacks.
    pub fn start_turns(&mut self, a: &Assets, id: usize) {
        self.selected = id;
        self.traffic = false;
        self.start(a);
        self.time = 0.;
        self.turn_demo = true;
        for _ in 0..30 * 60 {
            self.tick(1. / 60., Input::default());
        }
    }
    pub fn start(&mut self, a: &Assets) {
        self.turn_demo = false;
        self.scene = crate::world::forest(a, &self.road);
        self.roadside = Roadside::new(a, &self.scene);
        self.rivals_home = 0;
        self.rivals = if self.traffic {
            Rival::grid(&self.road, self.selected)
        } else {
            vec![]
        };
        #[cfg(not(any(test, target_arch = "wasm32")))]
        {
            crate::race_art::warm(self.selected);
            for rival in &self.rivals {
                crate::race_art::warm(rival.id);
            }
        }
        self.mode = Start;
        self.service = Service::default();
        self.run_id = self.run_id.wrapping_add(1);
        self.braking = false;
        self.car = self.road.start(0.);
        self.camera = self.car.pos + V::dir(self.car.yaw) * 4.;
        self.time = -3.;
        self.sector = 0;
        self.progress = 0.;
        self.recovery = 0.;
        self.missed_gate = false;
        self.stop_notice = 0.;
        self.at_limit = false;
        self.longest_jump = 0.;
        self.split = 0.;
        self.debt = 0.;
        self.emit = 0.;
    }
    fn reset(&mut self) {
        self.service.elapsed = 0.;
        let mut damage = self.car.damage;
        damage.impact = 0.;
        let next = (self.sector + 1) as f32 * self.road.length / SECTORS as f32;
        self.progress = self
            .progress
            .clamp(0., if self.missed_gate { next - 8. } else { next });
        self.missed_gate = false;
        self.stop_notice = 0.;
        self.at_limit = false;
        self.car = self.road.start(self.progress);
        self.car.damage = damage;
        self.recovery = 1.2;
        self.time += 2.;
        self.camera = self.car.pos;
    }
    fn tune(&mut self, previous: bool) {
        self.playlist.step(previous);
        self.song_progress = 0.;
    }
    // Both players report real playback progress, even while the race clock is frozen.
    pub fn radio_progress(&mut self, progress: f32) {
        if progress == -1. {
            self.radio_errors += 1;
            if self.radio_errors < crate::sound::SONGS.len() {
                self.tune(false);
            }
        } else if progress >= 1. {
            self.radio_errors = 0;
            self.tune(false);
        } else {
            if progress > 0. {
                self.radio_errors = 0;
            }
            self.song_progress = progress;
        }
    }
    pub fn key(&mut self, k: KeyCode, a: &Assets) {
        use KeyCode::*;
        let k = if self.mode == Mode::Pause && !self.turn_demo {
            match k {
                ArrowUp | ArrowDown => {
                    let n = crate::hud::ACTIONS.len();
                    self.pause_row = (self.pause_row + if k == ArrowUp { n - 1 } else { 1 }) % n;
                    return;
                }
                Enter => crate::hud::ACTIONS[self.pause_row].2,
                ArrowLeft => KeyO,
                ArrowRight => KeyP,
                _ => k,
            }
        } else {
            k
        };
        match k {
            KeyL => self.night = !self.night,
            KeyH if self.night => self.high_beams = !self.high_beams,
            KeyM => self.muted = !self.muted,
            KeyJ => {
                self.music = !self.music || self.music_level == 0;
                if self.music_level == 0 {
                    self.music_level = 100;
                }
            }
            KeyN if self.mode != Finish => {
                self.navigator = !self.navigator || self.copilot_level == 0;
                if self.copilot_level == 0 {
                    self.copilot_level = 100;
                }
                self.show_mix(crate::hud::Fader::Copilot);
            }
            Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | Digit6 => {
                let delta = if matches!(k, Digit1 | Digit3 | Digit5) {
                    -5
                } else {
                    5
                };
                let fader = match k {
                    Digit1 | Digit2 => crate::hud::Fader::Engine,
                    Digit3 | Digit4 => crate::hud::Fader::Music,
                    _ => crate::hud::Fader::Copilot,
                };
                fader.set(self, (fader.level(self) as i32 + delta).clamp(0, 100) as u8);
                self.show_mix(fader);
            }
            KeyO | KeyP => {
                self.radio_errors = 0;
                self.tune(k == KeyO);
            }
            KeyK => self.effects = !self.effects,
            KeyI => {
                self.engine_level = match self.engine_level {
                    0 => 100,
                    55.. => 54,
                    _ => 0,
                };
                self.show_mix(crate::hud::Fader::Engine);
            }
            _ => {}
        }
        if self.turn_demo {
            match k {
                Enter => self.start(a),
                Space | Escape => {
                    self.mode = if self.mode == Mode::Pause {
                        Race
                    } else {
                        Mode::Pause
                    }
                }
                _ => {}
            }
            return;
        }
        match (self.mode, k) {
            (Garage, KeyB | Tab) => {
                let next = (self.selected / PAGE + 1) * PAGE;
                let start = if next >= CARS.len() { 0 } else { next };
                self.selected = start + (self.selected % PAGE).min(CARS.len() - start - 1);
            }
            (Garage, KeyV) => self.traffic = !self.traffic,
            (_, KeyT) => self.diag = !self.diag,
            (Garage, ArrowRight | KeyD) => {
                self.selected = (self.selected + 1) % CARS.len();
            }
            (Garage, ArrowLeft | KeyA) => {
                self.selected = (self.selected + CARS.len() - 1) % CARS.len();
            }
            (Garage, ArrowUp | ArrowDown | KeyW | KeyS) => {
                let step = if matches!(k, ArrowUp | KeyW) {
                    STAGES.len() - 1
                } else {
                    1
                };
                self.road = Road::stage((self.road.stage + step) % STAGES.len());
            }
            (Finish, KeyN) if self.road.stage + 1 < STAGES.len() => {
                self.road = Road::stage(self.road.stage + 1);
                self.start(a);
            }
            (Garage, Enter | Space) | (Finish, Enter) | (Mode::Pause | Finish, KeyR) => {
                self.start(a)
            }
            (Race, KeyR) => {
                if self.car.vel.len() == 0.
                    && self.car.spin == 0.
                    && self.car.ride.air == 0.
                    && self.service.elapsed == 0.
                {
                    self.reset();
                } else {
                    self.stop_notice = 1.35;
                }
            }
            (Race | Start, Escape) => {
                self.pause_row = 0;
                self.show_controls = false;
                self.mode = Mode::Pause;
            }
            (Mode::Pause, KeyC) => self.show_controls = !self.show_controls,
            (Mode::Pause, Escape | Enter) => self.mode = if self.time < 0. { Start } else { Race },
            (Mode::Pause | Finish, KeyG) | (Finish, Escape) => {
                self.mode = Garage;
            }
            _ => {}
        }
    }
    pub fn tick(&mut self, dt: f32, input: Input) {
        if self.mode == Pause || self.mode == Finish {
            return;
        }
        self.clock += dt;
        self.mix_notice = (self.mix_notice - dt).max(0.);
        if self.mode == Garage {
            return;
        }
        let input = if self.turn_demo { self.pilot() } else { input };
        self.braking = input.hand
            || (input.brake > 0.1 && !self.car.reverse)
            || (input.gas > 0.1 && self.car.reverse);
        self.debt += dt;
        while self.debt >= DT && self.mode != Finish {
            self.debt -= DT;
            let on_grid = self.time < 0.;
            self.time += DT;
            if on_grid {
                self.car.rev(input);
                if self.time < 0. {
                    continue;
                }
                self.car.release_clutch(input);
            }
            self.mode = Race;
            self.step(input);
        }
        self.scene.time = self.clock;
        self.scene.effects.update(dt);
        if self.time >= 0. {
            self.roadside
                .animate(&mut self.scene, &self.road, &self.car, &self.rivals, dt);
        }
    }
    pub fn pit_ahead(&self) -> Option<(usize, f32)> {
        self.road.pits.iter().enumerate().find_map(|(i, &s)| {
            let d = s - self.progress;
            (self.service.used & (1 << i) == 0 && (-PIT_RADIUS..=130.).contains(&d))
                .then_some((i, d))
        })
    }

    fn service_step(&mut self, h: Hit) -> bool {
        self.service.repaired = (self.service.repaired - DT).max(0.);
        let Some((i, _)) = self.pit_ahead().filter(|&(i, d)| {
            self.service.held
                && self.car.damage.total() > 0.
                && self.car.ride.air == 0.
                && h.d.abs() <= WIDTH
                && d.abs() <= PIT_RADIUS
                && (self.road.pits[i] - h.s).abs() <= PIT_RADIUS
        }) else {
            self.service.elapsed = 0.;
            return false;
        };
        // The crew takes control inside the signed zone. Park on the verge
        // without granting any forward progress. The race clock keeps running.
        self.service.elapsed += DT;
        let car = &mut self.car;
        car.vel = V::default();
        car.spin = 0.;
        car.acc = V::default();
        car.reverse = false;
        car.gear = 0;
        car.shift = 0.;
        car.throttle = 0.;
        car.wheel_speed = [0.; 4];
        car.slip = 0.;
        car.steer = 0.;
        car.damage.impact = 0.;
        car.pos = car.pos + h.dir.right() * (4.15 - h.d).clamp(-DT * 10., DT * 10.);
        let delta = h.dir.angle() - car.yaw;
        car.yaw += delta.sin().atan2(delta.cos()) * (DT * 8.);
        let (heights, _) = self.road.terrain(h, car, &CARS[self.selected]);
        car.ride.step(&CARS[self.selected], heights, car.acc);
        self.braking = true;
        if self.service.elapsed >= SERVICE_TIME {
            car.damage = Damage::default();
            self.service.elapsed = 0.;
            self.service.used |= 1 << i;
            self.service.repaired = 1.5;
        }
        true
    }

    fn step(&mut self, input: Input) {
        let c = self.spec();
        let h = self.road.nearest(self.car.pos);
        let (heights, surfaces) = self.road.terrain(h, &self.car, c);
        let air = self.car.ride.air;
        let pos = self.car.pos;
        let servicing = self.service_step(h);
        if !servicing {
            self.car.step(c, input, heights, surfaces);
        }
        if air == 0. && self.car.ride.air > 0. {
            self.takeoff = pos;
        } else if air > 0.14 && self.car.ride.air == 0. {
            self.longest_jump = self.longest_jump.max((self.car.pos - self.takeoff).len());
            // A single, outward fan from the tires touching down first.
            let impact = self.car.ride.impact;
            for (i, w) in self.car.ride.wheels.iter().enumerate() {
                if w.load < 5. || impact < 0.14 {
                    continue;
                }
                let at =
                    self.car.pos + crate::race_art::contact(self.selected, i).rot(self.car.yaw);
                let dir = V(-0.55, if i % 2 == 0 { -1. } else { 1. }).rot(self.car.yaw);
                let mut spray = Burst::preset("dust");
                spray.dir = [dir.0, dir.1];
                spray.cone = 0.68;
                spray.speed = [44., 112. + 165. * impact];
                spray.up = [36., 84. + 89. * impact];
                spray.drag = 1.65;
                spray.gravity = 205.;
                spray.size = [0.65, 3. + 3.5 * impact];
                spray.life = [0.26, 0.76];
                spray.tint = if self.road.asphalt() && !self.road.wet && h.d.abs() < WIDTH {
                    [188, 193, 201, 57]
                } else if self.road.route == 5 {
                    [224, 244, 255, 162]
                } else if self.road.wet {
                    spray.size = [0.5, 1.6];
                    [167, 214, 238, 154]
                } else {
                    [255, 208, 148, 104]
                };
                self.scene.effects.burst_with(
                    self.roadside.dust,
                    at.px(),
                    4.,
                    (5. + 11. * impact) as usize,
                    &spray,
                );
            }
        }
        // Keep the last valid recovery point off-road. Returning to the
        // road reattaches progress without awarding any missed sector.
        let next = (self.sector + 1) as f32 * self.road.length / SECTORS as f32;
        if h.d.abs() < 11.6 {
            self.missed_gate = h.s >= next + 1. || (self.missed_gate && h.s >= next);
            self.progress = h.s.min(next);
        }
        self.stop_notice = (self.stop_notice - DT).max(0.);
        self.recovery = (self.recovery - DT).max(0.);
        if !self.missed_gate
            && self.progress >= next
            && h.s >= next
            && h.s < next + 1.
            && h.d.abs() <= WIDTH + 1.
            && self.car.vel.dot(h.dir) > 0.
        {
            self.sector += 1;
            self.split = self.time;
            if self.sector == SECTORS {
                self.mode = Finish;
                let best = &mut self.best[self.road.stage];
                if !self.turn_demo && (*best == 0. || self.time < *best) {
                    *best = self.time;
                }
            }
        }
        if self.mode == Finish {
            return;
        }
        let mut field = [self.car.pos; 4];
        for (i, r) in self.rivals.iter().enumerate() {
            field[i + 1] = r.car.pos;
        }
        let count = self.rivals.len();
        for rival in &mut self.rivals {
            rival.step(&self.road, &field[..=count]);
            self.roadside
                .collide(&mut self.scene, &mut rival.car, rival.id);
            if servicing {
                continue;
            }
            self.roadside.cars(
                &mut self.car,
                self.selected,
                &mut rival.car,
                rival.id,
                &mut self.scene,
            );
        }
        self.rivals.retain(|r| r.progress < self.road.length + 18.);
        self.rivals_home += count - self.rivals.len();
        for i in 0..self.rivals.len() {
            let (before, after) = self.rivals.split_at_mut(i);
            let b = &mut after[0];
            for a in before {
                self.roadside
                    .cars(&mut a.car, a.id, &mut b.car, b.id, &mut self.scene);
            }
        }
        if !servicing {
            self.roadside
                .collide(&mut self.scene, &mut self.car, self.selected);
        }
        // Resolve after scenery and car contacts, including while airborne.
        self.at_limit = contain_car(&self.road, &mut self.car);
        for r in &mut self.rivals {
            contain_car(&self.road, &mut r.car);
        }
        let v = self.car.vel;
        let speed = v.len();
        // Lead the driver into the bend. Limit the offset at high speed so
        // the car remains clear of the HUD in every direction.
        let horizon = (speed * 0.82).min(30.);
        let ahead = self.road.at(h.s + horizon).p;
        let lead = if v.dot(h.dir) > 0. {
            (ahead - h.p) * 0.35 + v * 0.165
        } else {
            v * 0.32
        };
        let offset = self.camera - self.car.pos + (self.car.pos + lead - self.camera) * (DT * 10.);
        self.camera = self.car.pos + offset * (10. / offset.len().max(10.));
        if self.car.damage.total() > 0.42
            && (self.time * 22.).floor() != ((self.time - DT) * 22.).floor()
        {
            let mut smoke = Burst::preset("dust");
            smoke.tint = [67, 56, 52, 138];
            smoke.up = [65., 111.];
            smoke.size = [1., 4.7];
            let end = if self.car.damage.panels[1] > self.car.damage.panels[0] {
                -1.65
            } else {
                1.65
            };
            self.scene.effects.burst_with(
                self.roadside.dust,
                (self.car.pos + V::dir(self.car.yaw) * end).px(),
                21.,
                1,
                &smoke,
            );
        }
        // A separate cadence for the large rolling wake caps overdraw
        // independently of the much smaller grit and tire particles.
        let plume_tick = (self.time * 30.).floor();
        if plume_tick != ((self.time - DT) * 30.).floor() {
            let fx = &mut self.scene.effects;
            tire_wake(fx, self.plume, &self.road, &self.car, self.selected, false);
            for r in &self.rivals {
                if (r.car.pos - self.car.pos).len() < 65. {
                    tire_wake(fx, self.plume, &self.road, &r.car, r.id, true);
                }
            }
        }
        self.emit += speed * DT;
        let rush = (speed / 32.).min(1.);
        let interval = 0.58 - 0.22 * rush;
        if self.emit > interval {
            self.emit -= interval;
            let wet = self.road.wet;
            if self.road.asphalt() && !wet && h.d.abs() < WIDTH - 0.6 {
                return;
            }
            let drift = self.car.slip > 2.4;
            for i in [2, 3] {
                if self.car.ride.wheels[i].load < 5. || speed < 2. {
                    continue;
                }
                let p = self.car.pos + crate::race_art::contact(self.selected, i).rot(self.car.yaw);
                let mut b = Burst::preset("dust");
                let side = if i == 2 { -1. } else { 1. };
                let eject = V(-1., side * 0.4).rot(self.car.yaw);
                b.dir = [eject.0, eject.1];
                b.cone = 0.46;
                b.speed = [12. + rush * 40., 35. + rush * 108.];
                b.size = [0.8 + rush, if drift { 4.2 } else { 2.2 + 1.9 * rush }];
                b.life = [0.15, 0.36 + 0.29 * rush];
                b.up = [8., 25. + rush * 48.];
                b.tint = if self.road.route == 5 {
                    [225, 245, 255, 147]
                } else if wet {
                    [175, 212, 224, 91]
                } else {
                    [238, 170, 99, if drift { 109 } else { 81 }]
                };
                self.scene.effects.burst_with(
                    self.roadside.dust,
                    p.px(),
                    4.,
                    if drift {
                        4
                    } else if speed > 15. {
                        2
                    } else {
                        1
                    },
                    &b,
                );
            }
        }
    }
    // Preview driver uses the same steering, brake and throttle inputs as the player.
    pub fn place(&self) -> usize {
        1 + self.rivals_home
            + self
                .rivals
                .iter()
                .filter(|r| r.progress > self.progress || r.progress >= self.road.length)
                .count()
    }
    pub fn pilot(&self) -> Input {
        let h = self.road.nearest(self.car.pos);
        let speed = self.car.vel.len();
        let desired = self
            .road
            .at(h.s + 5. + speed * if self.road.asphalt() { 0.51 } else { 0.44 })
            .p
            - self.car.pos;
        let rel = desired.rot(-self.car.yaw);
        let target = approach_speed(
            &self.road,
            h.s,
            self.spec(),
            if self.road.asphalt() { 38. } else { 36. },
        );
        Input {
            steer: (rel.angle() * 4.1
                - self.car.spin * if self.road.asphalt() { 0.27 } else { 0.12 })
            .clamp(-1., 1.),
            gas: ((target - speed) * 0.8).clamp(0., 1.),
            brake: ((speed - target - 0.8) * 0.6).clamp(0., 1.),
            hand: false,
        }
    }
}

// Shared braking plan. Only the cap, line and safety margin differ by driver.
pub fn approach_speed(road: &Road, station: f32, spec: &Spec, max_speed: f32) -> f32 {
    // Estimate corner entry speed from the tightest upcoming arc and
    // the braking distance left, including the approach to a jump.
    let grip = if road.asphalt() {
        if road.wet {
            0.90
        } else {
            0.975
        }
    } else if road.route == 5 {
        0.88
    } else if road.wet {
        0.84
    } else {
        1.
    } - (spec.accel - 11.6).max(0.) * 0.08;
    // Leave extra braking room after the longer airborne sections.
    let grip = if matches!(road.route, 4 | 5) {
        grip * 0.9
    } else {
        grip
    };
    let mut target = max_speed;
    // Set up the landing before braking becomes unavailable on the crest.
    for &(center, half, height) in &road.crests {
        let distance = road.along(center) - station;
        if (-half..125.).contains(&distance) {
            let approach = if road.asphalt() {
                (half / height * 1.52).clamp(22., 27.)
            } else {
                (half / height * 1.52).clamp(22., 27.)
            };
            target = target.min((approach.powi(2) + 11. * (distance - half - 6.).max(0.)).sqrt());
        }
    }
    for n in 0..=24 {
        let distance = n as f32 * 5.;
        let s = station + distance;
        let turn = (road.at(s + 9.).dir - road.at(s - 9.).dir).len();
        let entry2 = 18. * 7.6 * grip / turn.max(0.05);
        // The wheels cannot brake over a crest. Allow for the jump
        // when the next turn comes just after the landing.
        let airborne = road
            .crests
            .iter()
            .map(|(x, half, _)| {
                let to_lip = road.along(*x) - station;
                if to_lip > -*half && to_lip < distance {
                    (distance - to_lip.max(0.)).min(1.76 * half)
                } else {
                    0.
                }
            })
            .sum::<f32>();
        let braking = 2. * 6.0 * grip * (distance - 11.2 - airborne).max(0.);
        target = target.min((entry2 + braking).sqrt());
    }
    target
}

// Billows are left in world space at each loaded tire. Lateral slip throws
// them across the road, then drag arrests their travel as the cloud rises.
fn tire_wake(fx: &mut Effects, sheet: usize, road: &Road, car: &Car, id: usize, rival: bool) {
    let speed = car.vel.len();
    if speed < 4. || car.ride.air > 0. {
        return;
    }
    let rush = ((speed - 4.) / 25.).clamp(0., 1.);
    let slide = (car.slip / 7.).min(1.);
    let dust = (rush * 1.16 + slide * 0.52).min(1.);
    let snow = road.route == 5;
    let paved = road.asphalt() && road.nearest(car.pos).d.abs() < WIDTH - 0.6;
    let wet = road.wet;
    // Clean tarmac carries only tyre smoke when sliding, or water in rain.
    if paved && !wet && car.slip < 1.25 {
        return;
    }
    let track = if paved && !wet {
        0.38 + 0.28 * slide
    } else if wet {
        0.66
    } else if snow {
        0.86
    } else if road.route == 4 {
        1.16
    } else {
        1.
    };
    let size = track * (if rival { 0.91 } else { 1. }) * (0.35 + 0.65 * dust);
    let density = (if rival { 0.74 } else { 1. }) * (0.22 + 0.78 * dust);
    let slip = car.vel.rot(-car.yaw).1;
    for k in 2..4 {
        if car.ride.wheels[k].load < 5. {
            continue;
        }
        let wheel = crate::race_art::contact(id, k);
        let side = wheel.1.signum();
        let pos = (car.pos + wheel.rot(car.yaw)).px();
        let dir = V(
            -1.,
            side * (0.44 + slide * 0.47) - slip.clamp(-9., 9.) * 0.11,
        )
        .rot(car.yaw);
        let tint = |rgb: [u8; 3], alpha: f32| [rgb[0], rgb[1], rgb[2], (alpha * density) as u8];
        let mut cloud = Burst::preset("dust");
        cloud.dir = [dir.0, dir.1];
        cloud.cone = 0.46;
        cloud.angle_spread = std::f32::consts::PI;
        cloud.spin = [0.35, 1.35];
        cloud.speed = [82. * size, 345. * size];
        cloud.drag = 1.48;
        cloud.up = [92. * size, 265. * size];
        cloud.fade = 0.83;
        cloud.life = if wet {
            [0.43, 0.94]
        } else if paved {
            [0.36, 0.81]
        } else if rival {
            [1.02, 1.71]
        } else {
            [1.37, 2.24]
        };
        cloud.size = [1.32 * size, 11.6 * size];
        cloud.tint = if wet {
            tint([187, 222, 238], 84.)
        } else if paved {
            tint([208, 215, 226], 35. + 48. * slide)
        } else if snow {
            tint([225, 246, 255], 115.)
        } else {
            tint([255, 202, 130], 128.)
        };
        fx.burst_with(sheet, pos, 6., 1, &cloud);

        if paved && !wet {
            continue;
        }
        // Denser, darker grains hug the ground and tumble outwards fast.
        cloud.life = [0.42, 0.85];
        cloud.speed = [82. * size, 298. * size];
        cloud.drag = 2.1;
        cloud.up = [13. * size, 72. * size];
        cloud.size = [1.08 * size, 6.38 * size];
        cloud.tint = if wet {
            tint([149, 195, 219], 86.)
        } else if snow {
            tint([176, 213, 242], 130.)
        } else {
            tint([205, 132, 64], 165.)
        };
        fx.burst_with(sheet, pos, 3., 1, &cloud);
    }
}

#[test]
fn tire_wake_needs_ground_and_respects_surface() {
    let dry = Road::stage(0);
    let mut car = Car::default();
    let mut fx = Effects::default();
    car.ride.wheels[2].load = 450.;
    tire_wake(&mut fx, 1, &dry, &car, 7, false);
    assert!(fx.particles.is_empty());
    car.vel = V(27., 0.);
    car.ride.air = 0.36;
    tire_wake(&mut fx, 1, &dry, &car, 7, false);
    assert!(fx.particles.is_empty());
    car.ride.air = 0.;
    let sample = |road: &Road| {
        let mut fx = Effects::default();
        tire_wake(&mut fx, 1, road, &car, 7, false);
        assert_eq!(fx.particles.len(), 2);
        let cloud = &fx.particles[0];
        let first = cloud.scale();
        let tint = cloud.tint;
        assert!(cloud.vel[0] < 0.);
        fx.update(0.35);
        assert!(fx.particles[0].scale() > first);
        let diameter = fx.particles[0].scale() * 64.;
        fx.update(2.4);
        assert!(fx.particles.is_empty());
        (diameter, tint)
    };
    let (width, sand) = sample(&dry);
    let (_, spray) = sample(&Road::stage(1));
    let (_, snow) = sample(&Road::stage(6));
    assert!(width > PX * 5. && sand[0] > sand[2]);
    assert!(spray[2] > spray[0] && snow[2] > snow[0] && snow != spray);
}

#[test]
fn rival_spray_uses_both_wheels_and_the_local_surface() {
    let mut fx = Effects::default();
    let dry = Road::stage(0);
    let mut r = Rival::grid(&dry, 9).remove(0);
    let field = [r.car.pos];
    for _ in 0..300 {
        r.step(&dry, &field);
    }
    tire_wake(&mut fx, 13, &dry, &r.car, r.id, true);
    assert_eq!(fx.particles.len(), 4);
    assert!(fx.particles.iter().all(|p| p.kind == 13 && p.tint[3] > 15));
    let paved = Road::stage(7);
    r.car = paved.start(25.);
    r.car.vel = V::dir(r.car.yaw) * 24.;
    for w in &mut r.car.ride.wheels {
        w.load = 2400.;
    }
    fx.particles.clear();
    tire_wake(&mut fx, 13, &paved, &r.car, r.id, true);
    assert!(fx.particles.is_empty());
    r.car.slip = 4.;
    tire_wake(&mut fx, 13, &paved, &r.car, r.id, true);
    assert_eq!(fx.particles.len(), 2);
    r.car.slip = 0.;
    let wet = Road::stage(8);
    r.car.pos = wet.at(25.).p;
    fx.particles.clear();
    tire_wake(&mut fx, 13, &wet, &r.car, r.id, true);
    assert!(fx.particles.len() == 4 && fx.particles[0].tint[2] > fx.particles[0].tint[0]);
}

#[test]
fn service_bays_are_optional_and_single_use() {
    let a = snowdrop::assets::load(&crate::art(), None).unwrap();
    let mut g = Game::new(&a);
    for stage in 0..STAGES.len() {
        let r = Road::stage(stage);
        assert!(r.pits.len() >= 2);
        for &s in &r.pits {
            assert!(r
                .crests
                .iter()
                .all(|&(at, half, _)| (r.along(at) - s).abs() > half + PIT_RADIUS));
        }
    }
    g.start(&a);
    g.time = 10.;
    g.mode = Race;
    g.progress = g.road.pits[0];
    g.sector = (g.progress * SECTORS as f32 / g.road.length) as usize;
    g.car = g.road.start(g.progress);
    g.car.damage.panels = [0.6, 0.2, 0.1, 0.3];
    g.tick(0.1, Input::default());
    assert_eq!(g.service.elapsed, 0.);
    g.service.held = true;
    for _ in 0..60 {
        g.tick(1. / 60., Input::default());
    }
    assert!(g.service.elapsed > 0.95);
    g.service.held = false;
    g.tick(0.05, Input::default());
    assert_eq!(g.service.elapsed, 0.);
    assert!(g.car.damage.total() > 0.);
    let before = g.rivals[0].progress;
    g.service.held = true;
    for _ in 0..155 {
        g.tick(1. / 60., Input::default());
    }
    assert!(g.time > 13.5 && g.rivals[0].progress > before);
    assert_eq!(g.car.damage.total(), 0.);
    assert_eq!(g.service.used, 1);
    g.car.damage.panels[0] = 0.2;
    g.tick(0.1, Input::default());
    assert_eq!(g.service.elapsed, 0.);
    g.start(&a);
    assert_eq!(g.service.used, 0);
}

#[test]
fn no_recovery_while_moving_or_offroad() {
    let a = snowdrop::assets::load(&crate::art(), None).unwrap();
    let mut g = Game::new(&a);
    g.start(&a);
    g.mode = Race;
    g.time = 10.;
    let h = g.road.at(0.);
    g.car.pos = h.p + h.dir.right() * 14.;
    g.car.vel = h.dir * 0.1;
    g.key(KeyCode::KeyR, &a);
    assert_eq!(g.time, 10.);
    g.tick(0.05, Input::default());
    assert!((g.car.pos - h.p).len() > 12.);
    assert_eq!(g.recovery, 0.);
    g.car.vel = V::default();
    g.car.ride.air = 0.25;
    g.key(KeyCode::KeyR, &a);
    assert_eq!(g.recovery, 0.);
}

#[test]
fn stage_limits_cover_starts_finishes_and_verges() {
    for stage in 0..STAGES.len() {
        let road = Road::stage(stage);
        for (s, sign, bound) in [
            (-18., -1., -START_APRON),
            (road.length + 26., 1., road.length + FINISH_RUNOFF),
        ] {
            let mut car = road.start(s);
            let dir = V::dir(car.yaw) * sign;
            car.vel = dir * 55.;
            assert!(contain_car(&road, &mut car), "stage {stage} at {s}");
            assert!((car.pos - road.at(bound).p).len() < 0.02);
            assert!(car.vel.len() < 0.01);
            car.vel = dir * -6.;
            contain_car(&road, &mut car);
            assert!(car.vel.dot(dir) < -5.99);
        }
        for n in (0..road.length as i32).step_by(5) {
            let h = road.at(n as f32);
            for side in [-1., 1.] {
                let mut car = road.start(h.s);
                car.pos = h.p + h.dir.right() * (WIDTH * side);
                car.vel = h.dir * 30.;
                assert!(!contain_car(&road, &mut car), "stage {stage} at {n}");
                assert!((car.vel - h.dir * 30.).len() < 0.01);
            }
        }
    }
    let road = Road::stage(0);
    let mut car = road.start(30.);
    car.pos = car.pos + V(0., 21.);
    let h = road.nearest(car.pos);
    let normal = (car.pos - h.p) * (1. / h.d.abs());
    let tangent = normal.right();
    car.vel = tangent * 17. + normal * 50.;
    car.ride.air = 0.6;
    assert!(contain_car(&road, &mut car));
    assert!((car.pos - h.p - normal * VERGE_LIMIT).len() < 0.01);
    assert!((car.vel - tangent * 17.).len() < 0.01);
}

#[test]
fn stage_limits_keep_cars_on_shore_and_allow_backing_out() {
    let road = Road::stage(2);
    let mut car = road.start(12.);
    let shore = road.shoreline(car.pos.0).unwrap();
    car.yaw = -std::f32::consts::FRAC_PI_2;
    car.vel = V(0., -58.);
    for _ in 0..720 {
        car.pos = car.pos + car.vel * DT;
        car.vel.1 -= DT * 8.;
        contain_car(&road, &mut car);
        assert!(car.pos.1 >= shore + 2.99);
    }
    assert!(contain_car(&road, &mut car));
    assert!(car.vel.len() < 0.1);
    for _ in 0..480 {
        let (heights, surface) = road.terrain(road.nearest(car.pos), &car, &CARS[0]);
        car.step(
            &CARS[0],
            Input {
                brake: 1.,
                ..Default::default()
            },
            heights,
            surface,
        );
        contain_car(&road, &mut car);
    }
    assert!(!contain_car(&road, &mut car));
    assert!(car.reverse && car.vel.1 > 1.);
}

// SI units. Local X points forward, Y right, positive pitch raises the nose.
use std::ops::{Add, Mul, Sub};
#[derive(Clone, Copy, Default, Debug)]
pub struct V(pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        V(self.0 * k, self.1 * k)
    }
}
impl V {
    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn right(self) -> Self {
        V(-self.1, self.0)
    }
    pub fn dir(a: f32) -> Self {
        V(a.cos(), a.sin())
    }
    pub fn angle(self) -> f32 {
        self.1.atan2(self.0)
    }
    pub fn rot(self, a: f32) -> Self {
        let f = Self::dir(a);
        f * self.0 + f.right() * self.1
    }
    pub fn px(self) -> [f32; 2] {
        [self.0 * PX, self.1 * PX]
    }
}
pub const PX: f32 = 31.;
pub const DT: f32 = 1. / 240.;
const G: f32 = 9.81;
const UNSPRUNG: f32 = 38.;
const TIRE: f32 = 215000.;
pub struct Spec {
    pub make: &'static str,
    pub name: &'static str,
    pub model: &'static str,
    pub mass: f32,
    pub wheelbase: f32,
    pub spring: f32,
    pub damping: f32,
    pub travel: f32,
    pub drive: f32,
    pub accel: f32,
    pub top: f32,
    pub mu: f32,
}
// Gameplay tunes, not manufacturer data. Drive = front share of engine effort.
pub const PAGE: usize = 6;
pub const LEGENDS: usize = 4 * PAGE;
pub const CARS: [Spec; LEGENDS + 2] = [
    Spec {
        make: "VARZI",
        name: "DART",
        model: "WEDGE COUPE",
        mass: 970.,
        wheelbase: 2.2,
        spring: 28500.,
        damping: 1970.,
        travel: 0.105,
        drive: 0.,
        accel: 9.8,
        top: 44.0,
        mu: 1.18,
    },
    Spec {
        make: "KENRO",
        name: "EMBER",
        model: "SPORT SEDAN",
        mass: 1320.,
        wheelbase: 2.51,
        spring: 41000.,
        damping: 2750.,
        travel: 0.125,
        drive: 0.46,
        accel: 11.6,
        top: 49.0,
        mu: 1.22,
    },
    Spec {
        make: "KENRO",
        name: "GALE",
        model: "TWO-DOOR SEDAN",
        mass: 1260.,
        wheelbase: 2.52,
        spring: 34500.,
        damping: 2460.,
        travel: 0.145,
        drive: 0.5,
        accel: 11.1,
        top: 48.0,
        mu: 1.25,
    },
    Spec {
        make: "TAKIO",
        name: "ARC",
        model: "FASTBACK",
        mass: 1340.,
        wheelbase: 2.54,
        spring: 37000.,
        damping: 2650.,
        travel: 0.13,
        drive: 0.52,
        accel: 10.7,
        top: 48.5,
        mu: 1.2,
    },
    Spec {
        make: "RENVA",
        name: "DUNE",
        model: "DESERT COUPE",
        mass: 1140.,
        wheelbase: 2.3,
        spring: 25300.,
        damping: 2120.,
        travel: 0.185,
        drive: 0.40,
        accel: 10.8,
        top: 50.0,
        mu: 1.16,
    },
    Spec {
        make: "VARZI",
        name: "SUMMIT",
        model: "BOX HATCH",
        mass: 1220.,
        wheelbase: 2.47,
        spring: 32300.,
        damping: 2330.,
        travel: 0.14,
        drive: 0.47,
        accel: 11.0,
        top: 46.5,
        mu: 1.24,
    },
    Spec {
        make: "VARZI",
        name: "NORTH",
        model: "MID-ENGINE COUPE",
        mass: 970.,
        wheelbase: 2.44,
        spring: 32900.,
        damping: 2160.,
        travel: 0.143,
        drive: 0.,
        accel: 11.2,
        top: 48.,
        mu: 1.23,
    },
    Spec {
        make: "NORDO",
        name: "STORM",
        model: "SHORT COUPE",
        mass: 1110.,
        wheelbase: 2.22,
        spring: 40700.,
        damping: 2540.,
        travel: 0.145,
        drive: 0.48,
        accel: 13.6,
        top: 54.,
        mu: 1.21,
    },
    Spec {
        make: "ORVET",
        name: "SPARK",
        model: "TURBO HATCH",
        mass: 945.,
        wheelbase: 2.54,
        spring: 32100.,
        damping: 2120.,
        travel: 0.16,
        drive: 0.38,
        accel: 13.,
        top: 52.,
        mu: 1.26,
    },
    Spec {
        make: "VARZI",
        name: "CYCLONE",
        model: "TWIN INTAKE",
        mass: 952.,
        wheelbase: 2.44,
        spring: 35600.,
        damping: 2210.,
        travel: 0.152,
        drive: 0.37,
        accel: 13.7,
        top: 53.,
        mu: 1.23,
    },
    Spec {
        make: "VELKO",
        name: "FROST",
        model: "MID-ENGINE COUPE",
        mass: 1080.,
        wheelbase: 2.53,
        spring: 36500.,
        damping: 2320.,
        travel: 0.165,
        drive: 0.39,
        accel: 12.5,
        top: 51.,
        mu: 1.22,
    },
    Spec {
        make: "BRAVIK",
        name: "STONE",
        model: "COMPACT HATCH",
        mass: 1020.,
        wheelbase: 2.41,
        spring: 36800.,
        damping: 2280.,
        travel: 0.149,
        drive: 0.42,
        accel: 11.9,
        top: 47.,
        mu: 1.24,
    },
    Spec {
        make: "TAKIO",
        name: "BLAZE",
        model: "WIDE HATCH",
        mass: 1260.0,
        wheelbase: 2.63,
        spring: 39900.0,
        damping: 2670.0,
        travel: 0.175,
        drive: 0.46,
        accel: 13.3,
        top: 53.0,
        mu: 1.3,
    },
    Spec {
        make: "SARON",
        name: "WAVE",
        model: "SPRINT HATCH",
        mass: 1270.0,
        wheelbase: 2.63,
        spring: 41800.0,
        damping: 2770.0,
        travel: 0.17,
        drive: 0.48,
        accel: 13.2,
        top: 54.0,
        mu: 1.29,
    },
    Spec {
        make: "VELKO",
        name: "NIGHT",
        model: "CROSSOVER",
        mass: 1265.0,
        wheelbase: 2.6,
        spring: 38400.0,
        damping: 2660.0,
        travel: 0.18,
        drive: 0.44,
        accel: 13.5,
        top: 53.5,
        mu: 1.28,
    },
    Spec {
        make: "NORDO",
        name: "SPRIG",
        model: "GRAVEL HATCH",
        mass: 1240.0,
        wheelbase: 2.56,
        spring: 38300.0,
        damping: 2510.0,
        travel: 0.157,
        drive: 0.5,
        accel: 11.9,
        top: 50.0,
        mu: 1.27,
    },
    Spec {
        make: "ORVET",
        name: "RUBY",
        model: "COMPACT HATCH",
        mass: 1230.0,
        wheelbase: 2.54,
        spring: 35200.0,
        damping: 2470.0,
        travel: 0.17,
        drive: 0.49,
        accel: 11.7,
        top: 49.5,
        mu: 1.26,
    },
    Spec {
        make: "RENVA",
        name: "AZURE",
        model: "SPORT HATCH",
        mass: 1235.0,
        wheelbase: 2.54,
        spring: 37200.0,
        damping: 2600.0,
        travel: 0.155,
        drive: 0.48,
        accel: 12.0,
        top: 50.5,
        mu: 1.26,
    },
    Spec {
        make: "KENRO",
        name: "EMBER IX",
        model: "TURBO SEDAN",
        mass: 1370.,
        wheelbase: 2.63,
        spring: 42600.,
        damping: 2920.,
        travel: 0.149,
        drive: 0.48,
        accel: 11.65,
        top: 51.0,
        mu: 1.24,
    },
    Spec {
        make: "KENRO",
        name: "GALE 06",
        model: "BOXER SEDAN",
        mass: 1250.,
        wheelbase: 2.54,
        spring: 39100.,
        damping: 2720.,
        travel: 0.155,
        drive: 0.45,
        accel: 12.1,
        top: 51.6,
        mu: 1.27,
    },
    Spec {
        make: "VELKO",
        name: "FLOW",
        model: "WIDE HATCH",
        mass: 1250.,
        wheelbase: 2.64,
        spring: 41200.,
        damping: 2810.,
        travel: 0.16,
        drive: 0.49,
        accel: 12.35,
        top: 52.0,
        mu: 1.28,
    },
    Spec {
        make: "SARON",
        name: "ARROW",
        model: "COUPE HATCH",
        mass: 1230.,
        wheelbase: 2.55,
        spring: 39800.,
        damping: 2660.,
        travel: 0.15,
        drive: 0.49,
        accel: 12.45,
        top: 51.2,
        mu: 1.3,
    },
    Spec {
        make: "ORVET",
        name: "SURGE",
        model: "HARDTOP COUPE",
        mass: 1260.,
        wheelbase: 2.61,
        spring: 42000.,
        damping: 2760.,
        travel: 0.145,
        drive: 0.47,
        accel: 11.95,
        top: 52.1,
        mu: 1.25,
    },
    Spec {
        make: "RENVA",
        name: "PINE",
        model: "SHORT HATCH",
        mass: 1230.,
        wheelbase: 2.46,
        spring: 36700.,
        damping: 2560.,
        travel: 0.166,
        drive: 0.5,
        accel: 11.7,
        top: 49.9,
        mu: 1.26,
    },
    Spec {
        make: "BRAVIK",
        name: "MEMO",
        model: "BOX COUPE",
        mass: 1120.,
        wheelbase: 2.56,
        spring: 34700.,
        damping: 2330.,
        travel: 0.118,
        drive: 0.,
        accel: 10.36,
        top: 50.4,
        mu: 1.22,
    },
    Spec {
        make: "RENVA",
        name: "SAHARA",
        model: "RAID COUPE",
        mass: 1380.,
        wheelbase: 2.29,
        spring: 37600.,
        damping: 2980.,
        travel: 0.205,
        drive: 0.4,
        accel: 11.4,
        top: 53.8,
        mu: 1.255,
    },
];
impl Spec {
    pub fn corner(&self, i: usize) -> V {
        V(
            if i < 2 { 0.5 } else { -0.5 } * self.wheelbase,
            if i % 2 == 0 { -0.77 } else { 0.77 },
        )
    }
}
#[derive(Default, Copy, Clone)]
pub struct Wheel {
    pub z: f32,
    vz: f32,
    pub load: f32,
    pub compression: f32,
}
#[derive(Default)]
pub struct Ride {
    pub z: f32,
    pub pitch: f32,
    pub roll: f32,
    pub vz: f32,
    dp: f32,
    dr: f32,
    pub wheels: [Wheel; 4],
    pub air: f32,
    pub impact: f32,
}
impl Ride {
    pub fn step(&mut self, c: &Spec, road: [f32; 4], acc: V) {
        let sprung = c.mass - 4. * UNSPRUNG;
        let mut force = -sprung * G;
        let mut pitch_moment = 0.;
        let mut roll_moment = 0.;
        let mut flying = true;
        self.impact = (self.impact - 4. * DT).max(0.);
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let V(x, y) = c.corner(i);
            w.compression = w.z - (self.z + x * self.pitch + y * self.roll);
        }
        let stroke = self.wheels.map(|w| w.compression);
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let V(x, y) = c.corner(i);
            let rel = w.vz - (self.vz + x * self.dp + y * self.dr);
            let damping = c.damping * if rel > 0. { 0.83 } else { 1.31 };
            let bump = (stroke[i] - c.travel * 0.8).max(0.);
            let droop = (-stroke[i] - c.travel * 0.78).max(0.);
            // Hydraulic bump stop dissipates energy on deep compression and rebound.
            let damping = damping + (bump * 65000. + (rel.abs() - 3.).max(0.) * 850.).min(8200.);
            let spring =
                sprung * G * 0.25 + c.spring * stroke[i] + damping * rel + 1550000. * bump * bump
                    - 1100000. * droop * droop
                    + 0.16 * c.spring * (stroke[i] - stroke[i ^ 1]);
            // Pneumatic contact is unilateral. At rest the reference tire is already deflected.
            let deflection = road[i] - w.z + c.mass * G * 0.25 / TIRE;
            w.load = if deflection > 0. {
                (TIRE * deflection - 680. * w.vz).max(0.)
            } else {
                0.
            };
            if w.load > 1. {
                flying = false;
            }
            force += spring;
            pitch_moment += spring * x;
            roll_moment += spring * y;
            w.vz += DT * ((w.load - spring) / UNSPRUNG - G);
            w.z += DT * w.vz;
        }
        if flying {
            // No contact patch to transmit acceleration as a pitching moment.
            // Retain takeoff rotation with mild angular damping on long flights.
            self.dp *= (-2.4 * DT).exp();
            self.dr *= (-1.6 * DT).exp();
            self.air += DT;
        } else {
            pitch_moment += sprung * acc.0 * 0.46;
            roll_moment -= sprung * acc.1 * 0.41;
            if self.air > 0.045 {
                self.impact = (-self.vz / 5.).clamp(0., 1.);
            }
            self.air = 0.;
        }
        self.vz += DT * force / sprung;
        self.dp += DT * pitch_moment / (sprung * 1.35);
        self.dr += DT * roll_moment / (sprung * 0.54);
        self.z += DT * self.vz;
        self.pitch += DT * self.dp;
        self.roll += DT * self.dr;
    }
}
#[derive(Default, Copy, Clone)]
pub struct Input {
    pub gas: f32,
    pub brake: f32,
    pub steer: f32,
    pub hand: bool,
}
/// Damage is local to the stage. Indices run nose, tail, left door, right door.
#[derive(Clone, Copy, Default, Debug)]
pub struct Damage {
    pub panels: [f32; 4],
    pub impact: f32,
    pub last: usize,
}
impl Damage {
    pub fn total(self) -> f32 {
        self.panels.iter().sum::<f32>().min(1.)
    }
    pub fn hit(&mut self, local: V, normal_speed: f32) -> f32 {
        if normal_speed < 1.6 || self.impact > 0. {
            return 0.;
        }
        let zone = if local.0.abs() > 0.62 {
            usize::from(local.0 < 0.)
        } else {
            2 + usize::from(local.1 > 0.)
        };
        let severity = ((normal_speed - 1.6) / 21.).clamp(0., 1.);
        let cost = (0.006 + severity * 0.14 + severity * severity * 0.45).min(1.);
        self.panels[zone] = (self.panels[zone] + cost).min(1.);
        self.last = zone;
        self.impact = 0.21 + severity * 0.79;
        self.impact
    }
}
#[derive(Default)]
pub struct Car {
    pub damage: Damage,
    // Index into the automatic gearbox. The HUD and the engine share shift timing.
    pub(crate) gear: usize,
    pub reverse: bool,
    pub(crate) shift: f32,
    pub throttle: f32,
    pub(crate) free_revs: f32,
    pub(crate) launch: f32,
    pub pos: V,
    pub yaw: f32,
    pub vel: V,
    pub spin: f32,
    pub steer: f32,
    pub ride: Ride,
    pub slip: f32,
    pub rotation: [f32; 4],
    pub wheel_speed: [f32; 4],
    pub acc: V,
}
pub const TACH: usize = 19;
pub const YELLOW: std::ops::Range<usize> = 12..16;
pub fn on_target(revs: f32) -> bool {
    YELLOW.contains(&((revs * TACH as f32) as usize))
}
const RATIOS: [f32; 5] = [0.225, 0.372, 0.552, 0.76, 1.];
const ROLLING: f32 = 0.45;
const AERO: f32 = 0.00155;
impl Car {
    // Ackermann geometry, signed about the middle of the front axle.
    pub fn wheel_angle(&self, spec: &Spec, i: usize) -> f32 {
        if i >= 2 {
            return 0.;
        }
        let t = self.steer.tan();
        (spec.wheelbase * t).atan2(spec.wheelbase - spec.corner(i).1 * t)
    }
    // Clutch open on the grid. The flywheel responds faster under power
    // than it coasts down, so tapping a digital throttle can hold the band.
    pub fn rev(&mut self, input: Input) {
        self.steer_toward(input.steer, 0.);
        self.throttle = input.gas;
        self.free_revs += (input.gas - self.free_revs).clamp(-0.88 * DT, 1.24 * DT);
    }
    pub fn release_clutch(&mut self, input: Input) {
        if on_target(self.free_revs) && !input.hand && input.brake == 0. {
            self.launch = 1.35;
        }
    }
    pub fn engine(&self, c: &Spec) -> (i32, f32) {
        let v = self.vel.dot(V::dir(self.yaw));
        let reverse = self.reverse || v < -0.5;
        let redline = if reverse {
            8.
        } else {
            c.top * RATIOS[self.gear]
        };
        let revs = (v.abs() / redline + self.throttle * 0.055 - self.shift * 0.09).clamp(0., 1.);
        (
            if reverse { -1 } else { self.gear as i32 + 1 },
            revs.max(self.free_revs),
        )
    }
    fn gearbox(&mut self, c: &Spec, speed: f32, gas: f32) {
        self.throttle += (gas - self.throttle) * DT * 15.;
        self.shift = (self.shift - DT / 0.115).max(0.);
        if self.shift > 0. || self.ride.air > 0. {
            return;
        }
        if self.gear + 1 < RATIOS.len() && speed > c.top * RATIOS[self.gear] {
            self.gear += 1;
            self.shift = 1.;
        } else if self.gear > 0 && speed < c.top * RATIOS[self.gear - 1] * 0.79 {
            self.gear -= 1;
            self.shift = 1.;
        }
    }

    pub fn steer_toward(&mut self, input: f32, speed: f32) {
        let [_, _, left, right] = self.damage.panels;
        let steering = input * (1. - 0.16 * (left + right).min(1.)) + (right - left) * 0.065;
        let target = steering * (0.54 / (1. + speed * speed * 0.0052));
        self.steer += (target - self.steer) * (DT * 12.);
    }
    pub fn step(&mut self, c: &Spec, cmd: Input, road: [f32; 4], surface: [f32; 4]) {
        self.damage.impact = (self.damage.impact - DT * 1.9).max(0.);
        self.ride.step(c, road, self.acc);
        let v = self.vel.rot(-self.yaw);
        let speed = v.0.abs();
        // Both pedals brake against the current direction before swapping gears.
        // Keep reverse selected while coasting, even on a soft shoulder.
        let back = cmd.brake > 0.05 && cmd.gas < 0.05 && !cmd.hand;
        if self.ride.air == 0. {
            if back && v.0 < 0.24 {
                self.reverse = true;
                self.gear = 0;
            } else if v.0 > 0.5 || (!back && v.0 >= -0.24) {
                self.reverse = false;
            }
        }
        let reverse = self.reverse && back;
        let forward_brake = cmd.gas > 0. && v.0 < -0.24;
        let throttle = if reverse {
            cmd.brake
        } else if forward_brake {
            0.
        } else {
            cmd.gas
        };
        self.gearbox(c, v.0, throttle);
        self.free_revs = (self.free_revs - 1.32 * DT).max(0.);
        self.launch = if cmd.hand || cmd.brake > 0. || self.damage.impact > 0. {
            0.
        } else {
            (self.launch - DT).max(0.)
        };
        // Feed launch torque through the driven contact patches only.
        let launch = (self.launch / 0.55).min(1.) * cmd.gas;
        let [nose, tail, left, right] = self.damage.panels;
        self.steer_toward(cmd.steer, speed);
        let braking = if forward_brake {
            cmd.gas
        } else if reverse {
            0.
        } else {
            cmd.brake
        };
        let motor = if reverse {
            -6.2 * cmd.brake * (1. - (-v.0 / 8.).max(0.).powi(2)).max(0.)
        } else if forward_brake {
            0.
        } else {
            // At nominal maximum speed, tractive effort balances road load.
            let load = ROLLING + AERO * c.top * c.top;
            let effort = c.accel - (c.accel - load) * (speed / c.top).powi(2);
            cmd.gas
                * (1. - 0.36 * nose - 0.18 * tail - 0.10 * self.damage.total())
                * effort.max(0.)
                * (1. + 0.44 * launch)
                * (1. - 0.38 * self.shift)
        };
        let mut force = V(0., 0.);
        let mut moment = 0.;
        let mut slip: f32 = 0.;
        for (i, w) in self.ride.wheels.iter().enumerate() {
            let r = c.corner(i);
            let angle = self.wheel_angle(c, i);
            let u = (v + r.right() * self.spin).rot(-angle);
            let rear_lock = i >= 2 && cmd.hand;
            let limit = w.load.min(c.mass * G * 0.52)
                * surface[i]
                * c.mu
                * (1. - 0.13 * if i % 2 == 0 { left } else { right });
            let share = if i < 2 { c.drive } else { 1. - c.drive };
            let brake = braking * if i < 2 { 3.4 } else { 2.25 } + if rear_lock { 5. } else { 0. };
            // Ease drive effort near the slip limit, leaving grip for turn-in.
            let traction = if cmd.hand {
                1.
            } else {
                1. - (if i < 2 { 0.32 } else { 0.45 }) * (u.1.abs() / 3.).min(1.)
            };
            let fx = (c.mass
                * (motor * traction * share * 0.5 - brake * (u.0 * 2.).clamp(-1., 1.)))
            .clamp(-limit, limit * (1. + 0.34 * launch));
            let capacity = (limit * limit - fx * fx * 0.84).max(0.).sqrt();
            let alpha = u.1.atan2(u.0.abs().max(2.5));
            let fy = -capacity
                * (alpha * if i < 2 { 8. } else { 10. }).tanh()
                * if rear_lock { 0.12 } else { 1. };
            let f = V(fx, fy).rot(angle);
            force = force + f;
            moment += r.0 * f.1 - r.1 * f.0;
            if limit > 1. {
                slip = slip.max(u.1.abs() + if rear_lock { speed } else { 0. });
            }
        }
        self.slip = slip;
        let contact = (self.ride.wheels.iter().map(|w| w.load).sum::<f32>() / (c.mass * G)).min(1.);
        // A loose verge builds resistance as the tyres plough through it.
        // Applying it all at rest can trap rear-drive cars below walking pace.
        let rough = (1. - surface.iter().sum::<f32>() / 4.).max(0.);
        let drag = AERO * v.len()
            + contact * (ROLLING / v.len().max(0.35) + rough * (3. / v.len().max(7.) + 0.33));
        self.acc = force * (1. / c.mass) - v * drag;
        self.vel = self.vel + self.acc.rot(self.yaw) * DT;
        self.pos = self.pos + self.vel * DT;
        for i in 0..4 {
            let velocity = v + c.corner(i).right() * self.spin;
            self.wheel_speed[i] = if i >= 2 && cmd.hand {
                0.
            } else if self.ride.wheels[i].load > 5. {
                velocity.dot(V::dir(self.wheel_angle(c, i)))
            } else {
                self.wheel_speed[i] * (1. - DT * 0.19)
            };
            let distance = self.wheel_speed[i] * DT;
            self.rotation[i] =
                (self.rotation[i] + distance / (0.34 * std::f32::consts::TAU)).rem_euclid(1.);
        }
        // Mild yaw assist counters a spin on loose ground. No steering in flight.
        let assist = if cmd.hand { 0.32 } else { 1.55 };
        self.spin += DT * (moment / (c.mass * 1.41) - contact * assist * self.spin);
        self.yaw += DT * self.spin;
        // Settle sub-pixel tyre creep so a stopped car has exactly zero speed.
        if self.ride.air == 0. && motor == 0. && self.vel.len() < 0.035 && self.spin.abs() < 0.015 {
            self.vel = V::default();
            self.spin = 0.;
        }
    }
}

#[cfg(test)]
mod speed_tests {
    use super::*;
    #[test]
    fn shift_and_reverse() {
        let c = &CARS[4];
        let mut car = Car::default();
        let boundary = c.top * RATIOS[0];
        car.gearbox(c, boundary + 0.1, 1.);
        assert_eq!(car.engine(c).0, 2);
        for _ in 0..120 {
            car.gearbox(c, boundary - 0.1, 0.);
        }
        assert_eq!(car.engine(c).0, 2);
        car.gearbox(c, boundary * 0.7, 0.);
        assert_eq!(car.engine(c).0, 1);
        car.vel = V(-2., 0.);
        assert_eq!(car.engine(c).0, -1);
    }
    #[test]
    fn full_throttle() {
        for c in &CARS {
            let mut car = Car::default();
            let throttle = Input {
                gas: 1.,
                ..Default::default()
            };
            let mut marks = [0.; 3];
            for i in 1..=240 * 30 {
                car.step(c, throttle, [0.; 4], [1.; 4]);
                for (n, t) in [3, 5, 30].iter().enumerate() {
                    if i == 240 * t {
                        marks[n] = car.vel.len() * 3.6;
                    }
                }
            }
            assert!(marks[1] > 100. && (marks[2] - c.top * 3.6).abs() < 2.);
            assert_eq!(car.engine(c).0, 5);
            println!("{} km/h at 3, 5, 30 seconds = {:.1?}", c.model, marks);
        }
    }
}

#[cfg(test)]
mod reversing {
    use super::*;
    #[test]
    fn brake_reverse_and_pull_away_on_all_surfaces() {
        for c in &CARS {
            for grip in [0.39, 0.88, 1., 1.19] {
                let mut car = Car {
                    vel: V(12., 0.),
                    ..Default::default()
                };
                let brake = Input {
                    brake: 1.,
                    ..Default::default()
                };
                car.step(c, brake, [0.; 4], [grip; 4]);
                assert!(!car.reverse);
                for _ in 0..240 * 6 {
                    car.step(c, brake, [0.; 4], [grip; 4]);
                }
                assert!(
                    car.reverse && car.vel.0 < -2. && car.vel.0 > -8.1,
                    "{} {} {}",
                    c.name,
                    grip,
                    car.vel.0
                );
                assert_eq!(car.engine(c).0, -1);
                assert!(car.throttle > 0.95);
                for _ in 0..240 * 3 {
                    car.step(
                        c,
                        Input {
                            gas: 1.,
                            ..Default::default()
                        },
                        [0.; 4],
                        [grip; 4],
                    );
                }
                assert!(!car.reverse && car.vel.0 > 1.);
            }
        }
    }
}

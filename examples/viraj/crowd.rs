// Roadside behaviour runs once per displayed frame, independently of car contacts.
use crate::{contact::Rival, physics::*, track::Road, world::ANGLE};
use snowdrop::{
    assets::Assets,
    scene::{vnoise, Scene},
};
use std::collections::HashMap;

struct Fan {
    index: usize,
    standing: usize,
    swimming: usize,
    home: V,
    pos: V,
    velocity: V,
    out: V,
    turn: f32,
    phase: f32,
    hold: f32,
    goal: V,
    lean: f32,
    wet: bool,
    next: Option<usize>,
}

#[derive(Default)]
pub struct Crowd {
    fans: Vec<Fan>,
    active: Vec<usize>,
    heads: HashMap<(i32, i32), usize>,
}

// Same coastline and noise as the offline stage tiles. On the inland routes
// the y coordinate can fall below sea level without there being a beach.
pub fn water(road: &Road, p: V, wet: bool) -> bool {
    if p.1 > 45. {
        return false;
    }
    let Some(shore) = road.shoreline(p.0) else {
        return false;
    };
    let d = shore + vnoise([p.0 * 12., p.1 * 12.], 21.) - p.1;
    d > (if wet { -0.08 } else { 0.12 }) && road.nearest(p).d.abs() > 6.9
}

fn unit(v: V) -> V {
    v * (1. / v.len().max(0.001))
}

impl Crowd {
    pub fn add(&mut self, a: &Assets, scene: &Scene, index: usize, style: &str) {
        let o = &scene.sprites[index];
        let home = V(o.pos[0], o.pos[1]) * (1. / PX);
        self.fans.push(Fan {
            index,
            standing: o.sheet,
            swimming: a.sprites.sheet(&format!("swim{style}")).unwrap_or(o.sheet),
            home,
            pos: home,
            velocity: V::default(),
            out: V::dir(o.turn) * -1.,
            turn: o.turn,
            phase: snowdrop::scene::hash2(index as i32, 731),
            hold: 0.,
            goal: home,
            lean: 0.,
            wet: false,
            next: None,
        });
    }

    pub fn step(
        &mut self,
        scene: &mut Scene,
        road: &Road,
        player: &Car,
        rivals: &[Rival],
        dt: f32,
    ) {
        if dt <= 0. {
            return;
        }
        self.active.clear();
        // Look down the path of every car. The outer rows must also react,
        // even when people closer to the road would miss the car entirely.
        for (i, f) in self.fans.iter_mut().enumerate() {
            let mut near = false;
            f.hold = (f.hold - dt).max(0.);
            for car in std::iter::once(player).chain(rivals.iter().map(|r| &r.car)) {
                let rel = f.pos - car.pos;
                if rel.dot(rel) > 65. * 65. {
                    continue;
                }
                let vv = car.vel.dot(car.vel);
                let t = (rel.dot(car.vel) / vv.max(0.01)).clamp(0., 0.78 + f.phase * 0.15);
                let sep = rel - car.vel * t;
                let d = sep.len();
                near |= d < 16.;
                if d >= if vv > 3. { 12.5 } else { 4.5 } {
                    continue;
                }
                // Vary the escape angle per person. Do not head back across
                // the course when a sliding car is already past the barrier.
                let side = (f.phase * 2. - 1.) * 2.85;
                let mut goal = f.home
                    + f.out * (3.5 + 2.9 * (f.phase * 17.).fract() + (10. - d).max(0.) * 0.54)
                    + f.out.right() * side;
                if d < 5. {
                    goal = f.pos
                        + unit(f.out + unit(sep) * 0.72 + f.out.right() * side * 0.26) * (6. - d);
                }
                if f.hold == 0.
                    || (d < 5. && (goal - f.home).dot(f.out) > (f.goal - f.home).dot(f.out))
                {
                    f.goal = goal;
                }
                f.hold = 1.2 + 0.8 * f.phase;
            }
            if !near
                && f.hold == 0.
                && !f.wet
                && (f.pos - f.home).dot(f.pos - f.home) < 0.0001
                && f.lean == 0.
            {
                continue;
            }
            self.active.push(i);
        }
        let steps = (dt * 50.).ceil().clamp(1., 6.) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.heads.clear();
            for &i in &self.active {
                let f = &mut self.fans[i];
                let fleeing = f.hold > 0.;
                let mut target = if fleeing { f.goal } else { f.home };
                // After a short splash, swim for dry ground while the cars pass.
                if f.wet && f.hold < 0.60 + 0.8 * f.phase {
                    f.goal = f.home;
                    target = f.home;
                }
                let dir = target - f.pos;
                let speed = if f.wet {
                    1.55 + f.phase * 0.55
                } else if fleeing {
                    5.4 + f.phase * 2.
                } else {
                    1.7
                };
                let wanted = dir * (speed / dir.len().max(0.55));
                f.velocity = f.velocity + (wanted - f.velocity) * (1. - (-h * 14.).exp());
                f.pos = f.pos + f.velocity * h;
                f.lean *= (-h * 7.).exp();
                if f.lean.abs() < 0.002 {
                    f.lean = 0.;
                }
                let cell = (
                    (f.pos.0 / 1.25).floor() as i32,
                    (f.pos.1 / 1.25).floor() as i32,
                );
                f.next = self.heads.insert(cell, i);
                // Only check earlier occupants of the nine neighbouring bins.
                let (prev, tail) = self.fans.split_at_mut(i);
                let f = &mut tail[0];
                for x in cell.0 - 1..=cell.0 + 1 {
                    for y in cell.1 - 1..=cell.1 + 1 {
                        let mut cursor = if (x, y) == cell {
                            f.next
                        } else {
                            self.heads.get(&(x, y)).copied()
                        };
                        while let Some(j) = cursor {
                            let other = &mut prev[j];
                            cursor = other.next;
                            bump(f, other);
                        }
                    }
                }
            }
        }
        for &i in &self.active {
            let f = &mut self.fans[i];
            let o = &mut scene.sprites[f.index];
            let swimming = water(road, f.pos, f.wet);
            if swimming && !f.wet && f.hold > 0. {
                // Let the first strokes carry the swimmer clear of the surf.
                f.goal = f.pos + V((f.phase - 0.5) * 2., -1.6);
                f.hold = f.hold.max(1.35 + 0.8 * f.phase);
            }
            f.wet = swimming;
            if f.hold == 0. && !f.wet && (f.pos - f.home).len() < 0.04 && f.velocity.len() < 0.18 {
                f.pos = f.home;
                f.velocity = V::default();
            }
            o.pos = f.pos.px();
            let speed = f.velocity.len();
            o.turn = if speed > 0.18 {
                f.velocity.angle()
            } else {
                f.turn
            };
            o.alt = 0.;
            o.spin = f.lean;
            if f.wet {
                o.sheet = f.swimming;
                o.spin = 0.;
                o.time = scene.time + f.phase;
            } else {
                o.sheet = f.standing;
                o.time = 0.;
                if speed > 0.18 {
                    let phase = scene.time * if f.hold > 0. { 12. } else { 7. } + f.phase * 10.;
                    o.time = (1. + phase.floor().rem_euclid(2.)) / 13.;
                    o.alt = (phase.fract() * std::f32::consts::PI).sin() * 2.;
                    o.spin += (f.velocity.rot(ANGLE).0 * 0.016).clamp(-0.1, 0.1);
                }
            }
        }
    }
}

fn bump(a: &mut Fan, b: &mut Fan) {
    if a.hold == 0. && b.hold == 0. && !a.wet && !b.wet {
        return;
    }
    let v = a.pos - b.pos;
    let radius = if a.wet || b.wet { 1.12 } else { 0.59 };
    if v.dot(v) >= radius * radius {
        return;
    }
    let d = v.len();
    let n = if d < 0.001 {
        a.out.right()
    } else {
        v * (1. / d)
    };
    let shift = n * ((radius - d) * 0.46);
    a.pos = a.pos + shift;
    b.pos = b.pos - shift;
    let closing = (b.velocity - a.velocity).dot(n).max(0.);
    let impulse = n * (closing * 0.59);
    a.velocity = a.velocity + impulse;
    b.velocity = b.velocity - impulse;
    // A shoulder check tilts both upper bodies around their planted feet.
    let lean = n.rot(ANGLE).0 * (closing * 0.058 + (radius - d) * 0.35);
    a.lean = (a.lean + lean).clamp(-0.29, 0.29);
    b.lean = (b.lean - lean).clamp(-0.29, 0.29);
}

#[test]
fn coastal_crowd_evacuates_swims_and_returns() {
    let mut a = snowdrop::assets::load(&crate::art(), None).unwrap();
    crate::swim::install(&mut a.sprites);
    let road = Road::stage(2);
    let mut scene = crate::world::forest(&a, &road);
    let mut crowd = Crowd::default();
    for (i, s) in scene.sprites.iter().enumerate() {
        if let Some(style) = a.sprites.sheets[s.sheet].id.strip_prefix("fan") {
            crowd.add(&a, &scene, i, style);
        }
    }
    let mut car = road.start(0.);
    let mut rivals = Rival::grid(&road, 0);
    rivals.truncate(1);
    car.pos = road.at(240.).p;
    let group: Vec<_> = crowd
        .fans
        .iter()
        .enumerate()
        .filter(|(_, f)| (f.home - road.at(8.).p).len() < 11.5)
        .map(|(i, _)| i)
        .collect();
    assert!(group.len() > 40);
    let mut wet = 0;
    let mut leaning = 0;
    let mut moved = vec![false; group.len()];
    for frame in 0..180 {
        scene.time = frame as f32 / 60.;
        let station = scene.time * 21.;
        rivals[0].car = road.start(station);
        rivals[0].car.vel = road.at(station).dir * 21.;
        crowd.step(&mut scene, &road, &car, &rivals, 1. / 60.);
        for (k, &i) in group.iter().enumerate() {
            let f = &crowd.fans[i];
            moved[k] |= (f.pos - f.home).len() > 1.;
            if f.wet {
                wet += 1;
                assert_ne!(f.standing, scene.sprites[f.index].sheet);
            }
            if f.lean.abs() > 0.05 {
                leaning += 1;
            }
        }
    }
    assert!(moved.iter().all(|m| *m));
    assert!(wet > 20 && leaning > 20, "wet {wet}, leaning {leaning}");
    for _ in 0..480 {
        crowd.step(&mut scene, &road, &car, &[], 1. / 60.);
    }
    for i in group {
        let f = &crowd.fans[i];
        assert!(!f.wet && (f.pos - f.home).len() < 0.05);
        assert_eq!(f.standing, scene.sprites[f.index].sheet);
    }
    assert!(!water(&Road::stage(8), V(70., 30.), false));
}

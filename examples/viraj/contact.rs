//! Contact impulses are in metres, seconds and kilograms. Scenery uses the
//! very same anchors as the visible sprites, including gaps between posts.
use crate::{physics::*, track::*};
use snowdrop::{assets::Assets, effects::Burst, scene::Scene};
use std::collections::HashMap;
pub struct Rival {
    pub grid_slot: usize,
    pub id: usize,
    pub car: Car,
    pub lane: f32,
    pub progress: f32,
    pace: f32,
    line: f32,
    target: f32,
    rethink: f32,
    stuck: f32,
    pub braking: bool,
}
impl Rival {
    pub fn grid(road: &Road, selected: usize) -> Vec<Self> {
        [(6.5, 2.05, 1.085), (13., -2.05, 1.06), (19.5, 1.65, 1.04)]
            .into_iter()
            .enumerate()
            .map(|(i, (at, lane, pace))| {
                let mut car = road.start(at);
                car.pos = car.pos + V::dir(car.yaw).right() * lane;
                // Two drivers catch the same launch band available to the player.
                car.free_revs = [0.74, 0.68, 0.58][i];
                car.release_clutch(Input {
                    gas: 1.,
                    ..Default::default()
                });
                Self {
                    grid_slot: i,
                    id: if selected >= LEGENDS {
                        [LEGENDS + 1 - (selected - LEGENDS), 4, 5][i]
                    } else {
                        (selected / PAGE) * PAGE + (selected + 1 + i * 2) % PAGE
                    },
                    car,
                    lane,
                    pace,
                    progress: at,
                    line: lane,
                    target: 0.,
                    rethink: 0.,
                    stuck: 0.,
                    braking: false,
                }
            })
            .collect()
    }
    pub fn step(&mut self, road: &Road, field: &[V]) {
        let c = &mut self.car;
        let spec = &CARS[self.id];
        let h = road.nearest(c.pos);
        let speed = c.vel.len();
        self.progress = h.s;
        // Hold the racing line when alongside someone. Move into the
        // free lane early enough to pass instead of shoving a slower car.
        self.rethink -= DT;
        if self.rethink <= 0. {
            self.rethink = 0.05;
            let cap = spec.top;
            let limit = crate::game::approach_speed(road, h.s, spec, cap);
            // Carry momentum on exit while reserving enough grip to recover off line.
            let margin = ((h.d.abs() - 2.6) * 0.07).clamp(0., 0.27);
            self.target = (limit * (self.pace - margin)).min(cap);

            let arc = (road.at(h.s + speed * 0.68 + 4.).dir - h.dir).dot(h.dir.right());
            let mut line = (self.lane * 0.28 + arc * 1.65).clamp(-1.35, 1.35);
            let mut nearest = 28.;
            for &pos in field {
                let rel = pos - c.pos;
                let gap = rel.dot(h.dir);
                if gap < -4.5 || gap > nearest || rel.len() < 0.5 {
                    continue;
                }
                let lateral = rel.dot(h.dir.right());
                if lateral.abs() > 4.5 {
                    continue;
                }
                nearest = gap;
                let pass = if lateral.abs() < 0.42 {
                    self.lane.signum()
                } else {
                    -lateral.signum()
                };
                line = (h.d + lateral + pass * 3.08).clamp(-3., 3.);
                if gap > 0. && gap < 7. && lateral.abs() < 1.9 {
                    self.target = self.target.min((speed - 3.).max(5.));
                }
            }
            self.line += (line - self.line).clamp(-0.27, 0.27);
        }
        let next = road.at(h.s + 5. + speed * if road.asphalt() { 0.50 } else { 0.40 });
        let aim = (next.p + next.dir.right() * self.line - c.pos).rot(-c.yaw);
        let goal = self.target;
        self.braking = speed > goal + 0.8;
        let cmd = Input {
            steer: (aim.angle() * 4.1 - c.spin * if road.asphalt() { 0.27 } else { 0.12 })
                .clamp(-1., 1.),
            gas: ((goal - speed) * 0.8).clamp(0., 1.),
            brake: ((speed - goal - 0.8) * 0.6).clamp(0., 1.),
            hand: false,
        };
        let (z, s) = road.terrain(h, c, spec);
        c.step(spec, cmd, z, s);
        if c.vel.dot(h.dir) < 1.5 || h.d.abs() > 6.2 {
            self.stuck += DT;
        } else {
            self.stuck = 0.;
        }
        if self.stuck > 2.6 || h.d.abs() > 11. {
            let damage = c.damage;
            *c = road.start(h.s);
            self.line = self.lane;
            self.rethink = 0.;
            c.pos = c.pos + V::dir(c.yaw).right() * self.lane;
            c.damage = damage;
            self.stuck = 0.;
        }
    }
}
fn burst(sheet: usize, scene: &mut Scene, pos: V, normal: V, shock: f32, tint: [u8; 4]) {
    let mut b = Burst::preset("spark");
    b.dir = [-normal.0, -normal.1];
    b.cone = 1.6;
    b.tint = tint;
    b.size = [0.3, 0.83];
    b.speed = [60., 185. + shock * 200.];
    b.up = [35., 128.];
    scene
        .effects
        .burst_with(sheet, pos.px(), 12., (9. + shock * 32.) as usize, &b);
}
fn arms(c: &Car, id: usize) -> [V; 3] {
    let axle = V::dir(c.yaw) * (CARS[id].wheelbase * 0.53);
    [axle, V::default(), axle * -1.]
}
const R: f32 = 1.;
fn normal(diff: V, fallback: V) -> V {
    if diff.len() < 0.0001 {
        fallback
    } else {
        diff * (1. / diff.len())
    }
}
impl Roadside {
    // Split a spray across the contact tangent. Low-speed rubs scuff paint
    // without ejecting bodywork. Bigger pieces fall and bounce sooner.
    fn scatter(parts: [usize; 3], scene: &mut Scene, pos: V, n: V, shock: f32, lift: f32) {
        if shock < 0.32 {
            return;
        }
        for sign in [-1., 1.] {
            let dir = n.right() * sign - n * 0.32;
            for (i, kind) in parts.into_iter().enumerate() {
                if shock < [0.65, 0.45, 0.32][i] {
                    continue;
                }
                let mut b = Burst::default();
                b.dir = [dir.0, dir.1];
                b.cone = 0.59;
                b.scatter = 6.;
                b.speed = [85. + 55. * shock, 130. + 240. * shock];
                b.up = [65., 100. + shock * 144.];
                b.gravity = [780., 620., 535.][i];
                b.drag = 0.94;
                b.life = [1.32, 2.1];
                b.bounce = 0.42;
                b.spin = [6., 18.];
                b.angle_spread = 3.14;
                b.size = [1.85, 1.42];
                b.fade = 0.28;
                let count = [1, 1 + (shock * 2.) as usize, 2 + (shock * 5.) as usize][i];
                scene
                    .effects
                    .burst_with(kind, pos.px(), lift + 16., count, &b);
            }
        }
    }
    pub fn cars(&self, a: &mut Car, ai: usize, b: &mut Car, bi: usize, scene: &mut Scene) {
        if (a.pos - b.pos).len() > 5.5 || (a.ride.z - b.ride.z).abs() > 1.4 {
            return;
        }
        let mut depth = 0.;
        let mut contact = None;
        for r in arms(a, ai) {
            for s in arms(b, bi) {
                let delta = (b.pos + s) - (a.pos + r);
                let overlap = 2. * R - delta.len();
                if overlap > depth {
                    depth = overlap;
                    contact = Some((r, s, normal(delta, normal(b.pos - a.pos, V::dir(a.yaw)))));
                }
            }
        }
        let Some((r, s, n)) = contact else { return };
        let ma = CARS[ai].mass;
        let mb = CARS[bi].mass;
        let inv_a = 1. / (ma * 1.72);
        let inv_b = 1. / (mb * 1.72);
        let ra = r.right().dot(n);
        let rb = s.right().dot(n);
        let closing = (a.vel - b.vel).dot(n) + a.spin * ra - b.spin * rb;
        a.pos = a.pos - n * (depth * mb / (ma + mb));
        b.pos = b.pos + n * (depth * ma / (ma + mb));
        if closing <= 0. {
            return;
        }
        let j = 1.29 * closing / (1. / ma + 1. / mb + ra * ra * inv_a + rb * rb * inv_b);
        a.vel = a.vel - n * (j / ma);
        b.vel = b.vel + n * (j / mb);
        a.spin = (a.spin - ra * j * inv_a).clamp(-7., 7.);
        b.spin = (b.spin + rb * j * inv_b).clamp(-7., 7.);
        let hit = a.damage.hit(n.rot(-a.yaw), closing * mb * 2. / (ma + mb));
        let other = b
            .damage
            .hit(n.rot(-b.yaw) * -1., closing * ma * 2. / (ma + mb));
        if hit.max(other) > 0. {
            Self::scatter(
                self.parts,
                scene,
                a.pos + r + n * R,
                n,
                hit.max(other),
                a.ride.z.max(b.ride.z) * PX,
            );
            burst(
                self.dust,
                scene,
                a.pos + r + n * R,
                n,
                hit.max(other),
                [255, 187, 78, 244],
            );
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Fence,
    Wall,
    Plant,
    Fixed,
}
struct Prop {
    index: usize,
    p: V,
    axis: V,
    half: f32,
    radius: f32,
    kind: Kind,
    spent: bool,
}
struct Fragment {
    index: usize,
    velocity: V,
    time: f32,
}
#[derive(Default)]
pub struct Roadside {
    cells: HashMap<(i32, i32), Vec<Prop>>,
    crowd: crate::crowd::Crowd,
    debris: Vec<Fragment>,
    pub dust: usize,
    broken: usize,
    fallen: usize,
    leaf: usize,
    parts: [usize; 3],
}
fn cell(p: V) -> (i32, i32) {
    ((p.0 / 10.).floor() as i32, (p.1 / 10.).floor() as i32)
}
impl Roadside {
    pub fn new(a: &Assets, scene: &Scene) -> Self {
        let mut result = Self {
            dust: a.sprites.sheet("dust").unwrap(),
            broken: a.sprites.sheet("broken").unwrap(),
            fallen: a.sprites.sheet("fallen").unwrap(),
            leaf: a.sprites.sheet("leaf").unwrap(),
            parts: ["bumper", "lens", "glass"].map(|id| a.sprites.sheet(id).unwrap()),
            ..Default::default()
        };
        for (index, o) in scene.sprites.iter().enumerate() {
            let id = &a.sprites.sheets[o.sheet].id;
            let p = V(o.pos[0], o.pos[1]) * (1. / PX);
            let axis = V::dir(o.turn);
            if let Some(style) = id.strip_prefix("fan") {
                result.crowd.add(a, scene, index, style);
                continue;
            }
            let (kind, half, radius) = match id.as_str() {
                "tape" => (Kind::Fence, 1., 0.06),
                "wall" => (Kind::Wall, 1., 0.24),
                "tower" => (Kind::Fixed, 0., 0.68),
                "stone" | "stoneSpire" => (Kind::Fixed, 0., 1.02),
                x if x.starts_with("brush") => (Kind::Plant, 0., 0.56),
                x if x.starts_with("pine") => (Kind::Fixed, 0., 0.35),
                _ => (Kind::Fence, 0., 0.19),
            };
            let scale = o.scale * 12. / PX;
            result.cells.entry(cell(p)).or_default().push(Prop {
                index,
                p,
                axis,
                half: half * scale,
                radius: radius * scale,
                kind,
                spent: false,
            });
        }
        result
    }
    pub fn collide(&mut self, scene: &mut Scene, c: &mut Car, id: usize) {
        let (x, y) = cell(c.pos);
        let arms = arms(c, id);
        for i in x - 1..=x + 1 {
            for j in y - 1..=y + 1 {
                let Some(props) = self.cells.get_mut(&(i, j)) else {
                    continue;
                };
                for prop in props {
                    let soft = matches!(prop.kind, Kind::Plant | Kind::Fence);
                    if prop.spent && soft || (prop.p - c.pos).len() > 5. {
                        continue;
                    }
                    let mut depth = 0.;
                    let mut contact = None;
                    for arm in arms {
                        let p = c.pos + arm;
                        let q = prop.p
                            + prop.axis
                                * ((p - prop.p).dot(prop.axis).clamp(-prop.half, prop.half));
                        let diff = q - p;
                        let overlap = R + prop.radius - diff.len();
                        if overlap > depth {
                            depth = overlap;
                            contact = Some((arm, normal(diff, V::dir(c.yaw)), q));
                        }
                    }
                    let Some((arm, n, p)) = contact else { continue };
                    let torque = arm.right().dot(n);
                    let closing = c.vel.dot(n) + c.spin * torque;
                    if soft {
                        if closing < 0.1 {
                            continue;
                        }
                        prop.spent = true;
                        let plant = prop.kind == Kind::Plant;
                        let o = &mut scene.sprites[prop.index];
                        o.sheet = if plant { self.leaf } else { self.fallen };
                        o.turn = 0.;
                        if !plant {
                            c.damage.hit(n.rot(-c.yaw), (closing * 0.29).min(6.));
                            self.debris.push(Fragment {
                                index: prop.index,
                                velocity: c.vel * 0.23,
                                time: 0.,
                            });
                        }
                        c.vel = c.vel * if plant { 0.957 } else { 0.91 };
                        burst(
                            self.dust,
                            scene,
                            p,
                            n,
                            0.2,
                            if plant {
                                [125, 141, 48, 230]
                            } else {
                                [255, 204, 147, 236]
                            },
                        );
                        continue;
                    }
                    c.pos = c.pos - n * (depth + 0.001);
                    if closing <= 0. {
                        continue;
                    }
                    let j = 1.24 * closing / (1. + torque * torque / 1.72);
                    c.vel = c.vel - n * j;
                    c.spin = (c.spin - torque * j / 1.72).clamp(-7., 7.);
                    let shock = c.damage.hit(n.rot(-c.yaw), closing);
                    if shock > 0. {
                        c.vel = c.vel * (1. - shock * 0.18);
                        if prop.kind == Kind::Wall {
                            scene.sprites[prop.index].sheet = self.broken;
                            if !prop.spent {
                                prop.p = prop.p + n * (shock * 0.28);
                                scene.sprites[prop.index].pos = prop.p.px();
                                prop.spent = true;
                            }
                        }
                        Self::scatter(
                            self.parts,
                            scene,
                            c.pos + arm + n * R,
                            n,
                            shock,
                            c.ride.z * PX,
                        );
                        burst(self.dust, scene, p, n, shock, [255, 180, 69, 245]);
                    }
                }
            }
        }
    }
    pub fn animate(
        &mut self,
        scene: &mut Scene,
        road: &Road,
        player: &Car,
        rivals: &[Rival],
        dt: f32,
    ) {
        self.debris.retain_mut(|d| {
            d.time += dt;
            let o = &mut scene.sprites[d.index];
            o.pos[0] += d.velocity.0 * dt * PX;
            o.pos[1] += d.velocity.1 * dt * PX;
            d.velocity = d.velocity * (-dt * 5.).exp();
            o.alt = (d.time * 4.8).min(std::f32::consts::PI).sin().max(0.) * 24.;
            o.spin += dt * 8.;
            d.time < 0.66
        });
        self.crowd.step(scene, road, player, rivals, dt);
    }
}

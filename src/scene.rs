//! Objects in a world, and the per-frame job of turning the ones in view into slice instances.
//!
//! `emit_object` is the skill's `drawStack` without the drawing: it walks the body and its moving parts slice by
//! slice and writes one `Instance` for each. The GPU does the rest.

use crate::assets::{Assets, ObjectDef, Sheet};
use crate::render::{Instance, DEPTH_RANGE, FLAG_SHADOW};
use std::f32::consts::PI;

pub struct Camera {
    pub center: [f32; 2],
    pub angle: f32,
    /// Size of the low-res picture.
    pub view: [f32; 2],
    pub squash: f32,
}

pub struct Options {
    /// Px each slice is raised above the one below.
    pub spacing: f32,
    /// Emit the top slice first. The picture is the same either way; the GPU can skip hidden pixels sooner.
    pub top_first: bool,
}

pub enum Motion {
    Still,
    /// Straight line at a constant speed, wrapping at the world's edges.
    Travel { vel: [f32; 2] },
    /// Back and forth along y between two points, turning round at each end.
    Patrol { x: f32, y0: f32, y1: f32, speed: f32, offset: f32 },
}

pub struct Object {
    pub def: usize,
    pub paint: usize,
    pub pos: [f32; 2],
    pub turn: f32,
    /// Px above the ground.
    pub alt: f32,
    /// Added to the scene time, so identical objects do not move in step.
    pub phase: f32,
    pub motion: Motion,
}

/// City streets the ground shader draws: blocks of `block` px repeating every `pitch` px.
pub struct Streets {
    pub pitch: [f32; 2],
    pub block: [f32; 2],
}

pub struct Scene {
    pub objects: Vec<Object>,
    pub world: [f32; 2],
    pub streets: Option<Streets>,
    pub time: f32,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }
    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}

/// Turn that points an object's front (the bottom edge of its slices) along `dir`.
fn facing(dir: [f32; 2]) -> f32 {
    (-dir[0]).atan2(dir[1])
}

impl Scene {
    /// One object standing where the skill's viewer puts it, for comparing pictures.
    pub fn single(def: usize, pos: [f32; 2], turn: f32, time: f32) -> Scene {
        Scene {
            objects: vec![Object { def, paint: 0, pos, turn, alt: 0.0, phase: 0.0, motion: Motion::Still }],
            world: [0.0, 0.0],
            streets: None,
            time,
        }
    }

    /// A city of about `count` objects: blocks of apartments, traffic on the east-west streets, parked cars and
    /// patrolling walkers on the north-south streets, gunships and a few breakwaters overhead.
    pub fn city(assets: &Assets, count: usize, seed: u64) -> Result<Scene, String> {
        let find = |id: &str| assets.def(id).ok_or_else(|| format!("the city needs an object called {id}"));
        let (apartment, car, walker, gunship, breakwater) = (find("apartment")?, find("car")?, find("walker")?, find("gunship")?, find("breakwater")?);
        let mut rng = Rng(seed.max(1));
        let (pitch, block) = ([272.0f32, 220.0], [192.0f32, 148.0]);
        const PER_BLOCK: f32 = 25.0;   // 12 apartments, 8 moving cars, 3 parked cars, 2 walkers
        let n = ((count as f32 / (PER_BLOCK * 1.0104)).sqrt().round() as usize).max(1);
        let world = [n as f32 * pitch[0], n as f32 * pitch[1]];
        let mut objects = Vec::new();
        let paints = |def: usize| assets.defs[def].paints.len();

        for by in 0..n {
            for bx in 0..n {
                let (ox, oy) = (bx as f32 * pitch[0], by as f32 * pitch[1]);
                for j in 0..3 {
                    for i in 0..4 {
                        objects.push(Object {
                            def: apartment,
                            paint: rng.below(paints(apartment)),
                            pos: [ox + 30.0 + i as f32 * 44.0, oy + 30.0 + j as f32 * 44.0],
                            turn: rng.below(4) as f32 * PI / 2.0,
                            alt: 0.0,
                            phase: 0.0,
                            motion: Motion::Still,
                        });
                    }
                }
                // traffic: the lane nearer the block runs east, the other one west
                for lane in 0..2 {
                    let dir = if lane == 0 { 1.0 } else { -1.0 };
                    for i in 0..4 {
                        objects.push(Object {
                            def: car,
                            paint: rng.below(paints(car)),
                            pos: [ox + 20.0 + i as f32 * 68.0 + rng.f() * 14.0, oy + block[1] + 20.0 + lane as f32 * 32.0],
                            turn: facing([dir, 0.0]),
                            alt: 0.0,
                            phase: 0.0,
                            motion: Motion::Travel { vel: [dir * 46.0, 0.0] },
                        });
                    }
                }
                for i in 0..3 {
                    objects.push(Object {
                        def: car,
                        paint: rng.below(paints(car)),
                        pos: [ox + block[0] + 16.0, oy + 30.0 + i as f32 * 48.0 + rng.f() * 4.0],
                        turn: rng.below(2) as f32 * PI,
                        alt: 0.0,
                        phase: 0.0,
                        motion: Motion::Still,
                    });
                }
                for i in 0..2 {
                    objects.push(Object {
                        def: walker,
                        paint: rng.below(paints(walker)),
                        pos: [0.0, 0.0],
                        turn: 0.0,
                        alt: 0.0,
                        phase: rng.f() * 8.0,
                        motion: Motion::Patrol { x: ox + block[0] + 54.0, y0: oy + 26.0, y1: oy + block[1] - 26.0, speed: 14.0, offset: i as f32 + rng.f() * 0.6 },
                    });
                }
            }
        }
        let fly = |rng: &mut Rng, def: usize, alt: f32, speed: f32, dirs: &[[f32; 2]]| {
            let d = dirs[rng.below(dirs.len())];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            Object {
                def,
                paint: rng.below(paints(def)),
                pos: [rng.f() * world[0], rng.f() * world[1]],
                turn: facing(d),
                alt,
                phase: rng.f() * 6.0,
                motion: Motion::Travel { vel: [d[0] / len * speed, d[1] / len * speed] },
            }
        };
        let ground = objects.len();
        for _ in 0..(ground / 100).max(1) {
            let speed = 30.0 + rng.f() * 20.0;
            let o = fly(&mut rng, gunship, 84.0, speed, &[[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]]);
            objects.push(o);
        }
        for _ in 0..(ground / 2500).max(1) {
            let o = fly(&mut rng, breakwater, 170.0, 12.0, &[[1.0, 0.0], [-1.0, 0.0]]);
            objects.push(o);
        }
        let mut scene = Scene { objects, world, streets: Some(Streets { pitch, block }), time: 0.0 };
        scene.update(0.0);
        Ok(scene)
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        let (world, time) = (self.world, self.time);
        for o in &mut self.objects {
            match o.motion {
                Motion::Still => {}
                Motion::Travel { vel } => {
                    o.pos[0] = (o.pos[0] + vel[0] * dt).rem_euclid(world[0]);
                    o.pos[1] = (o.pos[1] + vel[1] * dt).rem_euclid(world[1]);
                }
                Motion::Patrol { x, y0, y1, speed, offset } => {
                    // u runs 0..2: down the street for the first half, back up for the second, with a turn at each end
                    const E: f32 = 0.06;
                    let u = (time * speed / (y1 - y0) + offset).rem_euclid(2.0);
                    let v = (u + E).rem_euclid(2.0);
                    let along = if u < 1.0 { u } else { 2.0 - u };
                    o.pos = [x, y0 + (y1 - y0) * along];
                    o.turn = if v < 2.0 * E {
                        PI + PI * v / (2.0 * E)
                    } else if v < 1.0 {
                        0.0
                    } else if v < 1.0 + 2.0 * E {
                        PI * (v - 1.0) / (2.0 * E)
                    } else {
                        PI
                    };
                }
            }
        }
    }

    /// Writes the slices of every object in view into `out`. Returns how many objects were in view.
    pub fn emit(&self, assets: &Assets, cam: &Camera, opts: &Options, out: &mut Vec<Instance>) -> usize {
        out.clear();
        let (cc, cs) = (cam.angle.cos(), cam.angle.sin());
        let mut seen = 0;
        for o in &self.objects {
            let def = &assets.defs[o.def];
            let rel = [o.pos[0] - cam.center[0], o.pos[1] - cam.center[1]];
            let sx = rel[0] * cc - rel[1] * cs + cam.view[0] * 0.5;
            let sy = (rel[0] * cs + rel[1] * cc) * cam.squash + cam.view[1] * 0.5;
            let r = def.radius + 4.0;
            let tall = def.top as f32 * opts.spacing + o.alt + 8.0;
            let low = 3.0 + o.alt * SHADOW_SLOPE;
            if sx + r + low < 0.0 || sx - r > cam.view[0] || sy + r + low < 0.0 || sy - r - tall > cam.view[1] {
                continue;
            }
            seen += 1;
            emit_object(def, o, self.time + o.phase, cam.angle, opts, out);
        }
        seen
    }
}

/// How far a flying object's shadow slides away, in px per px of altitude.
const SHADOW_SLOPE: f32 = 0.3;

fn frame(sheets: &[Sheet], t: f32, fps: f32) -> &Sheet {
    &sheets[(t * fps + 1e-4).floor().max(0.0) as usize % sheets.len()]
}

fn round(v: f32) -> f32 {
    (v + 0.5).floor()
}

struct Live<'a> {
    sheet: &'a Sheet,
    at: [f32; 2],
    rot: [f32; 2],
    z: i32,
    count: i32,
}

fn emit_object(def: &ObjectDef, o: &Object, t: f32, cam_angle: f32, opts: &Options, out: &mut Vec<Instance>) {
    let paint = &def.paints[o.paint];
    let body = frame(&paint.frames, t, def.fps);
    let turn = (o.turn + cam_angle) as f64;
    let (c, s) = (turn.cos() as f32, turn.sin() as f32);
    let (hw, hh) = ((def.w / 2) as f32, (def.h / 2) as f32);
    let alt = round(o.alt);
    let raise = alt + if def.bob.is_some() { round(def.curve(&def.bob, t)) } else { 0.0 };
    let alt_slices = round(alt / opts.spacing.max(0.25)) as i32;
    let flags = (paint.blink_base as i16 & 63) | ((def.light_scale as i16) << 6);

    let mut live: [Option<Live>; 8] = Default::default();
    let mut top = def.count as i32;
    for (n, p) in def.parts.iter().enumerate().take(8) {
        let pt = turn + def.curve(&p.turn, t) as f64;
        let z = p.z + round(def.step(&p.lift, t)) as i32;
        top = top.max(z + p.count as i32);
        live[n] = Some(Live {
            sheet: frame(&paint.parts[n], t, p.fps),
            at: [p.at[0] + def.curve(&p.move_x, t) + 0.5 - hw, p.at[1] + def.curve(&p.move_y, t) + 0.5 - hh],
            rot: [pt.cos() as f32, pt.sin() as f32],
            z,
            count: p.count as i32,
        });
    }

    let mut slice = |z: i32| {
        let lift = round(z as f32 * opts.spacing) + raise;
        let depth = (lift + 1.0 + z as f32 / 256.0) / DEPTH_RANGE;
        let height = (z + 1 + alt_slices) as i16;
        if z < def.count as i32 {
            let sl = body.slices[z as usize];
            if sl.w > 0 {
                out.push(Instance {
                    anchor: o.pos,
                    part: [0.0, 0.0],
                    rot: [c, s, c, s],
                    ltd: [lift, t, depth],
                    rect: [sl.x, sl.y, sl.w, sl.h],
                    misc: [sl.ox, sl.oy, height, flags],
                });
            }
        }
        for (n, q) in live.iter().enumerate() {
            let Some(q) = q else { break };
            let zi = z - q.z;
            if zi < 0 || zi >= q.count {
                continue;
            }
            let sl = q.sheet.slices[zi as usize];
            if sl.w > 0 {
                out.push(Instance {
                    anchor: o.pos,
                    part: q.at,
                    rot: [c, s, q.rot[0], q.rot[1]],
                    ltd: [lift, t, depth + (n + 1) as f32 / (2048.0 * DEPTH_RANGE)],
                    rect: [sl.x, sl.y, sl.w, sl.h],
                    misc: [sl.ox, sl.oy, height, flags],
                });
            }
        }
    };
    if opts.top_first {
        (0..top).rev().for_each(&mut slice);
    } else {
        (0..top).for_each(&mut slice);
    }

    // ground shadow: the footprint slice, drawn flat and below everything
    let sl = body.slices[(def.shadow_slice as usize).min(body.slices.len() - 1)];
    if sl.w > 0 {
        out.push(Instance {
            anchor: o.pos,
            part: [0.0, 0.0],
            rot: [c, s, c, s],
            ltd: [3.0 + round(o.alt * SHADOW_SLOPE), t, 0.5 / DEPTH_RANGE],
            rect: [sl.x, sl.y, sl.w, sl.h],
            misc: [sl.ox, sl.oy, 0, flags | FLAG_SHADOW],
        });
    }
}

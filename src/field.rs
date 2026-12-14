//! The field: the scene the game is played in. A wide windy meadow at dusk with a path that swings north through
//! a torii to a small shrine in a fenced yard, grass and pampas in drifts, maples that drop petals, pines and rocks.
//!
//! Everything is placed by rule from a seed. The ground itself is painted by the light shader (`meadow_at`); the
//! `Meadow` in the scene has the same shapes, so grass is planted where the shader paints grass and nothing grows
//! on the path.

use crate::assets::Assets;
use crate::collide::{Collider, Shape};
use crate::effects::{Burst, Effects, Emitter};
use crate::scene::{vnoise, Meadow, Motion, Object, Rng, Scene, Wind};
use std::f32::consts::PI;

/// Where the field's cast starts, and the solid shapes no object's own `solid` gives.
pub struct Stage {
    pub player: [f32; 2],
    pub bandits: Vec<[f32; 2]>,
    /// The torii's two posts and the edges of the world.
    pub extra: Vec<Collider>,
    /// A walk for `game::Auto`, which plays the scene off-screen: through the grass, back to the path, through the
    /// torii and up to the shrine.
    pub route: Vec<[f32; 2]>,
}

const WORLD: f32 = 2400.0;
/// Px between grass tufts where they stand thickest.
const TUFT: f32 = 8.0;
/// `Meadow::bare` above this is painted as bare earth by the shader.
const BARE: f32 = 0.63;

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Where the grass stands thick, 0..1: it comes in drifts.
fn drift_at(at: [f32; 2]) -> f32 {
    vnoise([at[0] + 777.0, at[1] + 131.0], 130.0) * 0.7 + vnoise([at[0] + 39.0, at[1] + 555.0], 37.0) * 0.3
}

fn smooth(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Scene {
    /// The field. Needs the field objects of art/field-objects.html (grass, pampas, maple, pine, rock, lantern,
    /// torii, shrine, fence, banner); petals fall if there is a sprite sheet called petal.
    pub fn field(assets: &Assets, seed: u64) -> Result<(Scene, Stage), String> {
        let find = |id: &str| assets.def(id).ok_or_else(|| format!("the field needs an object called {id}: run tools/export.js with art/field-objects.html"));
        let (grass, pampas, maple, pine, rock) = (find("grass")?, find("pampas")?, find("maple")?, find("pine")?, find("rock")?);
        let (lantern, torii, shrine, fence, banner) = (find("lantern")?, find("torii")?, find("shrine")?, find("fence")?, find("banner")?);
        let mut rng = Rng(seed.max(1));
        let world = [WORLD, WORLD];
        let meadow = Meadow { yard: [1200.0, 760.0], yard_r: 160.0, swing: 150.0, swing_len: 1250.0, half: 13.0 };
        let yard = meadow.yard;
        let mut objects: Vec<Object> = Vec::new();
        let thing = |def: usize, paint: usize, pos: [f32; 2], turn: f32, scale: f32| Object {
            def,
            paint: paint % assets.defs[def].paints.len(),
            pos,
            turn,
            alt: 0.0,
            phase: 0.0,
            motion: Motion::Still,
            sway: None,
            flash: 0.0,
            solid: None,
            scale,
        };

        // The shrine and what stands round it. The characters are 30 px tall, the buildings were drawn small, so
        // the big things are drawn at twice their size and the furniture at one and a half.
        objects.push(thing(shrine, 0, [yard[0], yard[1] - 84.0], 0.0, 2.0));
        let gate = [yard[0], yard[1] + meadow.yard_r + 120.0];
        objects.push(thing(torii, 0, gate, 0.0, 2.0));
        for (dx, dy) in [(-52.0, -30.0), (52.0, -30.0), (-50.0, 120.0), (50.0, 120.0)] {
            objects.push(thing(lantern, 0, [yard[0] + dx, yard[1] + dy], 0.0, 1.5));
        }
        for dx in [-34.0, 34.0] {
            objects.push(thing(lantern, 1, [gate[0] + dx, gate[1] + 70.0], 0.0, 1.5));
        }
        for (dx, dy, paint) in [(-62.0, 8.0, 0), (62.0, 8.0, 0), (-84.0, -96.0, 1), (84.0, -96.0, 1)] {
            let at = if paint == 0 { [gate[0] + dx, gate[1] + dy] } else { [yard[0] + dx, yard[1] + dy] };
            objects.push(Object { sway: Some(0.3), ..thing(banner, paint, at, 0.0, 1.5) });
        }
        // a fence round the yard, open to the south where the path comes in
        let (ring, long) = (meadow.yard_r + 9.0, 32.0 * 1.5);
        let sections = ((2.0 * PI - 0.9) * ring / long).floor() as usize;
        for k in 0..sections {
            // angles measured from south (+y), going round by the west
            let a = 0.45 + (k as f32 + 0.5) * (2.0 * PI - 0.9) / sections as f32;
            let at = [yard[0] - a.sin() * ring, yard[1] + a.cos() * ring];
            objects.push(thing(fence, 0, at, (-a.sin()).atan2(-a.cos()), 1.5));
        }

        // Trees: a maple grove behind the shrine, then maples and pines over the field, none nearer the path than
        // their crowns reach. Their trunks are solid; their crowns sway only a little.
        let mut trees: Vec<[f32; 2]> = Vec::new();
        let mut maples: Vec<(usize, f32)> = Vec::new();
        let plant = |objects: &mut Vec<Object>, rng: &mut Rng, def: usize, paint: usize, at: [f32; 2]| {
            let scale = 1.7 + rng.f() * 0.6;
            objects.push(Object { sway: Some(0.07 + rng.f() * 0.04), ..thing(def, paint, at, rng.f() * 2.0 * PI, scale) });
        };
        for k in 0..7 {
            let a = PI * (0.46 + k as f32 * 0.18) + rng.f() * 0.1;
            let at = [yard[0] - a.sin() * (ring + 52.0 + rng.f() * 30.0), yard[1] + a.cos() * (ring + 52.0 + rng.f() * 30.0)];
            trees.push(at);
            maples.push((objects.len(), 0.0));
            plant(&mut objects, &mut rng, maple, if k % 3 == 1 { 1 } else { 0 }, at);
        }
        let mut tries = 0;
        while trees.len() < 64 && tries < 4000 {
            tries += 1;
            let at = [60.0 + rng.f() * (WORLD - 120.0), 60.0 + rng.f() * (WORLD - 120.0)];
            // trees keep to their own kind: maples where one noise runs high, pines where it runs low
            let kind = vnoise(at, 420.0);
            if meadow.off_path(at) < 60.0 || dist(at, gate) < 150.0 || trees.iter().any(|&t| dist(t, at) < 84.0) || (kind > 0.42 && kind < 0.52) {
                continue;
            }
            trees.push(at);
            if kind >= 0.52 {
                maples.push((objects.len(), 0.0));
                let paint = [0, 0, 1, 0, 1, 2][rng.below(6)];
                plant(&mut objects, &mut rng, maple, paint, at);
            } else {
                let paint = [0, 0, 1][rng.below(3)];
                plant(&mut objects, &mut rng, pine, paint, at);
            }
        }
        for m in &mut maples {
            m.1 = objects[m.0].scale;
        }

        // rocks, most of them where the ground is bare, a few big ones
        let mut rocks = 0;
        tries = 0;
        while rocks < 70 && tries < 4000 {
            tries += 1;
            let at = [30.0 + rng.f() * (WORLD - 60.0), 30.0 + rng.f() * (WORLD - 60.0)];
            if meadow.off_path(at) < 16.0 || trees.iter().any(|&t| dist(t, at) < 20.0) || (Meadow::bare(at) < BARE - 0.04 && rng.f() < 0.75) {
                continue;
            }
            rocks += 1;
            let scale = if rng.f() < 0.2 { 1.8 + rng.f() * 0.7 } else { 0.9 + rng.f() * 0.6 };
            objects.push(thing(rock, [0, 0, 1, 2][rng.below(4)], at, rng.f() * 2.0 * PI, scale));
        }

        // Pampas in clumps, some of them beside the path.
        let mut clumps = 0;
        tries = 0;
        while clumps < 70 && tries < 4000 {
            tries += 1;
            let mut at = [40.0 + rng.f() * (WORLD - 80.0), 40.0 + rng.f() * (WORLD - 80.0)];
            if clumps % 4 == 0 && at[1] > yard[1] + 200.0 {
                at[0] = meadow.path_x(at[1]) + (28.0 + rng.f() * 22.0) * if rng.f() < 0.5 { -1.0 } else { 1.0 };
            }
            if meadow.off_path(at) < 22.0 || Meadow::bare(at) > BARE - 0.02 {
                continue;
            }
            clumps += 1;
            let paint = [0, 0, 0, 1, 2][rng.below(5)];
            for _ in 0..4 + rng.below(7) {
                let (a, r) = (rng.f() * 2.0 * PI, rng.f().sqrt() * 17.0);
                let p = [at[0] + a.cos() * r, at[1] + a.sin() * r];
                if meadow.off_path(p) > 8.0 {
                    objects.push(Object { sway: Some(0.6), ..thing(pampas, paint, p, rng.f() * 2.0 * PI, 1.25 + rng.f() * 0.55) });
                }
            }
        }

        // Grass: a grid of places, each planted or not. Thick in drifts, thin between them, none where the shader
        // paints bare earth, the path or the yard; taller in the middle of a drift; gold and blue-green in drifts
        // of their own.
        let n = (WORLD / TUFT) as usize;
        for j in 0..n {
            for i in 0..n {
                let at = [(i as f32 + 0.1 + rng.f() * 0.8) * TUFT, (j as f32 + 0.1 + rng.f() * 0.8) * TUFT];
                let (luck, pick, turn, size) = (rng.f(), rng.f(), rng.f(), rng.f());
                let bare = Meadow::bare(at);
                let off = meadow.off_path(at);
                if off < 5.0 + luck * 5.0 || bare > BARE - 0.025 + luck * 0.03 {
                    continue;
                }
                let drift = drift_at(at);
                // thinner toward bare ground, and trampled a little beside the path
                let thick = (0.06 + 0.86 * smooth(0.36, 0.60, drift)) * smooth(BARE, BARE - 0.10, bare) * (0.55 + 0.45 * smooth(5.0, 30.0, off));
                if luck > thick {
                    continue;
                }
                let tone = vnoise([at[0] + 1234.0, at[1] + 4321.0], 230.0) + (pick - 0.5) * 0.22 + if size > 0.9 { (turn - 0.5) * 0.9 } else { 0.0 };
                let paint = if tone > 0.63 { 1 } else if tone < 0.27 { 2 } else { 0 };
                let scale = 0.9 + 0.75 * smooth(0.40, 0.72, drift) * (0.5 + size * 0.5) + size * 0.15;
                objects.push(thing(grass, paint, at, turn * 2.0 * PI, scale));
            }
        }

        let mut scene = Scene::new(objects, world, None, Effects::new(&assets.sprites));
        scene.wind = Wind { dir: [1.0, 0.3], strength: 0.55, gust_len: 340.0, gust_speed: 130.0 };

        // petals come off every red and amber maple and drift downwind as they fall
        if let Some(petal) = assets.sprites.sheet("petal") {
            for &(index, scale) in &maples {
                let o = &scene.objects[index];
                let tint = match o.paint {
                    0 => [255, 255, 255, 255],
                    1 => [255, 196, 96, 255],
                    _ => continue,
                };
                let shape = Burst {
                    dir: scene.wind.dir,
                    cone: 0.5,
                    speed: [26.0, 60.0],
                    up: [-6.0, 10.0],
                    gravity: 9.0,
                    drag: 0.5,
                    life: [4.0, 6.5],
                    size: [1.0, 1.0],
                    scatter: 15.0 * scale,
                    fade: 0.2,
                    tint,
                    ..scene.effects.preset(petal)
                };
                scene.effects.emitters.push(Emitter { kind: petal, pos: o.pos, height: 27.0 * scale, rate: 2.2, left: f32::INFINITY, shape, owed: 0.0 });
            }
        }

        // the torii's posts (a box round the whole gate would close it), and the edges of the world
        let post = |dx: f32| Collider { pos: [gate[0] + dx, gate[1]], shape: Shape::Circle { r: 5.0 }, z: [0.0, 80.0], tag: usize::MAX };
        let wall = |x: f32, y: f32, hx: f32, hy: f32| Collider { pos: [x, y], shape: Shape::Box { half: [hx, hy], rot: [1.0, 0.0] }, z: [0.0, 1000.0], tag: usize::MAX };
        let (h, edge) = (WORLD * 0.5, 24.0);
        let extra = vec![post(-28.0), post(28.0), wall(h, -edge, h + 2.0 * edge, 2.0 * edge), wall(h, WORLD + edge, h + 2.0 * edge, 2.0 * edge), wall(-edge, h, 2.0 * edge, h), wall(WORLD + edge, h, 2.0 * edge, h)];

        let on_path = |y: f32| [meadow.path_x(y), y];
        let player = on_path(1560.0);
        let bandits = vec![[yard[0] - 70.0, yard[1] + 70.0], [yard[0] + 76.0, yard[1] + 40.0], [yard[0] + 8.0, yard[1] - 10.0], [gate[0] + 44.0, gate[1] + 130.0]];
        // the stand-in player's walk starts with the thickest grass near by, so its wading can be looked at
        let mut deep = ([player[0] + 110.0, player[1] - 60.0], 0.0);
        for j in 0..12 {
            for i in 0..24 {
                let at = [player[0] - 230.0 + i as f32 * 20.0, player[1] - 230.0 + j as f32 * 20.0];
                // the middle of a drift: thick here and all round
                let thick = [[0.0, 0.0], [24.0, 0.0], [-24.0, 0.0], [0.0, 24.0], [0.0, -24.0]]
                    .iter()
                    .map(|d| [at[0] + d[0], at[1] + d[1]])
                    .map(|p| if meadow.off_path(p) > 30.0 && Meadow::bare(p) < BARE - 0.1 { drift_at(p) } else { 0.0 })
                    .fold(1.0, f32::min);
                if thick > deep.1 && !trees.iter().any(|&t| dist(t, at) < 110.0) {
                    deep = (at, thick);
                }
            }
        }
        let route = vec![
            deep.0,
            [deep.0[0] + 30.0, deep.0[1] - 40.0],
            on_path(1280.0),
            on_path(1160.0),
            on_path(gate[1] + 150.0),
            [gate[0], gate[1] + 30.0],
            [gate[0], gate[1] - 40.0],
            [yard[0], yard[1] + 60.0],
            [yard[0], yard[1] - 20.0],
        ];
        scene.focus = player;
        scene.meadow = Some(meadow);
        scene.update(0.0);
        Ok((scene, Stage { player, bandits, extra, route }))
    }
}

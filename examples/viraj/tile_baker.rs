// Offline stage art. Bake an independent sprite sheet for each point-to-point route.
use crate::{physics::*, track::*, *};
use snowdrop::{app, scene::Camera};
#[test]
#[ignore]
fn bake_tiles() {
    let a = assets::load(&art(), None).unwrap();
    let game = Game::new(&a);

    let mut cam = Camera {
        center: [0.; 2],
        view: [640., 360.],
        angle: world::ANGLE,
        squash: app::tilted(35.264).0,
        shake: [0.; 2],
    };
    let (adapter, device, queue) = pollster::block_on(render::open_gpu(&gpu(), None)).unwrap();
    let mut r = Renderer::with_lighting(
        &adapter,
        device,
        queue,
        &a,
        None,
        (640, 360),
        include_str!("tiles.wgsl"),
    )
    .unwrap();
    let mut g = app::globals(&a, &game.scene, &cam, false, false);
    g.ground[0] = 1.;
    g.ground[1] = 1.;
    r.draw(&g, &[], &[], &[], None);
    sprite_baker::export("paddock", 640, 360, &r.read_picture());
    const L: usize = 160;
    cam.view = [L as f32; 2];
    r.resize((L as u32, L as u32));
    let mut routes: Vec<Vec<(i32, i32)>> = vec![];
    if std::env::var_os("VIRAJ_APPEND_ROUTES").is_some() {
        routes = serde_json::from_slice(&std::fs::read(art().join("tiles.json")).unwrap()).unwrap();
    }
    for stage in ROUTES {
        let road = Road::stage(stage);
        if road.route < routes.len() {
            continue;
        }
        let mut path = road.points.clone();
        for i in 1..=11 {
            let d = i as f32 * 4.;
            path.insert(0, (road.at(-d).p, -d));
            path.push((road.at(road.length + d).p, road.length + d));
        }
        let mut tiles = vec![];
        for y in -28..28 {
            for x in -12..75 {
                let c = V((x * 800 + 400) as f32, (y * 800 + 400) as f32);
                if !path.iter().any(|(p, _)| {
                    let q = p.rot(cam.angle) * PX - c;
                    q.0.abs() < 1580. && (p.rot(cam.angle).1 * PX * cam.squash - c.1).abs() < 1230.
                }) {
                    continue;
                }
                let p = V(c.0, c.1 / cam.squash).rot(-cam.angle) * (1. / PX);
                cam.center = p.px();
                let mut g = app::globals(&a, &game.scene, &cam, false, false);
                g.ground = [0., 0., road.length, 0.];
                let mut n = 0;
                for pair in path.windows(2) {
                    let [(u, s), (v, t)] = [pair[0], pair[1]];
                    if (u - p).len() > 43. {
                        continue;
                    }
                    assert!(n < 120, "too many segments for road tile");
                    g.blink[n] = [u.0, u.1, v.0 - u.0, v.1 - u.1];
                    g.blink[n + 1] = [s, t - s, 0., 0.];
                    n += 2;
                }
                g.ground[1] = n as f32;
                // Only pass crests near this tile, even on a long stage.
                let mut slots = g.blink[120..124].iter_mut();
                for &(s, half, height) in &road.crests {
                    if (road.at(s).p - p).len() < 43. + half {
                        *slots.next().expect("too many jumps near one tile") =
                            [s, half, height, 0.];
                    }
                }
                for v in slots {
                    *v = [-100., 1., 0., 0.];
                }
                g.blink[124][3] = PX;
                g.blink[125] = road.bumps;
                g.blink[126][0] = road.route as f32;
                r.draw(&g, &[], &[], &[], None);
                tiles.push(((x, y), r.read_picture()));
            }
        }
        let rows = tiles.len().div_ceil(25);
        println!("{} tiles, {rows} rows", tiles.len());
        let mut image = vec![0; 25 * rows * L * L * 4];
        for (i, (_, tile)) in tiles.iter().enumerate() {
            for y in 0..L {
                let x = ((i / 25 * L + y) * 25 + i % 25) * L * 4;
                image[x..x + L * 4].copy_from_slice(&tile[y * L * 4..(y + 1) * L * 4]);
            }
        }
        sprite_baker::export(&format!("route{}", road.route), 25 * L, rows * L, &image);
        routes.push(tiles.iter().map(|t| t.0).collect::<Vec<_>>());
    }
    std::fs::write(
        art().join("tiles.json"),
        serde_json::to_string(&routes).unwrap(),
    )
    .unwrap();
}

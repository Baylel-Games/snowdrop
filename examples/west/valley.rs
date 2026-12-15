use super::{BARRIERS, LETTERS};
use snowdrop::assets::{Assets, Solid};
use snowdrop::effects::Effects;
use snowdrop::scene::{Light, Motion, Object, Rng, Scene, Wind};

pub struct Valley {
    pub mail: Vec<usize>,
    pub train: Vec<usize>,
    pub fires: Vec<[f32; 2]>,
    pub wanderers: Vec<(usize, f32)>,
}

struct Painter<'a> {
    assets: &'a Assets,
    scene: Scene,
    rng: Rng,
}

impl Painter<'_> {
    fn place(&mut self, id: &str, x: f32, y: f32, scale: f32) -> usize {
        let n = self.scene.objects.len();
        self.scene.objects.push(Object {
            def: self
                .assets
                .def(id)
                .unwrap_or_else(|| panic!("missing Western stack {id}")),
            pos: [x, y],
            turn: 0.,
            scale,
            motion: Motion::Still,
            phase: self.rng.f() * 4.,
            alt: 0.,
            paint: 0,
            flash: 0.,
            sway: None,
            solid: match id {
                "saloon" => Some(Solid::Box([83., 38.])),
                "telegraph" => Some(Solid::Box([58., 38.])),
                "chapel" => Some(Solid::Box([53., 38.])),
                "depot" => Some(Solid::Box([94., 42.])),
                "wagon" => Some(Solid::Box([43., 19.])),
                "water_tower" => Some(Solid::Round(29.)),
                "windmill" => Some(Solid::Round(16.)),
                "fence" => Some(Solid::Box([30., 4.])),
                "snag" | "fire" | "barrel" => Some(Solid::Round(9.)),
                "pole" | "cactus" | "lantern" | "cross" => Some(Solid::Round(5.)),
                _ => None,
            },
        });
        n
    }
    fn light(&mut self, x: f32, y: f32, radius: f32, strength: f32) {
        self.scene.lights.push(Light {
            pos: [x, y],
            radius,
            strength,
            colour: [1., 0.51, 0.14],
        });
    }
    fn lamp(&mut self, x: f32, y: f32) {
        self.place("lantern", x, y, 1.);
        self.light(x + 8., y, 84., 0.84);
    }
    fn fence(&mut self, x: f32, y: f32, n: usize) {
        for k in 0..n {
            self.place("fence", x + 60. * k as f32, y, 1.);
        }
    }
    fn line(&mut self, x: f32, y: f32, n: usize) {
        for i in 0..n {
            let at = x + i as f32 * 235.;
            self.place("pole", at, y, 1.);
            if i + 1 < n {
                self.place("wire", at + 98., y, 1.);
            }
        }
    }
}

pub fn build(assets: &Assets) -> (Scene, Valley) {
    let mut p = Painter {
        assets,
        rng: Rng(4127),
        scene: Scene::new(vec![], [9000., 1800.], None, Effects::new(&assets.sprites)),
    };
    p.scene.wind = Wind {
        dir: [-1., 0.22],
        strength: 0.68,
        gust_len: 218.,
        gust_speed: 110.,
    };
    let mut v = Valley {
        mail: vec![],
        train: vec![],
        fires: vec![],
        wanderers: vec![],
    };
    // Stagecoach stop, post office and stockyards.
    p.place("windmill", 304., 762., 0.78);
    p.fence(209., 826., 3);
    p.fence(567., 832., 2);
    p.place("saloon", 747., 790., 1.);
    p.place("barrel", 675., 845., 1.);
    p.place("barrel", 692., 853., 0.82);
    p.place("barrel", 829., 842., 1.);
    p.place("wagon", 908., 809., 1.);
    p.place("telegraph", 1078., 793., 1.);
    p.place("water_tower", 1233., 743., 0.84);
    p.fence(1250., 846., 5);
    p.line(981., 735., 4);
    p.place("snag", 175., 841., 1.16);
    p.place("cactus", 399., 848., 0.83);
    p.place("cactus", 246., 1330., 1.34);
    p.place("yucca", 738., 1270., 1.36);
    p.place("rock", 755., 1292., 1.7);
    p.place("snag", 847., 1378., 1.);
    p.place("lantern", 359., 858., 1.);
    p.light(367., 858., 82., 0.87);
    p.light(747., 864., 112., 0.95);
    p.light(1100., 861., 110., 1.);
    p.lamp(633., 864.);
    p.lamp(1169., 859.);
    p.lamp(1420., 863.);
    p.place("local", 715., 852., 1.);
    p.place("local", 1132., 847., 1.);
    // The shallow salt flats, a wrecked mail camp and a forest of dead cottonwood.
    for (x, y, k) in [
        (1650., 725., 0.75),
        (1800., 820., 1.),
        (1880., 767., 0.58),
        (2220., 736., 0.8),
        (2370., 756., 0.65),
        (2440., 1265., 1.),
        (2560., 830., 1.3),
        (2854., 797., 1.2),
        (3142., 769., 0.82),
        (3447., 786., 1.),
        (3504., 750., 0.7),
        (3830., 762., 1.22),
        (4236., 810., 0.71),
        (4626., 808., 1.04),
        (4910., 771., 1.18),
        (5370., 756., 0.68),
        (5622., 785., 0.95),
        (5976., 765., 0.86),
        (6900., 813., 1.22),
    ] {
        p.place("snag", x, y, k);
    }
    p.place("wagon", 3000., 815., 1.);
    p.place("barrel", 2920., 869., 1.);
    p.place("local", 3062., 866., 0.99);
    p.fence(3205., 792., 4);
    p.place("windmill", 3594., 758., 0.8);
    p.place("water_tower", 3900., 805., 0.66);
    p.place("wagon", 4160., 798., 0.85);
    p.fence(4350., 841., 3);
    // Bell Hill. Graves, the yard and a short run of wire.
    p.place("chapel", 4800., 798., 1.);
    p.fence(4642., 843., 2);
    p.fence(4910., 849., 4);
    for j in 0..12 {
        let x = 4912. + (j % 6) as f32 * 38. + (j / 6) as f32 * 16.;
        p.place("cross", x, 809. - (j / 6) as f32 * 53., 0.77);
    }
    p.lamp(4716., 858.);
    p.lamp(4878., 859.);
    p.light(4800., 843., 98., 0.9);
    p.place("local", 4766., 849., 1.);
    p.line(5210., 714., 3);
    p.line(6260., 713., 5);
    p.place("windmill", 6160., 744., 1.);
    p.place("wagon", 6410., 812., 1.);
    p.fence(6510., 847., 5);
    p.place("water_tower", 6920., 763., 0.95);
    p.lamp(6838., 848.);
    // The last platform. The locomotive arrives from the left after the signal.
    for i in 0..22 {
        p.place("track", 6530. + 96. * i as f32, 745., 1.);
    }
    p.place("depot", 7529., 812., 1.);
    p.place("barrel", 7431., 865., 1.);
    p.place("barrel", 7445., 870., 0.82);
    p.place("local", 7536., 876., 1.);
    p.lamp(7380., 865.);
    p.lamp(7659., 865.);
    p.light(7500., 854., 106., 1.);
    p.fence(7704., 840., 6);
    for id in [
        "engine", "tender", "carriage", "carriage", "carriage", "carriage",
    ] {
        let i = p.place(id, -2000., 745., 1.);
        p.scene.objects[i].motion = Motion::Free;
        p.scene.objects[i].alt = 4.;
        v.train.push(i);
    }
    // Campfires and faces along the road.
    for (x, y) in [
        (556., 851.),
        (2055., 864.),
        (3095., 871.),
        (4092., 856.),
        (5748., 862.),
        (6360., 866.),
        (7190., 844.),
    ] {
        p.place("fire", x, y, 1.);
        p.light(x, y, 126., 1.);
        v.fires.push([x, y]);
    }
    for (x, y) in [
        (862., 884.),
        (1192., 885.),
        (2977., 887.),
        (4205., 872.),
        (4944., 886.),
        (6322., 888.),
        (7412., 890.),
    ] {
        let i = p.place("local", x, y, 0.94);
        p.scene.objects[i].motion = Motion::Free;
        v.wanderers.push((i, x));
    }
    for &(x, y) in &BARRIERS {
        p.place("rock", x, y, 0.82);
        p.place("grass", x - 18., y + 8., 1.);
        p.place("grass", x + 16., y - 6., 0.84);
    }
    for &(x, y) in &LETTERS {
        let i = p.place("mail", x, y, 1.);
        p.scene.objects[i].motion = Motion::Free;
        v.mail.push(i);
    }

    // Scatter in clumps, leaving openings around buildings and across the salt flats.
    for _ in 0..630 {
        let x = p.rng.f() * 8250.;
        let front = p.rng.f() < 0.56;
        let y = if front {
            1180. + p.rng.f() * 335.
        } else {
            696. + p.rng.f() * 170.
        };
        let count = p.rng.below(7) + 3;
        let flats = (1640.0..2480.).contains(&x) || (5300.0..6240.).contains(&x);
        if !front
            && (flats || (650.0..1260.).contains(&x) || (4670.0..5110.).contains(&x) || x > 6800.)
        {
            continue;
        }
        for k in 0..count {
            let ox = x + p.rng.f() * 75. - 37.;
            let oy = y + p.rng.f() * 32. - 16.;
            let mut size = 0.48 + p.rng.f() * 0.66;
            if front {
                size *= 1.23;
            }
            let mut id = match p.rng.below(12) {
                0..=1 => "sage",
                2 => "yucca",
                3 if k == 0 => "rock",
                _ => "grass",
            };
            let mut angle = p.rng.f() * 1.8;
            if k == 0 && p.rng.f() < 0.28 && (x > 1370. || x < 148.) {
                id = if p.rng.f() < 0.54 && (!front || oy > 1345.) {
                    "cactus"
                } else {
                    "rock"
                };
                angle = 0.;
                if oy > 1360. {
                    size *= 1.38;
                }
            }
            if (oy - 1000.).abs() < 226. && front {
                size *= 0.56;
            }
            if id == "yucca" {
                angle *= 0.11;
            }
            let i = p.place(id, ox, oy, size);
            p.scene.objects[i].turn = angle;
        }
    }
    for i in 0..190 {
        let x = i as f32 * 44.;
        let y = if p.rng.below(2) == 0 {
            875. + p.rng.f() * 26.
        } else {
            1115. + p.rng.f() * 25.
        };
        for j in 0..3 {
            let s = 0.28 + p.rng.f() * 0.39;
            p.place("grass", x + j as f32 * 8., y, s);
        }
    }
    // Distinct skyline silhouettes between settlements.
    for (x, y, scale) in [
        (1479., 785., 1.27),
        (1568., 718., 0.72),
        (2680., 792., 1.35),
        (2747., 794., 0.89),
        (3287., 835., 1.1),
        (3762., 806., 0.86),
        (4459., 765., 1.6),
        (5214., 840., 0.92),
        (6310., 773., 1.4),
        (6679., 785., 1.),
        (7782., 835., 0.92),
    ] {
        p.place("cactus", x, y, scale);
    }
    (p.scene, v)
}

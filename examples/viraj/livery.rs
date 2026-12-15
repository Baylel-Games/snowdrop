//! Shared, offline livery plates. The same type and team colours are
//! stamped in portrait pixels and sampled in the rotating car's local space.
use crate::physics::CARS;
use std::sync::OnceLock;

const INK: u32 = 0x14182b;
const PAPER: u32 = 0xfffaeb;
const GOLD: u32 = 0xffcd39;
const RED: u32 = 0xe32432;
const BLUE: u32 = 0x1e4097;
const GREEN: u32 = 0x006147;

// Sponsor, backing, lettering, accent.
const TEAMS: [(&str, u32, u32, u32); CARS.len()] = [
    ("VERDO", GREEN, PAPER, RED),
    ("KAYRO", PAPER, INK, RED),
    ("ZENTO", GOLD, INK, PAPER),
    ("VEXOL", PAPER, RED, GREEN),
    ("ARVEN", INK, PAPER, GOLD),
    ("NIVRA", INK, PAPER, RED),
    ("NIVRA", INK, PAPER, RED),
    ("RYKON", GOLD, INK, RED),
    ("VOLTI", BLUE, PAPER, GOLD),
    ("NIVRA", INK, PAPER, RED),
    ("KLYRO", BLUE, PAPER, 0x24b7ee),
    ("TEKRA", INK, PAPER, 0x33c6fd),
    ("KAYRO", INK, PAPER, RED),
    ("RYKON", 0xff5d19, INK, PAPER),
    ("KLYRO", 0x3e1a79, PAPER, 0xfa2e9b),
    ("VERDO", GREEN, PAPER, 0xabfa14),
    ("VEXOL", INK, PAPER, RED),
    ("ARVEN", BLUE, PAPER, RED),
    ("KAYRO", PAPER, INK, RED),
    ("ZENTO", GOLD, INK, BLUE),
    ("KLYRO", GREEN, PAPER, BLUE),
    ("RYKON", BLUE, PAPER, RED),
    ("VEXOL", RED, PAPER, INK),
    ("VERDO", GREEN, PAPER, INK),
    ("TEKRA", INK, PAPER, RED),
    ("ARVEN", BLUE, PAPER, GOLD),
];
#[derive(Clone, Copy)]
pub enum Mark {
    Make,
    Sponsor,
    Badge,
    Tyre,
    Oil,
    Energy,
}
use Mark::*;

// Race entry numbers match the original hand-painted doors.
const ENTRIES: [&str; 26] = [
    "14", "1", "3", "1", "176", "1", "1", "5", "3", "6", "4", "5", "1", "8", "4", "2", "6", "7",
    "9", "5", "3", "1", "7", "6", "12", "186",
];
pub fn entry(id: usize, u: f32, v: f32) -> Option<u32> {
    if u.abs() >= 0.5 || v.abs() >= 0.5 {
        return None;
    }
    if u.abs() > 0.465 || v.abs() > 0.45 {
        return Some(INK);
    }
    if v < -0.34 {
        return Some(GOLD);
    }
    // 3 x 5 racing numerals with one column of clear space.
    let digits = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 2, 2, 2],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];
    let number = ENTRIES[id].as_bytes();
    let w = number.len() * 4 - 1;
    let x = (u + 0.013 * v) * [0., 5.6, 9.3, 13.3][number.len()] + w as f32 * 0.5;
    let y = (v + 0.294) * 7.5;
    let k = x as usize;
    if x >= 0.
        && k < w
        && k % 4 < 3
        && (0.0..5.).contains(&y)
        && digits[(number[k / 4] - b'0') as usize][y as usize] & (4 >> (k % 4)) != 0
    {
        Some(INK)
    } else {
        Some(PAPER)
    }
}

fn shade(rgb: u32, amount: f32) -> u32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    u32::from_be_bytes([0, r, g, b].map(|v| (v as f32 * amount) as u8))
}
// Separate tyre, lubricant and drink contracts for each team.
const CONTRACTS: [[usize; 3]; 26] = [
    [1, 2, 3],
    [2, 1, 1],
    [0, 2, 0],
    [1, 0, 3],
    [3, 1, 2],
    [0, 0, 2],
    [3, 0, 2],
    [0, 3, 1],
    [2, 1, 3],
    [1, 0, 2],
    [3, 2, 2],
    [2, 3, 1],
    [1, 0, 1],
    [2, 1, 3],
    [3, 3, 0],
    [1, 2, 0],
    [0, 0, 1],
    [3, 1, 2],
    [1, 0, 1],
    [0, 2, 3],
    [2, 1, 0],
    [3, 3, 2],
    [1, 0, 1],
    [0, 2, 0],
    [2, 3, 2],
    [3, 1, 3],
];
// Normalized plate coordinates, with the origin at its centre.
pub fn plate(id: usize, kind: Mark, mut u: f32, v: f32) -> Option<u32> {
    if v.abs() >= 0.5 || u.abs() >= 0.61 {
        return None;
    }
    let (sponsor, back, ink, accent) = TEAMS[id];
    let make = CARS[id].make;
    let [tire, oil, energy] = CONTRACTS[id];
    let (word, bg, fg) = match kind {
        Make => (make, INK, PAPER),
        Sponsor => (sponsor, back, ink),
        Badge => (&make[..1], INK, PAPER),
        Tyre => [
            ("RUVEX", GOLD, INK),
            ("GRYX", INK, PAPER),
            ("TYRQ", 0xffedcc, 0xa51229),
            ("KORD", 0x1842a4, PAPER),
        ][tire],
        Oil => [
            ("AXOIL", 0xc7192b, PAPER),
            ("ORVY", 0x13245a, 0xffd249),
            ("ZYNQ", 0x045847, PAPER),
            ("LUBR", PAPER, 0x9b192a),
        ][oil],
        Energy => [
            ("VYLT", 0x191437, 0xb6fc39),
            ("ZAVK", 0x331627, 0xffd257),
            ("NYXO", 0x102357, PAPER),
            ("KYZU", 0xfbda66, 0x202335),
        ][energy],
    };
    let badge = matches!(kind, Badge);
    if !badge {
        u += v * if matches!(kind, Energy) { 0.064 } else { 0.024 };
    }
    if u.abs() > 0.5 || (badge && u.abs() + v.abs() > 0.81) {
        return None;
    }
    if badge && (u.abs() > 0.41 || v.abs() > 0.41) {
        return Some(accent);
    }
    // Round the oil can, clip corners of the power logo and border pale plates.
    if matches!(kind, Oil) && (u.abs() + v.abs() * 0.17 > 0.54) {
        return None;
    }
    if matches!(kind, Energy) && (u.abs() + v.abs() * 0.22 > 0.554) {
        return None;
    }
    if matches!(kind, Tyre | Oil | Energy) && (u.abs() > 0.484 || v.abs() > 0.438) {
        return Some(if bg == PAPER || bg == GOLD || bg == 0xfbda66 {
            shade(bg, 0.54)
        } else {
            shade(bg, 0.68)
        });
    }
    if u < -0.35 {
        let x = (u + 0.425) * 6.7;
        match kind {
            Tyre => {
                return Some(
                    if (x + v.abs() * 0.72).abs() < 0.17 || (x + v.abs() * 0.72 - 0.44).abs() < 0.11
                    {
                        fg
                    } else {
                        bg
                    },
                )
            }
            Oil => {
                return Some(if x.abs() < 0.27 + v * 0.46 && x.hypot(v - 0.09) < 0.31 {
                    fg
                } else {
                    bg
                })
            }
            Energy => {
                return Some(
                    if (x + v * 0.82 - if v > 0. { 0.1 } else { -0.1 }).abs() < 0.185 {
                        [0xff3775, 0xff4924, 0x4fe6ff, 0xe03024][energy]
                    } else {
                        bg
                    },
                )
            }
            _ => {}
        }
    }
    if !badge && u < -0.37 {
        return Some(if u < -0.45 || (-0.422..-0.39).contains(&u) {
            accent
        } else {
            bg
        });
    }
    let w = (word.len() * 6 - 1) as f32;
    let x = if badge {
        (u + 0.32) / 0.64
    } else {
        (u + 0.347 + v * 0.034) / 0.79
    };
    let y = (v + 0.335) / 0.67;
    if !(0.0..1.).contains(&x) || !(0.0..1.).contains(&y) {
        return Some(bg);
    }
    static FONT: OnceLock<Vec<u8>> = OnceLock::new();
    let font = FONT.get_or_init(snowdrop::ui::font_picture);
    let lit = |col: f32, row: f32| {
        let i = col as usize;
        let c = word.as_bytes()[i / 6] as usize;
        font[row as usize * snowdrop::ui::FONT_SIZE.0 as usize + (c - 32) * 6 + i % 6] != 0
    };
    let (col, row) = (x * w, y * 7.);
    let bold = matches!(kind, Energy | Tyre | Oil);
    Some(
        if lit(col, row)
            || lit(col - 0.3, row)
            || (bold && (lit(col, row - 0.31) || lit(col - 0.3, row - 0.31)))
        {
            fg
        } else {
            bg
        },
    )
}

// Each car has its own windscreen, side panel, grille and optional bonnet
// position. Coordinates are in the original portrait sheet's pixel grid.
type Slot = (i32, i32, i32, i32, i32);
const SLOTS: [[Slot; 4]; CARS.len()] = [
    [
        (385, 103, 159, 22, 0),
        (612, 182, 98, 28, -5),
        (205, 268, 22, 21, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (1093, 86, 151, 23, 0),
        (1272, 201, 87, 25, -9),
        (889, 223, 21, 20, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (375, 433, 158, 23, 0),
        (554, 555, 96, 29, -5),
        (192, 561, 21, 19, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (1091, 445, 160, 23, 0),
        (1315, 519, 92, 28, -14),
        (893, 565, 24, 20, 0),
        (918, 529, 95, 21, 0),
    ],
    [
        (385, 778, 148, 21, 0),
        (530, 962, 90, 20, -1),
        (205, 895, 19, 18, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (1096, 780, 150, 22, 0),
        (1261, 932, 102, 30, -5),
        (887, 905, 25, 24, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (374, 112, 146, 21, 0),
        (562, 224, 79, 29, -4),
        (187, 252, 22, 22, 0),
        (220, 204, 101, 22, 0),
    ],
    [
        (1082, 94, 153, 23, 0),
        (1314, 171, 91, 23, -3),
        (909, 213, 24, 23, 0),
        (1322, 80, 87, 21, 0),
    ],
    [
        (372, 440, 157, 24, 0),
        (522, 622, 98, 24, -7),
        (215, 569, 22, 20, 0),
        (222, 538, 99, 21, 0),
    ],
    [
        (1063, 444, 153, 22, 0),
        (1252, 566, 56, 22, -6),
        (915, 574, 22, 21, 0),
        (949, 531, 103, 22, 0),
    ],
    [
        (373, 810, 144, 21, 0),
        (548, 927, 86, 28, -11),
        (201, 925, 23, 20, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (1065, 800, 154, 22, 0),
        (1307, 901, 107, 25, -13),
        (936, 935, 21, 18, 0),
        (926, 996, 154, 27, 0),
    ],
    [
        (347, 99, 178, 23, 0),
        (562, 225, 58, 21, -10),
        (207, 246, 24, 21, 0),
        (207, 304, 89, 26, 0),
    ],
    [
        (1088, 99, 169, 23, 0),
        (1270, 217, 55, 20, -11),
        (901, 249, 21, 19, 0),
        (898, 297, 100, 29, 0),
    ],
    [
        (372, 453, 179, 24, 0),
        (574, 602, 71, 22, -13),
        (196, 623, 25, 22, 0),
        (234, 553, 101, 24, 0),
    ],
    [
        (1072, 453, 179, 24, 0),
        (1287, 594, 78, 25, -11),
        (917, 587, 22, 20, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (344, 812, 175, 24, 0),
        (569, 924, 68, 24, -10),
        (201, 937, 24, 22, 0),
        (199, 991, 105, 24, 0),
    ],
    [
        (1072, 812, 169, 24, 0),
        (1290, 953, 74, 25, -9),
        (914, 958, 24, 23, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (364, 96, 156, 20, 0),
        (563, 191, 76, 23, -12),
        (187, 250, 30, 29, 0),
        (224, 215, 93, 19, 0),
    ],
    [
        (1086, 96, 147, 21, 0),
        (1287, 185, 69, 23, -12),
        (900, 244, 28, 22, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (360, 447, 156, 19, 0),
        (568, 551, 69, 22, -13),
        (189, 595, 26, 21, 0),
        (260, 563, 105, 22, 0),
    ],
    [
        (1084, 451, 158, 20, 0),
        (1299, 553, 75, 22, -13),
        (905, 601, 27, 22, 0),
        (916, 560, 98, 21, 0),
    ],
    [
        (377, 803, 148, 19, 0),
        (584, 898, 65, 22, -14),
        (203, 1004, 29, 25, 0),
        (230, 918, 92, 20, 0),
    ],
    [
        (1079, 805, 147, 20, 0),
        (1295, 892, 70, 23, -15),
        (912, 952, 29, 24, 0),
        (1010, 915, 90, 19, 0),
    ],
    [
        (596, 136, 250, 32, 0),
        (985, 279, 94, 25, -9),
        (0, 0, 0, 0, 0),
        (0, 0, 0, 0, 0),
    ],
    [
        (615, 758, 220, 31, 0),
        (1041, 876, 94, 23, -7),
        (0, 0, 0, 0, 0),
        (358, 936, 139, 32, 0),
    ],
];

// Additional sponsor panels, measured at half-size in each portrait
// master. Keep the door entry readable and the grille and glass clear.
// Tread, oil drop and lightning. A zero reuses the bonnet slot.
const KIT: [[Slot; 3]; 26] = [
    [
        (102, 143, 38, 8, 0),
        (268, 141, 35, 8, -1),
        (113, 93, 42, 10, 0),
    ],
    [
        (445, 144, 42, 10, 0),
        (633, 117, 32, 9, -5),
        (478, 94, 37, 8, 0),
    ],
    [
        (102, 319, 41, 10, 0),
        (274, 293, 33, 10, -2),
        (110, 261, 40, 9, 0),
    ],
    [
        (443, 316, 44, 10, 0),
        (617, 317, 37, 8, -1),
        (0, 0, 0, 0, 0),
    ],
    [
        (103, 468, 40, 9, 0),
        (267, 428, 32, 8, 0),
        (116, 431, 39, 9, 0),
    ],
    [
        (457, 474, 44, 9, 0),
        (629, 483, 34, 8, -2),
        (460, 432, 45, 10, 0),
    ],
    [(96, 146, 41, 8, 0), (281, 128, 33, 9, -1), (0, 0, 0, 0, 0)],
    [
        (661, 40, 43, 10, 0),
        (609, 136, 34, 8, -1),
        (486, 90, 42, 9, 0),
    ],
    [
        (107, 304, 39, 10, 0),
        (288, 290, 22, 8, -2),
        (0, 0, 0, 0, 0),
    ],
    [(455, 314, 42, 9, 0), (624, 300, 27, 9, -4), (0, 0, 0, 0, 0)],
    [
        (96, 489, 36, 8, 0),
        (272, 480, 34, 10, -3),
        (110, 446, 42, 10, 0),
    ],
    [
        (463, 499, 53, 10, 0),
        (608, 495, 34, 8, -2),
        (460, 443, 42, 9, 0),
    ],
    [
        (104, 151, 44, 10, 0),
        (281, 128, 28, 8, -5),
        (103, 105, 42, 10, 0),
    ],
    [
        (456, 112, 38, 8, 0),
        (634, 124, 27, 8, -5),
        (450, 149, 50, 13, 0),
    ],
    [(106, 327, 41, 9, 0), (277, 316, 34, 8, -5), (0, 0, 0, 0, 0)],
    [
        (460, 331, 42, 9, 0),
        (642, 311, 31, 9, -5),
        (463, 282, 41, 9, 0),
    ],
    [
        (98, 510, 43, 9, 0),
        (282, 479, 30, 9, -5),
        (102, 455, 39, 9, 0),
    ],
    [
        (465, 500, 40, 9, 0),
        (643, 492, 31, 9, -3),
        (465, 460, 44, 10, 0),
    ],
    [(95, 155, 40, 8, 0), (280, 111, 30, 9, -5), (0, 0, 0, 0, 0)],
    [
        (455, 154, 39, 9, 0),
        (644, 109, 32, 9, -5),
        (468, 109, 39, 9, 0),
    ],
    [(100, 329, 46, 9, 0), (282, 292, 35, 9, -5), (0, 0, 0, 0, 0)],
    [(454, 325, 42, 9, 0), (648, 292, 33, 9, -6), (0, 0, 0, 0, 0)],
    [
        (110, 507, 49, 10, 0),
        (289, 466, 33, 9, -6),
        (0, 0, 0, 0, 0),
    ],
    [(450, 510, 43, 9, 0), (646, 464, 31, 9, -7), (0, 0, 0, 0, 0)],
    [
        (143, 244, 77, 16, 0),
        (488, 170, 54, 15, -9),
        (173, 149, 73, 16, -1),
    ],
    [
        (132, 539, 69, 16, 1),
        (430, 541, 60, 14, -5),
        (0, 0, 0, 0, 0),
    ],
];

#[test]
#[ignore = "regenerate garage livery sprites"]
fn bake_portraits() {
    // At thumbnail size, nearest sampling of the full 724 px portrait loses
    // strokes and wheel spokes. Bake a separate, alpha-weighted 1:1 atlas.
    const W: usize = 174;
    const H: usize = 87;
    let mut cards = vec![0u8; W * H * 26 * 4];
    for (page, name) in ["classics", "groupb", "modern", "millennium", "legends"]
        .iter()
        .enumerate()
    {
        let source = crate::art()
            .parent()
            .unwrap()
            .join(format!("design/paint/{name}.png"));
        let (mut pixels, w, h) = snowdrop::assets::read_png(&source).unwrap();
        assert_eq!(
            (w, h),
            if page == 4 {
                (1254, 1254)
            } else {
                (1448, 1086)
            }
        );
        for id in page * 6..(page * 6 + 6).min(CARS.len()) {
            let [make, team, badge, extra] = SLOTS[id];
            let [tyre, oil, power] =
                KIT[id].map(|(x, y, w, h, dy)| (2 * x, 2 * y, 2 * w, 2 * h, 2 * dy));
            let power = if power.2 == 0 { extra } else { power };
            for (kind, (cx, cy, width, height, slope)) in [
                (Make, make),
                (Sponsor, team),
                (Badge, badge),
                (Tyre, tyre),
                (Oil, oil),
                (Energy, power),
            ] {
                if width == 0 {
                    continue;
                }
                let dy = height + slope.abs();
                for y in cy - dy..cy + dy {
                    for x in cx - width..cx + width {
                        // Filter the lettering in the panel's tilted space before
                        // the game samples the portrait at two display sizes.
                        let index = (y as usize * w as usize + x as usize) * 4;
                        let mut rgb = [0u32; 3];
                        let mut painted = false;
                        for sy in [-0.375, -0.125, 0.125, 0.375] {
                            for sx in [-0.375, -0.125, 0.125, 0.375] {
                                let u = ((x - cx) as f32 + sx) / width as f32;
                                let v = ((y - cy) as f32 + sy - u * slope as f32) / height as f32;
                                let sample = plate(id, kind, u, v);
                                painted |= sample.is_some();
                                for k in 0..3 {
                                    rgb[k] += sample
                                        .map_or(pixels[index + k], |c| c.to_be_bytes()[1 + k])
                                        as u32;
                                }
                            }
                        }
                        if painted {
                            assert!(pixels[index + 3] > 127, "decal outside car {id} at {x},{y}");
                            pixels[index..index + 3]
                                .copy_from_slice(&rgb.map(|c| ((c + 8) / 16) as u8));
                        }
                    }
                }
            }
        }
        if page == 3 {
            // Align the three baselines with the garage's 362 px cells.
            let row = 4 * w as usize;
            pixels.copy_within(18 * row..374 * row, 0);
            pixels[356 * row..375 * row].fill(0);
        }
        let cols = if page == 4 { 1 } else { 2 };
        let cell = w as usize / cols;
        for id in page * 6..(page * 6 + 6).min(CARS.len()) {
            let ox = id % 6 % cols * cell;
            let oy = id % 6 / cols * (cell / 2);
            for y in 0..H {
                for x in 0..W {
                    let mut rgb = [0usize; 3];
                    let mut alpha = 0;
                    for sy in 0..5 {
                        let j = oy + ((10 * y + 2 * sy + 1) * cell) / (10 * W);
                        for sx in 0..5 {
                            let i = ox + ((10 * x + 2 * sx + 1) * cell) / (10 * W);
                            let k = 4 * (j * w as usize + i);
                            let a = pixels[k + 3] as usize;
                            alpha += a;
                            for c in 0..3 {
                                rgb[c] += a * pixels[k + c] as usize;
                            }
                        }
                    }
                    if alpha >= 25 * 96 {
                        let k = 4 * ((id / 13 * H + y) * 13 * W + id % 13 * W + x);
                        cards[k..k + 3].copy_from_slice(&rgb.map(|v| (v / alpha) as u8));
                        cards[k + 3] = 255;
                    }
                }
            }
        }
        crate::sprite_baker::export(name, w as usize, h as usize, &pixels)
    }
    crate::sprite_baker::export("cards", W * 13, H * 2, &cards);
}

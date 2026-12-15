use crate::physics::*;
use std::f32::consts::PI;
// Shared by suspension samples, course markings, the shader and pace notes.
pub const BUMPS: [f32; 4] = [43., 12., 0.062, 1.72];
pub const WIDTH: f32 = 5.8;
pub const SECTORS: usize = 8;
pub const STAGES: [&str; 10] = [
    "DATCA",
    "DATCA REVERSE",
    "BOZBURUN",
    "KAZDAGI",
    "SAKLIKENT",
    "CAPPADOCIA",
    "ULUDAG",
    "KAS",
    "BOLU",
    "TOROS",
];
pub const CONDITIONS: [&str; 10] = [
    "GRAVEL",
    "RAIN REV",
    "COAST",
    "WET FOREST",
    "CANYON",
    "DUST",
    "SNOW",
    "ASPHALT",
    "WET ASPHALT",
    "ASPHALT",
];
#[cfg(test)]
pub const ROUTES: [usize; 9] = [0, 2, 3, 4, 5, 6, 7, 8, 9];
// The same corner keeps its grade at every approach speed. Sample the
// heading on 20 m chords to smooth the ~4 m polyline joints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    pub entry: f32,
    pub exit: f32,
    pub right: bool,
    pub grade: u8,
}

impl Turn {
    pub fn direction(self) -> &'static str {
        if self.right {
            "RIGHT"
        } else {
            "LEFT"
        }
    }
    fn grade(peak: f32) -> u8 {
        // Degrees of heading change per 20 m, tightest first.
        1 + [38., 29., 21., 15., 11.]
            .iter()
            .filter(|&&threshold| peak < threshold)
            .count() as u8
    }
}
pub struct Road {
    pub turns: Vec<Turn>,
    pub pits: Vec<f32>,
    pub stage: usize,
    pub route: usize,
    spans: Vec<(V, V)>,
    pub points: Vec<(V, f32)>,
    pub length: f32,
    pub wet: bool,
    pub crests: Vec<(f32, f32, f32)>,
    pub bumps: [f32; 4],
    pub tiles: std::cell::RefCell<crate::world::RoadTiles>,
}
#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub p: V,
    pub dir: V,
    pub d: f32,
    pub s: f32,
}
impl Road {
    // Smooth coastline shared by the vehicle limit and the spectator water
    // test. tiles.wgsl adds up to one metre of foam/noise on top of it.
    pub fn shoreline(&self, x: f32) -> Option<f32> {
        match self.route {
            0 | 6 => Some(38.),
            1 => Some(42. + (x * 0.043).sin() * 1.25),
            _ => None,
        }
    }

    pub fn asphalt(&self) -> bool {
        self.route >= 6
    }
    pub fn new(wet: bool) -> Self {
        Self::stage(usize::from(wet))
    }
    pub fn stage(stage: usize) -> Self {
        let route = [0, 0, 1, 2, 3, 4, 5, 6, 7, 8][stage];
        // Hand-set rally roads. The reverse stage shares the dry road art.
        let path: &[(i32, i32)] = match route {
            0 => &[
                (112, 70),
                (198, 70),
                (235, 90),
                (256, 143),
                (303, 155),
                (338, 119),
                (359, 68),
                (407, 57),
                (443, 98),
                (428, 164),
                (375, 216),
                (317, 230),
                (279, 206),
                (227, 220),
                (186, 269),
                (130, 264),
                (103, 229),
                (134, 197),
                (175, 168),
                (159, 132),
                (99, 136),
                (47, 142),
                (10, 184),
                (-31, 223),
                (-105, 220),
            ],
            // Long, fast coastal bends broken by two inland headlands.
            1 => &[
                (60, 55),
                (180, 55),
                (254, 68),
                (325, 72),
                (398, 54),
                (470, 65),
                (509, 119),
                (566, 138),
                (614, 107),
                (659, 59),
                (731, 53),
                (830, 69),
                (890, 55),
                (966, 57),
                (1038, 111),
                (1114, 117),
                (1183, 68),
                (1255, 53),
                (1360, 61),
            ],
            // Climbing switchbacks in the pines.
            2 => &[
                (58, 380),
                (164, 380),
                (246, 349),
                (324, 350),
                (356, 322),
                (334, 284),
                (249, 279),
                (178, 291),
                (120, 267),
                (89, 218),
                (127, 180),
                (207, 192),
                (262, 227),
                (332, 219),
                (387, 165),
                (373, 120),
                (310, 114),
                (236, 140),
                (171, 111),
                (132, 64),
                (55, 51),
                (-42, 66),
            ],
            // A sequence of alternating ravines and sweeping exits.
            3 => &[
                (50, 97),
                (156, 97),
                (210, 138),
                (200, 210),
                (159, 274),
                (170, 326),
                (224, 340),
                (281, 287),
                (302, 200),
                (350, 164),
                (420, 167),
                (457, 119),
                (510, 93),
                (552, 135),
                (537, 211),
                (479, 244),
                (411, 251),
                (382, 297),
                (422, 340),
                (513, 355),
                (595, 331),
                (656, 354),
                (704, 417),
            ],
            // Valley floor, an uphill traverse, then a second ridge on the way out.
            4 => &[
                (10, 65),
                (185, 65),
                (290, 99),
                (430, 76),
                (539, 42),
                (669, 61),
                (718, 118),
                (695, 180),
                (616, 196),
                (474, 173),
                (362, 192),
                (262, 236),
                (140, 221),
                (59, 239),
                (25, 303),
                (65, 359),
                (208, 374),
                (340, 337),
                (430, 299),
                (520, 322),
                (650, 392),
                (794, 378),
                (908, 338),
                (963, 370),
                (967, 429),
                (904, 485),
                (789, 520),
                (680, 509),
                (539, 466),
                (395, 484),
                (265, 532),
                (112, 542),
                (-35, 509),
            ],
            // Snow road through a saddle. Two switchbacks separate the long descents.
            5 => &[
                (20, 580),
                (182, 580),
                (293, 538),
                (406, 548),
                (503, 599),
                (639, 597),
                (770, 530),
                (874, 509),
                (912, 447),
                (880, 398),
                (759, 399),
                (657, 447),
                (549, 452),
                (439, 410),
                (285, 418),
                (182, 466),
                (96, 456),
                (58, 398),
                (89, 341),
                (192, 320),
                (315, 326),
                (440, 269),
                (564, 276),
                (685, 326),
                (801, 301),
                (885, 231),
                (1018, 227),
                (1083, 192),
                (1093, 119),
                (1036, 73),
                (870, 76),
                (725, 135),
                (614, 145),
                (497, 98),
                (351, 83),
                (211, 130),
                (94, 134),
                (-45, 98),
            ],
            // Kaş: open seafront, inland S bends, then a dash across the plateau.
            6 => &[
                (10, 60),
                (218, 60),
                (315, 85),
                (442, 65),
                (569, 55),
                (695, 79),
                (810, 60),
                (961, 58),
                (1120, 93),
                (1246, 80),
                (1280, 124),
                (1228, 182),
                (1120, 198),
                (975, 164),
                (873, 187),
                (785, 255),
                (710, 248),
                (606, 175),
                (502, 166),
                (385, 218),
                (207, 186),
                (61, 199),
                (15, 254),
                (54, 326),
                (175, 335),
                (279, 303),
                (388, 354),
                (500, 387),
                (623, 339),
                (734, 365),
                (896, 337),
                (986, 280),
                (1110, 312),
                (1238, 290),
                (1305, 363),
                (1253, 440),
                (1100, 475),
                (936, 440),
                (808, 478),
                (720, 555),
                (562, 552),
                (387, 481),
                (210, 517),
                (62, 522),
                (-91, 490),
            ],
            // Bolu: wet approach through the woods, three successive hairpins,
            // a diagonal descent and a second set of tight switchbacks.
            7 => &[
                (72, 48),
                (230, 48),
                (318, 88),
                (428, 55),
                (515, 84),
                (615, 43),
                (765, 57),
                (841, 121),
                (969, 128),
                (1046, 75),
                (1116, 90),
                (1136, 155),
                (1072, 208),
                (948, 209),
                (817, 243),
                (735, 194),
                (649, 116),
                (563, 169),
                (399, 179),
                (322, 231),
                (235, 169),
                (95, 161),
                (41, 201),
                (80, 253),
                (203, 271),
                (277, 339),
                (390, 312),
                (468, 251),
                (570, 267),
                (663, 336),
                (814, 329),
                (922, 282),
                (1045, 321),
                (1110, 380),
                (1056, 448),
                (950, 447),
                (824, 403),
                (760, 448),
                (776, 528),
                (862, 598),
                (1032, 578),
                (1118, 640),
                (1069, 714),
                (928, 704),
                (795, 752),
                (672, 671),
                (659, 540),
                (581, 431),
                (469, 374),
                (373, 439),
                (209, 456),
                (87, 416),
                (52, 473),
                (122, 556),
                (241, 542),
                (350, 596),
                (495, 551),
                (543, 618),
                (459, 709),
                (335, 744),
                (180, 691),
                (24, 719),
            ],
            // Toros: dry mountain pass. A technical climb opens into fast sweepers.
            8 => &[
                (55, 774),
                (235, 774),
                (330, 740),
                (411, 774),
                (486, 737),
                (472, 664),
                (325, 622),
                (183, 671),
                (80, 606),
                (138, 518),
                (265, 500),
                (385, 559),
                (533, 537),
                (609, 579),
                (590, 715),
                (664, 783),
                (789, 739),
                (927, 768),
                (1061, 694),
                (1188, 692),
                (1241, 638),
                (1192, 569),
                (1078, 585),
                (950, 534),
                (875, 591),
                (773, 622),
                (702, 550),
                (723, 428),
                (593, 376),
                (465, 410),
                (372, 344),
                (259, 389),
                (131, 367),
                (27, 411),
                (-29, 338),
                (47, 269),
                (168, 283),
                (303, 228),
                (411, 254),
                (508, 311),
                (640, 269),
                (796, 321),
                (872, 401),
                (998, 423),
                (1129, 378),
                (1219, 446),
                (1285, 389),
                (1226, 305),
                (1081, 249),
                (906, 236),
                (812, 143),
                (697, 100),
                (565, 158),
                (399, 116),
                (256, 138),
                (130, 74),
                (-45, 64),
            ],
            _ => unreachable!(),
        };
        let mut knots: Vec<_> = path.iter().map(|&(x, y)| V(x as f32, y as f32)).collect();
        if stage == 1 {
            knots.reverse();
        }
        let mut points = vec![];
        let mut stations = vec![];
        let mut length = 0.;
        let mut prev = knots[0];
        let n = knots.len();
        for i in 0..n - 1 {
            let b = knots[i];
            let c = knots[i + 1];
            let a = if i > 0 { knots[i - 1] } else { b * 2. - c };
            let d = knots.get(i + 2).copied().unwrap_or(c * 2. - b);
            let steps = ((c - b).len() / 4.).ceil() as usize;
            for j in 0..steps {
                let t = j as f32 / steps as f32;
                let p = b
                    + (c - a) * (0.5 * t)
                    + (a * 2. - b * 5. + c * 4. - d) * (0.5 * t * t)
                    + (b * 3. - a - c * 3. + d) * (0.5 * t * t * t);
                length += (p - prev).len();
                if j == 0 {
                    stations.push(length);
                }
                points.push((p, length));
                prev = p;
            }
        }
        let end = knots[n - 1];
        length += (end - prev).len();
        points.push((end, length));
        stations.push(length);
        // Locate a jump by its position on a hand-picked straight. The same
        // station drives suspension, spectator placement, notes and road paint.
        let jumps = |layout: &[(usize, f32, f32, f32)]| {
            layout
                .iter()
                .map(|&(i, t, half, rise)| {
                    (
                        stations[i] + (stations[i + 1] - stations[i]) * t,
                        half,
                        rise,
                    )
                })
                .collect()
        };
        let crests = match route {
            0 => CRESTS.to_vec(),
            1 => vec![
                (68., 12., 0.54),
                (378., 14., 0.66),
                (756., 13., 0.68),
                (1188., 11., 0.60),
            ],
            2 => vec![
                (72., 11., 0.56),
                (405., 11., 0.56),
                (738., 11., 0.62),
                (1160., 10., 0.45),
            ],
            3 => vec![
                (62., 10., 0.53),
                (434., 10., 0.63),
                (742., 13., 0.64),
                (1200., 10., 0.52),
            ],
            4 => jumps(&[
                (0, 0.51, 12., 1.02),
                (2, 0.29, 11., 0.76),
                (2, 0.72, 12., 1.01),
                (4, 0.37, 13., 0.95),
                (8, 0.57, 12., 1.08),
                (11, 0.43, 11., 0.87),
                (15, 0.42, 13., 1.19),
                (16, 0.54, 11., 0.83),
                (19, 0.5, 12., 1.05),
                (20, 0.53, 12., 0.88),
                (25, 0.42, 12., 0.91),
                (27, 0.51, 13., 1.14),
                (30, 0.23, 11., 0.80),
                (30, 0.72, 12., 1.06),
                (31, 0.56, 13., 1.17),
            ]),
            5 => jumps(&[
                (0, 0.59, 13., 1.08),
                (2, 0.38, 12., 0.83),
                (4, 0.45, 12., 0.95),
                (5, 0.56, 14., 1.24),
                (9, 0.49, 11., 0.84),
                (11, 0.43, 12., 0.94),
                (13, 0.33, 12., 1.02),
                (13, 0.74, 11., 0.76),
                (15, 0.33, 11., 0.82),
                (19, 0.38, 13., 1.14),
                (20, 0.55, 12., 0.90),
                (22, 0.48, 12., 0.85),
                (25, 0.49, 13., 1.12),
                (29, 0.3, 11., 0.78),
                (29, 0.73, 12., 0.96),
                (31, 0.45, 12., 0.87),
                (33, 0.51, 13., 1.14),
                (36, 0.52, 13., 1.20),
            ]),
            6 => jumps(&[
                (0, 0.65, 14., 0.78),
                (7, 0.43, 14., 0.72),
                (19, 0.4, 13., 0.76),
                (29, 0.43, 13., 0.81),
                (40, 0.48, 15., 0.79),
                (43, 0.45, 14., 0.80),
            ]),
            7 => jumps(&[
                (0, 0.64, 13., 0.74),
                (17, 0.52, 13., 0.72),
                (29, 0.45, 12., 0.74),
                (39, 0.43, 12., 0.68),
                (49, 0.48, 13., 0.74),
                (60, 0.5, 13., 0.75),
            ]),
            8 => jumps(&[
                (0, 0.68, 13., 0.92),
                (6, 0.5, 12., 0.75),
                (11, 0.4, 12., 0.72),
                (17, 0.41, 13., 0.84),
                (25, 0.46, 12., 0.68),
                (28, 0.4, 13., 0.76),
                (36, 0.44, 12., 0.75),
                (40, 0.41, 13., 0.83),
                (48, 0.53, 13., 0.92),
                (52, 0.46, 12., 0.8),
                (55, 0.44, 14., 0.86),
            ]),
            _ => unreachable!(),
        };
        let bumps = [
            BUMPS,
            [39., 11., 0.055, 1.34],
            [51., 13., 0.06, 1.82],
            [300., 16., 0.07, 1.5],
            [45., 16., 0.064, 1.58],
            [48., 13., 0.061, 1.50],
            [62., 14., 0.038, 1.52],
            [46., 12., 0.037, 1.66],
            [53., 14., 0.042, 1.45],
        ][route];
        let spans = (0..points.len() - 1)
            .step_by(16)
            .map(|i| {
                let mut lo = points[i].0;
                let mut hi = lo;
                for &(p, _) in &points[i + 1..=(i + 16).min(points.len() - 1)] {
                    lo = V(lo.0.min(p.0), lo.1.min(p.1));
                    hi = V(hi.0.max(p.0), hi.1.max(p.1));
                }
                (lo, hi)
            })
            .collect();
        let mut road = Self {
            spans,
            turns: Vec::new(),
            pits: Vec::new(),
            stage,
            route,
            points,
            length,
            wet: matches!(stage, 1 | 3 | 8),
            crests,
            bumps,
            tiles: Default::default(),
        };
        road.turns = road.read_turns();
        // Keep service bays off ramps, sector gates and sharp bends.
        let count = if length > 5000. {
            4
        } else if length > 2500. {
            3
        } else {
            2
        };
        for i in 1..=count {
            let ideal = length * i as f32 / (count + 1) as f32;
            let gate = length / SECTORS as f32;
            let best = (-90..=90)
                .map(|k| ideal + 2. * k as f32)
                .filter(|&s| {
                    let dry = road.along(s);
                    (s / gate - (s / gate).round()).abs() * gate > 35.
                        && (dry - bumps[0]).abs() > bumps[1] + 32.
                        && road
                            .crests
                            .iter()
                            .all(|&(at, half, _)| (dry - at).abs() > half + 34.)
                })
                .min_by_key(|&s| {
                    let bend = (road.at(s + 17.).dir - road.at(s - 17.).dir).len();
                    ((s - ideal).abs() + bend * 180.) as i32
                })
                .expect("stage needs a level service bay");
            road.pits.push(best);
        }
        road
    }

    fn read_turns(&self) -> Vec<Turn> {
        let steps = (self.length / 2.).round() as usize;
        let spacing = self.length / steps as f32;
        // A short interruption in a long curve is still one call.
        // Changes of sign always start a new one, even in a tight S.
        let mut turns = Vec::new();
        let mut run: Option<Turn> = None;
        let mut angle = 0.;
        for i in 0..=steps {
            let s = i as f32 * spacing;
            let p = self.at(s).p;
            let incoming = p - self.at(s - 20.).p;
            let outgoing = self.at(s + 20.).p - p;
            let delta = outgoing
                .dot(incoming.right())
                .atan2(outgoing.dot(incoming))
                .to_degrees();
            let right = delta > 0.;
            let curvature = delta.abs();
            let bending = curvature >= 5.;
            if let Some(t) = run {
                if s - t.exit > 14. || (bending && right != t.right) {
                    if angle >= 14. {
                        turns.push(t);
                    }
                    run = None;
                    angle = 0.;
                }
            }
            if bending {
                let t = run.get_or_insert(Turn {
                    entry: s,
                    exit: s,
                    right,
                    grade: 6,
                });
                t.grade = t.grade.min(Turn::grade(curvature));
                t.exit = s;
                angle += curvature * spacing / 20.;
            }
        }
        if let Some(t) = run {
            if angle >= 14. {
                turns.push(t);
            }
        }
        turns
    }

    pub fn pace_notes(&self, s: f32, speed: f32) -> Option<(Turn, Option<Turn>)> {
        let lead = (speed * 2.4).clamp(42., 100.);
        let i = self.turns.partition_point(|t| t.exit < s);
        let turn = *self.turns.get(i)?;
        if turn.entry > s + lead {
            return None;
        }
        let next = self.turns.get(i + 1).copied().filter(|n| {
            n.right != turn.right && n.entry - turn.exit <= 30. && n.entry <= s + lead + 18.
        });
        Some((turn, next))
    }

    // Continue along the endpoint tangents for the start apron and finish runoff.
    pub fn at(&self, s: f32) -> Hit {
        let i = self
            .points
            .partition_point(|&(_, v)| v <= s)
            .saturating_sub(1)
            .min(self.points.len() - 2);
        let (p, a) = self.points[i];
        let (q, b) = self.points[i + 1];
        let dir = (q - p) * (1. / (b - a));
        Hit {
            p: p + dir * (s - a),
            dir,
            s,
            d: 0.,
        }
    }
    pub fn nearest(&self, pos: V) -> Hit {
        let mut best = f32::MAX;
        let mut h = Hit::default();
        for (block, &(lo, hi)) in self.spans.iter().enumerate() {
            let start = block * 16;
            let end = (start + 16).min(self.points.len() - 1);
            // The start and finish tangents extend beyond the stored polyline.
            if start > 0 && end < self.points.len() - 1 {
                let x = (lo.0 - pos.0).max(pos.0 - hi.0).max(0.);
                let y = (lo.1 - pos.1).max(pos.1 - hi.1).max(0.);
                if x * x + y * y > best {
                    continue;
                }
            }
            for i in start..end {
                let pair = &self.points[i..=i + 1];
                let [(p, a), (q, b)] = [pair[0], pair[1]];
                let v = q - p;
                let t = ((pos - p).dot(v) / v.dot(v)).clamp(
                    if i == 0 { -16. / (b - a) } else { 0. },
                    if i + 2 == self.points.len() {
                        1. + 28. / (b - a)
                    } else {
                        1.
                    },
                );
                let diff = pos - (p + v * t);
                let d2 = diff.dot(diff);
                if d2 < best {
                    best = d2;
                    let dir = v * (1. / (b - a));
                    h = Hit {
                        p: p + v * t,
                        dir,
                        d: d2.sqrt().copysign(diff.dot(dir.right())),
                        s: a + (b - a) * t,
                    };
                }
            }
        }
        h
    }
    pub fn crowd(&self, s: f32) -> f32 {
        let gate = self.length / SECTORS as f32;
        let gate_distance = ((s + gate * 0.5).rem_euclid(gate) - gate * 0.5).abs();
        let jump_distance = self
            .crests
            .iter()
            .map(|(x, _, _)| (self.along(s) - x).abs())
            .fold(f32::INFINITY, f32::min);
        (1. - ((gate_distance - 11.).min(jump_distance - 23.)) / 13.).clamp(0., 1.)
    }
    pub fn along(&self, dry_s: f32) -> f32 {
        if self.stage == 1 {
            self.length - dry_s
        } else {
            dry_s
        }
    }
    pub fn height(&self, s: f32, d: f32) -> f32 {
        let s = self.along(s);
        // A rolled dirt crest and staggered washboard sections. Smooth derivatives at both edges.
        let mut z = 0.;
        for &(center, half, h) in &self.crests {
            let u = (s - center) / half;
            if u.abs() < 1. {
                z += 0.5 * h * (1. + (u * PI).cos());
            }
        }
        let [center, half, height, freq] = self.bumps;
        let envelope = (1. - ((s - center) / half).abs()).clamp(0., 1.);
        z += height * envelope * (1. + (s * freq + d * 0.6).cos());
        let rough = if d.abs() > WIDTH {
            0.035
        } else if self.asphalt() {
            0.003
        } else {
            0.009
        };
        z + rough
            * (1. - ((s - self.length * 0.5).abs() - self.length * 0.5 + 4.).max(0.) / 4.)
                .clamp(0., 1.)
            * ((s * 1.83 + d).sin() * 0.55 + (s * 3.1 - d * 2.7).sin() * 0.45)
    }
    pub fn terrain(&self, h: Hit, car: &Car, c: &Spec) -> ([f32; 4], [f32; 4]) {
        let mut road = [0.; 4];
        let mut surface = [0.; 4];
        for i in 0..4 {
            let dp = c.corner(i).rot(car.yaw);
            let s = h.s + dp.dot(h.dir);
            let d = h.d + dp.dot(h.dir.right());
            road[i] = self.height(s, d);
            let shoulder = ((d.abs() - WIDTH) * 1.5).clamp(0., 1.);
            surface[i] = if self.asphalt() {
                let tar = if self.wet { 1.02 } else { 1.19 };
                tar - shoulder * (tar - 0.54)
            } else {
                (if self.route == 5 {
                    0.91
                } else if self.wet {
                    0.88
                } else {
                    1.
                }) - shoulder * 0.49
            };
        }
        (road, surface)
    }
    pub fn start(&self, s: f32) -> Car {
        let h = self.at(s);
        let mut car = Car {
            pos: h.p,
            yaw: h.dir.angle(),
            ..Default::default()
        };
        car.ride.z = self.height(h.s, 0.);
        for w in &mut car.ride.wheels {
            w.z = car.ride.z;
        }
        car
    }
}
pub const CRESTS: [(f32, f32, f32); 4] = [
    (77., 10., 0.62),
    (342., 12., 0.79),
    (658., 9., 0.44),
    (995., 11., 0.68),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paved_stages_have_continuous_tiles_and_more_grip() {
        let routes: Vec<Vec<(i32, i32)>> =
            serde_json::from_str(include_str!("art/tiles.json")).unwrap();
        let grip = |id| {
            let r = Road::stage(id);
            let car = r.start(22.);
            r.terrain(r.at(22.), &car, &CARS[0]).1[0]
        };
        assert!(grip(7) > grip(8) && grip(8) > grip(3));
        for id in 7..STAGES.len() {
            let road = Road::stage(id);
            let covered: std::collections::HashSet<_> =
                routes[road.route].iter().copied().collect();
            for &(p, _) in &road.points {
                let v = p.rot(crate::world::ANGLE) * PX;
                for x in [-750., 0., 750.] {
                    for y in [-425., 0., 425.] {
                        let tile = (
                            ((v.0 + x) / 800.).floor() as i32,
                            ((v.1 * 0.57735 + y) / 800.).floor() as i32,
                        );
                        assert!(covered.contains(&tile), "stage {id} missing {tile:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn corner_grades() {
        let mut seen = [[false; 6]; 2];
        for stage in 0..STAGES.len() {
            let road = Road::stage(stage);
            assert!(!road.turns.is_empty());
            let mut last = 0.;
            for t in &road.turns {
                assert!(last < t.entry && t.entry < t.exit && t.exit <= road.length);
                last = t.exit;
                assert!((1..=6).contains(&t.grade));
                seen[t.right as usize][t.grade as usize - 1] = true;
                for v in [0., 12., 32., 54.] {
                    assert_eq!(road.pace_notes(t.entry, v).unwrap().0, *t);
                    assert_eq!(road.pace_notes(t.exit, v).unwrap().0, *t);
                }
                println!(
                    "TURN,{},{:.0},{:.0},{},{}",
                    STAGES[stage],
                    t.entry,
                    t.exit,
                    t.direction(),
                    t.grade
                );
            }
            assert!(road.pace_notes(road.length, 50.).is_none());
        }
        assert!(seen.iter().flatten().all(|v| *v), "{seen:?}");
    }
    #[test]
    fn reversed_notes_mirror_the_same_bends() {
        let a = Road::stage(0);
        let b = Road::stage(1);
        assert_eq!(a.turns.len(), b.turns.len());
        for (f, r) in a.turns.iter().zip(b.turns.iter().rev()) {
            assert_ne!(f.right, r.right);
            assert_eq!(f.grade, r.grade);
            assert!((f.entry + r.exit - a.length).abs() < 2.1);
            assert!((f.exit + r.entry - a.length).abs() < 2.1);
        }
    }
    #[test]
    fn preview_timing_and_linked_corners() {
        let mut road = Road::stage(0);
        road.turns = vec![
            Turn {
                entry: 120.,
                exit: 155.,
                right: false,
                grade: 3,
            },
            Turn {
                entry: 165.,
                exit: 205.,
                right: true,
                grade: 5,
            },
        ];
        assert!(road.pace_notes(50., 12.).is_none());
        assert_eq!(road.pace_notes(50., 35.), Some((road.turns[0], None)));
        assert_eq!(
            road.pace_notes(125., 12.),
            Some((road.turns[0], Some(road.turns[1])))
        );
        assert_eq!(road.pace_notes(156., 12.), Some((road.turns[1], None)));
        assert_eq!(Turn::grade(38.), 1);
        assert_eq!(Turn::grade(9.), 6);
    }
    #[test]
    fn both_directions_cross_the_marked_ridges() {
        for id in 0..STAGES.len() {
            let road = Road::stage(id);
            for &(center, half, height) in &road.crests {
                assert!((road.height(road.along(center), 0.) - height).abs() < 0.01);
                for edge in [center - half, center + half] {
                    assert!(road.height(road.along(edge), 0.).abs() < 0.01);
                }
            }
            let [center, half, height, freq] = road.bumps;
            let peak = (center * freq / (2. * PI)).round() * (2. * PI) / freq;
            let top = road.height(road.along(peak), 0.);
            let low = road.height(road.along(peak + PI / freq), 0.);
            assert!(top - low > 1.3 * height);
            assert!(road.height(road.along(center - half), 0.).abs() < 0.01);
        }
    }
    #[test]
    fn suspension() {
        for c in &CARS {
            let mut ride = Ride::default();
            for _ in 0..480 {
                ride.step(c, [0.; 4], V::default());
            }
            assert!(ride.z.abs() < 0.0001);
            let weight = ride.wheels.iter().map(|w| w.load).sum::<f32>();
            assert!((weight - c.mass * 9.81).abs() < 2.);
            for _ in 0..30 {
                ride.step(c, [0.09, 0., 0., 0.], V::default());
            }
            assert!(ride.roll < -0.005 && ride.pitch > 0.005);
            for _ in 0..720 {
                ride.step(c, [0.; 4], V::default());
            }
            assert!(ride.roll.abs() + ride.pitch.abs() + ride.z.abs() < 0.001);
        }
    }
    #[test]
    fn jump() {
        let tr = Road::new(false);
        for c in &CARS {
            for speed in [6., 24.] {
                let mut ride = Ride::default();
                let mut air = 0f32;
                let mut max = 0f32;
                let mut land = 0f32;
                let mut stroke = 0f32;
                for j in 0..2400 {
                    let s = 55. + j as f32 * DT * speed;
                    let heights =
                        std::array::from_fn(|i| tr.height(s + c.corner(i).0, c.corner(i).1));
                    ride.step(c, heights, V::default());
                    air = air.max(ride.air);
                    max = max.max(ride.z - tr.height(s, 0.));
                    land = land.max(ride.impact);
                    for w in &ride.wheels {
                        stroke = stroke.max(w.compression);
                        assert!(w.load >= 0.);
                    }
                }
                println!("{} {speed} m/s: flight {air:.3} s, clearance {max:.3} m, peak travel {stroke:.3} m",c.model);
                if speed < 10. {
                    assert_eq!(air, 0.);
                } else {
                    assert!(air > 0.15 && land > 0.1);
                }
                assert!(ride.z.abs() < 0.025 && stroke < c.travel + 0.12);
            }
        }
    }
    #[test]
    fn airborne() {
        let mut a = Car::default();
        a.ride.z = 3.;
        for w in &mut a.ride.wheels {
            w.z = 3.;
        }
        for _ in 0..120 {
            a.step(
                &CARS[0],
                Input {
                    gas: 1.,
                    steer: 1.,
                    ..Default::default()
                },
                [0.; 4],
                [1.; 4],
            );
        }
        assert!(a.vel.len() < 0.001 && a.spin.abs() < 0.001);
        assert!((a.ride.vz + 4.905).abs() < 0.01);
    }
}

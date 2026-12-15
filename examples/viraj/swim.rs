// Build the small swimming sheets once at load time. Keep the actual heads,
// caps and shirt colours of the twelve trackside sprites.
use crate::physics::V;
use snowdrop::sprites::{Anim, SpriteSet, SpriteSheet};
use std::f32::consts::TAU;

const W: u32 = 30;
const H: u32 = 21;
const FRAMES: u32 = 8;
const DIRS: u32 = 8;
const COATS: [u32; 12] = [
    0x243b59, 0x71412e, 0xd94729, 0xf5c265, 0x222033, 0x48677a, 0xe9d2ab, 0x404d49, 0x9a3324,
    0x182338, 0x35718f, 0x692235,
];

pub fn install(set: &mut SpriteSet) {
    let stride = set.atlas_w;
    let base = set.atlas_h;
    assert!(W * FRAMES * 12 <= stride);
    set.atlas_h += DIRS * H;
    let offset = (stride * base * 4) as usize;
    set.atlas.resize((stride * set.atlas_h * 4) as usize, 0);
    let (source, output) = set.atlas.split_at_mut(offset);
    for (style, coat) in COATS.into_iter().enumerate() {
        let start = style as u32 * W * FRAMES;
        let fan = &set.sheets[set
            .sheets
            .iter()
            .position(|s| s.id == format!("fan{style}"))
            .unwrap()];
        let skin = [0xc68056, 0xefaf78, 0x9a5d40][style % 3];
        for dir in 0..DIRS {
            let [u, v, _, _] = fan.cell(0, dir, 1);
            let forward = V::dir(dir as f32 * TAU / DIRS as f32);
            for frame in 0..FRAMES {
                let t = frame as f32 * TAU / FRAMES as f32;
                let origin = (start + frame * W + dir * H * stride) as usize;
                let mut dot = |x: i32, y: i32, rgb: u32| {
                    let (x, y) = (x + 15, y + 12);
                    if !(0..W as i32).contains(&x) || !(0..H as i32).contains(&y) {
                        return;
                    }
                    let i = 4 * (origin + x as usize + y as usize * stride as usize);
                    output[i..i + 4].copy_from_slice(&[
                        (rgb >> 16) as u8,
                        (rgb >> 8) as u8,
                        rgb as u8,
                        255,
                    ]);
                };
                // Broken foam rings expand at water level around each stroke.
                for i in 0..64 {
                    let a = i as f32 * TAU / 64.;
                    if (a * 5. + t).sin() < -0.22 {
                        continue;
                    }
                    let radius = 9. + (frame % 4) as f32;
                    let x = (a.cos() * radius).round() as i32;
                    let y = (a.sin() * radius * 0.42).round() as i32;
                    dot(x, y + 1, 0x218fa2);
                    dot(x, y, if i % 5 < 3 { 0xb6f1e4 } else { 0x70d5d4 });
                }
                let bob = (t * 2.).sin().round() as i32;
                for x in -5i32..=5 {
                    for y in -4i32..=0 {
                        if x.abs() + y.abs() < 8 {
                            dot(x, y + bob, if y == 0 { 0x225366 } else { coat });
                        }
                    }
                }
                // Alternating crawl, with the returning elbow above the surface.
                for side in [-1., 1.] {
                    let reach = side * t.cos();
                    let lift = (side * t.sin()).max(0.);
                    let shoulder = forward.right() * (3. * side);
                    let hand = forward * (reach * 9.) + forward.right() * (6. * side);
                    for i in 0..=10 {
                        let k = i as f32 * 0.1;
                        let p = shoulder * (1. - k) + hand * k;
                        let x = p.0.round() as i32;
                        let y = (p.1 * 0.52 - 2. + k * 2. - lift * 4. * (k * 2.35).sin()).round()
                            as i32;
                        let colour = if i >= 8 { skin } else { coat };
                        for dx in 0..2 {
                            dot(x + dx, y + 1, 0x253849);
                            dot(x + dx, y, colour);
                            dot(x + dx, y - 1, colour);
                        }
                        if i == 10 && lift < 0.2 {
                            for (dx, dy) in [(-2, 1), (-1, 1), (1, 0), (2, -2), (0, -3)] {
                                dot(x + dx, y + dy, 0xd4fff5);
                            }
                        }
                    }
                }
                // Copy the same directional running head above the shoulders.
                for y in -23..=-15 {
                    for x in -4..=5 {
                        let sx = u as i32 + fan.pivot[0] as i32 + x;
                        let sy = v as i32 + fan.pivot[1] as i32 + y;
                        let i = 4 * (sy * stride as i32 + sx) as usize;
                        let p = &source[i..i + 4];
                        if p[3] > 127 {
                            dot(x, y + 13 + bob, u32::from_be_bytes([0, p[0], p[1], p[2]]));
                        }
                    }
                }
                for x in -5..=5 {
                    dot(x, 1 + ((x + frame as i32) / 3).rem_euclid(2), 0x92e4db);
                }
            }
        }
        set.sheets.push(SpriteSheet {
            id: format!("swim{style}"),
            frame: [W, H],
            pivot: [15., 12.],
            height: 12.,
            additive: false,
            glow: false,
            shadow: 0.,
            at: [start, base],
            anims: vec![Anim {
                name: "loop".into(),
                row: 0,
                dirs: DIRS,
                frames: FRAMES,
                fps: 10.,
                looped: true,
            }],
        });
    }
}

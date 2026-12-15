//! Only flat Snowdrop sprites. Body, four directional wheels, shadow and damage decals.
use crate::physics::*;
use snowdrop::{assets::Assets, render::SpriteInstance as Quad};
use std::f32::consts::TAU;
// Rear lens centres (half track and height in sprite units).
// Both the sheet exporter and the night pass read the same anchors.
pub const REAR_LAMPS: [[f32; 2]; CARS.len()] = [
    [8.75, 10.45],
    [9.2, 12.05],
    [8.25, 11.75],
    [6.68, 10.57],
    [8., 11.18],
    [11.68, 10.1],
    [11.1, 10.76],
    [10.45, 12.35],
    [10.65, 11.86],
    [13.62, 12.38],
    [7.28, 11.24],
    [11.04, 11.85],
    [10.33, 13.4],
    [10.36, 14.18],
    [10.1, 14.12],
    [9.85, 13.4],
    [10.54, 13.1],
    [9.92, 12.2],
    [9.27, 11.87],
    [9.28, 11.49],
    [11.56, 13.72],
    [9.17, 10.8],
    [8.37, 11.45],
    [11.04, 11.81],
    [9.53, 11.54],
    [8.99, 12.18],
];
pub fn contact(id: usize, k: usize) -> V {
    let x = [
        19., 22., 22., 22., 20., 21., 21.5, 19., 21., 21., 21., 19.8, 21.3, 21.6, 21.4, 21., 20.8,
        20.9, 22.6, 22., 21.8, 21., 21.6, 20.5, 22., 20.,
    ][id];
    V(
        if k < 2 { x } else { -x },
        if k % 2 == 0 { -13.4 } else { 13.4 },
    ) * (2. / PX)
}
pub fn pic(anchor: [f32; 2], rect: [u16; 4], pivot: [i16; 2], scale: f32) -> Quad {
    Quad {
        anchor,
        rect,
        misc: [pivot[0], pivot[1], 1, 0],
        lss: [0., scale, 0., 0.],
        extra: [0; 4],
        tint: [255; 4],
    }
}
pub fn frame(a: &Assets, name: &str) -> [u16; 4] {
    a.sprites.sheets[a.sprites.sheet(name).unwrap()].cell(0, 0, 0)
}
// Keep only the four most recently viewed sheets decoded. The GPU atlas
// contains one 170x136 sprite per car, independent of the direction count.
struct Page {
    id: usize,
    parked: bool,
    pixels: Vec<u8>,
    cell: Vec<u8>,
    current: Option<usize>,
}
thread_local! {
 static PAGES: std::cell::RefCell<Vec<Page>>=const{std::cell::RefCell::new(Vec::new())};
}
const DRIVE: usize = 320;
const TURN: usize = 192;
const ROW: usize = 170 * 4;
const STRIDE: usize = 16 * ROW;
fn with_frame<T>(id: usize, parked: bool, n: usize, read: impl FnOnce(&[u8]) -> T) -> T {
    PAGES.with(|cache| {
        let mut pages = cache.borrow_mut();
        if let Some(i) = pages.iter().position(|p| p.id == id && p.parked == parked) {
            let page = pages.remove(i);
            pages.push(page);
        } else {
            if pages.len() == 4 {
                pages.remove(0);
            }
            let stem = if parked { "turn" } else { "car" };
            let (pixels, w, h) = crate::race_data::load(&format!("{stem}{id:02}"));
            assert_eq!(w as usize * 4, STRIDE);
            assert_eq!(h as usize, 136 * (if parked { TURN } else { DRIVE }) / 16);
            pages.push(Page {
                id,
                parked,
                pixels,
                cell: vec![0; ROW * 136],
                current: None,
            });
        }
        let page = pages.last_mut().unwrap();
        if page.current != Some(n) {
            let start = n / 16 * 136 * STRIDE + n % 16 * ROW;
            for (j, dst) in page.cell.chunks_exact_mut(ROW).enumerate() {
                let at = start + j * STRIDE;
                dst.copy_from_slice(&page.pixels[at..at + ROW]);
            }
            page.current = Some(n);
        }
        read(&page.cell)
    })
}
#[cfg(not(any(test, target_arch = "wasm32")))]
pub fn warm(id: usize) {
    with_frame(id, false, 0, |_| {});
}
pub(crate) fn heading(yaw: f32, parked: bool) -> (usize, f32, f32) {
    let (count, offset, q) = if parked {
        (TURN, 2.46, 0.16)
    } else {
        (DRIVE, 0., 0.57735026)
    };
    let n =
        (((yaw - offset) / TAU * count as f32).round() as i32).rem_euclid(count as i32) as usize;
    (n, offset + TAU * n as f32 / count as f32, q)
}
fn wheel_frame(a: &Assets, c: &Car, id: usize, k: usize, yaw: f32) -> [u16; 4] {
    let sheet = &a.sprites.sheets[a.sprites.sheet("wheel").unwrap()];
    let angle = yaw + c.wheel_angle(&CARS[id], k);
    let phase = (c.rotation[k] * 32.).round() as u32 % 32;
    let speed = c.wheel_speed[k].abs();
    sheet.cell(
        0,
        sheet.dir(0, angle),
        phase + if speed > 13. { 32 } else { 0 },
    )
}

fn draw(
    r: Option<&snowdrop::render::Renderer>,
    a: &Assets,
    out: &mut Vec<Quad>,
    id: usize,
    car: &Car,
    yaw: f32,
    pos: [f32; 2],
    scale: f32,
    portrait: bool,
    ground: f32,
) {
    let sheet = &a.sprites.sheets[a.sprites.sheet("cars").unwrap()];
    let (n, theta, q) = heading(yaw, portrait);
    let cell = sheet.cell(0, id as u32 / 8, id as u32 % 8);
    if let Some(renderer) = r {
        with_frame(id, portrait, n, |bytes| {
            renderer.write_sprite_cell(cell, bytes, ROW as u32)
        });
    }
    let [x, y, _, _] = cell;
    let up = (1f32 - q * q).sqrt();
    let (sn, cs) = theta.sin_cos();
    let mut shadow = pic(pos, frame(a, "garage-shadow"), [32, 5], scale * 1.83);
    shadow.lss[0] = ground * PX * up;
    shadow.lss[3] = if portrait { 0. } else { -0.2 };
    if !portrait {
        let footprint = &a.sprites.sheets[a.sprites.sheet("shade").unwrap()];
        let dir = (n % (DRIVE / 2)) as u32;
        shadow.rect = footprint.cell(0, dir / 16, dir % 16);
        shadow.misc[0] = 40;
        shadow.misc[1] = 28;
        shadow.lss[1] = scale * if matches!(id, 0 | 8 | 11) { 1.89 } else { 2. };
    }
    out.push(shadow);
    let ride = &car.ride;
    let mut body = pic(pos, [x, y, 170, 136], [85, 90], scale);
    body.lss[0] = ride.z * PX * up;
    // Small bias keeps the tires above the contact shadow. A nearer
    // canopy or boulder must still win the ground-depth comparison.
    body.lss[3] = if portrait { 120. } else { 12. };
    // The stage shader assigns each damaged body its own material slot.
    // Wheels and shadows never participate, including the arch cutouts.
    body.misc[2] = if !portrait && car.damage.total() > 0. {
        220
    } else {
        224
    };
    let tilt = up * (ride.pitch * cs - ride.roll * sn).clamp(-0.4, 0.4);
    let tilt = if tilt.abs() < 0.005 { 0. } else { tilt };
    // A vertical strip can move a pixel independently. Compress paint at the struck edge.
    let [nose, tail, left, right] = car.damage.panels;
    if portrait || (tilt == 0. && car.damage.total() == 0.) {
        out.push(body);
    } else {
        for col in 0..170 {
            let u = col as f32 - 85.;
            let end = if u * cs > 0. { nose } else { tail };
            let side = if u * sn > 0. { left } else { right };
            let fold = ((u.abs() - 41.) / 37.).clamp(0., 1.);
            let crush = fold * (cs.abs() * end * 14. + sn.abs() * side * 7.);
            let mut strip = body;
            strip.rect[0] += col;
            strip.rect[2] = 1;
            // With a bumper facing the camera, horizontal deformation
            // alone leaves an intact silhouette. Tear away its lower lip
            // inside the contact patch, keeping both wheel arches intact.
            let facing = if sn > 0. { nose } else { tail };
            if facing > 0.42 && sn.abs() > 0.8 {
                let across = (u - sn.signum() * cs * 64.) / sn;
                let weight = (1. - (across / 22.).powi(2)).max(0.);
                let fold = weight * (facing - 0.42) * (18. + 5. * (across * 0.51).sin());
                if fold > 0. {
                    strip.rect[3] =
                        (90. + q * (64. * sn.abs() - across * cs) - 5. - fold).round() as u16;
                }
            }
            strip.misc[0] = (-u + u.signum() * crush).round() as i16;
            strip.lss[0] += tilt * u + crush * (0.25 + 0.22 * (u * 0.49).sin());
            let patina = (crush * 14.).min(118.) as u8;
            strip.tint = [255 - patina, 255 - patina, 255 - patina, 255];
            out.push(strip);
        }
    }
    if portrait {
        return;
    }
    for k in 0..4 {
        let p = contact(id, k).rot(theta) * PX;
        let mut wheel = pic(
            pos,
            wheel_frame(a, car, id, k, theta),
            [
                16 - p.0.round() as i16,
                16 - (p.1 * q - 11. * up).round() as i16,
            ],
            scale,
        );
        // The sprite pitches along its screen X axis. Project the hub using
        // the same arch, then add only suspension motion in chassis space.
        let arch = body.lss[0] + tilt * p.0;
        let spec = &CARS[id];
        let corner = spec.corner(k);
        let mount = ride.z + ride.pitch * corner.0 + ride.roll * corner.1;
        let stroke = (ride.wheels[k].z - mount).clamp(-spec.travel, spec.travel);
        wheel.lss[0] = arch + stroke * PX * up;
        wheel.lss[3] = body.lss[3] - 1.;
        wheel.misc[2] = 224;
        if matches!(id, 0 | 2 | 19 | 24) {
            wheel.tint = [255, 190, 84, 255];
        }
        if (k % 2 == 0) == ((theta + car.wheel_angle(&CARS[id], k)).cos() > 0.) {
            wheel.tint = [54, 50, 59, 255];
        }
        if matches!(id, 4 | 25) {
            let tire = if id == 25 { 1.135 } else { 1.045 };
            wheel.lss[1] *= tire;
            wheel.misc[0] = 16 - (p.0 / tire).round() as i16;
            wheel.misc[1] =
                16 - ((p.1 * q - (if id == 25 { 13. } else { 12.5 }) * up) / tire).round() as i16;
        }
        // The resting tire fills the arch in the original body sprites.
        // Keep a dark half-cell there behind the moving tire at full lock.
        if (k % 2 == 0) != (cs > 0.) {
            let sheet = &a.sprites.sheets[a.sprites.sheet("wheel").unwrap()];
            let mut well = wheel;
            well.rect = sheet.cell(0, sheet.dir(0, theta), 0);
            well.rect[3] = 21;
            well.tint = [20, 18, 26, 255];
            well.lss[0] = arch;
            well.lss[3] = body.lss[3] - 3.;
            if r.is_some() {
                out.push(well);
            }
        }
        out.push(wheel);
    }
}
fn portrait(a: &Assets, out: &mut Vec<Quad>, id: usize, anchor: [f32; 2], hero: bool) {
    let sheet = ["classics", "groupb", "modern", "millennium", "legends"][id / PAGE];
    let sheet = &a.sprites.sheets[a.sprites.sheet(sheet).unwrap()];
    let i = (id % PAGE) as u32;
    let cell = if id >= LEGENDS {
        let mut pair = sheet.cell(0, i, 0);
        pair[2] *= 2;
        pair
    } else {
        sheet.cell(0, i / 2, i % 2)
    };
    let bottom = if hero {
        anchor[1] + 126.
    } else {
        anchor[1] + 31.
    };
    let base = [
        354, 354, 693, 693, 1039, 1039, 341, 341, 696, 696, 1047, 1047, 358, 358, 714, 714, 1075,
        1075, 348, 348, 716, 716, 1070, 1070, 594, 1234,
    ][id]
        - cell[1] as i32
        + sheet.at[1] as i32;
    let mut shade = pic(
        [anchor[0], bottom - 4.],
        frame(a, "footprint"),
        [64, 4],
        if hero { 4.65 } else { 1.21 },
    );
    shade.lss[3] = 0.;
    out.push(shade);
    let mut q = if hero {
        let scale = if id >= 2 * PAGE { 0.85 } else { 0.9 };
        pic(
            [anchor[0], bottom],
            cell,
            [(cell[2] / 2) as i16, base as i16],
            scale * 724. / cell[2] as f32,
        )
    } else {
        let cards = &a.sprites.sheets[a.sprites.sheet("cards").unwrap()];
        let small = cards.cell(0, id as u32 / 13, id as u32 % 13);
        let baseline = (174. * base as f32 / cell[2] as f32).round() as i16;
        pic([anchor[0], bottom], small, [87, baseline], 1.)
    };
    q.lss[3] = 64.;
    out.push(q);
}
pub fn garage(a: &Assets, out: &mut Vec<Quad>, id: usize) {
    let page = id / PAGE * PAGE;
    for i in page..(page + PAGE).min(CARS.len()) {
        portrait(
            a,
            out,
            i,
            [
                128. + (if page == LEGENDS { 612. } else { 204. }) * (i - page) as f32 - 640.,
                if page == LEGENDS { 230. } else { 205. },
            ],
            false,
        );
    }
    portrait(a, out, id, [-252., -51.], true);
}
pub fn race(
    r: &snowdrop::render::Renderer,
    a: &Assets,
    out: &mut Vec<Quad>,
    id: usize,
    car: &Car,
    ground: f32,
) {
    draw(
        Some(r),
        a,
        out,
        id,
        car,
        car.yaw + crate::world::ANGLE,
        car.pos.px(),
        1.,
        false,
        ground,
    );
}
/// A contact sheet from the actual driving projection in both directions.
#[cfg(not(target_arch = "wasm32"))]
pub fn lineup(a: &Assets, out: &std::path::Path) {
    let rear = std::env::args().nth(2).as_deref() == Some("--field");
    for (name, ids) in [
        ("lineup", &[4, 0, 1, 2, 3, 5][..]),
        ("legends", &[24, 25]),
        ("group-b", &[6, 7, 8, 9, 10, 11]),
        ("modern", &[12, 13, 14, 15, 16, 17]),
        ("millennium", &[18, 19, 20, 21, 22, 23]),
    ] {
        let mut ui = snowdrop::ui::Ui::default();
        let (w, h) = (1440, 340 * ids.len().div_ceil(2));
        let mut buf = vec![255u8; w * h * 4];
        for (n, id) in ids.iter().copied().enumerate() {
            let x = (n % 2 * 720) as f32;
            let y = (n / 2 * 340) as f32;
            let [_, r, g, b] = [
                0xd55563u32,
                0x236963,
                0x475482,
                0xc57836,
                0x447498,
                0x984956,
            ][n]
                .to_be_bytes();
            ui.rect(x, y, 720., 340., [r, g, b, 255]);
            ui.text(
                x + 30.,
                y + 26.,
                2.,
                [255, 247, 218, 255],
                &format!(
                    "{:02}  /  {}  {}",
                    id + 1,
                    crate::physics::CARS[id].make,
                    crate::physics::CARS[id].name
                ),
            );
            for (u, yaw) in [
                (
                    184.,
                    if rear {
                        -std::f32::consts::FRAC_PI_2
                    } else {
                        2.34
                    },
                ),
                (536., -0.8),
            ] {
                let parked = rear && u < 200.;
                let mut parts = vec![];
                draw(
                    None,
                    a,
                    &mut parts,
                    id,
                    &Car::default(),
                    yaw,
                    [x + u, y + 221.],
                    2.,
                    parked,
                    0.,
                );
                let (n, _, _) = heading(yaw, parked);
                with_frame(id, parked, n, |body| {
                    for (idx, q) in parts[1..].iter().enumerate().rev() {
                        let [l, t, w, h] = q.rect.map(usize::from);
                        for j in 0..h {
                            for i in 0..w {
                                let k = ((t + j) * a.sprites.atlas_w as usize + l + i) * 4;
                                let pixel = if idx == 0 {
                                    let start = j * ROW + i * 4;
                                    &body[start..start + 4]
                                } else {
                                    &a.sprites.atlas[k..k + 4]
                                };
                                if pixel[3] > 0 {
                                    ui.rect(
                                        q.anchor[0] + (i as f32 - q.misc[0] as f32) * 2.,
                                        q.anchor[1] + (j as f32 - q.misc[1] as f32) * 2.,
                                        2.,
                                        2.,
                                        [0, 1, 2, 3].map(|i| {
                                            (pixel[i] as u16 * q.tint[i] as u16 / 255) as u8
                                        }),
                                    );
                                }
                            }
                        }
                    }
                });
            }
        }
        let font = snowdrop::ui::font_picture();
        for q in ui.quads {
            let [x, y, l, t] = q.rect.map(|p| p as usize);
            let a = q.colour[3] as u32;
            for v in y..y + t {
                for u in x..x + l {
                    if q.uv[2] > 0. {
                        let row = (v - y) * 7 / t;
                        let col = q.uv[0] as usize + (u - x) * 5 / l;
                        if font[row * snowdrop::ui::FONT_SIZE.0 as usize + col] == 0 {
                            continue;
                        }
                    }
                    for c in 0..3 {
                        let p = &mut buf[(v * w + u) * 4 + c];
                        *p = ((*p as u32 * (255 - a) + q.colour[c] as u32 * a) / 255) as u8;
                    }
                }
            }
        }
        snowdrop::app::save_shot(
            &out.join(if rear {
                format!("rear-{name}.png")
            } else {
                format!("{name}.png")
            }),
            &buf,
            w as u32,
            h as u32,
            1,
        )
        .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headings_wrap_at_full_turn() {
        for (parked, count, offset) in [(true, TURN, 2.46), (false, DRIVE, 0.)] {
            for i in 0..count {
                let yaw = offset + TAU * i as f32 / count as f32;
                assert_eq!(heading(yaw, parked).0, i);
                assert_eq!(heading(yaw - TAU, parked).0, i);
            }
        }
    }

    #[test]
    fn airborne_hubs_follow_the_rendered_arch() {
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut quads = vec![];
        for (id, spec) in CARS.iter().enumerate() {
            for yaw in [-0.71, 0.38, 1.57, 2.45, 3.14, 4.12] {
                let (_, theta, squash) = heading(yaw, false);
                let up = (1. - squash * squash).sqrt();
                for travel in [-spec.travel, 0., spec.travel * 1.2] {
                    let mut car = Car::default();
                    let ride = &mut car.ride;
                    ride.z = 3.48;
                    ride.pitch = -0.58;
                    ride.roll = 0.11;
                    for k in 0..4 {
                        let V(x, y) = spec.corner(k);
                        ride.wheels[k].z = ride.z + x * ride.pitch + y * ride.roll + travel;
                    }
                    quads.clear();
                    draw(None, &a, &mut quads, id, &car, yaw, [0.; 2], 1., false, 0.);
                    let hubs = &quads[quads.len() - 4..];
                    for (k, hub) in hubs.iter().enumerate() {
                        let col = 85 + (contact(id, k).rot(theta).0 * PX).round() as i32;
                        let arch = quads[1 + col as usize].lss[0];
                        let delta = hub.lss[0] - arch;
                        assert!(
                            (delta - travel.min(spec.travel) * PX * up).abs() < 0.2,
                            "car {id}, hub {k}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn steering_and_spin_select_independent_wheel_sprites() {
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut game = crate::Game::new(&a);
        game.traffic = false;
        game.selected = 4;
        game.start(&a);
        let s = game.spec();
        let frame = |car: &Car, k| wheel_frame(&a, car, 4, k, 0.);
        let straight = frame(&game.car, 0);
        for sign in [1., -1.] {
            game.tick(
                0.5,
                Input {
                    steer: sign,
                    ..Default::default()
                },
            );
            let c = &game.car;
            let inside = usize::from(sign > 0.);
            assert!(c.wheel_angle(s, inside) * sign > c.wheel_angle(s, 1 - inside) * sign);
            assert!(c.wheel_angle(s, 1 - inside) * sign > 0.);
            assert_ne!(frame(c, 0)[1], straight[1]);
            assert_ne!(frame(c, 1)[1], straight[1]);
            assert_eq!(frame(c, 2), straight);
            assert_eq!(frame(c, 3), straight);
            assert_eq!(c.rotation, [0.; 4]);
        }
        let c = &mut game.car;
        c.vel = V::dir(c.yaw) * 7.;
        for _ in 0..30 {
            c.step(
                s,
                Input {
                    hand: true,
                    ..Default::default()
                },
                [0.; 4],
                [1.; 4],
            );
        }
        assert_eq!(c.rotation[2..], [0.; 2]);
        assert_ne!(frame(c, 0)[0], straight[0]);
        assert_ne!(frame(c, 1)[0], straight[0]);
        c.wheel_speed[0] = 20.;
        assert!(frame(c, 0)[0] >= straight[0] + 32 * 32);
    }
}

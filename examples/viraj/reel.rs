// Deterministic gameplay capture. This mode alone uses the external ffmpeg tool.
use super::*;
use std::io::Write;
use std::process::{Command, Stdio};
// Controlled setups for capture and for the end-to-end collision tests.
pub fn overtake(g: &mut Game, a: &Assets) {
    g.traffic = true;
    g.start(a);
    g.time = 0.;
    let r = &mut g.rivals[0];
    r.lane = 0.46;
    r.car = g.road.start(13.);
    r.car.pos = r.car.pos + physics::V::dir(r.car.yaw).right() * r.lane;
}
pub fn verge(g: &mut Game, a: &Assets) {
    g.traffic = false;
    g.start(a);
    g.time = 0.;
    let at = g.road.at(49.);
    g.car = g.road.start(at.s);
    g.camera = g.car.pos;
    g.progress = at.s;
    g.car.yaw += 0.36;
    g.car.vel = physics::V::dir(g.car.yaw) * 19.;
}
pub fn record(a: &Assets, g: &mut Game, r: &mut Renderer, modern: bool) {
    let mut pipe = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1280x720",
            "-r",
            "60",
            "-i",
            "pipe:0",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "out/viraj/picture.mp4",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    let mut pcm = std::fs::File::create("out/viraj/motor.f32").unwrap();
    let mut synth = sound::Synth::default();
    let mut samples = [0.; 800];
    const FRAMES: usize = 240;
    for frame in 0..9 * FRAMES {
        if frame % FRAMES == 0 {
            let shot = frame / FRAMES;
            if modern {
                let (stage, car, jump) = [
                    (5, 12, 0),
                    (6, 13, 3),
                    (5, 14, 4),
                    (6, 15, 7),
                    (5, 16, 6),
                    (6, 17, 13),
                    (5, 12, 11),
                    (6, 14, 15),
                    (5, 13, 13),
                ][shot];
                g.road = track::Road::stage(stage);
                g.selected = car;
                g.traffic = false;
                g.start(a);
                g.time = 0.;
                let approach = g.road.crests[jump].0 - 39.;
                for _ in 0..18000 {
                    if g.progress >= approach {
                        break;
                    }
                    g.tick(1. / 60., g.pilot());
                }
            } else {
                g.selected = [6, 7, 8, 9, 10, 11, 7, 4, 6][shot];
                g.road = track::Road::stage([0, 2, 3, 4, 1, 2, 0, 0, 0][shot]);
                g.traffic = shot == 0;
                match shot {
                    7 => overtake(g, a),
                    8 => verge(g, a),
                    _ => g.start(a),
                }
                g.time = 0.;
                for _ in 0..[78, 1770, 910, 1890, 710, 275, 150, 88, 0][shot] {
                    let cmd = if shot == 6 {
                        Input {
                            gas: 1.,
                            ..Default::default()
                        }
                    } else {
                        g.pilot()
                    };
                    g.tick(1. / 60., cmd);
                }
            }
        }
        let cmd = if modern {
            g.pilot()
        } else if frame >= 8 * FRAMES && frame < 8 * FRAMES + 64 {
            Input::default()
        } else if (6..8).contains(&(frame / FRAMES)) && g.car.damage.total() == 0. {
            Input {
                gas: 1.,
                ..Default::default()
            }
        } else {
            g.pilot()
        };
        g.tick(1. / 60., cmd);
        paint(r, g, a, None);
        pipe.stdin
            .as_mut()
            .unwrap()
            .write_all(&r.read_picture())
            .unwrap();
        synth.fill(&mut samples, sound::parameters(g));
        pcm.write_all(bytemuck::cast_slice(&samples)).unwrap();
    }
    drop(pcm);
    assert!(pipe.wait().unwrap().success());
    assert!(Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-i",
            "out/viraj/picture.mp4",
            "-f",
            "f32le",
            "-ar",
            "48000",
            "-ac",
            "1",
            "-i",
            "out/viraj/motor.f32",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-af",
            "afade=t=out:st=35.75:d=0.25",
            "-movflags",
            "+faststart",
            if modern {
                "out/viraj/Modern.mp4"
            } else {
                "out/viraj/Viraj.mp4"
            }
        ])
        .status()
        .unwrap()
        .success());
}

// Same race renderer as the main window, with a tighter follow camera for the tires.
pub fn motion(a: &Assets, g: &mut Game, r: &mut Renderer) {
    let mut pipe = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1280x720",
            "-r",
            "60",
            "-i",
            "pipe:0",
            "-vf",
            "crop=320:180:480:258,scale=960:540:flags=neighbor",
            "-c:v",
            "libx264",
            "-crf",
            "15",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "out/viraj/Wheels.mp4",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    g.selected = 4;
    g.traffic = false;
    g.start(a);
    for f in 0..540 {
        let cmd = if f < 330 {
            let steer = match f {
                15..=56 => -1.,
                61..=110 => 1.,
                116..=146 => -1.,
                _ => 0.,
            };
            Input {
                steer,
                gas: if f >= 180 { 0.72 } else { 0. },
                ..Default::default()
            }
        } else {
            if f == 330 {
                g.selected = 2;
                g.start(a);
                g.time = 0.;
                for _ in 0..260 {
                    g.tick(1. / 60., g.pilot());
                }
            }
            g.pilot()
        };
        g.tick(1. / 60., cmd);
        g.camera = g.car.pos;
        paint(r, g, a, None);
        pipe.stdin
            .as_mut()
            .unwrap()
            .write_all(&r.read_picture())
            .unwrap();
    }
    assert!(pipe.wait().unwrap().success());
}

// Capture the solo switchbacks, then the run out of the start gate.
pub fn turns(a: &Assets, g: &mut Game, r: &mut Renderer) {
    let mut pipe = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1280x720",
            "-r",
            "60",
            "-i",
            "pipe:0",
            "-vf",
            "crop=384:216:448:240,scale=1152:648:flags=neighbor",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "15",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "out/viraj/911-turns.mp4",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    g.start_turns(a,4);
    for f in 0..26 * 60 {
        if f == 19 * 60 {
            g.start(a);
            g.turn_demo = true;
            g.time = 0.;
        }
        g.tick(1. / 60., Input::default());
        paint(r, g, a, None);
        pipe.stdin
            .as_mut()
            .unwrap()
            .write_all(&r.read_picture())
            .unwrap();
    }
    assert!(pipe.wait().unwrap().success());
}

// Portrait camera negative, including a cut in mid-flight between two eras.
// Durations are in frames at 60 Hz. Shoot slow motion at the physics tick
// rate instead of interpolating the painted sprite frames in post.
pub fn short(a: &Assets, g: &mut Game, r: &mut Renderer) {
    use physics::V;
    let mut pipe = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1280x720",
            "-r",
            "60",
            "-i",
            "pipe:0",
            "-vf",
            "crop=720:720",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "11",
            "-pix_fmt",
            "yuv420p",
            "out/viraj/short-camera.mp4",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    let mut audio = std::fs::File::create("out/viraj/short-engine.f32").unwrap();
    let mut synth = sound::Synth::default();
    let mut samples = [0.; 800];
    // Car, stage, distance, initial speed, frame count, ticks per frame,
    // preroll ticks, initial body angle relative to the velocity vector.
    let shots = [
        (7, 5, 961., 32., 120, 2, 68, 0.),
        (7, 0, 1007., 14., 120, 4, 91, -0.13),
        (6, 4, 403., 22., 60, 4, 83, -0.12),
        (9, 3, 382., 25., 60, 4, 128, 0.),
        (10, 6, 1293., 30., 60, 3, 143, 0.),
        (11, 0, 156., 18., 60, 4, 135, -0.28),
        (9, 0, 793., 15., 120, 4, 65, 0.19),
        (8, 5, 62., 37., 120, 3, 0, 0.),
        (12, 5, 62., 37., 120, 3, 360, 0.),
        (13, 6, 689., 32., 90, 4, 100, 0.),
        (14, 6, 2526., 28., 30, 4, 132, 0.),
        (15, 4, 1160., 19., 60, 4, 156, -0.22),
        (16, 2, 347., 26., 60, 4, 117, 0.),
        (17, 3, 1126., 25., 60, 4, 159, 0.),
        (14, 0, 905., 13., 90, 4, 60, 0.24),
        (10, 6, 1066., 31., 30, 3, 135, 0.),
        (8, 5, 2151., 29., 30, 3, 138, 0.),
        (6, 5, 2151., 29., 30, 3, 228, 0.),
        (7, 5, 61., 34., 150, 4, 54, 0.),
    ];
    let mut count = 0;
    for (i, (car, stage, start, speed, frames, ticks, warm, drift)) in shots.into_iter().enumerate()
    {
        g.selected = car;
        g.road = track::Road::stage(stage);
        g.traffic = false;
        g.start(a);
        g.time = 4.;
        g.clock = 4.;
        g.progress = start;
        g.sector = (start * track::SECTORS as f32 / g.road.length) as usize;
        g.car = g.road.start(start);
        g.car.vel = V::dir(g.car.yaw) * speed;
        g.car.yaw += drift;
        let drive = |g: &mut Game, n: usize| {
            for _ in 0..n {
                let cmd = if drift == 0. {
                    Input {
                        gas: 1.,
                        ..Default::default()
                    }
                } else {
                    g.pilot()
                };
                g.tick(physics::DT, cmd);
            }
        };
        drive(g, warm);
        for f in 0..frames {
            drive(g, ticks);
            let d = f as f32 / (frames - 1) as f32 - 0.5;
            let lead = match i {
                0 | 7 | 8 => 0.,
                2 | 4 | 10 | 12 | 15 => -d * 6.,
                18 => -d * 5. - ((d - 0.26) * 49.).max(0.),
                _ => -d * 2.7,
            };
            let v = g.car.vel;
            let flight = g.car.ride.z.max(0.);
            let offset = V(0., -1.42 - flight * 0.91).rot(-world::ANGLE);
            g.camera = g.car.pos + v * (lead / v.len().max(1.)) + offset;
            if f % 30 == 0 || f == frames - 1 {
                println!(
                    "{} {} {} {:.1} yaw {:.0} z {:.2} hit {:.2} damage {:.2}",
                    count,
                    i,
                    f,
                    g.progress,
                    (g.car.yaw + world::ANGLE).to_degrees(),
                    flight,
                    g.car.ride.impact,
                    g.car.damage.total()
                );
            }
            world::paint_clean(r, g, a);
            pipe.stdin
                .as_mut()
                .unwrap()
                .write_all(&r.read_picture())
                .unwrap();
            synth.fill(&mut samples, sound::parameters(g));
            audio.write_all(bytemuck::cast_slice(&samples)).unwrap();
            count += 1;
        }
    }
    assert!(pipe.wait().unwrap().success());
}

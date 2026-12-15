//! `--bench`: the autopilot drives whole stages without a window and says PASS or FAIL.
use crate::{
    gpu,
    game::{Game, Mode},
    paint, renderer, track, SIZE,
};
#[cfg(not(target_os = "macos"))]
use crate::{navigator, sound};
use snowdrop::{assets::Assets, render};
use std::path::Path;

pub const HELP: &str = "Aegean Rally
  (no flags)            play in a window
  --bench               no window: the autopilot drives all ten stages, PASS or FAIL for each,
                        a picture of each in out/viraj/; exit code 1 after a FAIL
    --stage N           only stage N
    --wav FILE          the sound of that stage (stage 3 unless told otherwise) as a WAV
  --preview [--stages]  no window: pictures for the README and for checking the art, in out/viraj/
  --smoke               open a window for a moment and close it";

const FRAME: f32 = 1. / 60.;
/// One car a stage, from every class.
const CARS: [usize; 10] = [4, 5, 7, 2, 9, 12, 13, 24, 15, 19];

fn value(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip_while(|a| a != flag);
    args.next()?;
    Some(args.next().unwrap_or_default())
}

/// True when every stage was driven to its finish.
pub fn run(a: &Assets, g: &mut Game) -> bool {
    let known = ["--bench", "--stage", "--wav"];
    if let Some(odd) = std::env::args().find(|s| s.starts_with("--") && !known.contains(&s.as_str())) {
        println!("--bench does not know {odd}\n{HELP}");
        return false;
    }
    let wav = value("--wav");
    let only = match value("--stage") {
        Some(n) => match n.parse::<usize>() {
            Ok(n) if (1..=track::STAGES.len()).contains(&n) => Some(n - 1),
            _ => {
                println!("--stage takes a number from 1 to {}", track::STAGES.len());
                return false;
            }
        },
        None => wav.as_ref().map(|_| 2),
    };
    let out = Path::new("out/viraj");
    std::fs::create_dir_all(out).unwrap();
    // The driving needs no GPU, only the pictures do.
    let mut draw = match pollster::block_on(render::open_gpu(&gpu(), None)) {
        Ok((adapter, device, queue)) => Some(renderer(a, &adapter, device, queue, None)),
        Err(e) => {
            println!("no pictures: {e}");
            None
        }
    };
    let mut fine = true;
    for stage in (0..track::STAGES.len()).filter(|s| only.is_none_or(|o| o == *s)) {
        g.road = track::Road::stage(stage);
        g.selected = CARS[stage];
        g.traffic = false;
        g.start(a);
        let mut tape = wav.as_ref().map(|_| Tape::new());
        let (mut jumps, mut flying, mut drawn) = (0, false, false);
        for _ in 0..24000 {
            g.tick(FRAME, g.pilot());
            let air = g.car.ride.air > 0.14;
            jumps += (air && !flying) as u32;
            flying = air;
            if !drawn && g.progress > 125. {
                drawn = true;
                if let Some(r) = &mut draw {
                    paint(r, g, a, None);
                    r.wait();
                    let file = out.join(format!("bench-{}.png", stage + 1));
                    snowdrop::app::save_shot(&file, &r.read_picture(), SIZE.0, SIZE.1, 1).unwrap();
                }
            }
            if let Some(tape) = &mut tape {
                tape.frame(g);
            }
            if g.mode == Mode::Finish {
                break;
            }
        }
        let ok = g.mode == Mode::Finish && !g.missed_gate;
        fine &= ok;
        println!(
            "{} stage {:2} {:13} {:.0} of {:.0} m in {:.1} s, {jumps} jumps, damage {:.0}%",
            if ok { "PASS" } else { "FAIL" },
            stage + 1,
            track::STAGES[stage],
            g.progress.min(g.road.length),
            g.road.length,
            g.time,
            g.car.damage.total().min(1.) * 100.,
        );
        if let (Some(tape), Some(file)) = (tape, &wav) {
            match tape.save(Path::new(file)) {
                Ok(()) => println!("sound saved in {file}"),
                Err(e) => {
                    println!("FAIL sound: {file}: {e}");
                    fine = false;
                }
            }
        }
    }
    fine
}

/// What a player would have heard, kept instead of played.
#[cfg(not(target_os = "macos"))]
struct Tape {
    out: sound::Output,
    heard: rodio::mixer::MixerSource,
    nav: navigator::Navigator,
    held: Vec<i16>,
}
#[cfg(not(target_os = "macos"))]
impl Tape {
    fn new() -> Self {
        let (out, heard) = sound::Output::silent();
        Self {
            out,
            heard,
            nav: Default::default(),
            held: vec![],
        }
    }
    fn frame(&mut self, g: &mut Game) {
        if let Some(line) = self.nav.update(g) {
            navigator::speak(&line);
        }
        // Always the first song, so two recordings can be compared.
        self.out.update(sound::parameters(g), sound::music_gain(g), g.copilot_gain(), Some(0));
        let samples = self.heard.by_ref().take(2 * 800);
        self.held.extend(samples.map(|v| (v.clamp(-1., 1.) * 32767.) as i16));
    }
    fn save(&self, file: &Path) -> std::io::Result<()> {
        let data: &[u8] = bytemuck::cast_slice(&self.held);
        let mut wav = Vec::with_capacity(44 + data.len());
        wav.extend(b"RIFF");
        wav.extend((36 + data.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        for v in [1u16, 2] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(48000u32.to_le_bytes());
        wav.extend((48000u32 * 4).to_le_bytes());
        for v in [4u16, 16] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(b"data");
        wav.extend((data.len() as u32).to_le_bytes());
        wav.extend(data);
        std::fs::write(file, wav)
    }
}

/// The Mac output plays music through NSSound, which cannot be recorded.
#[cfg(target_os = "macos")]
struct Tape;
#[cfg(target_os = "macos")]
impl Tape {
    fn new() -> Self {
        Self
    }
    fn frame(&mut self, _: &mut Game) {}
    fn save(&self, _: &Path) -> std::io::Result<()> {
        Err(std::io::Error::other("not available on macOS"))
    }
}

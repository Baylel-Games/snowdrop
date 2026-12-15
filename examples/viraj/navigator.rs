// Road warnings and grade cards share a single source with the spoken notes.
use crate::{
    game::{Game, Mode},
    physics::V,
    track::Turn,
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Warning {
    Recovered,
    WrongWay,
    Air,
    Finish,
    Bumps,
    Crest(f32),
    Jump(f32),
}

#[derive(Default)]
pub struct Notes {
    warning: Option<(Warning, f32)>,
    pub turns: Option<(Turn, Option<Turn>)>,
}
impl Notes {
    pub fn read(g: &Game) -> Self {
        use Warning::*;
        let road = &g.road;
        let h = road.nearest(g.car.pos);
        let speed = g.car.vel.len();
        // Allow for the distance prefix and a reaction window at racing speed.
        let look = (speed * 2.9).clamp(35., 100.);
        if g.recovery > 0. || V::dir(g.car.yaw).dot(h.dir) < -0.25 {
            return Self {
                warning: Some((if g.recovery > 0. { Recovered } else { WrongWay }, 0.)),
                turns: None,
            };
        }
        let remaining = road.length - h.s;
        let wash = road.along(road.bumps[0]) - h.s;
        let crest = road
            .crests
            .iter()
            .map(|(x, _, _)| road.along(*x))
            .filter(|&s| s >= h.s - 3.)
            .fold(f32::INFINITY, f32::min);
        let to_bumps = wash - road.bumps[1];
        let to_crest = crest - h.s;
        // The coastal stage puts the first crest only four metres beyond
        // the rough section. Once on the bumps, show the next hazard.
        let warning = if g.car.ride.air > 0.14 {
            Some((Air, g.car.ride.air))
        } else if remaining < 90. && !road.crests.iter().any(|&(s, _, _)| road.along(s) > h.s) {
            Some((Finish, remaining.max(0.)))
        } else if to_bumps > 0. && to_bumps < look && to_bumps < to_crest {
            Some((Bumps, to_bumps))
        } else if to_crest < look {
            Some((
                if road.route >= 4 {
                    Jump(crest)
                } else {
                    Crest(crest)
                },
                to_crest,
            ))
        } else if to_bumps <= 0. && wash >= -road.bumps[1] {
            Some((Bumps, 0.))
        } else {
            None
        };
        Self {
            warning,
            turns: road.pace_notes(h.s, speed),
        }
    }
    pub fn label(&self) -> String {
        use Warning::*;
        let Some((kind, d)) = self.warning else {
            return String::new();
        };
        let name = match kind {
            Recovered => return "RECOVERED  +2 S".into(),
            WrongWay => return "WRONG WAY".into(),
            Air => return format!("AIR TIME  {d:.2} S"),
            Finish => return format!("FINISH  {d:.0} M"),
            Bumps => "BUMPS",
            Crest(_) => "CREST",
            Jump(_) => "JUMP",
        };
        if d <= 0. || (kind != Bumps && d < 4.) {
            name.into()
        } else {
            format!("{name}  {:.0} M", d.ceil())
        }
    }
}

#[derive(Default)]
pub struct Navigator {
    run_id: u32,
    last_turn: Option<f32>,
    last_warning: Option<Warning>,
    bumps_called: bool,
    countdown: Option<i32>,
    active: bool,
    ready: f32,
    pit: Option<usize>,
    serviced: bool,
}
fn turn_text(t: Turn) -> String {
    let side = if t.right { "Right" } else { "Left" };
    let grade = ["one", "two", "three", "four", "five", "six"][t.grade as usize - 1];
    format!("{side} {grade}")
}
impl Navigator {
    // None leaves playback alone. Empty text cancels a call on pause or mute.
    pub fn update(&mut self, g: &Game) -> Option<String> {
        if self.run_id != g.run_id {
            *self = Self {
                run_id: g.run_id,
                active: self.active,
                ..Default::default()
            };
        }
        if g.copilot_gain() == 0. || !matches!(g.mode, Mode::Start | Mode::Race) {
            self.ready = 0.;
            return std::mem::take(&mut self.active).then(String::new);
        }
        self.active = true;
        if g.time < 0.7 {
            let n = (-g.time).ceil().clamp(0., 3.) as i32;
            if self.countdown == Some(n) {
                return None;
            }
            self.countdown = Some(n);
            let line = ["Go!", "One", "Two", "Three"][n as usize];
            self.ready = g.time + duration(line);
            return Some(line.into());
        }
        if g.car.reverse {
            return None;
        }
        if g.service.repaired > 0. && !self.serviced {
            self.serviced = true;
            self.ready = g.time + duration("Repairs complete. Go!");
            return Some("Repairs complete. Go!".into());
        }
        if g.service.elapsed > 0. {
            self.serviced = false;
            return None;
        }
        if let Some(line) = self.call(Notes::read(g), g.time, g.car.vel.len()) {
            return Some(line);
        }
        if let Some((i, d)) = g.pit_ahead() {
            if self.pit != Some(i) && d > 0. && g.time > self.ready && g.car.damage.total() > 0. {
                self.pit = Some(i);
                self.serviced = false;
                self.ready = g.time + duration("Service ahead");
                return Some("Service ahead".into());
            }
        }
        None
    }
    fn call(&mut self, notes: Notes, time: f32, speed: f32) -> Option<String> {
        use Warning::*;
        if let Some((kind, distance)) = notes.warning {
            if kind != Air
                && self.last_warning != Some(kind)
                && !(kind == Bumps && self.bumps_called)
            {
                if time < self.ready && !matches!(kind, WrongWay | Recovered) {
                    return None;
                }
                self.last_warning = Some(kind);
                self.bumps_called |= kind == Bumps;
                let spoken = match kind {
                    Recovered => "Recovered. Two second penalty.",
                    WrongWay => "Wrong way!",
                    Finish => "Finish!",
                    Bumps => "Bumps!",
                    Crest(_) => "Crest!",
                    Jump(_) => "Jump!",
                    Air => unreachable!(),
                };
                // Read the current along-road distance, even if another note
                // occupied the radio when the hazard first came into view.
                let mut line = spoken.to_owned();
                if distance >= 10. && matches!(kind, Crest(_) | Jump(_) | Bumps | Finish) {
                    let metres = ((distance / 10.).round() as u32).clamp(1, 10) * 10;
                    let full = format!("{metres} metres, {spoken}");
                    if distance >= speed * duration(&full) {
                        line = full;
                    }
                }
                self.ready = time + duration(&line);
                return Some(line);
            }
        } else if matches!(self.last_warning, Some(Recovered | WrongWay)) {
            self.last_warning = None;
        }
        if time < self.ready {
            return None;
        }
        let (turn, next) = notes.turns?;
        let mut line = String::new();
        if self.last_turn.is_none_or(|s| s < turn.entry) {
            line = turn_text(turn);
            self.last_turn = Some(turn.entry);
        }
        if let Some(t) = next {
            if self.last_turn.is_none_or(|s| s < t.entry) {
                line.push_str(if line.is_empty() { "Into " } else { " into " });
                line.push_str(&turn_text(t));
                self.last_turn = Some(t.entry);
            }
        }
        if line.is_empty() {
            return None;
        }
        self.ready = time + duration(&line);
        Some(line)
    }
}

include!("pace_bank.rs");
const PCM: &[u8] = include_bytes!("art/pace.pcm");

fn clip(line: &str) -> &'static [u8] {
    let Some(&(_, start, len)) = CLIPS.iter().find(|c| c.0.eq_ignore_ascii_case(line)) else {
        debug_assert!(line.is_empty(), "Missing co-driver line {line}");
        return &[];
    };
    &PCM[2 * start..2 * (start + len)]
}

// The second take includes "into", pronounced as one phrase with the turn.
fn parts(line: &str) -> [&'static [u8]; 2] {
    match line.find(" into ") {
        Some(i) => [clip(&line[..i]), clip(&line[i + 1..])],
        None => [clip(line), &[]],
    }
}
fn duration(line: &str) -> f32 {
    parts(line).iter().map(|p| p.len()).sum::<usize>() as f32 / 48000. + 0.045
}
pub fn speak(line: &str) {
    let samples: Vec<f32> = parts(line)
        .into_iter()
        .flat_map(|p| p.chunks_exact(2))
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.)
        .collect();
    #[cfg(target_arch = "wasm32")]
    crate::web::speak(&samples);
    #[cfg(not(target_arch = "wasm32"))]
    crate::sound::speak(samples);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intercom_covers_turns_and_countdown() {
        for right in [true, false] {
            for grade in 1..=6 {
                let name = turn_text(Turn {
                    right,
                    grade,
                    entry: 0.,
                    exit: 1.,
                });
                let linked = format!("Right three into {name}");
                assert!(parts(&linked).iter().all(|p| !p.is_empty()));
                assert!(duration(&linked) > duration(&name));
            }
        }
        for word in ["Three", "Two", "One", "Go!"] {
            assert!((0.2..1.).contains(&duration(word)));
        }
        for &(name, _, _) in CLIPS {
            assert!(clip(name).len() > 4000);
        }
    }
    #[test]
    fn chains_and_hazards_are_announced_once() {
        let mut nav = Navigator::default();
        let a = Turn {
            entry: 45.,
            exit: 56.,
            right: true,
            grade: 3,
        };
        let b = Turn {
            entry: 70.,
            exit: 96.,
            right: false,
            grade: 1,
        };
        let pair = || Notes {
            turns: Some((a, Some(b))),
            warning: None,
        };
        assert_eq!(
            nav.call(pair(), 1., 0.).as_deref(),
            Some("Right three into Left one")
        );
        assert!(nav.call(pair(), 2., 0.).is_none());
        let next = || Notes {
            turns: Some((b, None)),
            warning: Some((Warning::Jump(110.), 24.)),
        };
        assert_eq!(
            nav.call(next(), 3., 10.).as_deref(),
            Some("20 metres, Jump!")
        );
        assert!(nav.call(next(), 4., 10.).is_none());
        assert_eq!(
            nav.call(
                Notes {
                    turns: None,
                    warning: Some((Warning::Jump(203.), 13.))
                },
                6.,
                20.
            )
            .as_deref(),
            Some("Jump!")
        );
    }
    #[test]
    fn hazards_have_complete_takes_and_do_not_cut_each_other_off() {
        for name in ["Crest!", "Bumps!", "Jump!", "Finish!"] {
            for metres in (10..=100).step_by(10) {
                let t = duration(&format!("{metres} metres, {name}"));
                assert!((1.3..2.5).contains(&t));
            }
        }
        let mut nav = Navigator::default();
        let note = |kind, d| Notes {
            turns: None,
            warning: Some((kind, d)),
        };
        assert_eq!(
            nav.call(note(Warning::Bumps, 31.), 1., 9.).as_deref(),
            Some("30 metres, Bumps!")
        );
        let crest = Warning::Crest(77.);
        assert!(nav.call(note(crest, 50.), 2., 14.).is_none());
        assert_eq!(
            nav.call(note(crest, 39.), 3., 15.).as_deref(),
            Some("40 metres, Crest!")
        );
        assert!(nav.call(note(crest, 10.), 5., 15.).is_none());
    }
    #[test]
    fn first_coastal_crest_does_not_wait_until_the_end_of_the_bumps() {
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&a);
        g.road = crate::track::Road::stage(2);
        g.car = g.road.start(39.);
        g.car.vel = V::dir(g.car.yaw) * 15.;
        let notes = Notes::read(&g);
        assert!(matches!(notes.warning, Some((Warning::Crest(_),d)) if d>27. && d<31.));
    }
    #[test]
    fn callout_pause_and_mute() {
        let assets = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&assets);
        let mut nav = Navigator::default();
        g.mode = Mode::Start;
        for (t, line) in [(-2.8, "Three"), (-1.7, "Two"), (-0.3, "One"), (0.1, "Go!")] {
            g.time = t;
            assert_eq!(nav.update(&g).as_deref(), Some(line));
            assert!(nav.update(&g).is_none());
        }
        g.mode = Mode::Pause;
        assert_eq!(nav.update(&g).as_deref(), Some(""));
        g.mode = Mode::Race;
        g.time = 1.;
        g.muted = true;
        assert!(nav.update(&g).is_none());
        g.muted = false;
        g.navigator = false;
        assert!(nav.update(&g).is_none());
    }
}

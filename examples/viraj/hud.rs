use crate::{game::*, physics::*, track::*, world::ANGLE};
use snowdrop::ui::{width, Colour, Ui};
const PAPER: Colour = [255, 247, 218, 255];
const INK: Colour = [16, 22, 36, 246];
const GOLD: Colour = [255, 194, 61, 255];
const POP: Colour = [255, 83, 55, 255];
const COOL: Colour = [160, 192, 209, 255];
const MINT: Colour = [106, 233, 196, 255];
fn stamp(t: f32) -> String {
    let n = (t.max(0.) * 100.) as u32;
    format!("{:02}:{:02}.{:02}", n / 6000, n / 100 % 60, n % 100)
}
fn middle(u: &mut Ui, x: f32, y: f32, k: f32, c: Colour, t: &str) {
    u.text(x - width(t, k) / 2., y, k, c, t);
}
fn logo(u: &mut Ui) {
    let a = [28, 54, 99, 99, 127, 99, 99];
    let e = [127, 96, 96, 126, 96, 96, 127];
    let glyphs = [
        a,
        e,
        [62, 99, 96, 111, 99, 99, 62],
        e,
        a,
        [99, 115, 123, 111, 103, 99, 99],
    ];
    for (offset, c) in [(2., GOLD), (0., INK)] {
        for (i, font) in glyphs.iter().enumerate() {
            for (j, &bits) in font.iter().enumerate() {
                for k in 0..7 {
                    if bits & (64 >> k) != 0 {
                        u.rect(
                            29. + (i * 8 + k) as f32 * 3.5 - j as f32 * 1.45 + offset,
                            18. + 5. * j as f32 + offset,
                            4.,
                            5.,
                            c,
                        );
                    }
                }
            }
        }
    }
    for i in 0..35 {
        for j in 0..3 {
            u.rect(
                201. + 7. * j as f32 - i as f32 * 0.29,
                18. + i as f32,
                5.,
                1.,
                [GOLD, POP, INK][j],
            );
        }
    }
    u.rect(19., 60., 55., 15., INK);
    middle(u, 46., 64., 1., PAPER, "R A L L Y");
}
use winit::keyboard::KeyCode;
const SLATE: Colour = [39, 51, 72, 255];
pub const ACTIONS: [(&str, &str, KeyCode); 4] = [
    ("RESUME", "ESC", KeyCode::Escape),
    ("RESTART STAGE", "R", KeyCode::KeyR),
    ("GARAGE", "G", KeyCode::KeyG),
    ("CONTROLS", "C", KeyCode::KeyC),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fader {
    Engine,
    Music,
    Copilot,
}
use Fader::*;
pub fn faders_visible(g: &Game) -> bool {
    !g.turn_demo && (g.mode == Mode::Garage || (g.mode == Mode::Pause && !g.show_controls))
}
impl Fader {
    // Shared layout for drawing, pointer capture and out-of-bounds drags.
    fn layout(self, mode: Mode) -> (f32, f32, f32) {
        let row = self as u8 as f32;
        if mode == Mode::Garage {
            (229., 26. + 20. * row, 175.)
        } else {
            (332., 142. + 21. * row, 174.)
        }
    }
    pub fn level(self, g: &Game) -> u8 {
        match self {
            Engine => g.engine_level,
            Music => g.music_level,
            Copilot => g.copilot_level,
        }
    }
    pub fn set(self, g: &mut Game, value: u8) {
        match self {
            Engine => g.engine_level = value.min(100),
            Copilot => {
                g.copilot_level = value.min(100);
                g.navigator = true;
            }
            Music => {
                g.music_level = value.min(100);
                g.music = true;
            }
        }
    }
    pub fn drag(self, g: &mut Game, x: f32) {
        let (left, _, w) = self.layout(g.mode);
        self.set(
            g,
            (((x - left - 68.) / (w - 104.)).clamp(0., 1.) * 100.).round() as u8,
        );
    }
    fn draw(self, g: &Game, u: &mut Ui) {
        let (x, y, w) = self.layout(g.mode);
        let (label, key, colour) = match self {
            Engine => ("ENGINE", "I", GOLD),
            Music => ("MUSIC", "J", MINT),
            Copilot => ("COPILOT", "N", [139, 194, 255, 255]),
        };
        let level = self.level(g);
        let muted = g.muted || (self == Music && !g.music) || (self == Copilot && !g.navigator);
        let tint = if muted || level == 0 { COOL } else { colour };
        u.rect(x, y - 8., w, 17., INK);
        u.rect(x + 3., y - 6., 13., 12., SLATE);
        middle(u, x + 10., y - 3., 1., tint, key);
        u.text(x + 20., y - 3., 1., PAPER, label);
        let start = x + 68.;
        let end = x + w - 36.;
        let knob = start + ((end - start) * level as f32 / 100.).round();
        u.rect(start, y - 2., end - start, 4., SLATE);
        u.rect(start, y - 2., knob - start, 4., tint);
        u.rect(knob - 3., y - 6., 7., 12., INK);
        u.rect(knob - 2., y - 5., 5., 10., tint);
        u.rect(knob, y - 3., 1., 6., INK);
        let value = if muted {
            "OFF".to_string()
        } else {
            format!("{level}%")
        };
        u.text(
            x + w - 4. - width(&value, 1.),
            y - 3.,
            1.,
            if muted { POP } else { tint },
            &value,
        );
    }
}
pub fn fader_hit(g: &Game, x: f32, y: f32) -> Option<Fader> {
    if !faders_visible(g) {
        return None;
    }
    [Engine, Music, Copilot].into_iter().find(|f| {
        let (left, mid, w) = f.layout(g.mode);
        (mid - y).abs() <= 8. && (left + 61. ..=left + w - 29.).contains(&x)
    })
}
fn mix(g: &Game, u: &mut Ui) {
    for f in [Engine, Music, Copilot] {
        f.draw(g, u);
    }
    let garage = g.mode == Mode::Garage;
    if !garage {
        u.rect(332., 113., 18., 14., SLATE);
        middle(u, 341., 117., 1., COOL, "M");
        u.text(360., 117., 1., PAPER, "MASTER");
        u.text(
            489.,
            117.,
            1.,
            if g.muted { POP } else { MINT },
            if g.muted { "OFF" } else { " ON" },
        );
    }
    let (x, y, w) = fx_bounds(g.mode);
    let on = g.effects && !g.muted;
    u.rect(x, y, w, 17., if garage { INK } else { SLATE });
    middle(
        u,
        x + w * 0.5,
        y + 5.,
        1.,
        if on { MINT } else { POP },
        if garage {
            "[K] FX"
        } else if on {
            "[K] FX ON"
        } else {
            "[K] FX OFF"
        },
    );
}

fn fx_bounds(mode: Mode) -> (f32, f32, f32) {
    if mode == Mode::Garage {
        (164., 59., 56.)
    } else {
        (332., 199., 174.)
    }
}

fn radio_bounds(mode: Mode) -> (f32, f32, f32, f32) {
    if mode == Mode::Garage {
        (19., 218., 290., 18.)
    } else {
        (134., 263., 372., 26.)
    }
}

pub fn menu_key(g: &Game, x: f32, y: f32) -> Option<KeyCode> {
    use KeyCode::*;
    if !matches!(g.mode, Mode::Garage | Mode::Pause) {
        return None;
    }
    if faders_visible(g) {
        for f in [Engine, Music, Copilot] {
            let (left, mid, w) = f.layout(g.mode);
            if (y - mid).abs() <= 8. && (left..left + w).contains(&x) {
                if fader_hit(g, x, y).is_some() {
                    return None;
                }
                return Some(if g.muted {
                    KeyM
                } else {
                    match f {
                        Engine => KeyI,
                        Music => KeyJ,
                        Copilot => KeyN,
                    }
                });
            }
        }
        let (left, top, w) = fx_bounds(g.mode);
        if (left..left + w).contains(&x) && (top..top + 17.).contains(&y) {
            return Some(if g.muted { KeyM } else { KeyK });
        }
        if g.mode == Mode::Pause && (332.0..506.).contains(&x) && (108.0..132.).contains(&y) {
            return Some(KeyM);
        }
    }
    let (left, top, w, h) = radio_bounds(g.mode);
    if (left..left + w).contains(&x) && (top..top + h).contains(&y) {
        return Some(if x >= left + w - 40. {
            KeyP
        } else if x >= left + w - 82. {
            KeyO
        } else if g.muted {
            KeyM
        } else if g.song_progress < 0. && g.music {
            return None;
        } else {
            KeyJ
        });
    }
    if g.mode == Mode::Pause {
        for i in 0..4 {
            let top = 108. + 28. * i as f32;
            if (top..top + 24.).contains(&y) {
                if (134.0..308.).contains(&x) {
                    return Some(ACTIONS[i].2);
                }
            }
        }
    }
    None
}

fn radio(g: &Game, u: &mut Ui) {
    use crate::sound::SONGS;
    let (x, y, w, h) = radio_bounds(g.mode);
    let mid = y + h / 2.;
    let right = x + w;
    let enabled = g.music && g.music_level > 0 && !g.muted;
    let accent = if enabled { MINT } else { POP };
    u.rect(x, y, w, h, INK);
    // Four LED columns follow playback rather than the frozen stage clock.
    for i in 0..4 {
        let phase = g.song_progress * 960. + i as f32 * 2.2;
        let height = if !enabled {
            2.
        } else {
            6. + (phase.sin() * 4.).round()
        };
        u.rect(
            x + 6. + 3. * i as f32,
            mid + 5. - height,
            2.,
            height,
            accent,
        );
    }
    let mut at = x + 24.;
    if g.mode == Mode::Pause {
        u.text(at, mid - 3., 1., accent, "RADIO");
        at += 38.;
    }
    u.text(
        at,
        mid - 3.,
        1.,
        accent,
        &format!("{:02}/{:02}", g.playlist.current() + 1, SONGS.len()),
    );
    let label = if g.muted {
        "MASTER MUTED  [M]"
    } else if !g.music || g.music_level == 0 {
        "MUSIC OFF  [J]"
    } else if g.radio_errors >= SONGS.len() {
        "RADIO OFFLINE"
    } else {
        SONGS[g.playlist.current()].1
    };
    u.text(at + 36., mid - 3., 1., PAPER, label);
    for (offset, label) in [(82., "[O] <"), (40., "> [P]")] {
        u.rect(right - offset, y, 40., h, SLATE);
        middle(u, right - offset + 20., mid - 3., 1., GOLD, label);
    }
    u.rect(x, y + h - 1., w - 84., 1., SLATE);
    u.rect(
        x,
        y + h - 1.,
        (w - 84.) * g.song_progress.max(0.),
        1.,
        accent,
    );
}

fn pause(g: &Game, u: &mut Ui) {
    let stage = g.road.stage;
    let fraction = (g.progress / g.road.length).clamp(0., 1.);
    u.dim(0.54);
    u.rect(120., 40., 408., 286., [7, 10, 16, 128]);
    u.rect(116., 36., 408., 286., [16, 22, 36, 253]);
    u.rect(116., 36., 408., 3., POP);
    for x in [134., 143.] {
        u.rect(x, 54., 6., 21., GOLD);
    }
    u.text(160., 54., 3., PAPER, "PAUSED");
    u.text(290., 54., 1., GOLD, &format!("STAGE {:02}", stage + 1));
    u.text(290., 68., 1., PAPER, STAGES[stage]);
    let time = stamp(g.time);
    u.text(506. - width(&time, 2.), 58., 2., PAPER, &time);
    u.rect(134., 88., 372., 3., SLATE);
    u.rect(134., 88., 372. * fraction, 3., GOLD);
    u.rect(319., 108., 1., 108., SLATE);
    for (i, (action, key, _)) in ACTIONS.iter().enumerate() {
        let y = 108. + 28. * i as f32;
        let (bg, fg) = if i == g.pause_row {
            (GOLD, INK)
        } else {
            (SLATE, PAPER)
        };
        u.rect(134., y, 174., 24., bg);
        u.text(
            145.,
            y + 9.,
            1.,
            fg,
            if i == 3 && g.show_controls {
                "AUDIO MIX"
            } else {
                action
            },
        );
        u.rect(271., y + 5., 30., 14., INK);
        middle(
            u,
            286.,
            y + 9.,
            1.,
            if i == g.pause_row { GOLD } else { COOL },
            key,
        );
    }
    if g.show_controls {
        for (i, (key, label)) in [
            ("W / S", "GAS / BRAKE / REV"),
            ("A / D", "STEER"),
            ("SPACE", "HANDBRAKE"),
            ("R", "RECOVER AT REST +2S"),
            ("E", "HOLD IN PIT TO FIX"),
            ("T", "TELEMETRY"),
            ("L / H", "NIGHT / BEAMS"),
            ("1 / 2", "ENGINE - / +"),
            ("3 / 4", "MUSIC - / +"),
            ("5 / 6", "COPILOT - / +"),
            ("N / F", "VOICE / FULL SCREEN"),
        ]
        .iter()
        .enumerate()
        {
            let y = 107. + 11. * i as f32;
            u.text(333., y, 1., GOLD, key);
            u.text(380., y, 1., PAPER, label);
        }
    } else {
        mix(g, u);
    }
    u.rect(134., 229., 372., 1., SLATE);
    u.text(134., 241., 1., COOL, "DAMAGE");
    for (i, (panel, value)) in ["FRONT", "REAR", "LEFT", "RIGHT"]
        .iter()
        .zip(g.car.damage.panels)
        .enumerate()
    {
        let x = 197. + 80. * i as f32;
        u.text(x, 241., 1., PAPER, panel);
        let pct = format!("{:.0}%", 100. * value);
        let c = if value >= 0.5 {
            POP
        } else if value > 0. {
            GOLD
        } else {
            COOL
        };
        u.text(x + 66. - width(&pct, 1.), 241., 1., c, &pct);
    }

    radio(g, u);
    let car = format!("{} {}", g.spec().make, g.spec().name);
    u.text(134., 301., 1., COOL, &car);
    let left = format!(
        "{:.2} KM TO FINISH",
        (g.road.length - g.progress).max(0.) / 1000.
    );
    u.text(506. - width(&left, 1.), 301., 1., COOL, &left);
}

fn garage(g: &Game, u: &mut Ui) {
    logo(u);
    radio(g, u);
    u.rect(77., 60., 84., 15., POP);
    middle(
        u,
        119.,
        64.,
        1.,
        INK,
        [
            "C L A S S I C",
            "G R O U P   B",
            "M O D E R N",
            "2 0 0 0 S",
            "L E G E N D S",
        ][g.selected / PAGE],
    );
    let c = g.spec();
    let stage = g.road.stage;
    u.text(
        433.,
        22.,
        1.,
        GOLD,
        &format!(
            "{}   {:02}/{:02}   [B] SWITCH",
            ["CLASSIC", "GROUP B", "MODERN", "2000S", "LEGENDS"][g.selected / PAGE],
            g.selected + 1,
            CARS.len()
        ),
    );
    u.text(432., 46., 3., PAPER, c.make);
    u.text(433., 76., 1., PAPER, &format!("{} / {}", c.name, c.model));
    mix(g, u);
    u.rect(433., 94., 185., 1., [77, 86, 103, 255]);
    for (i, (label, value)) in [
        (
            "DRIVETRAIN",
            if c.drive == 0. { "RWD" } else { "AWD" }.to_owned(),
        ),
        ("TOP SPEED", format!("{:.0} KM/H", c.top * 3.6)),
        ("SUSPENSION TRAVEL", format!("{:.0} MM", c.travel * 1000.)),
    ]
    .iter()
    .enumerate()
    {
        let y = 108. + i as f32 * 16.;
        u.text(433., y, 1., COOL, label);
        u.text(618. - width(value, 1.), y, 1., PAPER, value);
    }
    u.rect(433., 161., 185., 1., [77, 86, 103, 255]);
    u.text(
        433.,
        173.,
        1.,
        GOLD,
        &format!(
            "STAGE {:02}/{:02}   [W/S]   {} JUMPS",
            stage + 1,
            STAGES.len(),
            g.road.crests.len()
        ),
    );
    u.text(
        433.,
        189.,
        2.,
        PAPER,
        if stage == 1 { "DATCA" } else { STAGES[stage] },
    );
    u.text(
        433.,
        209.,
        1.,
        COOL,
        &format!("{:.2} KM / {}", g.road.length / 1000., CONDITIONS[stage]),
    );
    u.text(
        433.,
        225.,
        1.,
        GOLD,
        if g.traffic {
            "[V] RIVALS ON"
        } else {
            "[V] SOLO TIME TRIAL"
        },
    );
    let color = if g.night { [163, 211, 255, 255] } else { GOLD };
    u.rect(317., 218., 75., 18., INK);
    u.rect(317., 218., 3., 18., color);
    middle(
        u,
        355.,
        224.,
        1.,
        color,
        if g.night { "[L] NIGHT" } else { "[L] DAY" },
    );
    route_map(g, u, V(587., 202.), V(55., 28.), false);
    u.rect(556., 224., 5., 5., MINT);
    u.text(564., 223., 1., COOL, "START");
    u.rect(598., 224., 5., 5., POP);
    u.text(606., 223., 1., COOL, "END");
    let page = g.selected / PAGE * PAGE;
    for (i, car) in CARS[page..(page + PAGE).min(CARS.len())].iter().enumerate() {
        if page == LEGENDS {
            let x = 15. + 306. * i as f32;
            let selected = g.selected == page + i;
            let accent = if selected { GOLD } else { COOL };
            u.rect(x + 98., 245., 204., 75., [36, 46, 63, 255]);
            u.text(x + 6., 250., 1., accent, &format!("{:02}", page + i + 1));
            u.text(x + 112., 254., 1., accent, car.make);
            u.text(x + 112., 270., 2., PAPER, car.name);
            u.text(
                x + 112.,
                297.,
                1.,
                COOL,
                &format!(
                    "{}  /  {}",
                    if car.drive == 0. { "RWD" } else { "AWD" },
                    car.model
                ),
            );
            if selected {
                u.frame(x, 245., 302., 75., GOLD);
            }
            continue;
        }
        let x = 15. + 102. * i as f32;
        let active = page + i == g.selected;
        u.text(
            x + 7.,
            251.,
            1.,
            if active { GOLD } else { COOL },
            &format!("{:02}", page + i + 1),
        );
        if active {
            u.frame(x, 245., 98., 75., GOLD);
            u.rect(x, 301., 98., 19., GOLD);
        }
        middle(
            u,
            x + 49.,
            307.,
            1.,
            if active { INK } else { PAPER },
            car.name,
        );
    }
    u.text(
        20.,
        333.,
        1.,
        PAPER,
        "[A / D] CAR    [W / S] STAGE    [B] CLASS    [V] RIVALS",
    );
    u.rect(440., 326., 182., 22., POP);
    middle(u, 531., 333., 1., INK, "[ENTER]    START STAGE  >>");
}
const RIVAL_COLOURS: [Colour; 3] = [
    [255, 87, 147, 255],
    [64, 183, 255, 255],
    [181, 244, 68, 255],
];

// Merge only along the road, never across adjacent legs of a hairpin.
// A pin represents the midpoint of the pack in metres, not screen space.
fn rival_packs(entries: &mut [(f32, usize)], scale: f32, mut pin: impl FnMut(f32, u8)) {
    entries.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut i = 0;
    while i < entries.len() {
        let start = entries[i].0;
        let mut mask = 1 << entries[i].1;
        i += 1;
        while i < entries.len() && (entries[i].0 - entries[i - 1].0) * scale < 6. {
            mask |= 1 << entries[i].1;
            i += 1;
        }
        pin((start + entries[i - 1].0) * 0.5, mask);
    }
}

fn route_map(g: &Game, u: &mut Ui, origin: V, size: V, live: bool) {
    let (mut lo, mut hi) = (V(f32::MAX, f32::MAX), V(f32::MIN, f32::MIN));
    for (p, _) in &g.road.points {
        let v = p.rot(ANGLE);
        lo = V(lo.0.min(v.0), lo.1.min(v.1));
        hi = V(hi.0.max(v.0), hi.1.max(v.1));
    }
    let scale = (size.0 / (hi.0 - lo.0)).min(size.1 / (hi.1 - lo.1));
    let at = |p: V| (p.rot(ANGLE) - (lo + hi) * 0.5) * scale + origin;
    for k in if live { [2.5, 1.] } else { [1.4, 0.7] } {
        for &(p, s) in &g.road.points {
            let m = at(p);
            let col = if k > 1. {
                INK
            } else if live && s < g.progress {
                MINT
            } else {
                PAPER
            };
            u.rect(m.0 - k, m.1 - k, 2. * k, 2. * k, col);
        }
    }
    for (d, color) in [(0., MINT), (g.road.length, POP)] {
        let v = at(g.road.at(d).p);
        u.rect(v.0 - 3., v.1 - 3., 7., 7., INK);
        u.rect(v.0 - 2., v.1 - 2., 5., 5., color);
    }
    if live {
        if g.sector + 1 < SECTORS {
            let n = at(g
                .road
                .at((g.sector + 1) as f32 * g.road.length / SECTORS as f32)
                .p);
            u.rect(n.0 - 2., n.1 - 2., 5., 5., GOLD);
        }
        for (i, &s) in g.road.pits.iter().enumerate() {
            if g.service.used & (1 << i) != 0 {
                continue;
            }
            let V(x, y) = at(g.road.at(s).p);
            u.rect(x - 4., y - 5., 9., 11., INK);
            u.text(x - 2., y - 3., 1., MINT, "P");
        }
        let V(px, py) = at(g.car.pos);
        let mut entries = [(0., 0); RIVAL_COLOURS.len()];
        for (entry, r) in entries.iter_mut().zip(&g.rivals) {
            *entry = (r.progress.clamp(0., g.road.length), r.grid_slot);
        }
        let mut close = false;
        rival_packs(&mut entries[..g.rivals.len()], scale, |s, mask| {
            let V(x, y) = at(g.road.at(s).p);
            close |= (px - x).abs() < 7. && (py - y).abs() < 7.;
            let n = mask.count_ones() as f32;
            u.rect(x - 3., y - 3., 7., 7., INK);
            let mut j = 0.;
            for (slot, colour) in RIVAL_COLOURS.iter().enumerate() {
                if mask & (1 << slot) == 0 {
                    continue;
                }
                let top = (5.0_f32 * j / n).round();
                j += 1.;
                let bottom = (5.0_f32 * j / n).round();
                u.rect(
                    x.round() - 2.,
                    y.round() - 2. + top,
                    5.,
                    bottom - top,
                    *colour,
                );
            }
        });
        if !g.rivals.is_empty() {
            u.rect(500., 125., 121., 14., INK);
            u.frame(508., 129., 6., 6., GOLD);
            u.text(519., 129., 1., PAPER, "YOU");
            for (i, &colour) in RIVAL_COLOURS.iter().enumerate() {
                u.rect(549. + i as f32 * 7., 129., 5., 6., colour);
            }
            u.text(574., 129., 1., PAPER, "RIVALS");
        }
        if close {
            // Keep the stripes visible even when all four cars coincide.
            u.frame(px - 5., py - 5., 11., 11., INK);
            u.frame(px - 4., py - 4., 9., 9., GOLD);
        } else {
            u.rect(px - 4., py - 4., 9., 9., INK);
            u.rect(px - 3., py - 3., 7., 7., GOLD);
            u.rect(px - 1., py - 1., 3., 3., INK);
        }
        let left = g.road.length - g.progress;
        if left >= 90. {
            u.rect(500., 108., 121., 15., INK);
            middle(
                u,
                560.,
                112.,
                1.,
                PAPER,
                &format!("{:.0} M TO FINISH", left),
            );
        }
    }
}
// Top-down pixel diagram: nose up, left and right from the driver's seat.
// Only the four body regions have a damage state. The drivetrain and wheels
// stay neutral because the simulation has no independent part health.
fn damage_map(u: &mut Ui, damage: Damage) {
    let panel = |v: f32| {
        if v >= 0.5 {
            [255, 64, 43, 255]
        } else if v >= 0.30 {
            [255, 133, 38, 255]
        } else if v > 0. {
            GOLD
        } else {
            PAPER
        }
    };
    let [nose, tail, left, right] = damage.panels.map(panel);
    u.rect(433., 270., 42., 73., INK);
    let mut px = |x: i32, y: i32, w: i32, h: i32, c: Colour| {
        u.rect(
            434. + 2. * x as f32,
            273. + 2. * y as f32,
            2. * w as f32,
            2. * h as f32,
            c,
        );
    };
    let metal = [171, 191, 207, 255];
    let shadow = [79, 96, 116, 255];
    // Taper bumpers into the fenders.
    px(6, 0, 8, 1, nose);
    px(3, 1, 14, 1, nose);
    px(2, 2, 16, 2, nose);
    px(2, 4, 3, 1, nose);
    px(15, 4, 3, 1, nose);
    px(2, 29, 16, 3, tail);
    px(3, 32, 14, 1, tail);
    px(6, 33, 8, 1, tail);
    for (x, inner, c) in [(1, 3, left), (17, 16, right)] {
        px(inner, 12, 1, 10, c);
        px(inner, 11, 1, 2, c);
        px(inner, 21, 1, 2, c);
        let edge = if x == 1 { 2 } else { 17 };
        px(edge, 10, 1, 2, c);
        px(edge, 22, 1, 2, c);
        let link = if x == 1 { 4 } else { 12 };
        for axle in [8, 26] {
            px(link, axle, 4, 1, metal);
            px(link + 1, axle - 1, 2, 3, metal);
            px(link + 1, axle, 2, 1, shadow);
            px(x, axle - 2, 2, 5, PAPER);
            px(x, axle - 2, 2, 1, metal);
            px(x, axle + 2, 2, 1, metal);
        }
    }
    px(9, 12, 2, 14, shadow);
    px(9, 14, 1, 11, metal);
    px(8, 24, 4, 4, metal);
    px(9, 25, 2, 2, shadow);
    px(7, 5, 6, 7, PAPER);
    px(8, 12, 4, 2, metal);
    px(9, 14, 2, 2, PAPER);
    for i in [6, 8, 10] {
        px(8, i, 1, 1, shadow);
        px(11, i, 1, 1, shadow);
    }
}
fn turn_card(u: &mut Ui, x: f32, y: f32, turn: Turn) {
    let tint = match turn.grade {
        1 | 2 => POP,
        3 | 4 => GOLD,
        _ => MINT,
    };
    u.rect(x, y, 108., 26., INK);
    // Mirrored pixel arrow and a separate high-contrast numeral. Direction
    // and severity stay readable without distinguishing the three colours.
    let sign = if turn.right { 1. } else { -1. };
    let mid = x + 13.;
    u.rect(mid - 7., y + 11., 14., 4., tint);
    for j in 0..4 {
        let dx = mid + sign * (6. - 2. * j as f32);
        u.rect(dx - 2., y + 11. - 2. * j as f32, 4., 4., tint);
        u.rect(dx - 2., y + 11. + 2. * j as f32, 4., 4., tint);
    }
    middle(u, x + 54., y + 6., 2., PAPER, turn.direction());
    u.rect(x + 84., y, 24., 26., tint);
    middle(u, x + 96., y + 6., 2., INK, &turn.grade.to_string());
}
fn turn_notes(u: &mut Ui, y: f32, turn: Turn, next: Option<Turn>) {
    if let Some(next) = next {
        turn_card(u, 195., y, turn);
        u.rect(303., y, 34., 26., [31, 42, 58, 250]);
        u.centred(y + 10., 1., COOL, "INTO");
        turn_card(u, 337., y, next);
    } else {
        turn_card(u, 266., y, turn);
    }
}

pub fn draw(g: &Game) -> Ui {
    use Mode::*;
    let mut u = Ui {
        size: [640., 360.],
        alpha: 1.,
        ..Default::default()
    };
    if g.mode == Pause && !g.turn_demo {
        pause(g, &mut u);
        return u;
    }
    if g.mix_notice > 0. {
        let (x, y) = if g.turn_demo {
            (170., 119.)
        } else {
            (16., 102.)
        };
        u.rect(x, y, 106., 16., INK);
        let text = if g.muted {
            "MASTER MUTED".into()
        } else {
            match g.mix_channel {
                Engine => format!("ENGINE  {}%", g.engine_level),
                Music => format!("MUSIC  {}%", g.music_level),
                Copilot if !g.navigator => "COPILOT OFF".into(),
                Copilot => format!("COPILOT  {}%", g.copilot_level),
            }
        };
        middle(&mut u, x + 53., y + 5., 1., GOLD, &text);
    }
    if g.turn_demo {
        // The close-up shows the central 320 x 180 UI units.
        u.rect(170., 99., 106., 17., INK);
        u.rect(170., 99., 3., 17., POP);
        u.text(
            179.,
            104.,
            1.,
            PAPER,
            &format!("{} {}", g.spec().make, g.spec().name),
        );
        u.text(250., 104., 1., GOLD, &format!("#{:02}", g.selected + 1));
        u.rect(410., 99., 60., 17., INK);
        middle(
            &mut u,
            440.,
            104.,
            1.,
            GOLD,
            &format!("{:.0} KM/H", g.car.vel.len() * 3.6),
        );
        let hint = if g.mode == Pause {
            "SPACE  RESUME     ENTER  DRIVE"
        } else {
            "SPACE  PAUSE     ENTER  DRIVE"
        };
        let w = width(hint, 1.);
        u.rect(312. - w / 2., 245., w + 16., 16., INK);
        middle(&mut u, 320., 250., 1., PAPER, hint);
        return u;
    }
    if g.mode == Garage {
        garage(g, &mut u);
        return u;
    }
    u.rect(16., 15., 119., 46., INK);
    u.rect(16., 15., 4., 46., POP);
    u.text(
        28.,
        23.,
        1.,
        GOLD,
        &format!("STAGE {:02}   {}/8", 1 + g.road.stage, g.sector),
    );
    u.text(28., 37., 2., PAPER, &stamp(g.time));
    u.rect(
        16.,
        61.,
        119. * (g.progress / g.road.length).clamp(0., 1.),
        3.,
        GOLD,
    );
    route_map(g, &mut u, V(560., 58.), V(105., 76.), true);
    if g.night {
        let lamp = if g.high_beams {
            [127, 200, 255, 255]
        } else {
            MINT
        };
        u.rect(16., 66., 119., 15., INK);
        u.rect(16., 66., 4., 15., lamp);
        u.text(
            26.,
            70.,
            1.,
            lamp,
            if g.high_beams {
                "NIGHT  [H] HIGH"
            } else {
                "NIGHT  [H] LOW"
            },
        );
    }
    if (!g.rivals.is_empty() || g.rivals_home > 0) && matches!(g.mode, Start | Race) {
        let y = if g.night { 83. } else { 66. };
        u.rect(16., y, 83., 15., INK);
        u.rect(16., y, 4., 15., MINT);
        u.text(26., y + 4., 1., PAPER, &format!("POS  {} / 4", g.place()));
    }
    if g.mode == Race {
        let prompt = if g.stop_notice > 0. {
            Some(("STOP BEFORE RECOVERY".into(), GOLD))
        } else if g.at_limit {
            Some(("STAGE EDGE   TURN BACK OR STOP + R".into(), GOLD))
        } else if g.missed_gate {
            Some(("MISSED GATE   TURN BACK OR STOP + R".into(), POP))
        } else if g.service.repaired > 0. {
            Some(("REPAIRED    GO!".into(), MINT))
        } else if let Some((_, d)) = g.pit_ahead() {
            let text = if g.service.elapsed > 0. {
                format!(
                    "PIT STOP    HOLD E    {:.1} S",
                    SERVICE_TIME - g.service.elapsed
                )
            } else if d > PIT_RADIUS {
                format!(
                    "PIT IN {:.0} M    HOLD E TO REPAIR",
                    (d - PIT_RADIUS).ceil()
                )
            } else if g.car.damage.total() == 0. {
                "PIT OPEN    NO DAMAGE".into()
            } else {
                "PIT OPEN    HOLD E TO REPAIR".into()
            };
            Some((text, MINT))
        } else {
            None
        };
        if let Some((text, tint)) = prompt {
            let w = width(&text, 1.) + 28.;
            u.rect(320. - w / 2., 281., w, 21., INK);
            u.rect(320. - w / 2., 281., 3., 21., tint);
            u.centred(288., 1., tint, &text);
            if g.service.elapsed > 0. {
                u.rect(
                    320. - w / 2.,
                    301.,
                    w * g.service.elapsed / SERVICE_TIME,
                    3.,
                    MINT,
                );
            }
        }
    }
    let speed = g.car.vel.len() * 3.6;
    let (gear, revs) = g.car.engine(g.spec());
    u.rect(477., 294., 147., 49., INK);
    u.rect(484., 301., 26., 25., if revs > 0.93 { POP } else { GOLD });
    middle(
        &mut u,
        497.,
        307.,
        2.,
        INK,
        &if gear < 0 {
            "R".into()
        } else {
            gear.to_string()
        },
    );
    u.text(
        519.,
        304.,
        3.,
        PAPER,
        &format!("{:03}", speed.round() as i32),
    );
    u.text(584., 317., 1., COOL, "KM/H");
    for i in 0..TACH {
        let c = if i as f32 >= revs * TACH as f32 {
            [65, 77, 99, 255]
        } else if i >= YELLOW.end {
            POP
        } else if i >= YELLOW.start {
            GOLD
        } else {
            MINT
        };
        u.rect(484. + i as f32 * 7., 332., 6., 5., c);
    }
    let damage = g.car.damage;
    if damage.total() > 0. {
        damage_map(&mut u, damage);
        let red = damage.total() > 0.5;
        let accent = if red || damage.impact > 0. { POP } else { GOLD };
        u.rect(477., 270., 147., 22., INK);
        u.rect(477., 270., 3., 22., accent);
        u.text(
            485.,
            278.,
            1.,
            accent,
            &format!("DAMAGE {:02}%", (damage.total() * 100.).round() as u32),
        );
        u.text(
            565.,
            278.,
            1.,
            PAPER,
            ["FRONT", "REAR", "LEFT", "RIGHT"][damage.last],
        );
        if damage.impact > 0. {
            let a = (damage.impact * 168.) as u8;
            u.frame(1., 1., 638., 358., [255, 65, 21, a]);
        }
    }
    if g.diag {
        u.rect(16., 242., 144., 101., INK);
        u.text(25., 250., 1., GOLD, "SUSPENSION    / MM");
        for (i, w) in g.car.ride.wheels.iter().enumerate() {
            let y = 266. + i as f32 * 13.;
            u.text(25., y, 1., PAPER, ["FL", "FR", "RL", "RR"][i]);
            let dx = (w.compression * 164.).clamp(-25., 25.);
            u.rect(55., y + 2., 51., 3., [75, 86, 105, 255]);
            u.rect(80., y - 1., 1., 9., PAPER);
            u.rect(
                80. + dx.min(0.),
                y + 1.,
                dx.abs(),
                5.,
                if dx > 0. { GOLD } else { MINT },
            );
            if w.load < 1. {
                u.text(119., y, 1., POP, "AIR");
            } else {
                u.text(
                    114.,
                    y,
                    1.,
                    PAPER,
                    &format!("{:+4.0}", w.compression * 1000.),
                );
            }
        }
        u.text(
            25.,
            325.,
            1.,
            COOL,
            &format!("AIR TIME   {:.2} S", g.car.ride.air),
        );
    }
    if g.mode == Start || g.mode == Race {
        if g.time < 0.7 && damage.total() == 0. {
            u.centred(69., 1., PAPER, STAGES[g.road.stage]);
            u.centred(
                85.,
                5.,
                GOLD,
                if g.time < -2. {
                    "3"
                } else if g.time < -1. {
                    "2"
                } else if g.time < 0. {
                    "1"
                } else {
                    "GO!"
                },
            );
            if g.time < 0. {
                let ready = on_target(revs);
                u.rect(213., 232., 214., 44., INK);
                u.text(
                    225.,
                    239.,
                    1.,
                    if ready { GOLD } else { PAPER },
                    "W   REV TO YELLOW",
                );
                u.text(
                    367.,
                    239.,
                    1.,
                    PAPER,
                    &format!("{:4.0} RPM", crate::sound::rpm(g, revs)),
                );
                for i in 0..TACH {
                    let col = if YELLOW.contains(&i) {
                        GOLD
                    } else if i >= YELLOW.end {
                        POP
                    } else if (i as f32) < revs * TACH as f32 {
                        MINT
                    } else {
                        [59, 73, 91, 255]
                    };
                    u.rect(225. + i as f32 * 10., 254., 9., 10., col);
                }
                let x = 225. + (revs * 190.).floor();
                u.rect(x - 2., 250., 5., 18., INK);
                u.rect(x - 1., 250., 3., 18., PAPER);
            } else if g.car.launch > 0. {
                u.rect(223., 239., 194., 25., GOLD);
                u.centred(245., 2., INK, "LAUNCH BOOST");
            } else {
                u.rect(112., 260., 416., 23., INK);
                u.centred(
                    268.,
                    1.,
                    PAPER,
                    "W THROTTLE   S BRAKE / REVERSE   A D STEER   SPACE HANDBRAKE",
                );
            }
        } else {
            let notes = crate::navigator::Notes::read(g);
            let cue = notes.label();
            if !cue.is_empty() {
                u.rect(256., 16., 128., 21., GOLD);
                u.centred(23., 1., INK, &cue);
            }
            if let Some((turn, next)) = notes.turns {
                turn_notes(&mut u, if cue.is_empty() { 16. } else { 39. }, turn, next);
            }
            if g.split > 0. && g.time - g.split < 1.6 {
                u.centred(
                    69.,
                    1.,
                    PAPER,
                    &format!("SPLIT {}   {}", g.sector, stamp(g.split)),
                );
            }
        }
    } else {
        u.dim(0.55);
        u.rect(166., 82., 308., 194., INK);
        u.rect(166., 82., 308., 4., POP);
        u.centred(104., 2., GOLD, "STAGE COMPLETE");
        if g.traffic {
            u.centred(121., 1., MINT, &format!("POSITION  {} / 4", g.place()));
        }
        u.centred(
            136.,
            1.,
            PAPER,
            &format!("{}  {}", g.spec().make, g.spec().name),
        );
        u.centred(159., 3., PAPER, &stamp(g.time));
        u.centred(
            200.,
            1.,
            MINT,
            &format!("SESSION BEST    {}", stamp(g.best[g.road.stage])),
        );
        u.centred(
            222.,
            1.,
            GOLD,
            &format!(
                "{}     LONGEST JUMP   {:.1} M",
                STAGES[g.road.stage], g.longest_jump
            ),
        );
        u.centred(
            244.,
            1.,
            PAPER,
            if g.road.stage + 1 < STAGES.len() {
                "N  NEXT STAGE    ENTER  RETRY    G  GARAGE"
            } else {
                "ENTER   RETRY     G   GARAGE"
            },
        );
    }
    u
}

#[cfg(test)]
mod mixer_map_tests {
    use super::*;
    #[test]
    fn mixer_shortcuts_and_five_point_steps() {
        use KeyCode::*;
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        for mode in [Mode::Garage, Mode::Race, Mode::Pause] {
            let mut g = Game::new(&a);
            g.mode = mode;
            let levels = |g: &Game| [g.engine_level, g.music_level, g.copilot_level];
            let start = levels(&g);
            for (i, (down, up)) in [(Digit1, Digit2), (Digit3, Digit4), (Digit5, Digit6)]
                .into_iter()
                .enumerate()
            {
                let mut expected = start;
                expected[i] -= 5;
                g.key(down, &a);
                assert_eq!(levels(&g), expected);
                g.key(up, &a);
                assert_eq!(levels(&g), start);
            }
            for level in [0, 100, 54] {
                g.key(KeyI, &a);
                assert_eq!(g.engine_level, level);
            }
            for enabled in [false, true] {
                g.key(KeyJ, &a);
                assert_eq!(g.music, enabled);
                g.key(KeyN, &a);
                assert_eq!(g.navigator, enabled);
            }
        }
    }

    #[test]
    fn separate_fader_tracks_and_drag_limits() {
        use crate::sound::{music_gain, parameters};
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&a);
        for mode in [Mode::Garage, Mode::Pause] {
            g.mode = mode;
            for f in [Engine, Music, Copilot] {
                let (x, y, w) = f.layout(mode);
                assert_eq!(fader_hit(&g, x + 70., y), Some(f));
                if f == Copilot {
                    assert_eq!(menu_key(&g, x + 25., y), Some(KeyCode::KeyN));
                }
                assert_eq!(menu_key(&g, x + 70., y), None);
                f.drag(&mut g, x - 10.);
                assert_eq!(f.level(&g), 0);
                f.drag(&mut g, x + w);
                assert_eq!(f.level(&g), 100);
            }
        }
        g.mode = Mode::Race;
        let mix = parameters(&g);
        let music = music_gain(&g);
        g.key(KeyCode::Digit5, &a);
        assert_eq!(g.copilot_gain(), 0.95);
        assert_eq!(parameters(&g), mix);
        assert_eq!(music_gain(&g), music);
        g.key(KeyCode::KeyN, &a);
        assert_eq!(g.copilot_gain(), 0.);
        g.key(KeyCode::KeyN, &a);
        assert_eq!(g.copilot_gain(), 0.95);
        g.key(KeyCode::Digit6, &a);
        assert_eq!(g.copilot_gain(), 1.);
        Copilot.set(&mut g, 0);
        assert_eq!(g.copilot_gain(), 0.);
        Music.set(&mut g, 25);
        assert_eq!(music_gain(&g), music * 0.25);
        assert_eq!(parameters(&g), mix);
        Engine.set(&mut g, 0);
        assert_eq!(music_gain(&g), music * 0.25);
        assert_eq!(&parameters(&g)[6..], &[0.; 6]);
    }
    #[test]
    fn rivals_share_route_pins_without_losing_colours() {
        let mut result = vec![];
        rival_packs(&mut [(19.5, 2), (6.5, 0), (13., 1)], 0.1, |s, mask| {
            result.push((s, mask))
        });
        assert_eq!(result, [(13., 0b111)]);
        result.clear();
        rival_packs(&mut [(26., 2), (14., 0), (10., 1)], 1., |s, mask| {
            result.push((s, mask))
        });
        assert_eq!(result, [(12., 0b011), (26., 0b100)]);
        result.clear();
        rival_packs(&mut [(45., 2), (45., 1)], 1., |s, mask| {
            result.push((s, mask))
        });
        assert_eq!(result, [(45., 0b110)]);
    }
}

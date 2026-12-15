use crate::game::{Game, Mode};
// Match the recordings to the original mix without re-encoding them.
// Filename, radio display title, linear trim based on integrated loudness.
pub const SONGS: &[(&str, &str, f32)] = &[
    ("music/arcade-rally.mp3", "ARCADE RALLY", 0.85),
    (
        "music/french-riviera-drive.mp3",
        "FRENCH RIVIERA DRIVE",
        0.87,
    ),
    (
        "music/headlights-in-the-fog.mp3",
        "HEADLIGHTS IN THE FOG",
        0.88,
    ),
    ("music/wet-road-midnight.mp3", "WET-ROAD MIDNIGHT", 0.81),
    (
        "music/french-riviera-drive-alt.mp3",
        "FRENCH RIVIERA DRIVE ALT",
        0.73,
    ),
    (
        "music/hypnotic-seventh-chords.mp3",
        "HYPNOTIC SEVENTH CHORDS",
        0.88,
    ),
    ("music/elastic-bassline.mp3", "ELASTIC BASSLINE", 0.81),
    ("music/hollow-organ-groove.mp3", "HOLLOW ORGAN GROOVE", 0.85),
    (
        "music/hypnotic-three-note-hook.mp3",
        "HYPNOTIC THREE-NOTE HOOK",
        0.87,
    ),
    (
        "music/where-the-road-bends.mp3",
        "WHERE THE ROAD BENDS",
        0.84,
    ),
];

// Keep one track of lookahead for web preloading and a bounded history for O.
pub struct Shuffle {
    order: std::collections::VecDeque<usize>,
    cursor: usize,
    seed: u64,
}
impl Shuffle {
    pub fn new() -> Self {
        let seed = web_time::SystemTime::now()
            .duration_since(web_time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let mut s = Self {
            order: Default::default(),
            cursor: 0,
            seed: seed | 1,
        };
        s.refill();
        s
    }
    fn refill(&mut self) {
        let mut round: Vec<_> = (0..SONGS.len()).collect();
        for i in (1..round.len()).rev() {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            round.swap(i, (self.seed % (i as u64 + 1)) as usize);
        }
        if self.order.back() == round.first() {
            round.swap(0, 1);
        }
        self.order.extend(round);
    }
    pub fn current(&self) -> usize {
        self.order[self.cursor]
    }
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn next(&self) -> usize {
        self.order[self.cursor + 1]
    }
    pub fn step(&mut self, previous: bool) {
        if previous {
            if self.cursor > 0 {
                self.cursor -= 1;
            } else {
                // Extend backwards without disturbing the preloaded sequence.
                let first = self.current();
                let mut future = std::mem::take(&mut self.order);
                self.refill();
                let last = self.order.len() - 1;
                if self.order[last] == first {
                    self.order.swap(0, last);
                }
                self.cursor = last;
                self.order.append(&mut future);
                self.order.truncate(3 * SONGS.len());
            }
        } else {
            self.cursor += 1;
            if self.cursor + 1 == self.order.len() {
                self.refill();
            }
            if self.cursor >= 2 * SONGS.len() {
                self.order.drain(..SONGS.len());
                self.cursor -= SONGS.len();
            }
        }
    }
}

#[test]
fn shuffled_radio_wraps_without_repeats() {
    let mut list = Shuffle::new();
    let mut last = None;
    for _ in 0..50 {
        let mut seen = vec![false; SONGS.len()];
        for _ in 0..SONGS.len() {
            let id = list.current();
            assert_ne!(last, Some(id));
            assert!(!seen[id]);
            seen[id] = true;
            last = Some(id);
            let expected = list.next();
            list.step(false);
            assert_eq!(list.current(), expected);
            list.step(true);
            assert_eq!(list.current(), id);
            list.step(false);
        }
    }
}

pub fn music_gain(g: &Game) -> f32 {
    let mix = if g.muted || !g.music {
        0.
    } else if g.mode == Mode::Pause {
        0.32
    } else if matches!(g.mode, Mode::Start | Mode::Race) {
        0.64
    } else {
        0.9
    };
    mix * (g.music_level as f32 / 100.)
}
// The same frame controls drive AudioQueue, rodio, Web Audio and reel exports.
// RPM, road, impact, start note, crowd, sample bank, six loop gains.
pub const N: usize = 12;
pub type Params = [f32; N];
pub const ANCHORS: [f32; 6] = [1200., 2400., 4200., 6600., 3000., 5400.];
const MOTORS: [(f32, f32); crate::physics::CARS.len()] = [
    // Idle and limiter for each car's own six recorded layers.
    (1160., 7800.),
    (1050., 7320.),
    (1060., 7080.),
    (1120., 6980.),
    (1150., 7660.),
    (1080., 7100.),
    (1250., 7800.),
    (1180., 7680.),
    (1280., 7650.),
    (1340., 7920.),
    (1160., 7490.),
    (1210., 7430.),
    (1190., 7520.),
    (1140., 7260.),
    (1230., 7760.),
    (1070., 6950.),
    (1060., 7010.),
    (1100., 7170.),
    (1170., 7480.),
    (1210., 7370.),
    (1130., 7220.),
    (1220., 7540.),
    (1160., 7410.),
    (1080., 6880.),
    (1230., 8070.),
    (1110., 7340.),
];

fn blend(p: &mut Params, layers: &[usize], level: f32) {
    // Smooth equal-power transitions between neighbouring recordings.
    for pair in layers.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if p[0] <= ANCHORS[b] || b == layers[layers.len() - 1] {
            let t = ((p[0] - ANCHORS[a]) / (ANCHORS[b] - ANCHORS[a])).clamp(0., 1.);
            let (hi, lo) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
            p[6 + a] += level * lo;
            p[6 + b] += level * hi;
            return;
        }
    }
}

pub fn rpm(g: &Game, revs: f32) -> f32 {
    let (idle, limit) = MOTORS[g.selected];
    idle + (limit - idle) * revs
}

pub fn parameters(g: &Game) -> Params {
    if g.muted || !matches!(g.mode, Mode::Start | Mode::Race) {
        return [0.; N];
    }
    let v = g.car.vel.len();
    let (_, revs) = g.car.engine(g.spec());
    let wind = (v / 38.).min(1.).powi(2) * 0.63;
    let gravel = if g.car.ride.air > 0. {
        0.
    } else {
        v * 0.009 + g.car.slip * 0.12
    };
    let noise = (wind + gravel).min(1.) * 0.53;
    let cue = if g.time >= 0. && g.time < 0.24 {
        880.
    } else if g.time < 0. && g.time.rem_euclid(1.) < 0.105 {
        523.
    } else {
        0.
    };
    let presence = g.road.crowd(g.progress);
    let mut p = [0.; N];
    p[0] = rpm(g, revs);
    p[1] = (noise + g.car.damage.impact).min(1.);
    p[2] = g.car.ride.impact.max(g.car.damage.impact);
    p[3] = cue;
    p[4] = presence * 0.48;
    if !g.effects {
        p[1..5].fill(0.);
    }
    p[5] = g.selected as f32;
    // Never cut the bus on a limiter or jump between throttle and coast
    // samples on a shift. Unload the clutch, keeping the crank turning.
    let cut = g.car.shift;
    let gas = g.car.throttle.clamp(0., 1.);
    let load = gas * (1. - 0.38 * cut);
    let lift = (1. - gas) * revs;
    // Relax the exhaust as acceleration tails off on long straights.
    // The throttle is usually a digital key held all the way down.
    let pull = if g.time < 0. {
        gas
    } else {
        (g.car.acc.0 / 6.).clamp(0., 1.)
    };
    let level = (0.31 + 0.12 * revs + 0.18 * load + 0.13 * load * pull + 0.04 * lift)
        * (1. - 0.22 * cut)
        * (1. - 0.12 * revs.powi(4))
        * (0.86 * g.engine_level as f32 / 100.);
    // The idle layer is shared. Avoid adding it twice at part throttle.
    let (drive, coast) = (load * std::f32::consts::FRAC_PI_2).sin_cos();
    blend(&mut p, &[0, 1, 2, 3], level * drive);
    let idle = p[6];
    p[6] = 0.;
    blend(&mut p, &[0, 4, 5], level * coast);
    p[6] = idle.hypot(p[6]);
    p
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Motor {
    bank: usize,
    head: [f32; 6],
    gains: [f32; 6],
    rpm: f32,
}
#[cfg(not(target_arch = "wasm32"))]
impl Motor {
    // 24 kHz mono PCM, six seamless 2.4 s loops per car.
    const LEN: usize = 57600;
    const WAV: &'static [u8] = include_bytes!("art/engines.wav");
    fn next(&mut self, p: &Params) -> f32 {
        if p[0] > 0. && (self.bank != p[5] as usize || self.rpm == 0.) {
            *self = Self {
                bank: p[5] as usize,
                rpm: p[0],
                ..Default::default()
            };
        }
        if p[0] > 0. {
            self.rpm += (p[0] - self.rpm) * 0.00038;
        }
        let mut engine = 0.;
        for (i, anchor) in ANCHORS.iter().enumerate() {
            self.gains[i] += (p[6 + i] - self.gains[i]) * 0.00068;
            let pos = self.head[i];
            if self.gains[i] > 0.00001 {
                let base = 44 + 2 * (self.bank * 6 + i) * Self::LEN;
                let sample = |j| {
                    let k = base + 2 * j;
                    i16::from_le_bytes([Self::WAV[k], Self::WAV[k + 1]]) as f32
                };
                let k = pos as usize;
                let a = sample(k);
                let b = sample((k + 1) % Self::LEN);
                engine += (a + (b - a) * pos.fract()) * self.gains[i];
            }
            self.head[i] += (self.rpm / anchor) * 0.5;
            if self.head[i] >= Self::LEN as f32 {
                self.head[i] -= Self::LEN as f32;
            }
        }
        engine / 32768.
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Synth {
    engine: Motor,
    note: f32,
    seed: u32,
    low: f32,
    stand: f32,
    resonance: f32,
    previous: f32,
    rumble: f32,
    time: f32,
    volume: f32,

    beep: f32,
}
#[cfg(not(target_arch = "wasm32"))]
impl Synth {
    pub fn fill(&mut self, out: &mut [f32], p: Params) {
        let [rpm, noise, thump, cue, crowd, ..] = p;
        use std::f32::consts::TAU;
        for sample in out {
            self.volume += (if rpm == 0. { 0. } else { 1. } - self.volume) * 0.004;
            self.note = (self.note + cue * TAU / 48000.) % TAU;
            self.beep += (if cue > 0. { 1. } else { 0. } - self.beep) * 0.01;
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let white = self.seed as i32 as f32 / 2147483648.;
            self.low += (white - self.low) * 0.036;
            // Distant cheering swells at the taped sections. A broad, slowly
            // moving vocal resonance keeps it separate from the gravel hiss.
            self.stand += (crowd - self.stand) * 0.00028;
            self.time = (self.time + 1. / 48000.) % 32.;
            let wave = (self.time * TAU * 1.25).sin();
            let pitch = 1.987 + 0.002 * wave;
            let filtered = white + pitch * self.resonance - 0.993 * self.previous;
            self.previous = self.resonance;
            self.resonance = filtered;
            let cheer = self.stand * (0.0021 + wave * 0.00035) * (filtered - self.previous);
            self.rumble += (self.low - self.rumble) * 0.012;
            let motor = self.engine.next(&p);
            *sample = self.volume
                * (motor
                    + cheer
                    + thump * self.rumble * 1.2
                    + noise * (white * 0.009 + self.low * 0.26)
                    + thump * self.low * 0.8
                    + self.beep * self.note.sin() * 0.055);
        }
    }
}

/// What every desktop output shares: the numbers the game sets each frame, the co-driver's
/// call and the mix of the two in 48 kHz stereo.
#[cfg(not(target_arch = "wasm32"))]
mod mix {
    use super::{Params, Synth, N};
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static PARAMS: [AtomicU32; N] = [const { AtomicU32::new(0) }; N];
    pub fn set(p: Params, voice: f32) {
        VOICE.store(voice.to_bits(), Relaxed);
        for (v, f) in PARAMS.iter().zip(p) {
            v.store(f.to_bits(), Relaxed);
        }
    }
    pub fn params() -> Params {
        std::array::from_fn(|i| f32::from_bits(PARAMS[i].load(Relaxed)))
    }
    /// How far the music steps back for the co-driver, 1 when nobody speaks.
    pub fn duck() -> f32 {
        f32::from_bits(DUCK.load(Relaxed))
    }

    // A single replaceable call, never a backlog of stale instructions.
    static CALL: std::sync::Mutex<Option<Vec<f32>>> = std::sync::Mutex::new(None);
    static VOICE: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
    static DUCK: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
    pub fn speak(samples: Vec<f32>) {
        *CALL.lock().unwrap() = Some(samples);
    }
    #[derive(Default)]
    pub struct Mixer {
        synth: Synth,
        call: Vec<f32>,
        cursor: usize,
        duck: f32,
        voice_gain: f32,
    }
    impl Mixer {
        pub fn mix(&mut self, out: &mut [f32], params: Params) {
            if let Ok(mut pending) = CALL.try_lock() {
                if let Some(samples) = pending.take() {
                    self.call = samples;
                    self.cursor = 0;
                }
            }
            let target = f32::from_bits(VOICE.load(Relaxed));
            let mut effects = [0.; 512];
            for block in out.chunks_mut(1024) {
                self.synth.fill(&mut effects[..block.len() / 2], params);
                for (pair, fx) in block.chunks_exact_mut(2).zip(effects.iter()) {
                    self.voice_gain += (target - self.voice_gain) / 240.;
                    let i = self.cursor / 2;
                    let voice = if let Some(&v) = self.call.get(i) {
                        self.duck += (0.43 * target - self.duck) / 864.;
                        let next = self.call.get(i + 1).copied().unwrap_or(0.);
                        self.cursor += 1;
                        if self.cursor % 2 == 0 {
                            (v + next) * 0.5
                        } else {
                            v
                        }
                    } else {
                        self.duck -= self.duck / 5280.;
                        0.
                    };
                    pair.fill(
                        (fx * 0.78 * (1. - self.duck) + voice * self.voice_gain).clamp(-1., 1.),
                    );
                }
            }
            DUCK.store((1. - self.duck).to_bits(), Relaxed);
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use mix::speak;
#[cfg(target_os = "macos")]
pub use mac::Output;
#[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
pub use desktop::Output;

/// Windows and Linux, through rodio as in the engine's own `Sound`.
#[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
pub mod desktop {
    use super::{
        mix::{self, Mixer},
        Params,
    };
    use rodio::{
        mixer::{mixer, Mixer as Bus, MixerSource},
        ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, SampleRate, Source,
    };
    use std::{io::Cursor, time::Duration};

    const STEREO: ChannelCount = ChannelCount::new(2).unwrap();
    const HZ: SampleRate = SampleRate::new(48000).unwrap();
    const CROSSFADE: f32 = 5.;

    /// The engine, the road and the co-driver.
    struct Stage {
        mixer: Mixer,
        block: [f32; 512],
        at: usize,
    }
    impl Iterator for Stage {
        type Item = f32;
        fn next(&mut self) -> Option<f32> {
            if self.at == self.block.len() {
                self.mixer.mix(&mut self.block, mix::params());
                self.at = 0;
            }
            self.at += 1;
            Some(self.block[self.at - 1])
        }
    }
    impl Source for Stage {
        fn current_span_len(&self) -> Option<usize> {
            None
        }
        fn channels(&self) -> ChannelCount {
            STEREO
        }
        fn sample_rate(&self) -> SampleRate {
            HZ
        }
        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    struct Deck {
        file: &'static str,
        player: Player,
        length: f32,
        trim: f32,
    }
    impl Deck {
        fn open(bus: &Bus, file: &'static str, trim: f32) -> Option<Self> {
            let bytes = std::fs::read(crate::art().join(file)).ok()?;
            let song = Decoder::try_from(Cursor::new(bytes)).ok()?;
            let length = song.total_duration()?.as_secs_f32();
            let player = Player::connect_new(bus);
            player.set_volume(0.);
            player.append(song);
            Some(Self {
                file,
                player,
                length,
                trim,
            })
        }
        fn time(&self) -> f32 {
            self.player.get_pos().as_secs_f32()
        }
    }

    pub struct Output {
        bus: Bus,
        current: Option<Deck>,
        tail: Option<Deck>,
        fade: f32,
        _device: Option<MixerDeviceSink>,
    }
    impl Output {
        pub fn new() -> Option<Self> {
            let mut device = DeviceSinkBuilder::open_default_sink().ok()?;
            device.log_on_drop(false);
            Some(Self::on(device.mixer().clone(), Some(device)))
        }
        /// Plays nothing: the second value hands out what would have been heard.
        pub fn silent() -> (Self, MixerSource) {
            let (bus, heard) = mixer(STEREO, HZ);
            (Self::on(bus, None), heard)
        }
        fn on(bus: Bus, device: Option<MixerDeviceSink>) -> Self {
            bus.add(Stage {
                mixer: Mixer::default(),
                block: [0.; 512],
                at: 512,
            });
            Self {
                bus,
                current: None,
                tail: None,
                fade: 0.08,
                _device: device,
            }
        }
        /// Returns how far the song has come: 1 asks for the next one, -1 says it cannot be played.
        pub fn update(&mut self, p: Params, music: f32, voice: f32, song: Option<usize>) -> f32 {
            mix::set(p, voice);
            let Some(song) = song else {
                return -1.;
            };
            let (file, _, trim) = super::SONGS[song];
            let volume = music * mix::duck();
            if self.current.as_ref().map(|d| d.file) != Some(file) {
                let Some(deck) = Deck::open(&self.bus, file, trim) else {
                    return -1.;
                };
                self.tail = self.current.replace(deck);
                self.fade = 0.08;
                if let Some(old) = &mut self.tail {
                    let left = old.length - old.time();
                    self.fade = if left <= CROSSFADE + 0.1 {
                        left.max(0.08)
                    } else {
                        0.8
                    };
                    if volume > 0. {
                        old.trim = (old.player.volume() / volume).min(old.trim);
                    }
                }
            }
            let current = self.current.as_ref().unwrap();
            let t = current.time();
            let x = (t / self.fade).clamp(0., 1.);
            let (up, down) = (x * std::f32::consts::FRAC_PI_2).sin_cos();
            current.player.set_volume(volume * current.trim * up);
            if let Some(old) = &self.tail {
                old.player.set_volume(volume * old.trim * down.max(0.));
                if x >= 1. {
                    self.tail = None;
                }
            }
            if current.length - t <= CROSSFADE || current.player.empty() {
                return 1.;
            }
            t / current.length
        }
    }

    #[test]
    #[ignore = "needs a sound device; plays a moment of silence"]
    fn the_sound_device_opens() {
        let mut out = Output::new().expect("no sound device");
        for _ in 0..20 {
            out.update([0.; super::N], 0., 0., Some(0));
            std::thread::sleep(Duration::from_millis(20));
        }
        // The song only moves on if the device takes samples.
        assert!(out.current.as_ref().unwrap().time() > 0.1);
    }
    #[test]
    fn every_track_has_a_length() {
        let (bus, _heard) = mixer(STEREO, HZ);
        for (file, _, trim) in super::SONGS {
            let deck = Deck::open(&bus, file, *trim).expect(file);
            assert!(deck.length > 100., "{file} {}", deck.length);
        }
    }
    #[test]
    fn radio_is_heard_moves_on_and_fades_over() {
        let (mut out, mut heard) = Output::silent();
        let mut loudest = |out: &mut Output, song, frames| {
            let (mut peak, mut progress) = (0f32, 0.);
            for _ in 0..frames {
                progress = out.update([0.; super::N], 0.9, 1., Some(song));
                for v in heard.by_ref().take(1600) {
                    peak = peak.max(v.abs());
                }
            }
            (peak, progress)
        };
        let (peak, progress) = loudest(&mut out, 0, 300);
        assert!(peak > 0.05 && peak < 1.2, "{peak}");
        assert!(progress > 0.01 && progress < 0.1, "{progress}");
        loudest(&mut out, 1, 2);
        assert!(out.tail.is_some());
        let (peak, _) = loudest(&mut out, 1, 120);
        assert!(peak > 0.02 && out.tail.is_none());
    }
}

#[cfg(target_os = "macos")]
pub mod mac {
    use super::{
        mix::{self, Mixer},
        Params,
    };
    use std::{ffi::c_void, ptr::null_mut};
    type Queue = *mut c_void;
    #[repr(C)]
    struct Format {
        rate: f64,
        id: u32,
        flags: u32,
        packet: u32,
        frames: u32,
        bytes: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }
    #[repr(C)]
    struct Buffer {
        capacity: u32,
        data: *mut f32,
        len: u32,
        user: Queue,
        packets: u32,
        descs: Queue,
        count: u32,
    }
    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioQueueNewOutput(
            fmt: *const Format,
            cb: unsafe extern "C" fn(Queue, Queue, *mut Buffer),
            user: Queue,
            loop_ref: Queue,
            mode: Queue,
            flags: u32,
            q: *mut Queue,
        ) -> i32;
        fn AudioQueueAllocateBuffer(q: Queue, n: u32, b: *mut *mut Buffer) -> i32;
        fn AudioQueueEnqueueBuffer(q: Queue, b: *mut Buffer, n: u32, desc: Queue) -> i32;
        fn AudioQueueStart(q: Queue, time: Queue) -> i32;
        fn AudioQueueDispose(q: Queue, now: u8) -> i32;
    }
    use objc2::{rc::Retained, ClassType};
    use objc2_app_kit::NSSound;
    use objc2_foundation::NSString;

    // Keep file I/O and native music playback on the app thread. Only the
    // synthesizer and its ducking envelope run in the AudioQueue callback.
    const CROSSFADE: f64 = 5.;
    struct Deck {
        file: &'static str,
        sound: Retained<NSSound>,
        trim: f32,
    }
    impl Drop for Deck {
        fn drop(&mut self) {
            unsafe {
                self.sound.stop();
            }
        }
    }
    #[derive(Default)]
    struct Player {
        current: Option<Deck>,
        tail: Option<Deck>,
        fade: f64,
    }
    impl Player {
        fn open(file: &str) -> Option<Retained<NSSound>> {
            let path = crate::art().join(file);
            let name = NSString::from_str(path.to_str()?);
            unsafe { NSSound::initWithContentsOfFile_byReference(NSSound::alloc(), &name, true) }
        }
        fn update(&mut self, file: &'static str, volume: f32, trim: f32) -> f32 {
            unsafe {
                if self.current.as_ref().map(|s| s.file) != Some(file) {
                    let Some(sound) = Self::open(file) else {
                        return -1.;
                    };
                    sound.setVolume(0.);
                    if !sound.play() {
                        return -1.;
                    }
                    self.tail = self.current.replace(Deck { file, sound, trim });
                    self.fade = 0.08;
                    if let Some(old) = &mut self.tail {
                        let left = old.sound.duration() - old.sound.currentTime();
                        self.fade = if left <= CROSSFADE + 0.1 {
                            left.max(0.08)
                        } else {
                            0.8
                        };
                        if volume > 0. {
                            old.trim = (old.sound.volume() / volume).min(old.trim);
                        }
                    }
                }
                let current = self.current.as_ref().unwrap();
                let t = current.sound.currentTime();
                let length = current.sound.duration();
                let x = (t / self.fade).clamp(0., 1.) as f32;
                let (up, down) = (x * std::f32::consts::FRAC_PI_2).sin_cos();
                current.sound.setVolume(volume * current.trim * up);
                if let Some(old) = &self.tail {
                    old.sound.setVolume(volume * old.trim * down.max(0.));
                    if x >= 1. {
                        self.tail = None;
                    }
                }
                if length - t <= CROSSFADE || !current.sound.isPlaying() {
                    return 1.;
                }
                (t / length) as f32
            }
        }
    }

    #[test]
    fn native_radio_can_decode_every_track() {
        for (file, _, _) in super::SONGS {
            let track = Player::open(file).expect(file);
            assert!(unsafe { track.duration() } > 100., "{file}");
        }
    }

    // AudioQueue serializes callbacks. Its context stays alive until synchronous disposal.
    unsafe extern "C" fn render(ctx: Queue, q: Queue, b: *mut Buffer) {
        let mixer = &mut *ctx.cast::<Mixer>();
        let out = std::slice::from_raw_parts_mut((*b).data, (*b).capacity as usize / 4);
        mixer.mix(out, mix::params());
        (*b).len = (*b).capacity;
        AudioQueueEnqueueBuffer(q, b, 0, null_mut());
    }
    pub struct Output(Queue, *mut Mixer, Player);
    impl Drop for Output {
        fn drop(&mut self) {
            unsafe {
                if AudioQueueDispose(self.0, 1) == 0 {
                    drop(Box::from_raw(self.1));
                }
            }
        }
    }
    impl Output {
        pub fn new() -> Option<Self> {
            unsafe {
                let mut q = null_mut();
                let fmt = Format {
                    rate: 48000.,
                    id: u32::from_be_bytes(*b"lpcm"),
                    flags: 9,
                    packet: 8,
                    frames: 1,
                    bytes: 8,
                    channels: 2,
                    bits: 32,
                    reserved: 0,
                };
                let ctx = Box::into_raw(Box::new(Mixer::default()));
                if AudioQueueNewOutput(&fmt, render, ctx.cast(), null_mut(), null_mut(), 0, &mut q)
                    != 0
                {
                    drop(Box::from_raw(ctx));
                    return None;
                }
                let output = Self(q, ctx, Player::default());
                for _ in 0..3 {
                    let mut b = null_mut();
                    if AudioQueueAllocateBuffer(q, 4096, &mut b) != 0 {
                        return None;
                    }
                    render(ctx.cast(), q, b);
                }
                (AudioQueueStart(q, null_mut()) == 0).then_some(output)
            }
        }
        pub fn update(&mut self, p: Params, music: f32, voice: f32, song: Option<usize>) -> f32 {
            mix::set(p, voice);
            let Some(song) = song else {
                return -1.;
            };
            let (file, _, trim) = super::SONGS[song];
            self.2.update(file, music * mix::duck(), trim)
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::physics::{Input, CARS};
    #[test]
    fn recordings_cover_the_grid() {
        assert_eq!(Motor::WAV.len(), 44 + CARS.len() * 6 * Motor::LEN * 2);
        let bytes = 6 * 2 * Motor::LEN;
        for (i, samples) in Motor::WAV[44..].chunks_exact(bytes).enumerate() {
            assert!(Motor::WAV[44..44 + i * bytes]
                .chunks_exact(bytes)
                .all(|other| other != samples));
        }
        let assets = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&assets);
        g.mode = Mode::Start;
        let mut banks = [false; CARS.len()];
        for id in 0..CARS.len() {
            g.selected = id;
            let mut mixer = Motor::default();
            let mut peak = 0f32;
            for step in 0..240 {
                g.car.free_revs = 1. - (step as f32 / 120. - 1.).abs();
                g.car.throttle = if step < 120 { 1. } else { 0. };
                let p = parameters(&g);
                banks[p[5] as usize] = true;
                let mut sum = 0.;
                for _ in 0..800 {
                    let v = mixer.next(&p);
                    peak = peak.max(v.abs());
                    sum += v * v;
                }
                assert!(
                    sum > 0.015 && peak < 1.,
                    "Car {id} step {step}, energy {sum}, peak {peak}"
                );
            }
            println!("{} peak {peak}", CARS[id].name);
            for _ in 0..24000 {
                mixer.next(&[0.; N]);
            }
            assert_eq!(mixer.next(&[0.; N]), 0.);
        }
        assert!(banks.into_iter().all(|b| b));
    }
    #[test]
    fn engine_level_is_independent_and_redline_is_steady() {
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&a);
        g.mode = Mode::Race;
        g.car.free_revs = 1.;
        g.car.throttle = 1.;
        let music = music_gain(&g);
        let low = parameters(&g);
        assert!(low[9] > 0.);
        for frame in 0..120 {
            g.clock = frame as f32 / 60.;
            assert_eq!(parameters(&g), low);
        }
        let cycle = |g: &mut Game| g.key(winit::keyboard::KeyCode::KeyI, &a);
        cycle(&mut g);
        let silent = parameters(&g);
        assert_eq!(&silent[..6], &low[..6]);
        assert!(silent[6..].iter().all(|v| *v == 0.));
        assert_eq!(music_gain(&g), music);
        cycle(&mut g);
        assert!(parameters(&g)[9] > low[9]);
        cycle(&mut g);
        assert_eq!(parameters(&g), low);
    }
    #[test]
    #[ignore = "render engine audio examples at 48 kHz"]
    fn export_engines() {
        use std::io::Write;
        let a = snowdrop::assets::load(&crate::art(), None).unwrap();
        let mut g = Game::new(&a);
        g.traffic = false;
        for id in [24, 2, 7, 25, 4, 18, 19, 12] {
            let path = format!("out/viraj/motor-{id}.f32");
            let mut file = std::fs::File::create(path).unwrap();
            g.selected = id;
            g.start(&a);
            let mut synth = Synth::default();
            for frame in 0..455 {
                let gas = matches!(frame,17..=50|71..=98|144..=388);
                g.tick(
                    1. / 60.,
                    Input {
                        gas: gas as u8 as f32,
                        ..Default::default()
                    },
                );
                let mut samples = [0.; 800];
                synth.fill(&mut samples, parameters(&g));
                file.write_all(bytemuck::cast_slice(&samples)).unwrap();
            }
        }
    }
}

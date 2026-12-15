// All of the samples are made here. No downloads or audio worklet needed.
(() => {
  "use strict";
  const tau = Math.PI * 2, random = Math.random, rate = 24000;
  const hz = midi => 440 * 2 ** ((midi - 69) / 12);
  const notes = new Map(), hooves = [], wind = [];
  let ctx, master, dry, room, noise, muted = false, paused = false, sleepTimer;
  let bar = 0, nextBar = 0, nextWind = 0, lastGameTime, stride = 0, airborne = false;

  function buffer(seconds, fill) {
    const b = ctx.createBuffer(1, Math.ceil(rate * seconds), rate);
    fill(b.getChannelData(0));
    return b;
  }

  // Steel string modes. Picking near the bridge excites high harmonics that
  // die away before the fundamental. Cache the few pitches used in the score.
  function guitar(midi) {
    if (notes.has(midi)) return notes.get(midi);
    const base = hz(midi);
    const sample = buffer(4.5, data => {
      for (let n = 1; n <= 24 && n * base < 8500; n++) {
        const f = base * n * (1 + n * n * 0.000018);
        const w = tau * f / rate;
        const decay = 0.96 + 0.0006 * f + 0.083 * n ** 1.45;
        const r = Math.exp(-decay / rate);
        const gain = Math.sin(n * 0.51) * Math.sin(n * 0.91) / n;
        // A damped resonator at each partial, stopping below -60 dB.
        const a = 2 * r * Math.cos(w), b = r * r;
        let prev = 0, cur = gain * Math.sin(w);
        const end = Math.min(data.length, rate * 7 / decay);
        for (let j = 0; j < end; j++) {
          data[j] += cur;
          const next = a * cur - b * prev;
          prev = cur;
          cur = next;
        }
      }
      let wood = 0;
      for (let j = 0; j < data.length; j++) {
        const t = j / rate;
        wood += 0.23 * (random() * 2 - 1 - wood);
        data[j] += wood * 0.42 * Math.exp(-88 * t);
        data[j] += 0.092 * Math.sin(tau * 109 * t) * Math.exp(-32 * t);
        data[j] *= Math.min(1, j / 50, (data.length - j) / 600);
      }
    });
    notes.set(midi, sample);
    return sample;
  }

  // Each hoof has a different hollow knock followed by grit hitting the soil.
  function hoof(pitch) {
    return buffer(0.23, data => {
      let grit = 0, mud = 0;
      for (let j = 0; j < data.length; j++) {
        const t = j / rate, strike = tau * pitch * t;
        grit += 0.31 * (random() * 2 - 1 - grit);
        mud += 0.09 * (grit - mud);
        const thud = Math.sin(strike * (1 + 0.6 * Math.exp(-42 * t))) * Math.exp(-32 * t);
        const clop = Math.sin(strike * 4.23) * Math.exp(-84 * t);
        const dirt = grit * (Math.exp(-23 * t) + 0.8 * Math.exp(-160 * t));
        const scrape = (mud + 0.17 * grit) * Math.exp(-34 * Math.abs(t - 0.038));
        data[j] = (thud * 0.57 + clop * 0.33 + dirt + scrape) * Math.min(1, j / 25);
      }
    });
  }

  function route(source, gain, pan, wet) {
    const level = ctx.createGain(), place = ctx.createStereoPanner();
    level.gain.value = gain;
    place.pan.value = pan;
    source.connect(level).connect(place).connect(dry);
    if (wet) {
      const send = ctx.createGain();
      send.gain.value = wet;
      place.connect(send).connect(room);
    }
    return level.gain;
  }

  function play(sample, at, volume, pan = 0, pitch = 1, wet = 0) {
    const player = ctx.createBufferSource();
    player.buffer = sample;
    player.playbackRate.value = pitch;
    route(player, volume, pan, wet);
    player.start(at);
  }

  function pick(midi, at, volume, pan = 0) {
    play(guitar(midi), at, volume, pan, 0.999 + 0.002 * random(), 0.43);
  }

  function envelope(source, at, volume, attack, duration, pan, wet) {
    const gain = route(source, 0, pan, wet);
    gain.setValueAtTime(0, at);
    gain.linearRampToValueAtTime(volume, at + attack);
    gain.exponentialRampToValueAtTime(0.00001, at + duration);
  }

  function tone(f, at, volume, attack, duration, pan = 0, bend = 1) {
    const osc = ctx.createOscillator();
    osc.frequency.setValueAtTime(f, at);
    osc.frequency.exponentialRampToValueAtTime(f * bend, at + duration);
    envelope(osc, at, volume, attack, duration, pan, 0.68);
    osc.start(at);
    osc.stop(at + duration);
  }

  function breeze(f, q) {
    const src = ctx.createBufferSource(), filter = ctx.createBiquadFilter();
    src.buffer = noise;
    src.loop = true;
    filter.type = "bandpass";
    filter.Q.value = q;
    filter.frequency.value = f;
    src.connect(filter);
    return {src, filter};
  }

  function rustle(at, f, volume, duration, pan = 0) {
    const {src, filter} = breeze(f, 1.4);
    envelope(filter, at, volume, Math.min(0.04, duration * 0.15), duration, pan, 0.16);
    src.start(at, random() * 5);
    src.stop(at + duration);
  }

  // Eight bars in drop D, leaving room between phrases for the trail sounds.
  // Each row is a bass note and a sequence of [eighth, MIDI, accent] triples.
  const theme = [
    [38, [1, 45, 0.6], [3, 62, 1], [6.5, 65, 0.7]],
    [38, [0.2, 57, 0.6], [2, 64, 0.85], [4, 62, 0.82]],
    [34, [0.2, 53, 0.75], [1, 57, 0.5], [4, 65, 0.8], [5, 69, 0.9]],
    [36, [1, 55, 0.7], [2.5, 67, 0.84]],
    [38, [0.15, 50, 0.6], [3, 69, 0.9], [5, 72, 0.7], [6, 74, 0.72]],
    [41, [1, 57, 0.6], [2, 69, 0.78], [4, 65, 0.86], [7, 64, 0.64]],
    [33, [0.17, 52, 0.55], [2, 61, 0.9], [4.5, 57, 0.75]],
    [38, [0.1, 45, 0.55], [0.35, 62, 1]],
  ];

  function phrase(at, dusk) {
    const [bass, ...melody] = theme[bar % theme.length];
    const eighth = 0.43 + 0.047 * dusk;
    const quiet = Math.floor(bar / theme.length) % 2;
    pick(bass, at, 0.182, -0.18);
    for (const [step, midi, level] of melody) {
      if (quiet && (bar % 4 === 3 || level < 0.65)) continue;
      const when = at + step * eighth + random() * 0.027;
      pick(midi, when, (quiet ? 0.108 : 0.159) * level, 0.13);
      if (!quiet && level >= 0.85) pick(midi + 12, when + 0.022, 0.026, -0.28);
    }
    if (bar % 4 === 0) {
      // Faint bowed double stop on the far side of the valley.
      for (const f of [146.6, 147.1, 219.8]) {
        tone(f, at, 0.012 + dusk * 0.006, 2.8, 12, -0.28, 1.002);
      }
    }
    bar++;
    nextBar = at + eighth * 8;
  }

  function build() {
    master = ctx.createGain();
    master.gain.value = 0;
    dry = ctx.createGain();
    const limiter = ctx.createDynamicsCompressor();
    limiter.threshold.value = -12;
    limiter.knee.value = 10;
    limiter.ratio.value = 5;
    limiter.attack.value = 0.004;
    limiter.release.value = 0.22;
    dry.connect(limiter).connect(master).connect(ctx.destination);

    // Wide, quick early reflections and a darker tail.
    room = ctx.createConvolver();
    const impulse = ctx.createBuffer(2, Math.floor(ctx.sampleRate * 2.6), ctx.sampleRate);
    for (let c = 0; c < 2; c++) {
      const samples = impulse.getChannelData(c);
      let low = 0;
      for (let j = Math.floor(0.047 * ctx.sampleRate); j < samples.length; j++) {
        low += 0.34 * (random() * 2 - 1 - low);
        samples[j] = low * Math.exp(-2.8 * j / ctx.sampleRate);
      }
    }
    room.buffer = impulse;
    room.connect(dry);
    noise = buffer(7, data => {
      for (let j = 0; j < data.length; j++) data[j] = 2 * random() - 1;
    });
    for (const [f, q, pan] of [[144, 0.86, -0.33], [523, 1.6, 0.42], [930, 6, 0.06]]) {
      const {src, filter} = breeze(f, q);
      const gain = route(filter, 0, pan, 0);
      src.playbackRate.value = 0.78 + random() * 0.42;
      src.start(0, random() * 6);
      wind.push({f, filter, gain});
    }
    for (const pitch of [102, 91, 128, 116]) hooves.push(hoof(pitch));
    nextBar = ctx.currentTime + 0.12;
  }

  function sleeping() {
    return muted || paused || document.hidden;
  }

  function sync() {
    if (!ctx) return;
    clearTimeout(sleepTimer);
    const quiet = sleeping();
    master.gain.setTargetAtTime(quiet ? 0 : 0.78, ctx.currentTime, quiet ? 0.01 : 0.04);
    if (quiet) {
      lastGameTime = undefined;
      sleepTimer = setTimeout(() => {
        if (sleeping()) ctx.suspend().catch(() => {});
      }, 65);
    } else {
      ctx.resume().catch(() => {});
    }
  }

  function unlock() {
    if (!ctx) {
      const Audio = window.AudioContext || window.webkitAudioContext;
      if (!Audio) return;
      ctx = new Audio();
      build();
      sync();
    } else if (ctx.state !== "running" && !sleeping()) {
      sync();
    }
  }

  function update(time, speed, inAir, dusk, onPause) {
    if (paused !== onPause) {
      paused = onPause;
      sync();
    }
    // The Rust controller keeps counting distance while airborne and reuses
    // that stride on landing. Track it even before the user enables sound.
    if (time < lastGameTime) stride = 0;
    const dt = Math.min(0.12, Math.max(0, time - (lastGameTime ?? time)));
    lastGameTime = time;
    const amount = Math.abs(speed) * dt / 96, start = stride;
    stride = (stride + amount) % 1;
    const landed = airborne && !inAir;
    airborne = inAir;
    if (!ctx || sleeping() || ctx.state !== "running") return;
    const now = ctx.currentTime;
    if (now + 0.16 >= nextBar) phrase(Math.max(now, nextBar), dusk);
    if (now >= nextWind) {
      const gust = 0.5 + 0.27 * Math.sin(now * 0.56) + 0.23 * Math.cos(now * 0.91);
      const level = 0.6 + 0.65 * gust + 0.33 * Math.abs(speed) / 235;
      wind.forEach(({f, filter, gain}, i) => {
        filter.frequency.setTargetAtTime(f * (0.86 + 0.35 * gust), now, 0.42);
        gain.setTargetAtTime([0.17, 0.046, 0.023][i] * level, now, 0.32);
      });
      nextWind = now + 0.15;
    }

    // Match the contact frames in rider.py. Preserve the spacing between
    // impacts even if several crossed during one slow browser frame.
    if (landed) {
      play(hooves[0], now, 0.43, -0.06, 0.77, 0.12);
      rustle(now, 730, 0.31, 0.67);
    }
    if (Math.abs(speed) <= 9 || inAir) return;
    for (const [index, frame] of [0, 2, 3, 5].entries()) {
      const offset = (frame / 12 - start + 1) % 1;
      if (offset >= amount) continue;
      const at = now + offset * dt / amount + random() * 0.009;
      const weight = [0.76, 1, 0.68, 0.9][index] * (0.1 + 0.14 * Math.abs(speed) / 235);
      play(hooves[index], at, weight * (0.88 + 0.24 * random()),
        index % 2 ? 0.12 : -0.12, 0.9 + random() * 0.19, 0.12);
    }
  }

  function cue(name) {
    if (!ctx || sleeping()) return;
    const at = ctx.currentTime;
    switch (name) {
      case "letter":
        rustle(at, 2900, 0.19, 0.28);
        rustle(at + 0.11, 1700, 0.24, 0.45);
        pick(69, at + 0.15, 0.18);
        pick(74, at + 0.3, 0.14);
        break;
      case "wire":
        for (const t of [0, 0.09, 0.19, 0.39, 0.59, 0.68]) {
          rustle(at + t, 2400, 0.28, 0.071);
          tone(880, at + t, 0.049, 0.005, t === 0.39 ? 0.23 : 0.1);
        }
        break;
      case "bell":
        for (const [ratio, volume, seconds] of [[0.5, 0.077, 9], [1, 0.11, 7],
          [1.19, 0.07, 6], [1.5, 0.04, 5], [2.01, 0.08, 4], [2.67, 0.042, 2], [4.13, 0.04, 1.1]]) {
          tone(293.66 * ratio, at, volume, 0.009, seconds, 0.24);
        }
        rustle(at, 810, 0.42, 0.31, 0.24);
        break;
      case "train":
        for (const [t, pan] of [[0, -0.58], [2.4, -0.14]]) {
          for (const f of [293.66, 349.23, 440.4, 586]) {
            tone(f, at + t, 0.044, 0.42, t ? 5.2 : 3.7, pan, 0.946);
          }
          rustle(at + t, 1350, 0.36, 4.5, pan);
        }
        // The locomotive takes just over three seconds to reach the depot.
        for (let i = 0; i < 21; i++) {
          const t = i * 0.32;
          const pan = (t - 3.25) * 0.23;
          const level = 1 - Math.abs(pan);
          rustle(at + t, 450, level * 0.39, 0.76, pan);
          play(hooves[1], at + t, level * 0.2, pan, 0.72);
          play(hooves[2], at + t + 0.086, level * 0.124, pan, 0.66);
        }
        break;
      case "win":
        [38, 45, 50, 57, 62, 66, 69, 74].forEach((m, j) => pick(m, at + j * 0.14, 0.185));
        break;
      case "jump":
        play(hooves[1], at, 0.32, 0, 0.76);
        rustle(at, 420, 0.38, 0.86);
        break;
      case "bump":
        play(hooves[3], at, 0.47, 0, 0.63);
        rustle(at, 720, 0.55, 0.66);
        tone(1860, at + 0.08, 0.039, 0.002, 0.58);
        break;
      case "fire":
        rustle(at, 188, 0.63, 2.9);
        for (let i = 0; i < 15; i++) rustle(at + random() * 1.8, 1500 + random() * 1900, 0.18, 0.09);
        break;
    }
  }

  document.addEventListener("visibilitychange", sync);
  window.score = {unlock, update, cue, mute(value) { muted = value; sync(); }};
})();

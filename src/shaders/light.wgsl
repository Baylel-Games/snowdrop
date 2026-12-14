// Everything that happens after the slices are drawn, in full-screen passes over the low-res picture:
//   fs_lamps   1/8 size: the largest light scale of any lamp pixel in each 8 x 8 block
//   fs_spread  1/8 size: the same, spread two blocks out, so one read tells a pixel whether a lamp is in reach
//   fs_light   the lighting, outline, lamp halo, ground and ground shadow of the skill's lightStack, per pixel
//
// A frame with effects uses fs_lamps_fx and fs_light_fx instead. They read two more pictures from the effects pass:
// `glow_tex`, whose pixels count as lamps for the mask and the halo, and `fx_tex`, which is laid over the finished
// pixel. They are separate entry points, not a switch in the globals, so a frame without effects runs the same
// code, at the same speed, as before effects existed.

struct Globals {
  view: vec4<f32>,     // width, height, squash, unused
  cam: vec4<f32>,      // centre x, y, cos, sin of the camera turn
  shake: vec4<f32>,    // whole px the picture is knocked aside this frame (x, y), unused
  light: vec4<f32>,    // light direction x, y on screen, outline on, lighting on
  ground: vec4<f32>,   // 0 flat colour / 1 city streets / 2 meadow; streets: pitch x, y; meadow: path swing, swing length, half width
  ground2: vec4<f32>,  // streets: block width, height; meadow: the yard's middle x, y and radius
  bg: vec4<f32>,       // flat ground colour 0..255
  world: vec4<f32>,    // world width, height
  wind: vec4<f32>,     // used by slices.wgsl
  wind2: vec4<f32>,
  pushers: array<vec4<f32>, 16>,
  blink: array<vec4<f32>, 128>,
  grade_mul: vec4<f32>,   // the time of day: every pixel but a lamp's is multiplied by rgb (w: 1 if there is one)
  grade_add: vec4<f32>,   // and has this added, 0..255 (w: number of lights)
  lights: array<vec4<f32>, 16>,      // x, y in the world, radius, strength
  light_col: array<vec4<f32>, 16>,   // colour 0..1
}
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var colour_tex: texture_2d<f32>;
@group(0) @binding(2) var info_tex: texture_2d<u32>;
@group(0) @binding(3) var lamp_tex: texture_2d<u32>;
@group(0) @binding(4) var fx_tex: texture_2d<f32>;     // effects: colour times opacity, opacity
@group(0) @binding(5) var glow_tex: texture_2d<f32>;   // effects that shine: their colour

const LAMP: u32 = 4u;
const SHADOW: u32 = 8u;
const OBJECT: u32 = 16u;
// A shining effect pixel is a lamp of this light scale: its halo reaches 4 px times this.
const GLOW_K: u32 = 2u;
// In the 1/8-size masks: the largest lamp scale in reach in the low two bits, and this bit where shining effect
// pixels are in reach, so only pixels near an effect pay for reading the glow picture.
const NEAR_GLOW: u32 = 4u;
// A lamp is a few pixels, an effect sprite a few dozen: each of its pixels gives this share of a lamp pixel's light.
const GLOW_GAIN: f32 = 0.4;

@vertex
fn vs(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
  return vec4<f32>(f32(i32(vi & 1u) * 4 - 1), f32(i32(vi >> 1u) * 4 - 1), 0.0, 1.0);
}

fn info_at(p: vec2<i32>) -> vec2<u32> {
  let size = vec2<i32>(textureDimensions(info_tex));
  if (p.x < 0 || p.y < 0 || p.x >= size.x || p.y >= size.y) { return vec2<u32>(0u); }
  return textureLoad(info_tex, p, 0).rg;
}
// The colour of a shining effect pixel, 0..1; black where there is none.
fn glow_at(p: vec2<i32>) -> vec3<f32> {
  let size = vec2<i32>(textureDimensions(glow_tex));
  if (p.x < 0 || p.y < 0 || p.x >= size.x || p.y >= size.y) { return vec3<f32>(0.0); }
  return textureLoad(glow_tex, p, 0).rgb;
}
fn height_at(p: vec2<i32>) -> i32 { return i32(info_at(p).r); }
fn is_object(p: vec2<i32>) -> bool { return (info_at(p).g & OBJECT) != 0u; }

@fragment
fn fs_lamps(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
  let base = vec2<i32>(pos.xy) * 8;
  var k = 0u;
  for (var y = 0; y < 8; y++) {
    for (var x = 0; x < 8; x++) {
      let i = info_at(base + vec2<i32>(x, y));
      if ((i.g & LAMP) != 0u) { k = max(k, i.g & 3u); }
    }
  }
  return vec4<u32>(k, 0u, 0u, 0u);
}

// The same, plus the NEAR_GLOW bit for a block that holds shining effect pixels.
@fragment
fn fs_lamps_fx(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
  let base = vec2<i32>(pos.xy) * 8;
  var k = 0u;
  var shining = 0u;
  for (var y = 0; y < 8; y++) {
    for (var x = 0; x < 8; x++) {
      let i = info_at(base + vec2<i32>(x, y));
      if ((i.g & LAMP) != 0u) { k = max(k, i.g & 3u); }
      if (shining == 0u) {
        let c = glow_at(base + vec2<i32>(x, y));
        if (max(c.r, max(c.g, c.b)) > 0.0) { shining = NEAR_GLOW; }
      }
    }
  }
  return vec4<u32>(k | shining, 0u, 0u, 0u);
}

@fragment
fn fs_spread(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<u32> {
  let p = vec2<i32>(pos.xy);
  let size = vec2<i32>(textureDimensions(lamp_tex));
  var k = 0u;
  var shining = 0u;
  for (var y = -2; y <= 2; y++) {
    for (var x = -2; x <= 2; x++) {
      let q = p + vec2<i32>(x, y);
      if (q.x < 0 || q.y < 0 || q.x >= size.x || q.y >= size.y) { continue; }
      let v = textureLoad(lamp_tex, q, 0).r;
      k = max(k, v & 3u);
      shining |= v & NEAR_GLOW;
    }
  }
  return vec4<u32>(k | shining, 0u, 0u, 0u);
}

fn px(v: vec3<f32>) -> vec3<f32> { return floor(clamp(v, vec3<f32>(0.0), vec3<f32>(255.0)) + 0.5); }

// A number 0..1 for a whole-number place. Integer arithmetic only, so scene.rs computes the very same numbers and
// can plant grass where this file paints grass.
fn hash2(p: vec2<i32>) -> f32 {
  var h = (u32(p.x) * 0x9E3779B1u) ^ (u32(p.y) * 0x85EBCA77u);
  h ^= h >> 15u; h *= 0x2C1B3C6Du; h ^= h >> 12u; h *= 0x297A2D39u; h ^= h >> 15u;
  return f32(h & 0xFFFFu) / 65535.0;
}
// Smooth noise 0..1 that changes over about `cell` px.
fn vnoise(p: vec2<f32>, cell: f32) -> f32 {
  let q = p / cell;
  let i = floor(q);
  let f = q - i;
  let u = f * f * (3.0 - 2.0 * f);
  let n = vec2<i32>(i);
  return mix(mix(hash2(n), hash2(n + vec2<i32>(1, 0)), u.x), mix(hash2(n + vec2<i32>(0, 1)), hash2(n + vec2<i32>(1, 1)), u.x), u.y);
}

// The meadow at dusk: a grass floor in a few warm greens, bare earth where the noise runs high (scene.rs plants no
// tufts there), and a trodden path that swings south from a round yard. `Meadow` in scene.rs has the same shapes.
fn meadow_at(w: vec2<f32>) -> vec3<f32> {
  let speck = hash2(vec2<i32>(w));
  let n2 = vnoise(w + vec2<f32>(311.0, 97.0), 53.0);
  let bare = vnoise(w, 190.0) * 0.65 + n2 * 0.35;
  let yard = g.ground2.xy;
  let south = w.y - yard.y;
  var d = length(w - yard) - g.ground2.z;
  if (south > 0.0) {
    let mid = yard.x + g.ground.y * sin(south * 6.2832 / g.ground.z) * clamp((south - 340.0) / 300.0, 0.0, 1.0);
    d = min(d, abs(w.x - mid) - g.ground.w);
  }
  d += (vnoise(w, 11.0) - 0.5) * 7.0;                                // a ragged edge
  if (d < 0.0) {
    if (speck > 0.95) { return vec3<f32>(178.0, 150.0, 110.0); }     // pebbles
    if (speck < 0.08) { return vec3<f32>(126.0, 98.0, 68.0); }
    if (d > -2.5) { return vec3<f32>(128.0, 100.0, 68.0); }          // darker toward the grass
    return vec3<f32>(152.0, 122.0, 84.0);
  }
  if (d < 2.0) { return vec3<f32>(66.0, 66.0, 36.0); }
  let dither = (speck - 0.5) * 0.09;
  if (bare + dither > 0.63) {
    if (speck > 0.93) { return vec3<f32>(132.0, 106.0, 72.0); }
    if (speck < 0.05) { return vec3<f32>(96.0, 78.0, 54.0); }
    let blotch = vnoise(w + vec2<f32>(57.0, 911.0), 19.0) + dither * 3.0;
    if (blotch > 0.66) { return vec3<f32>(102.0, 90.0, 56.0); }       // a little moss
    return select(vec3<f32>(110.0, 88.0, 60.0), vec3<f32>(120.0, 96.0, 64.0), bare + dither > 0.69);
  }
  if (bare + dither > 0.60) { return vec3<f32>(88.0, 82.0, 46.0); }  // thin grass round the bare patches
  let tone = n2 + (speck - 0.5) * 0.25;
  if (tone > 0.62) { return vec3<f32>(96.0, 100.0, 48.0); }
  if (tone > 0.38) { return vec3<f32>(82.0, 90.0, 44.0); }
  return vec3<f32>(70.0, 80.0, 42.0);
}

// The ground under a screen pixel, 0..255: one flat colour, city blocks and streets, or a meadow, drawn from the
// world position.
fn world_at(p: vec2<f32>) -> vec2<f32> {
  let r = vec2<f32>(p.x - g.view.x * 0.5 - g.shake.x, (p.y - g.view.y * 0.5 - g.shake.y) / g.view.z);
  return floor(g.cam.xy + vec2<f32>(r.x * g.cam.z + r.y * g.cam.w, -r.x * g.cam.w + r.y * g.cam.z));
}

fn ground_at(p: vec2<f32>) -> vec3<f32> {
  if (g.ground.x < 0.5) { return g.bg.rgb; }
  let w = world_at(p);
  if (g.ground.x > 1.5) {
    // Past the world's edge nothing is planted: there it is the dark floor of the wood that stands round the field,
    // with a ragged edge. (The field's own camera never looks this far.)
    let past = max(max(-w.x, w.x - g.world.x), max(-w.y, w.y - g.world.y));
    if (past > (vnoise(w, 23.0) - 0.5) * 24.0) { return select(vec3<f32>(24.0, 30.0, 22.0), vec3<f32>(30.0, 36.0, 25.0), hash2(vec2<i32>(w)) > 0.6); }
    return meadow_at(w);
  }
  if (w.x < 0.0 || w.y < 0.0 || w.x >= g.world.x || w.y >= g.world.y) { return vec3<f32>(16.0, 19.0, 25.0); }
  let pitch = g.ground.yz;
  let block = g.ground2.xy;
  let l = w - floor(w / pitch) * pitch;
  if (l.x < block.x && l.y < block.y) {
    let edge = l.x < 2.0 || l.y < 2.0 || l.x >= block.x - 2.0 || l.y >= block.y - 2.0;
    if (edge) { return vec3<f32>(74.0, 80.0, 94.0); }
    let tile = (i32(l.x) % 16 == 0) || (i32(l.y) % 16 == 0);
    return select(vec3<f32>(52.0, 57.0, 70.0), vec3<f32>(46.0, 51.0, 63.0), tile);
  }
  var road = vec3<f32>(30.0, 34.0, 42.0);
  let across = l.y - block.y - (pitch.y - block.y) * 0.5;          // distance from the middle of the east-west street
  if (l.y >= block.y && abs(across) < 1.0 && i32(w.x) % 24 < 12) { road = vec3<f32>(120.0, 112.0, 84.0); }
  let along = l.x - block.x - (pitch.x - block.x) * 0.4;           // parking line on the north-south street
  if (l.x >= block.x && l.y < block.y && abs(along) < 1.0) { road = vec3<f32>(58.0, 62.0, 72.0); }
  return road;
}

// Halo: every lamp pixel within reach of `p` adds a little of its colour.
fn halo(p: vec2<i32>) -> vec3<f32> {
  var acc = vec3<f32>(0.0);
  let reach = 4 * i32(textureLoad(lamp_tex, p / 8, 0).r & 3u);
  for (var dy = -reach; dy <= reach; dy++) {
    for (var dx = -reach; dx <= reach; dx++) {
      let q = p + vec2<i32>(dx, dy);
      let i = info_at(q);
      if ((i.g & LAMP) == 0u) { continue; }
      let kq = f32(i.g & 3u);
      let rr = 4.0 * kq + 0.3;
      let d = length(vec2<f32>(f32(dx), f32(dy)));
      if (d > rr || d == 0.0) { continue; }
      let w = 1.0 - d / rr;
      acc += textureLoad(colour_tex, q, 0).rgb * 255.0 * (w * w * 0.085 / (kq * kq));
    }
  }
  return acc;
}

// The same, with shining effect pixels as lamps too.
fn halo_fx(p: vec2<i32>) -> vec3<f32> {
  var acc = vec3<f32>(0.0);
  let mask = textureLoad(lamp_tex, p / 8, 0).r;
  let near_glow = (mask & NEAR_GLOW) != 0u;
  let reach = 4 * i32(max(mask & 3u, select(0u, GLOW_K, near_glow)));
  for (var dy = -reach; dy <= reach; dy++) {
    for (var dx = -reach; dx <= reach; dx++) {
      let q = p + vec2<i32>(dx, dy);
      let i = info_at(q);
      var kq = f32(i.g & 3u);
      var shine = vec3<f32>(0.0);
      if ((i.g & LAMP) != 0u) {
        shine = textureLoad(colour_tex, q, 0).rgb;
      } else {
        if (!near_glow) { continue; }
        shine = glow_at(q) * GLOW_GAIN;
        if (max(shine.r, max(shine.g, shine.b)) <= 0.0) { continue; }
        kq = f32(GLOW_K);
      }
      let rr = 4.0 * kq + 0.3;
      let d = length(vec2<f32>(f32(dx), f32(dy)));
      if (d > rr || d == 0.0) { continue; }
      let w = 1.0 - d / rr;
      acc += shine * 255.0 * (w * w * 0.085 / (kq * kq));
    }
  }
  return acc;
}

fn light(pos: vec4<f32>, fx: bool) -> vec4<f32> {
  let p = vec2<i32>(pos.xy);
  let me = info_at(p);
  let object = (me.g & OBJECT) != 0u;
  let lamp = (me.g & LAMP) != 0u;
  let lit = g.light.w > 0.5;
  var colour = textureLoad(colour_tex, p, 0).rgb * 255.0;
  var outline = false;

  if (object) {
    if (lit && !lamp) {
      let k = i32(me.g & 3u);
      let h = i32(me.r);
      let lx = g.light.x;
      let ly = g.light.y;
      let wx = abs(lx);
      var sx = 0;
      if (lx > 0.2) { sx = 1; } else if (lx < -0.2) { sx = -1; }
      var f = 1.0;
      if (height_at(p + vec2<i32>(0, -1)) > h) { f = 0.82 + 0.3 * ly; }               // wall: lit from the front, dim from behind
      if (sx != 0) {
        let toward = height_at(p + vec2<i32>(sx * 2 * k, 0));
        let away = height_at(p - vec2<i32>(sx * 2 * k, 0));
        if (toward >= h + 2 * k) { f *= 1.0 - 0.38 * wx; }                             // in the shade of something taller
        else if (toward < h - k) { f *= 1.0 + 0.28 * wx; }                             // edge facing the light
        if (away < h - k && toward >= h - k) { f *= 1.0 - 0.16 * wx; }                 // edge facing away
      }
      if (ly < -0.2 && height_at(p + vec2<i32>(0, -3 * k)) > h + 4 * k) { f *= 1.0 + 0.3 * ly; }   // shadow from a taller part behind
      if (ly > 0.2 && height_at(p + vec2<i32>(0, 3 * k)) > h + k) { f *= 1.0 - 0.3 * ly; }         // or from one in front
      f *= 0.92;
      colour = px(colour * f * vec3<f32>(0.95, 1.0, 1.06));
    }
  } else if (g.light.z > 0.5) {
    outline = is_object(p + vec2<i32>(-1, 0)) || is_object(p + vec2<i32>(1, 0)) || is_object(p + vec2<i32>(0, -1)) || is_object(p + vec2<i32>(0, 1));
  }

  var acc = vec3<f32>(0.0);
  if (lit) {
    if (fx) { acc = halo_fx(p); } else { acc = halo(p); }
  }
  let m = max(acc.r, max(acc.g, acc.b));
  let ground = ground_at(pos.xy);

  var out = ground;
  if (object) {
    out = colour;
    if (m >= 3.0 && !lamp) { out = px(colour + acc); }
  } else if (outline) {
    out = vec3<f32>(6.0, 8.0, 14.0);
    if (m >= 3.0) { out = px(out + acc); }
  } else if (m >= 3.0) {
    let a = floor(min(170.0, m * 1.5) + 0.5) / 255.0;                                  // a translucent glow over the ground
    out = px(acc / m * 255.0) * a + ground * (1.0 - a);
  } else if ((me.g & SHADOW) != 0u) {
    out = ground * (1.0 - 120.0 / 255.0);
  }
  // The time of day colours everything but the lamps. Near a light the pixel goes back toward what it was before
  // that, tinted by the light: by night a lantern stands in a pool of its own daylight, and whoever walks into it
  // is lit. The light falls on the ground under the pixel, which for an object is as far below it as it is high.
  if (g.grade_mul.w > 0.5 && !lamp) {
    let plain = out;
    out = out * g.grade_mul.rgb + g.grade_add.rgb;
    let count = i32(g.grade_add.w);
    if (count > 0) {
      var at = pos.xy;
      if (object) { at.y += f32(me.r); }
      let w = world_at(at);
      var lit_by = vec3<f32>(0.0);
      var share = 0.0;
      for (var i = 0; i < count; i++) {
        let l = g.lights[i];
        let d = length(w - l.xy) / l.z;
        if (d >= 1.0) { continue; }
        // steps of brightness, not a smooth fade: the picture is pixel art
        let a = floor((1.0 - d) * (1.0 - d) * l.w * 6.0 + 0.5 + (hash2(vec2<i32>(pos.xy)) - 0.5) * 0.6) / 6.0;
        lit_by += g.light_col[i].rgb * a;
        share += a;
      }
      if (share > 0.0) {
        let a = min(share, 1.0);
        out = mix(out, plain * (lit_by / share) * 1.12, a);
      }
    }
  }
  // hit flash: an object or sprite pixel goes toward white, whatever the lighting and the dusk made of it
  let flash = me.g >> 8u;
  if (object && flash != 0u) { out = mix(out, vec3<f32>(255.0), f32(flash) / 255.0); }
  // effects go over everything: fx.a of the scene is hidden, fx.rgb is added
  if (fx) {
    let f = textureLoad(fx_tex, p, 0);
    out = out * (1.0 - f.a) + f.rgb * 255.0;
  }
  return vec4<f32>(out / 255.0, 1.0);
}

@fragment
fn fs_light(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> { return light(pos, false); }

@fragment
fn fs_light_fx(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> { return light(pos, true); }

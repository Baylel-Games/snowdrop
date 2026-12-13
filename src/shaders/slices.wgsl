// Draws every slice of every object as one instanced quad into three targets:
//   colour  the slice pixel as painted
//   info    r = height (slice index + 1, plus altitude), g = flags (see below)
//   depth   how far the slice is raised, so a higher slice always wins: no sorting anywhere
//
// The slice pixel under a screen pixel is found exactly the way the skill's JavaScript renderer finds it:
// from the pixel centre, un-squash, un-rotate, floor. That keeps the look pixel for pixel.

struct Globals {
  view: vec4<f32>,     // width, height of the low-res picture, squash, unused
  cam: vec4<f32>,      // centre x, y in the world, cos and sin of the camera turn
  light: vec4<f32>,
  ground: vec4<f32>,
  ground2: vec4<f32>,
  bg: vec4<f32>,
  world: vec4<f32>,
  blink: array<vec4<f32>, 128>,   // two per lamp: (off colour 0..255, on share), (period, phase, 0, 0)
}
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var atlas: texture_2d<f32>;

// info.g flags
const LAMP: u32 = 4u;      // glows: stays full bright and casts a halo
const SHADOW: u32 = 8u;    // ground shadow, not part of an object
const OBJECT: u32 = 16u;   // an object pixel (bits 0-1 hold the object's light scale)

struct Instance {
  @location(0) anchor: vec2<f32>,   // the object's place in the world
  @location(1) part: vec2<f32>,     // this slice's pivot relative to the object's pivot, in slice px
  @location(2) rot: vec4<f32>,      // cos, sin of the object's turn on screen, then of this slice's turn
  @location(3) ltd: vec3<f32>,      // lift in px, the object's animation time, depth
  @location(4) rect: vec4<u32>,     // x, y in the atlas and width, height of the trimmed slice
  @location(5) misc: vec4<i32>,     // trimmed rectangle's corner relative to the pivot, height, flags
}

struct Varying {
  @builtin(position) pos: vec4<f32>,
  @location(0) @interpolate(flat) centre: vec4<f32>,   // slice pivot on screen, cos, sin
  @location(1) @interpolate(flat) rect: vec4<u32>,
  @location(2) @interpolate(flat) misc: vec4<i32>,
  @location(3) @interpolate(flat) time: f32,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, in: Instance) -> Varying {
  let squash = g.view.z;
  let rel = in.anchor - g.cam.xy;
  let turned = vec2<f32>(rel.x * g.cam.z - rel.y * g.cam.w, rel.x * g.cam.w + rel.y * g.cam.z);
  // the object snaps to whole pixels; its slices and parts then keep their places relative to each other
  let anchor = floor(vec2<f32>(turned.x + g.view.x * 0.5, turned.y * squash + g.view.y * 0.5) + 0.5);
  var c = anchor + vec2<f32>(in.part.x * in.rot.x - in.part.y * in.rot.y, (in.part.x * in.rot.y + in.part.y * in.rot.x) * squash);
  if ((in.misc.w & 256) != 0) { c += vec2<f32>(in.ltd.x); } else { c.y -= in.ltd.x; }

  // the quad is the trimmed rectangle plus one texel all round; the fragment shader cuts the exact shape
  let lo = vec2<f32>(in.misc.xy) - 1.0;
  let hi = vec2<f32>(in.misc.xy) + vec2<f32>(in.rect.zw) + 1.0;
  let corner = vec2<f32>(f32(vi & 1u), f32((vi >> 1u) & 1u));
  let r = mix(lo, hi, corner);
  let s = c + vec2<f32>(r.x * in.rot.z - r.y * in.rot.w, (r.x * in.rot.w + r.y * in.rot.z) * squash);

  var out: Varying;
  out.pos = vec4<f32>(s.x / g.view.x * 2.0 - 1.0, 1.0 - s.y / g.view.y * 2.0, in.ltd.z, 1.0);
  out.centre = vec4<f32>(c, in.rot.zw);
  out.rect = in.rect;
  out.misc = in.misc;
  out.time = in.ltd.y;
  return out;
}

struct Targets {
  @location(0) colour: vec4<f32>,
  @location(1) info: vec4<u32>,
}

@fragment
fn fs(in: Varying) -> Targets {
  let e = in.pos.xy - in.centre.xy;
  let ey = e.y / g.view.z;
  let s = vec2<f32>(e.x * in.centre.z + ey * in.centre.w, -e.x * in.centre.w + ey * in.centre.z);
  let local = vec2<i32>(floor(s)) - in.misc.xy;
  if (local.x < 0 || local.y < 0 || local.x >= i32(in.rect.z) || local.y >= i32(in.rect.w)) { discard; }
  let texel = textureLoad(atlas, vec2<i32>(in.rect.xy) + local, 0);
  let code = u32(texel.a * 255.0 + 0.5);
  if (code == 0u) { discard; }

  var out: Targets;
  let flags = u32(in.misc.w);
  if ((flags & 256u) != 0u) {
    out.colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.info = vec4<u32>(0u, SHADOW, 0u, 0u);
    return out;
  }
  var colour = texel.rgb;
  var lamp = 0u;
  if (code != 255u) {
    lamp = (code - 2u) & 1u;
    let n = (code - 2u) >> 1u;
    if (n > 0u) {
      let i = ((flags & 63u) + n - 1u) * 2u;
      let phase = fract(in.time / g.blink[i + 1u].x + g.blink[i + 1u].y);
      if (phase >= g.blink[i].w) { colour = g.blink[i].rgb / 255.0; lamp = 0u; }
    }
  }
  out.colour = vec4<f32>(colour, 1.0);
  out.info = vec4<u32>(u32(in.misc.z), OBJECT | (lamp * LAMP) | ((flags >> 6u) & 3u), 0u, 0u);
  return out;
}

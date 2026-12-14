#!/usr/bin/env node
// Turns the objects of sprite-stack viewer pages (the sprite-stack-object skill's output) into files the engine loads.
//
//   node tools/export.js [--out DIR] [page1.html page2.html ...]
//
// With no page it reads the skill's example page. Several pages are merged into one objects.json, in the order given;
// an object id may appear only once. (The older form, node tools/export.js viewer.html [more pages] outDir, still works.)
//
// Writes into DIR (default: assets):
//   objects.json          one entry per object: sizes, paints, parts, animation, and "sway" and "solid" when the page gives them
//   sheets/*.png          the slice sheets exactly as the skill draws them: one row of slices, ground slice on the left
//   ref/<id>-<n>.png      the object drawn by the page's own JavaScript renderer, for comparing with the engine
//
// The page describes motion with JavaScript functions of time (turn, move, lift, bob). The engine cannot run those,
// so each one is sampled RATE times a second over the object's loop and stored as a list of numbers.
// Needs only Node (no packages).
const fs = require("fs"), path = require("path"), zlib = require("zlib"), os = require("os");

const files = [];
let outDir = "assets";
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a === "--out") {
    outDir = process.argv[++i];
    if (!outDir) { console.error("--out needs a folder"); process.exit(2); }
  }
  else if (a.startsWith("-")) { console.error("usage: node tools/export.js [--out DIR] [page1.html page2.html ...]   (did not understand " + a + ")"); process.exit(2); }
  // A page is whatever is named, with any extension, as it always was. Only a last argument that is neither called
  // .html nor an existing file, after at least one page, is the folder to write to (the older form).
  else if (/\.html?$/i.test(a) || !(i === process.argv.length - 1 && files.length) || (fs.existsSync(a) && fs.statSync(a).isFile())) files.push(a);
  else outDir = a;
}
if (!files.length) files.push(path.join(os.homedir(), ".claude/skills/sprite-stack-object/examples/sprite-stack-viewer.html"));
const RATE = 120, BG = [26, 31, 39];
// the views the reference pictures are taken from: turn in degrees, time in seconds
const REFS = [{ turn: 35, t: 1.3 }, { turn: 200, t: 2.7 }, { turn: 0, t: 0 }];

// Each page brings its own copy of the skill's renderer and its own build functions, so each is loaded on its own.
function loadPage(file) {
  const html = fs.readFileSync(file, "utf8").split("\r").join("");
  if (!html.includes("//CORE-START") || !html.includes("var OBJECTS = [")) throw new Error(file + ": not a sprite-stack viewer page");
  const core = html.split("//CORE-START")[1].split("//CORE-END")[0];
  const objText = (html.split("var OBJECTS = [")[1] || "").split("\n];")[0];
  return new Function(core + "\nreturn { set: function (w, h, c, v) { W = w; H = h; COUNT = c; VIEW = v; }," +
    " height: function (b) { HEIGHT = b; }, prepareSheet: prepareSheet, blinkStack: blinkStack, frameOf: frameOf," +
    " lightStack: lightStack, drawSlice: drawSlice, drawStack: drawStack, outlineStack: outlineStack, OBJECTS: [" + objText + "\n] };")();
}

const crcTable = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
function crc(buf) { let c = -1; for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; }
function chunk(type, data) {
  const head = Buffer.alloc(8); head.writeUInt32BE(data.length, 0); head.write(type, 4, "ascii");
  const tail = Buffer.alloc(4); tail.writeUInt32BE(crc(Buffer.concat([head.subarray(4), data])), 0);
  return Buffer.concat([head, data, tail]);
}
function writePng(out, rgba, w, h) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) Buffer.from(rgba.buffer, rgba.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 6;
  fs.writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr),
    chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]));
}

function rgb(c) { const t = new Uint8ClampedArray(3); t[0] = c[0]; t[1] = c[1]; t[2] = c[2]; return [t[0], t[1], t[2]]; }   // round the way a sheet does
function sample(fn, loop, pick) {
  const v = [];
  for (let i = 0; i <= Math.round(loop * RATE); i++) v.push(+pick(fn(i / RATE)).toFixed(5));
  return v;
}

fs.mkdirSync(path.join(outDir, "sheets"), { recursive: true });
fs.mkdirSync(path.join(outDir, "ref"), { recursive: true });
const objects = [], from = {};
let sheetCount = 0;

for (const file of files) {
const C = loadPage(file);
for (const O of C.OBJECTS) {
  if (from[O.id]) throw new Error("object id " + O.id + " is in both " + from[O.id] + " and " + file + ": ids must be unique");
  from[O.id] = file;
  C.set(O.w, O.h, O.count, O.view);
  const entry = { id: O.id, name: O.name, w: O.w, h: O.h, count: O.count, view: O.view, pos: O.pos, shadowSlice: O.shadowSlice,
    lightScale: O.lightScale || 1, maxSpacing: O.maxSpacing, loop: 0, fps: 8, rate: RATE, bob: null, parts: [], paints: [] };
  // Optional, for the engine alone, and written only when the page gives them (a loader takes sway as 0 and solid as none):
  //   sway   0 rigid .. 1 bends fully in the wind
  //   solid  what cannot be walked through, in px around the pivot: a radius, or [halfWidth, halfDepth] for a box
  if (O.sway !== undefined) {
    if (typeof O.sway !== "number" || !(O.sway >= 0 && O.sway <= 1)) throw new Error(O.id + ": sway must be a number from 0 to 1");
    entry.sway = O.sway;
  }
  if (O.solid !== undefined) {
    const ok = v => typeof v === "number" && v > 0 && isFinite(v);
    if (!(ok(O.solid) || (Array.isArray(O.solid) && O.solid.length === 2 && O.solid.every(ok)))) throw new Error(O.id + ": solid must be a radius or [halfWidth, halfDepth], in px");
    entry.solid = O.solid;
  }

  O.paints.forEach((paint, pi) => {
    const sheet = C.prepareSheet(O.build(paint), O.w, O.h, O.count);
    function save(s, name) {
      writePng(path.join(outDir, "sheets", name), s.data, s.width, s.height);
      sheetCount++;
      return "sheets/" + name;
    }
    const P = { name: paint.name, emissive: (sheet.emissive || []).map(rgb), blink: [], frames: [], parts: [] };
    (sheet.blink || []).forEach(b => P.blink.push({ c: rgb(b.c), off: rgb(b.off), period: b.period, on: b.on === undefined ? 0.5 : b.on, phase: b.phase || 0 }));
    (sheet.frames || [sheet]).forEach((f, n) => P.frames.push(save(f, O.id + "-" + pi + "-f" + n + ".png")));
    (sheet.parts || []).forEach((p, n) => {
      P.parts.push((p.sheet.frames || [p.sheet]).map((f, m) => save(f, O.id + "-" + pi + "-p" + n + "-f" + m + ".png")));
    });
    entry.paints.push(P);

    if (pi > 0) return;
    // motion is the same for every paint, so it is sampled once
    const loop = sheet.loop || 0;
    entry.loop = loop; entry.fps = sheet.fps || 8;
    if ((sheet.parts || sheet.bob) && !loop) throw new Error(O.id + ": moving parts or a bob need loop set");
    if (sheet.bob) entry.bob = sample(sheet.bob, loop, v => v);
    (sheet.parts || []).forEach(p => entry.parts.push({
      w: p.w, h: p.h, count: p.count, at: p.at, z: p.z, fps: p.sheet.fps || 8,
      turn: p.turn ? sample(p.turn, loop, v => v) : null,
      moveX: p.move ? sample(p.move, loop, v => v[0]) : null,
      moveY: p.move ? sample(p.move, loop, v => v[1]) : null,
      lift: p.lift ? sample(p.lift, loop, v => Math.round(v)) : null
    }));

    // reference pictures from the page's own renderer
    const V = O.view, px = O.pos[0], py = O.pos[1], k = O.lightScale || 1;
    REFS.forEach((r, n) => {
      const turn = r.turn * Math.PI / 180, t = r.t;
      const hb = new Uint8Array(V * V), b = new Uint8ClampedArray(V * V * 4);
      C.height(hb); C.drawStack(b, sheet, px, py, turn, 0.75, 1, t); C.height(null);
      C.blinkStack(b, sheet, t);
      C.outlineStack(b, [6, 8, 14]);
      C.lightStack(b, hb, sheet, 315, k);
      C.drawSlice(b, C.frameOf(sheet, t), O.shadowSlice, px + 3, py + 3, turn, 0.75, 0, [0, 0, 0, 120]);
      const flat = new Uint8ClampedArray(V * V * 4);
      for (let i = 0; i < V * V * 4; i += 4) {
        const al = b[i + 3] / 255;
        for (let c = 0; c < 3; c++) flat[i + c] = Math.round(b[i + c] * al + BG[c] * (1 - al));
        flat[i + 3] = 255;
      }
      writePng(path.join(outDir, "ref", O.id + "-" + n + ".png"), flat, V, V);
    });
  });
  objects.push(entry);
  console.log(O.id + ": " + entry.paints.length + " paints, " + entry.paints[0].frames.length + " frame(s), " + entry.parts.length + " part(s)");
}
}

fs.writeFileSync(path.join(outDir, "objects.json"), JSON.stringify({ refs: REFS, background: BG, objects: objects }));
console.log(sheetCount + " sheets and " + objects.length * REFS.length + " reference pictures written to " + path.resolve(outDir));

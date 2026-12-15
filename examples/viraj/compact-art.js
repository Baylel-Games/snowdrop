// Lossless race sheets, shared by desktop and browser releases.
// Usage: node examples/viraj/compact-art.js <output directory>
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { deflateSync } = require("node:zlib");
const input = path.join(__dirname, "art/sprites");

// Store a frequency-ordered RGBA palette followed by low and high index
// planes. Small indices dominate the long flat sections of road. Cars
// compress better as raw RGBA because of their large transparent margins.
function encode(src, indexed) {
  const png = fs.readFileSync(src);
  const w = png.readUInt32BE(16), h = png.readUInt32BE(20);
  const raw = execFileSync("ffmpeg", ["-v","error","-nostdin","-i",src,
    "-frames:v","1","-pix_fmt","rgba","-f","rawvideo","-"], {maxBuffer:w*h*4+65536});
  if (raw.length !== w*h*4) throw Error("Invalid dimensions: "+src);
  let pixels = raw, colors = 0;
  if (indexed) {
    const freq = new Map();
    for(let i=0;i<raw.length;i+=4){
      const c=raw.readUInt32LE(i);
      freq.set(c,(freq.get(c)||0)+1);
    }
    if (freq.size <= 65536) {
      colors=freq.size;
      pixels=Buffer.allocUnsafe(colors*4+w*h*2);
      [...freq].sort((a,b)=>b[1]-a[1]).forEach(([c],i)=>{
        pixels.writeUInt32LE(c,i*4);
        freq.set(c,i);
      });
      for(let i=0;i<w*h;i++){
        const index=freq.get(raw.readUInt32LE(i*4));
        pixels[colors*4+i]=index & 255;
        pixels[colors*4+w*h+i]=index >> 8;
      }
    }
  }
  const header = Buffer.alloc(16);
  header.write("VRA1");
  header.writeUInt32LE(w,4);
  header.writeUInt32LE(h,8);
  header.writeUInt32LE(colors,12);
  return Buffer.concat([header,deflateSync(pixels,{level:7})]);
}
function compact(out) {
  fs.mkdirSync(out,{recursive:true});
  // Use the lossless sheets shipped with the demo, then overlay any
  // locally baked PNGs (including new cars and routes).
  const shared = path.join(__dirname, "../aegean_rally/race");
  for (const file of fs.readdirSync(shared)) {
    if (/^(car|route)\d+\.vra$/.test(file))
      fs.copyFileSync(path.join(shared,file),path.join(out,file));
  }
  for (const dir of ["", "drive"]) {
    for (const file of fs.readdirSync(path.join(input,dir))) {
      if (!/^(route\d+|car\d+)\.png$/.test(file)) continue;
      const data=encode(path.join(input,dir,file),dir==="");
      fs.writeFileSync(path.join(out,file.replace(".png",".vra")),data);
    }
  }
}
// Race sheets and embedded data are not part of the shared garage pack.
function commonFiles() {
  return ["objects.json", ...fs.readdirSync(input)
    .filter(file=>/\.(png|json)$/.test(file) && !/^route\d+\.png$/.test(file))
    .map(file=>"sprites/"+file)];
}
function musicFiles() {
  return fs.readdirSync(path.join(__dirname,"art/music"))
    .filter(file=>file.endsWith(".mp3")).map(file=>"music/"+file);
}
function desktop(out) {
  compact(path.join(out,"race"));
  for (const name of [...commonFiles(), ...musicFiles(), "engine-credits.txt"]) {
    const dest=path.join(out,name);
    fs.mkdirSync(path.dirname(dest),{recursive:true});
    fs.copyFileSync(path.join(__dirname,"art",name),dest);
  }
}
if(require.main===module) {
  if(process.argv[2]==="--mac") desktop(process.argv[3]);
  else compact(process.argv[2]);
}
module.exports={compact,commonFiles,musicFiles};

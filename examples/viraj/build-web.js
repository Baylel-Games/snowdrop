// Run with node examples/viraj/build-web.js from the game repository.
const fs = require("node:fs"), path = require("node:path");
const {execFileSync} = require("node:child_process");
const root = path.resolve(__dirname, "../..");
const hosted = process.argv.includes("--hosted");
const out = path.join(root, hosted ? "out/viraj-hosted" : "out/viraj-web");
const run = (cmd, args) => execFileSync(cmd, args, {cwd:root, stdio:"inherit"});
fs.mkdirSync(out, {recursive:true});
const {compact,commonFiles,musicFiles}=require("./compact-art.js");
const {createHash}=require("node:crypto");
const art=path.join(__dirname,"art");
const u32=n=>{const b=Buffer.alloc(4); b.writeUInt32LE(n); return b;};
function versioned(file,data) {
  const hash=createHash("sha256").update(data).digest("hex").slice(0,12);
  return {url:"./"+file+"?v="+hash,length:data.length};
}
const files=commonFiles().map(name=>{
  const key=Buffer.from("art/"+name), data=fs.readFileSync(path.join(art,name));
  return Buffer.concat([u32(key.length),key,u32(data.length),data]);
});
const garage=Buffer.concat([u32(files.length),...files]);
fs.writeFileSync(path.join(out,"garage.pack"),garage);
fs.mkdirSync(path.join(out,"music"),{recursive:true});
for (const name of [...musicFiles(),"engine-credits.txt"]) {
  fs.copyFileSync(path.join(art,name),path.join(out,name));
}

const race=path.join(out,"race");
compact(race);
const bank=fs.readFileSync(path.join(art,"engines.wav"));
const stride=6*57600*2;
if(bank.length!==44+26*stride || bank.toString("ascii",36,40)!=="data")
  throw Error("Unexpected engine bank layout");
for(let id=0;id<26;id++){
  const start=44+id*stride;
  fs.writeFileSync(path.join(race,"engine"+id+".pcm"),bank.subarray(start,start+stride));
}
const manifest={};
for(const name of fs.readdirSync(race)){
  if(!/^(?:engine\d+\.pcm|(?:car|route)\d+\.vra)$/.test(name))continue;
  const data=fs.readFileSync(path.join(race,name));
  manifest[path.parse(name).name]=versioned("race/"+name,data);
}
const target = "wasm32-unknown-unknown";
run("cargo", ["build","--release","--locked","--target",target,"--example","viraj"]);
run("wasm-bindgen", ["--target","web","--no-typescript","--out-dir",out,
  path.join(process.env.CARGO_TARGET_DIR || "target",target,"release/examples/viraj.wasm")]);
const url=file=>versioned(file,fs.readFileSync(path.join(out,file))).url;
const html=fs.readFileSync(path.join(__dirname,"web.html"),"utf8")
  .replace("./viraj.js",url("viraj.js"))
  .replace("/*GARAGE*/{}",JSON.stringify(versioned("garage.pack",garage)))
  .replace("/*RACE_FILES*/{}",JSON.stringify(manifest))
  .replace("init()", 'init({module_or_path:"'+url("viraj_bg.wasm")+'"})');
fs.writeFileSync(path.join(out,"index.html"),html);
// Retire only the superseded build outputs when upgrading an existing build.
for(const name of fs.readdirSync(out)){
  if(/^(?:stage-\d+\.pack|viraj\.pack|engines\.wav)$/.test(name))fs.unlinkSync(path.join(out,name));
}

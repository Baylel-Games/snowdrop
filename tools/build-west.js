// node tools/build-west.js  |  Set PYTHON to a Python with Pillow and NumPy installed.
const {execFileSync} = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const root = path.join(__dirname,'..');
const run = (cmd,args) => execFileSync(cmd,args,{cwd:root,stdio:'inherit'});
const web = path.join(root,'web','west');
const read = file => fs.readFileSync(path.join(web,file),'utf8');

if (!process.argv.includes('--package-only')) {
  const bundled = path.join(require('node:os').homedir(),'.cache/codex-runtimes/codex-primary-runtime/dependencies/python/python.exe');
  const python = process.env.PYTHON || (process.platform==='win32'?(fs.existsSync(bundled)?bundled:'python'):'python3');
  run(python,['-B','tools/west/export.py']);
  run('cargo',['build','--release','--locked','--target','wasm32-unknown-unknown','--example','west']);
  run('wasm-bindgen',['--target','web','--no-typescript','--out-dir','web/west/pkg',
    'target/wasm32-unknown-unknown/release/examples/west.wasm']);
}

// Keep the ordinary static build and a second copy that works without a server.
// Inline the generated ES module in its own scope and supply init with bytes directly.
const wasm = fs.readFileSync(path.join(web,'pkg/west_bg.wasm')).toString('base64');
const loader = read('pkg/west.js');
const html = read('index.html')
  .replace('<link rel="stylesheet" href="trail.css">',()=>'<style>'+read('trail.css')+'</style>')
  .replace('<script src="sound.js"></script>',()=>'<script>'+read('sound.js')+'</script>')
  .replace('<script src="trail.js"></script>',()=>'<script>'+read('trail.js')+'</script>')
  .replace("import init from './pkg/west.js';",()=>loader)
  .replace('init().then(',()=>"__wbg_init({module_or_path:Uint8Array.from(atob('"+wasm+"'),ch=>ch.charCodeAt(0))}).then(");
if (!html.includes('__wbg_init({module_or_path:')) throw new Error('Unexpected boot script');
const out = path.join(root,'out','Last Bend.html');
fs.mkdirSync(path.dirname(out),{recursive:true});
fs.writeFileSync(out,html);
console.log('Play '+out+' or serve web/west/');

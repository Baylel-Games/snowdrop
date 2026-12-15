#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
node examples/viraj/art.js
cargo build --locked --release --example viraj
app="out/Viraj.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "${CARGO_TARGET_DIR:-target}/release/examples/viraj" "$app/Contents/MacOS/Viraj"
# Stage the new resources separately so old uncompressed sheets cannot linger.
staging=$(mktemp -d "out/viraj-art.XXXXXX")
node examples/viraj/compact-art.js --mac "$staging/art"
rsync -a --delete "$staging/art/" "$app/Contents/Resources/art/"
rm -rf "$staging"
icons="out/Viraj.iconset"
mkdir -p "$icons"
for n in 16 32 128 256 512; do
  sips -z "$n" "$n" examples/viraj/art/icon.png --out "$icons/icon_${n}x${n}.png" >/dev/null
  sips -z "$((2*n))" "$((2*n))" examples/viraj/art/icon.png --out "$icons/icon_${n}x${n}@2x.png" >/dev/null
done
node - "$icons" "$app/Contents/Resources/Viraj.icns" <<'NODE'
const fs=require('node:fs')
function block(name,data){
 const b=Buffer.alloc(8)
 b.write(name);b.writeUInt32BE(data.length+8,4)
 return Buffer.concat([b,data])
}
const entries=['icp4','ic11','icp5','ic12','ic07','ic13','ic08','ic14','ic09','ic10']
const icons=entries.map((id,i)=>{
 const n=[16,32,128,256,512][i>>1]
 const file='icon_'+n+'x'+n+(i%2?'@2x':'')+'.png'
 return block(id,fs.readFileSync(process.argv[2]+'/'+file))
})
fs.writeFileSync(process.argv[3],block('icns',Buffer.concat(icons)))
NODE
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIconFile</key><string>Viraj.icns</string>
<key>CFBundleName</key><string>Aegean Rally</string>
<key>CFBundleIdentifier</key><string>local.snowdrop.viraj</string>
<key>CFBundleExecutable</key><string>Viraj</string>
<key>CFBundleVersion</key><string>8</string>
<key>CFBundleShortVersionString</key><string>0.8</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"

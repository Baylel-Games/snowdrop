# Builds the field for a browser into web/: run from the project folder, then serve web/ over http.
#   one-time setup:  rustup target add wasm32-unknown-unknown ; cargo install wasm-bindgen-cli
#   serve:           python -m http.server 8080 --directory web     then open http://localhost:8080
$ErrorActionPreference = "Stop"
cargo run --release -- --pack web/field.pack
if (-not $?) { exit 1 }
cargo build --release --target wasm32-unknown-unknown --example field
if (-not $?) { exit 1 }
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/examples/field.wasm
if (-not $?) { exit 1 }
Write-Host "built: web/index.html, web/pkg/field.js, web/pkg/field_bg.wasm"

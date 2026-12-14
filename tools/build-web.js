// Builds the field for a browser into web/:  node tools/build-web.js   then   node tools/serve-web.js
// One-time setup:  rustup target add wasm32-unknown-unknown   and   cargo install wasm-bindgen-cli --version <the
// wasm-bindgen version in Cargo.lock>
const { execFileSync } = require("child_process");
const path = require("path");
const run = (cmd, args) => execFileSync(cmd, args, { cwd: path.join(__dirname, ".."), stdio: "inherit" });
run("cargo", ["run", "--release", "--", "--pack", "web/field.pack"]);
run("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", "--example", "field"]);
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", "web/pkg", "target/wasm32-unknown-unknown/release/examples/field.wasm"]);
console.log("built: web/index.html, web/pkg/field.js, web/pkg/field_bg.wasm");

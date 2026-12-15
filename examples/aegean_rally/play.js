// Run from any directory with Node 20+. Only the pinned game files are served.
const fs = require("node:fs/promises");
const path = require("node:path");
const http = require("node:http");
const { createHash } = require("node:crypto");
const files = require("./files.json");

const release = "https://aegean-rally.linendelta9.chatgpt.site/";
const out = path.resolve(__dirname, "../../out");
const cache = path.join(out, "aegean-rally-web");
const build = path.join(out, "viraj-web");
const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm", ".mp3": "audio/mpeg", ".txt": "text/plain; charset=utf-8",
};
const matches = (name, data) => createHash("sha256").update(data).digest("hex") === files[name];

async function asset(name, install = false) {
  const dest = path.join(cache, name);
  let data;
  for (const local of [dest, path.join(build, name)]) {
    try {
      const bytes = await fs.readFile(local);
      if (!matches(name, bytes)) continue;
      if (!install || local === dest) return bytes;
      data = bytes;
      break;
    } catch (e) {
      if (e.code !== "ENOENT") throw e;
    }
  }
  if (!data) {
    const response = await fetch(new URL(name, release), {signal: AbortSignal.timeout(90000)});
    if (!response.ok) throw Error(name + " HTTP " + response.status);
    data = Buffer.from(await response.arrayBuffer());
    if (!matches(name, data)) throw Error("Release checksum mismatch for " + name);
  }
  await fs.mkdir(path.dirname(dest), {recursive: true});
  await fs.writeFile(dest, data);
  return data;
}

async function install() {
  const queue = Object.keys(files);
  async function worker() {
    while (queue.length) await asset(queue.shift(), true);
  }
  await Promise.all([worker(), worker(), worker()]);
  await fs.copyFile(path.join(__dirname, "index.html"), path.join(cache, "index.html"));
  console.log("Offline WebGPU demo ready in " + cache);
}

function serve(port) {
  const server = http.createServer(async (req, res) => {
    const name = req.url.split("?")[0].slice(1) || "index.html";
    if (name !== "index.html" && !Object.hasOwn(files, name)) {
      res.writeHead(404).end();
      return;
    }
    try {
      const data = name === "index.html" ? await fs.readFile(path.join(__dirname, name)) : await asset(name);
      res.writeHead(200, {
        "Content-Type": types[path.extname(name)] || "application/octet-stream",
        "Content-Length": data.length,
        "Cache-Control": name === "index.html" ? "no-cache" : "private, max-age=3600",
      });
      res.end(data);
    } catch (error) {
      console.error(error.message);
      res.writeHead(502).end("Game file unavailable. Check your connection and retry.");
    }
  });
  server.listen(port, "127.0.0.1", () => {
    console.log("Aegean Rally http://127.0.0.1:" + server.address().port + "/?stage=3");
  });
}

if (process.argv[2] === "--download") {
  install().catch(error => { console.error(error.message); process.exitCode = 1; });
} else {
  serve(Number(process.argv[2] || 8784));
}

// Run from any directory with Node 20+. Only the pinned game files are served.
const fs = require("node:fs/promises");
const path = require("node:path");
const http = require("node:http");
const { createHash } = require("node:crypto");
const files = require("./files.json");

const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm", ".mp3": "audio/mpeg", ".txt": "text/plain; charset=utf-8",
};

async function asset(name) {
  const data = await fs.readFile(path.join(__dirname, name));
  const digest = createHash("sha256").update(data).digest("hex");
  if (digest !== files[name]) throw Error("Checksum mismatch for " + name);
  return data;
}

async function check() {
  for (const name of Object.keys(files)) await asset(name);
  console.log("Verified " + Object.keys(files).length + " local game files.");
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
      res.writeHead(502).end("Game file missing or damaged. Run play.js --check to identify it.");
    }
  });
  server.listen(port, "127.0.0.1", () => {
    console.log("Aegean Rally http://127.0.0.1:" + server.address().port + "/?stage=3");
  });
}

const arg = process.argv[2];
if (arg === "--check" || arg === "--download") {
  check().catch(error => { console.error(error.message); process.exitCode = 1; });
} else {
  serve(Number(arg || 8784));
}

// Shows the built site on this computer: node tools/serve.mjs [port] [--vercel]
// With --vercel it serves target/vercel-output with the same headers that Vercel will send.
import { existsSync, readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const target = join(fileURLToPath(new URL("..", import.meta.url)), "target");
const packed = args.includes("--vercel");
const root = packed ? join(target, "vercel-output", "static") : join(target, "site");
const config = join(target, "vercel-output", "config.json");
const extra = packed && existsSync(config) ? JSON.parse(readFileSync(config, "utf8")).routes[0].headers : { "cache-control": "no-cache" };
const port = Number(args.find((a) => /^\d+$/.test(a)) ?? 4173);
const types = {
  ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8",
  ".json": "application/json", ".wasm": "application/wasm", ".svg": "image/svg+xml",
  ".woff2": "font/woff2", ".txt": "text/plain; charset=utf-8",
};
createServer(async (req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://localhost").pathname);
  // Pages have no ending in the address: /data is data.html.
  const name = path.endsWith("/") ? path + "index.html" : extname(path) ? path : path + ".html";
  const file = normalize(join(root, name));
  if (!file.startsWith(root + sep)) return res.writeHead(403).end();
  try {
    const body = await readFile(file);
    res.writeHead(200, { ...extra, "content-type": types[extname(file)] ?? "application/octet-stream" }).end(body);
  } catch {
    // The same page that Vercel sends for an unknown address.
    const lost = await readFile(join(root, "404.html")).catch(() => "Not found");
    res.writeHead(404, { ...extra, "content-type": types[".html"] }).end(lost);
  }
}).listen(port, "127.0.0.1", () => console.log(`http://localhost:${port}`));

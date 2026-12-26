// Turns target/site into the folder that `vercel deploy --prebuilt` uploads (Build Output API, version 3).
// node tools/package.mjs            writes target/vercel-output; the deploy job puts it into .vercel/output
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, extname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const root = fileURLToPath(new URL("..", import.meta.url));
const site = join(root, "target", "site");
const out = join(root, "target", "vercel-output");
const fail = (why) => { console.error(`package: ${why}`); process.exit(1); };

if (!existsSync(join(site, "index.html"))) fail("no target/site, run tools/build.sh first");
const files = readdirSync(site, { recursive: true, withFileTypes: true })
  .filter((f) => f.isFile())
  .map((f) => relative(site, join(f.parentPath, f.name)).replaceAll("\\", "/"))
  .filter((f) => !f.endsWith(".d.ts"));

// Only what a page needs may go out. A report, a table or a log that got here by mistake stops the build.
const allowed = new Set([".html", ".css", ".js", ".json", ".wasm", ".svg"]);
const strange = files.filter((f) => !allowed.has(extname(f)));
if (strange.length) fail(`unexpected files: ${strange.join(", ")}`);
for (const need of [/^index\.html$/, /^icon\.svg$/, /^worker\.js$/, /^worker\.wasm$/, /^pkg\/terraces\.(js|css|wasm)$/, /^pkg\/split_boot_.*\.wasm$/, /^pkg\/split_write_dossier_.*\.wasm$/]) {
  if (!files.some((f) => need.test(f))) fail(`nothing matches ${need}`);
}

// Scripts written into the page are allowed by their hash, everything else must come from this site.
const html = readFileSync(join(site, "index.html"), "utf8");
const hashes = [...html.matchAll(/<script(?![^>]*\ssrc=)[^>]*>([\s\S]*?)<\/script>/g)]
  .map((m) => `'sha256-${createHash("sha256").update(m[1]).digest("base64")}'`);
if (!hashes.length) fail("no scripts found in index.html");
const policy = [
  "default-src 'none'",
  `script-src 'self' 'wasm-unsafe-eval' ${[...new Set(hashes)].join(" ")}`,
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "connect-src 'self'",
  "worker-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join("; ");
const headers = {
  "content-security-policy": policy,
  "x-content-type-options": "nosniff",
  "referrer-policy": "strict-origin-when-cross-origin",
  "permissions-policy": "camera=(), microphone=(), geolocation=()",
  // File names stay the same from build to build, so a browser has to ask whether a file has changed.
  "cache-control": "public, max-age=0, must-revalidate",
};

rmSync(out, { recursive: true, force: true });
for (const f of files) {
  mkdirSync(dirname(join(out, "static", f)), { recursive: true });
  cpSync(join(site, f), join(out, "static", f));
}
const config = { version: 3, routes: [{ src: "/(.*)", headers, continue: true }, { handle: "filesystem" }] };
writeFileSync(join(out, "config.json"), JSON.stringify(config, null, 2) + "\n");

let total = 0;
for (const f of files.sort()) {
  const body = readFileSync(join(site, f));
  const small = gzipSync(body).length;
  total += small;
  console.log(`${String(Math.ceil(small / 1024)).padStart(6)} KB gzip  ${f}`);
  if (/[A-Z]:\\Users\\/.test(body.toString("latin1"))) console.warn("        built on a personal computer: this file keeps its folder names, publish the build of GitHub Actions");
}
console.log(`${String(Math.ceil(total / 1024)).padStart(6)} KB gzip  ${files.length} files in target/vercel-output`);

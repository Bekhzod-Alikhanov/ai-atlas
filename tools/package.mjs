// Turns target/site into the folder that `vercel deploy --prebuilt` uploads (Build Output API, version 3).
// node tools/package.mjs            writes target/vercel-output; the deploy job puts it into .vercel/output
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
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
const allowed = new Set([".html", ".css", ".js", ".json", ".wasm", ".svg", ".woff2", ".txt"]);
const table = "ai-readiness-2026.csv"; // our own table for visitors, made from the published scores
const strange = files.filter((f) => !allowed.has(extname(f)) && f !== table);
if (strange.length) fail(`unexpected files: ${strange.join(", ")}`);
for (const need of [/^index\.html$/, /^data\.html$/, /^404\.html$/, /^weights\.html$/, /^country\/uzbekistan\.html$/, /^regions\.html$/, /^compare\.html$/, /^story\/central-asia\.html$/, /^ai-readiness-2026\.csv$/, /^fonts\/.*-OFL\.txt$/, /^icon\.svg$/, /^pkg\/atlas\.(js|css|wasm)$/, /^pkg\/split_boot_.*\.wasm$/, /^pkg\/split_write_dossier_.*\.wasm$/]) {
  if (!files.some((f) => need.test(f))) fail(`nothing matches ${need}`);
}

// Fonts and program files go into folders that carry a fingerprint of their contents, so a browser can keep them for a
// year: other contents have another address. The files of one folder find each other by relative names.
const pages = files.filter((f) => f.endsWith(".html"));
const bodies = new Map(files.map((f) => [f, readFileSync(join(site, f))]));
const rewrite = (list, change) => { for (const f of list) bodies.set(f, Buffer.from(change(bodies.get(f).toString("utf8")))); };
const stamp = (dir) => {
  const h = createHash("sha256");
  for (const f of files.filter((f) => f.startsWith(`${dir}/`)).sort()) h.update(`${f}\0${bodies.get(f).length}\0`).update(bodies.get(f));
  return `${dir}-${h.digest("hex").slice(0, 16)}`;
};
const fonts = stamp("fonts");
rewrite([...pages, "pkg/atlas.css"], (s) => s.replace(/(["'(])\/fonts\//g, `$1/${fonts}/`));
const pkg = stamp("pkg");
rewrite(pages, (s) => s.replaceAll('"/pkg/', `"/${pkg}/`).replaceAll('"pkg", "atlas"', `"${pkg}", "atlas"`));
// The page names the parts of the program that its own pieces need. Otherwise the browser learns of them only when the
// main part has arrived and started. Fonts and styles go first: these parts bring no text.
const glue = files.find((f) => /^pkg\/__wasm_split\..*\.js$/.test(f)) ?? fail("no list of the parts of the program");
const loads = Object.entries(JSON.parse(bodies.get("pkg/__wasm_split_manifest.json").toString("utf8")))
  .flatMap(([k, parts]) => { const m = k.match(/^(.+)_loader_\d+$/); return m ? [[m[1], parts]] : []; });
if (!loads.length) fail("no pieces with parts of their own");
const used = new Set();
rewrite(pages, (s) => {
  const here = new Set([...s.matchAll(/data-component="([A-Za-z]+)_[0-9a-f]+"/g)].map((m) => m[1].toLowerCase()));
  const parts = new Set(loads.filter(([name]) => here.has(name) && used.add(name)).flatMap(([, parts]) => parts));
  const links = [`<link rel="modulepreload" href="/${glue.replace(/^pkg/, pkg)}">`,
    ...[...parts].map((p) => `<link rel="preload" href="/${pkg}/${p}.wasm" as="fetch" type="application/wasm" crossorigin="anonymous" fetchpriority="low">`)];
  return s.replace("</head>", `${links.join("")}</head>`);
});
for (const [name] of loads) if (!used.has(name)) fail(`no page has the piece ${name}`);
const address = (f) => f.replace(/^fonts\//, `${fonts}/`).replace(/^pkg\//, `${pkg}/`);
const served = new Set(files.map((f) => `/${address(f)}`));
for (const f of files.filter((f) => /\.(html|css|js)$/.test(f))) {
  const s = bodies.get(f).toString("utf8");
  const old = s.match(/["'(]\/?(pkg|fonts)(\/|["'])/);
  if (old) fail(`${f} still asks for ${old[0]}`);
  for (const [, to] of s.matchAll(/["'(](\/(?:pkg|fonts)-[^"')]+)/g)) if (!served.has(to)) fail(`${f} asks for ${to}, which is not there`);
}
for (const f of pages) if (!bodies.get(f).includes(`"${pkg}", "atlas"`)) fail(`${f} does not start the program from ${pkg}`);

// Scripts written into the pages are allowed by their hash, everything else must come from this site.
const html = pages.map((f) => bodies.get(f).toString("utf8")).join("\n");
const hashes = [...html.matchAll(/<script(?![^>]*\ssrc=)[^>]*>([\s\S]*?)<\/script>/g)]
  .map((m) => `'sha256-${createHash("sha256").update(m[1]).digest("base64")}'`);
if (!hashes.length) fail("no scripts found in the pages");
const policy = [
  "default-src 'none'",
  `script-src 'self' 'wasm-unsafe-eval' ${[...new Set(hashes)].join(" ")}`,
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "font-src 'self'",
  "connect-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join("; ");
const headers = {
  "content-security-policy": policy,
  "x-content-type-options": "nosniff",
  "referrer-policy": "strict-origin-when-cross-origin",
  "permissions-policy": "camera=(), microphone=(), geolocation=()",
  // Pages keep their addresses from build to build, so a browser has to ask whether a page has changed.
  "cache-control": "public, max-age=0, must-revalidate",
};

rmSync(out, { recursive: true, force: true });
for (const f of files) {
  mkdirSync(dirname(join(out, "static", address(f))), { recursive: true });
  writeFileSync(join(out, "static", address(f)), bodies.get(f));
}
// Addresses have no ending: data.html answers at /data.
const overrides = Object.fromEntries(pages.filter((f) => f !== "index.html" && f !== "404.html").map((f) => [f, { path: f.replace(/\.html$/, "") }]));
// "hit" is a file that was found: a missing one must not be remembered for a year.
const kept = { src: "/(?:pkg|fonts)-[0-9a-f]{16}/.*", headers: { "cache-control": "public, max-age=31536000, immutable" }, continue: true, important: true };
const routes = [
  { src: "/(.*)", headers, continue: true },
  { handle: "filesystem" },
  { handle: "hit" }, kept,
  { handle: "error" }, { src: "/(.*)", status: 404, dest: "/404.html" },
];
const config = { version: 3, routes, overrides };
writeFileSync(join(out, "config.json"), JSON.stringify(config, null, 2) + "\n");

let total = 0;
const rooms = files.filter((f) => f.startsWith("country/")).length;
if (rooms !== 196) fail(`${rooms} pages of countries instead of 196`);
const nine = files.filter((f) => f.startsWith("region/")).length;
if (nine !== 9) fail(`${nine} pages of regions instead of 9`);
for (const f of files.sort()) {
  const body = bodies.get(f);
  const small = gzipSync(body).length;
  total += small;
  if (!f.startsWith("country/") || f.endsWith("uzbekistan.html")) console.log(`${String(Math.ceil(small / 1024)).padStart(6)} KB gzip  ${address(f)}`);
  if (/[A-Z]:\\Users\\/.test(body.toString("latin1"))) console.warn("        built on a personal computer: this file keeps its folder names, publish the build of GitHub Actions");
}
console.log(`${String(Math.ceil(total / 1024)).padStart(6)} KB gzip  ${files.length} files in target/vercel-output`);

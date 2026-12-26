// Opens the packed site in a real browser with the headers of Vercel and checks that it works: node tools/smoke.mjs [--3d]
// Numbers here are the published 2026 ranks and scores, and one scenario checked by tools/verify.
import { execFile, spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const port = 4187;
const text = (q) => `(document.querySelector('${q}')?.textContent ?? '').replace(/\\s+/g,' ').trim()`;
const seen = `[...document.querySelectorAll('.sum')].filter(e=>e.getBoundingClientRect().height>0).map(e=>e.textContent.replace(/[^\\d.→ ]/g,'').trim()).join()`;
const ready = `document.documentElement.hasAttribute('data-ready')`;
const flat = process.argv.includes("--3d") ? "" : "&flat";
const pages = [
  ["first screen", `/?${flat.slice(1)}`, `[${ready}, ${text(".rank")}, ${seen}].join('|')`, "true|1st|82.75"],
  ["reform by link", `/?c=uzbekistan&m=reforms&r=2:60${flat}`, `[${ready}, ${text(".rank")}, ${seen}].join('|')`, "true|38th|57.03 → 63.10"],
  ["story by link", `/?m=story&s=8${flat}`, `[${ready}, ${text(".numbers tbody tr:last-child td")}].join('|')`, "true|42"],
  ["dossier", `/?c=uzbekistan${flat}`, `(async()=>{const o=URL.createObjectURL;let got='';URL.createObjectURL=b=>{got=b.type+' '+(b.size>20000);return o.call(URL,b)};document.querySelector('.dossier').click();for(let i=0;i<80&&!got;i++)await new Promise(r=>setTimeout(r,100));return got})()`, "application/pdf true"],
  ["worker", `/?${flat.slice(1)}`, `new Promise(r=>{const w=new Worker('/worker.js');w.onerror=()=>r('error');w.onmessage=e=>r(e.data?e.data[4].byteLength>1000:'nothing');w.postMessage([51,80,90,70])})`, "true"],
];
if (!flat) pages.push(["3D", "/", `document.querySelector('.lab').classList.contains('live')`, "true"]);

const server = spawn(process.execPath, [`${here}serve.mjs`, String(port), "--vercel"], { stdio: ["ignore", "pipe", "inherit"] });
await new Promise((r) => server.stdout.once("data", r));
const open = ([name, path, code, want]) => new Promise((done) => {
  const args = [`${here}bench.mjs`, `http://127.0.0.1:${port}${path}`, "--size=1280x800", "--dpr=1", `--run=${code}@@${flat ? 5000 : 7000}`];
  execFile(process.execPath, args, { maxBuffer: 1e8 }, (error, out) => {
    const got = out.split("\n").find((l) => l.startsWith("run "))?.slice(4).trim();
    // A script stopped by the security policy or a file that failed leaves a line in the console.
    const trouble = out.match(/.*(Content Security Policy|Refused to|Failed to load|exception ).*/)?.[0].trim();
    const ok = got === want && !trouble && !error;
    console.log(`${ok ? "ok " : "BAD"} ${name}: ${got}${ok ? "" : `, expected ${want}`}${trouble ? `, console: ${trouble}` : ""}`);
    done(ok);
  });
});
const results = await Promise.all(pages.map(open));
server.kill();
process.exit(results.every(Boolean) ? 0 : 1);

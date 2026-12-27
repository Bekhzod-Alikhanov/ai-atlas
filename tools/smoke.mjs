// Opens the packed site in a real browser with the headers of Vercel and checks that it works: node tools/smoke.mjs [--3d]
// The live site is checked in the same way: node tools/smoke.mjs --3d --url=https://...
// Numbers here are the published 2026 ranks and scores, and one scenario checked by tools/verify.
import { execFile, spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const port = 4187;
const live = process.argv.find((a) => a.startsWith("--url="))?.slice(6).replace(/\/$/, "");
const base = live ?? `http://127.0.0.1:${port}`;
const text = (q) => `(document.querySelector('${q}')?.textContent ?? '').replace(/\\s+/g,' ').trim()`;
const three = process.argv.includes("--3d");
const pages = [
  ["world", "/", `(async()=>{const o=[${text("h1")}.slice(0,9), document.querySelectorAll('.dot').length, [...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join('')];const f=document.querySelector('#find');f.value='turkey';f.dispatchEvent(new Event('change'));await new Promise(r=>setTimeout(r,200));o.push([...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join(''), location.search);return o.join('|')})()`, "How ready|196|United States, 1st|Türkiye, 51st|?c=turkiye"],
  ["country", "/country/uzbekistan", `(async()=>{const sl=ms=>new Promise(r=>setTimeout(r,ms));const o=[${text("h1")}, ${text(".result")}];const f=document.querySelector('.try input');f.value='60';f.dispatchEvent(new Event('input'));await sl(150);o.push(${text(".result")});const u=URL.createObjectURL;let got='';URL.createObjectURL=b=>{got=b.type+' '+(b.size>20000);return u.call(URL,b)};document.querySelector('.take .dossier').click();for(let i=0;i<80&&!got;i++)await sl(100);o.push(got);return o.join('|')})()`, "Uzbekistan|AI infrastructure from 39.8 to 49.8: 45th instead of 52nd.|AI infrastructure from 39.8 to 60.0: 38th instead of 52nd.|application/pdf true"],
  ["search leads to a room", "/country/uzbekistan", `(async()=>{const f=document.querySelector('#find');f.value='ivory coast';f.dispatchEvent(new Event('change'));return 'sent'})()`, "/country/cote-d-ivoire Côte d'Ivoire", `location.pathname+' '+${text("h1")}`],
  ["region", "/region/south-and-central-asia", `[${text("h1")}, document.querySelectorAll('#members .lane').length, ${text("#pillars h2")}.slice(0,30).trim()].join('|')`, "South and Central Asia|17|Above the world average in two"],
  ["comparison by link", "/compare?c=uzbekistan,kazakhstan,viet-nam", `(async()=>{const o=[${text(".versus h1")}, document.querySelector('.room').dataset.region];const f=document.querySelectorAll('.slot input')[3];f.value='kenya';f.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,200));o.push(location.search, document.querySelectorAll('#numbers tbody tr').length);return o.join('|')})()`, "Most apart on governance, closest on public sector adoption|5|?c=uzbekistan,kazakhstan,viet-nam,kenya|4"],
  ["story", "/story/central-asia", `[document.querySelectorAll('.step').length, document.querySelectorAll('figure').length].join('|')`, "8|14"],
  ["sorting", "/data", `(async()=>{const first=()=>document.querySelector('tbody th').textContent;document.querySelectorAll('thead button')[9].click();const a=first();const s=document.querySelector('#only');s.value='Pacific';s.dispatchEvent(new Event('change'));await new Promise(r=>setTimeout(r,200));const n=[...document.querySelectorAll('tbody tr')].filter(e=>!e.hidden).length;const f=await fetch('/ai-readiness-2026.csv');return [a,n,(await f.text()).split('\\r\\n').length-1].join('|')})()`, "Germany|13|197"],
  ["table", "/data", `[document.querySelectorAll('tbody tr').length, ${text("tbody tr:nth-child(52)")}.slice(0,24)].join('|')`, "196|Uzbekistan526257.0392.00"],
  ["unknown address", "/country/atlantis", `(async()=>{const r=await fetch(location.href);return [r.status,${text("h1")}].join('|')})()`, "404|There is no such room"],
  ["weights by link", "/weights?c=uzbekistan&w=100-0-0", `(async()=>{const o=[${text("#mix h2")}];document.querySelectorAll('.ready button')[5].click();await new Promise(r=>setTimeout(r,500));o.push(${text("#mix h2")}, location.search);return o.join('|')})()`, "Uzbekistan: 15th instead of 52nd|Uzbekistan: 80th instead of 52nd|?c=uzbekistan&w=0-0-100"],
  ["old link to a reform", "/?c=uzbekistan&m=reforms&r=2:60", `[location.pathname, ${text(".result")}].join('|')`, "/country/uzbekistan|AI infrastructure from 39.8 to 60.0: 38th instead of 52nd."],
  ["old link to the story", "/?m=story&s=8", `location.pathname+location.hash`, "/story/central-asia#step-8"],
];
if (three) pages.push(["3D", "/weights?relief", `document.querySelector('.model').classList.contains('live')`, "true"]);

const server = live ? null : spawn(process.execPath, [`${here}serve.mjs`, String(port), "--vercel"], { stdio: ["ignore", "pipe", "inherit"] });
if (server) await new Promise((r) => server.stdout.once("data", r));
// The fifth item is asked after the page has changed; the last answer counts.
const open = ([name, path, code, want, later]) => new Promise((done) => {
  const args = [`${here}bench.mjs`, `${base}${path}`, "--size=1280x800", "--dpr=1", `--run=${code}@@${three ? 7000 : 5000}`, ...(later ? [`--run=${later}@@${three ? 9000 : 7000}`] : [])];
  execFile(process.execPath, args, { maxBuffer: 1e8 }, (error, out) => {
    const got = out.split("\n").findLast((l) => l.startsWith("run "))?.slice(4).trim();
    // A script stopped by the security policy or a file that failed leaves a line in the console.
    // Chrome itself notes the answer 404, and that answer is what the page of unknown addresses must give.
    const log = name === "unknown address" ? out.replace(/.*status of 404.*/g, "") : out;
    const trouble = log.match(/.*(Content Security Policy|Refused to|Failed to load|exception ).*/)?.[0].trim();
    const ok = got === want && !trouble && !error;
    console.log(`${ok ? "ok " : "BAD"} ${name}: ${got}${ok ? "" : `, expected ${want}`}${trouble ? `, console: ${trouble}` : ""}`);
    done(ok);
  });
});
const results = await Promise.all(pages.map(open));
server?.kill();
process.exit(results.every(Boolean) ? 0 : 1);

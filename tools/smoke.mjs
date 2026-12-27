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
// Name, address, the answer that must come, and a script. The script is asked until it gives the answer, because a busy
// machine needs time to load the page. It acts only when the page has not reacted yet, so it can run many times.
const set = (q, v, event = "input") => `(e=>{if(e&&e.value!=='${v}'){e.value='${v}';e.dispatchEvent(new Event('${event}',{bubbles:true}))}})(document.querySelector('${q}'))`;
const pages = [
  ["world as text", "/", "How ready|196|United States, 1st", `[${text("h1")}.slice(0,9), document.querySelectorAll('.dot').length, [...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join('')].join('|')`],
  ["world, a country found", "/", "Türkiye, 51st|?c=turkiye", `(()=>{const f=document.querySelector('#find');if(!location.search){f.value='turkey';f.dispatchEvent(new Event('change'))}return [[...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join(''), location.search].join('|')})()`],
  ["country as text", "/country/uzbekistan", "Uzbekistan|AI infrastructure from 39.8 to 49.8: 45th instead of 52nd.", `[${text("h1")}, ${text(".result")}].join('|')`],
  ["country, the scale moved", "/country/uzbekistan", "AI infrastructure from 39.8 to 60.0: 38th instead of 52nd.", `(()=>{const f=document.querySelector('.try input');f.value='60';f.dispatchEvent(new Event('input',{bubbles:true}));return ${text(".result")}})()`],
  ["dossier", "/country/uzbekistan", "application/pdf true", `(()=>{if(!window.kept){window.kept=URL.createObjectURL;URL.createObjectURL=b=>{window.got=b.type+' '+(b.size>20000);return kept.call(URL,b)}}if(!window.got)document.querySelector('.take .dossier').click();return window.got})()`],
  ["search leads to a room", "/country/uzbekistan", "/country/cote-d-ivoire Côte d'Ivoire", `(()=>{if(location.pathname==='/country/uzbekistan'){const f=document.querySelector('#find');f.value='ivory coast';f.dispatchEvent(new Event('change'))}return location.pathname+' '+${text("h1")}})()`],
  ["region", "/region/south-and-central-asia", "South and Central Asia|17|Above the world average in two", `[${text("h1")}, document.querySelectorAll('#members .lane').length, ${text("#pillars h2")}.slice(0,30).trim()].join('|')`],
  ["comparison by link", "/compare?c=uzbekistan,kazakhstan,viet-nam", "Most apart on governance, closest on public sector adoption|5|3", `[${text(".versus h1")}, document.querySelector('.room').dataset.region, document.querySelectorAll('#numbers tbody tr').length].join('|')`],
  ["comparison, a fourth added", "/compare?c=uzbekistan,kazakhstan,viet-nam", "Most apart on resilience, closest on public sector adoption|?c=uzbekistan,kazakhstan,viet-nam,kenya|4", `(()=>{const f=document.querySelectorAll('.slot input')[3];if(document.documentElement.hasAttribute('data-ready')&&!location.search.includes('kenya')){f.value='kenya';f.dispatchEvent(new Event('change',{bubbles:true}))}return [${text(".versus h1")}, location.search, document.querySelectorAll('#numbers tbody tr').length].join('|')})()`],
  ["story", "/story/central-asia", "8|14", `[document.querySelectorAll('.step').length, document.querySelectorAll('figure').length].join('|')`],
  ["table", "/data", "196|Uzbekistan526257.0392.00", `[document.querySelectorAll('tbody tr').length, ${text("tbody tr:nth-child(52)")}.slice(0,24)].join('|')`],
  ["sorting and the file", "/data", "Germany|13|197", `(async()=>{const first=()=>document.querySelector('tbody th').textContent;if(first()!=='Germany')document.querySelectorAll('thead button')[9].click();${set("#only", "Pacific", "change")};const n=[...document.querySelectorAll('tbody tr')].filter(e=>!e.hidden).length;if(n!==13)document.querySelector('#only').dispatchEvent(new Event('change',{bubbles:true}));const f=await fetch('/ai-readiness-2026.csv');return [first(),n,(await f.text()).split('\\r\\n').length-1].join('|')})()`],
  ["unknown address", "/country/atlantis", "404|There is no such room", `(async()=>{const r=await fetch(location.href);return [r.status,${text("h1")}].join('|')})()`],
  ["weights by link", "/weights?c=uzbekistan&w=100-0-0", "Uzbekistan: 15th instead of 52nd", text("#mix h2")],
  ["weights, a ready mix", "/weights?c=uzbekistan&w=100-0-0", "Uzbekistan: 80th instead of 52nd|?c=uzbekistan&w=0-0-100", `(()=>{if(document.documentElement.hasAttribute('data-ready')&&!location.search.endsWith('0-0-100'))document.querySelectorAll('.ready button')[5].click();return [${text("#mix h2")}, location.search].join('|')})()`],
  ["old link to a reform", "/?c=uzbekistan&m=reforms&r=2:60", "/country/uzbekistan|AI infrastructure from 39.8 to 60.0: 38th instead of 52nd.", `[location.pathname, ${text(".result")}].join('|')`],
  ["old link to the story", "/?m=story&s=8", "/story/central-asia#step-8", `location.pathname+location.hash`],
];
if (three) pages.push(["3D", "/weights?relief", "true", `String(document.querySelector('.model').classList.contains('live'))`]);

const server = live ? null : spawn(process.execPath, [`${here}serve.mjs`, String(port), "--vercel"], { stdio: ["ignore", "pipe", "inherit"] });
if (server) await new Promise((r) => server.stdout.once("data", r));
const open = ([name, path, want, code]) => new Promise((done) => {
  const args = [`${here}bench.mjs`, `${base}${path}`, "--size=1280x800", "--dpr=1", `--until=${want}@@${code}`];
  execFile(process.execPath, args, { maxBuffer: 1e8 }, (error, out) => {
    const got = out.split("\n").findLast((l) => l.startsWith("run "))?.slice(4).trim();
    // A script stopped by the security policy or a file that failed leaves a line in the console.
    // Chrome itself notes the answer 404, and that answer is what the page of unknown addresses must give.
    const log = name === "unknown address" ? out.replace(/.*status of 404.*/g, "") : out;
    const trouble = log.match(/.*(Content Security Policy|Refused to|Failed to load|exception ).*/)?.[0].trim();
    const ok = got === want && !trouble && !error;
    console.log(`${ok ? "ok " : "BAD"} ${name}: ${got}${ok ? "" : `, expected ${want}`}${trouble ? `, console: ${trouble}` : ""}${error ? `, ${String(error.stderr || error.message).trim().split("\n").at(-1).slice(0, 200)}` : ""}`);
    done(ok);
  });
});
// Three windows at a time: a small machine has two or four cores.
const results = [], queue = [...pages];
await Promise.all([1, 2, 3].map(async () => { while (queue.length) results.push(await open(queue.shift())); }));
server?.kill();
process.exit(results.every(Boolean) ? 0 : 1);

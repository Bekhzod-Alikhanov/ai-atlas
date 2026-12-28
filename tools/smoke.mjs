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
const parts = (...own) => `(()=>{const main=performance.getEntriesByType('resource').find(r=>/[/]atlas[.]js$/.test(r.name)),all=performance.getEntriesByType('resource').filter(r=>/[/](chunk|split)_[^/]*[.]wasm$|[/]__wasm_split[^/]*[.]js$/.test(r.name));if(!${JSON.stringify(own)}.every(n=>all.some(r=>r.name.includes('split_'+n+'_loader'))))return;const named=new Set([...document.querySelectorAll('link[rel=preload],link[rel=modulepreload]')].map(l=>l.href)),late=all.filter(r=>!named.has(r.name)||r.startTime>main.responseEnd);return '${own.join(", ")}: '+(late.length?late.length+' parts asked for by the program':'every part asked for by the page')})()`;
const pages = [
  ["world as text", "/", "How ready|196|United States, 1st", `[${text("h1")}.slice(0,9), document.querySelectorAll('.dot').length, [...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join('')].join('|')`],
  ["world, a country found", "/", "Türkiye, 51st|?c=turkiye", `(()=>{const f=document.querySelector('#find');if(!location.search){f.value='turkey';f.dispatchEvent(new Event('change'))}return [[...document.querySelectorAll('.tag strong,.tag .in1')].map(e=>e.textContent).join(''), location.search].join('|')})()`],
  // The halls turn with a short script of the page, so the way down is not empty when the program does not arrive.
  ["halls without the program", "/", "3|1|not ready", `(()=>{document.querySelector('#pillars').scrollIntoView({behavior:'instant'});return [document.querySelector('.museum').dataset.hall, getComputedStyle(document.querySelector('#pillars .told')).opacity, document.documentElement.hasAttribute('data-ready')?'ready':'not ready'].join('|')})()`, "", "--block=.wasm"],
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
  // Files with a fingerprint in the name are kept for a year. The page itself and a wrong address never are.
  ["files are kept", "/country/uzbekistan", "kept 5 kinds|page asks again|missing 404 asks again", `(async()=>{const head=async u=>{const r=await fetch(u,{method:'HEAD'});return [r.status,r.headers.get('cache-control')??'']};if(!performance.getEntriesByType('resource').some(r=>r.name.includes('__wasm')))return;const all=[...new Set(performance.getEntriesByType('resource').map(r=>r.name.split('?')[0]).filter(n=>(n.includes('/pkg')||n.includes('/fonts'))&&!n.includes('/pkg-0000000000000000/')))];const kinds=new Set();for(const u of all){const [s,c]=await head(u);if(s!==200||!/-[0-9a-f]{16}\\//.test(u)||!/max-age=31536000, immutable/.test(c))return 'not kept: '+u.split('/').slice(3).join('/')+' '+c;kinds.add(u.includes('__wasm')?'parts':u.split('.').at(-1))}const again=([,c])=>/max-age=0, must-revalidate/.test(c)?'asks again':'KEPT '+c;const page=await head('/country/uzbekistan'),lost=await head('/pkg-0000000000000000/atlas.js');return ['kept '+kinds.size+' kinds','page '+again(page),'missing '+lost[0]+' '+again(lost)].join('|')})()`],
  // The page names the parts of the program that it needs, so they do not wait for the main one. How many parts there are
  // depends on the machine that builds the site, so nothing is counted here.
  ["parts come with the page", "/weights", "mixer: every part asked for by the page", parts("mixer")],
  ["parts of a country", "/country/uzbekistan", "ladder, papers, cite: every part asked for by the page", parts("ladder", "papers", "cite")],
  // Chrome fetches a page while the mouse rests on its link. The last item is the link that a mouse follows.
  ["next page comes early", "/", "/regions fetched before the click", `document.readyState==='complete'&&location.pathname!=='/'?location.pathname+(performance.getEntriesByType('navigation')[0].deliveryType==='navigational-prefetch'?' fetched before the click':' fetched after the click'):undefined`, '.top nav a[href="/regions"]'],
];
if (three) pages.push(["3D", "/weights?relief", "true", `String(document.querySelector('.model').classList.contains('live'))`]);

const server = live ? null : spawn(process.execPath, [`${here}serve.mjs`, String(port), "--vercel"], { stdio: ["ignore", "pipe", "inherit"] });
if (server) await new Promise((r) => server.stdout.once("data", r));
const open = ([name, path, want, code, go, flag]) => new Promise((done) => {
  const args = [`${here}bench.mjs`, `${base}${path}`, "--size=1280x800", "--dpr=1", `--until=${want}@@${code}`, ...(go ? [`--go=${go}`] : []), ...(flag ? [flag] : [])];
  execFile(process.execPath, args, { maxBuffer: 1e8 }, (error, out) => {
    const got = out.split("\n").findLast((l) => l.startsWith("run "))?.slice(4).trim();
    // A script stopped by the security policy or a file that failed leaves a line in the console.
    // Chrome itself notes the answer 404, and two tests ask for an address that is not there.
    const log = name.startsWith("halls without") ? "" : ["unknown address", "files are kept"].includes(name) ? out.replace(/.*status of 404.*/g, "") : out;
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

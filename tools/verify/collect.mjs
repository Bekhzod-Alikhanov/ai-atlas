// node collect.mjs <what> <out.json> : reads numbers off the live page, through clicks or through addresses.
import { execFile } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const here = dirname(fileURLToPath(import.meta.url));
const [what, out] = process.argv.slice(2);
const lib = readFileSync(join(here, "lib.js"), "utf8");
const json = (f) => readFileSync(join(here, f), "utf8");
const links = `const LINKS = ${JSON.stringify(JSON.stringify(JSON.parse(readFileSync(join(here, "old-links.json"), "utf8")).map((l) => l[0])))};`;
const jobs = {
  mixer: `
    const out = [], names = every("#names option").map((o) => o.value); let seed = 23; const rnd = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
    const pick = async (n) => { const f = one("#find"); f.value = n; f.dispatchEvent(new Event("change", { bubbles: true })); await sl(60); };
    const take = async (step) => { await sl(420); await rest(); const c = (q) => { const e = one(".plan " + q); return [+e.getAttribute("cx"), +e.getAttribute("cy")]; };
      const top = one(".standing").getBoundingClientRect().top, high = one(".standing .self").getBoundingClientRect().height;
      out.push({ step, name: one("#find").value, big: txt(one(".entry .big")), h2: txt(one("#mix h2")), share: every(".scale strong").map(txt), slide: every(".scale input").map((e) => +e.value), ready: every(".ready button").map((b) => [txt(b.querySelector("span")), txt(b.querySelector("b")), b.getAttribute("aria-pressed")]),
        rows: every(".standing li").filter((e) => !e.classList.contains("off")).map((e) => [Math.round((e.getBoundingClientRect().top - top) / high), ...[...e.children].map(txt), e.classList.contains("self")]).sort((a, b) => a[0] - b[0]), you: c(".you"), flag: c(".flag"), split: c(".split"), search: location.search, paint: one(".room").dataset.region }); };
    await sl(300); await take("start");
    for (let i = 0; i < 16; i++) {
      if (i % 2 === 0) await pick(names[rnd(names.length)]);
      if (i % 5 === 4) every(".ready button")[rnd(6)].click(); else { const k = rnd(3), e = every(".scale input")[k]; e.value = String(rnd(101)); e.dispatchEvent(new Event("input", { bubbles: true })); }
      await take(i);
    }
    // The map itself: the colour of the ground at random points.
    const maps = [];
    for (const n of ["Uzbekistan", "United Arab Emirates", "Eritrea", "France"]) {
      await pick(n); await sl(200); const paths = every(".plan g:first-of-type path"), svg = one(".plan"), dots = [];
      for (let i = 0; i < 60; i++) { let a = (rnd(996) + 2.3) / 1000, b = (rnd(996) + 2.3) / 1000; if (a + b > 1) [a, b] = [1 - a, 1 - b]; const w = [a, b, 1 - a - b], p = svg.createSVGPoint(); p.x = 500 * w[0] + 60 * w[1] + 940 * w[2]; p.y = 812 * w[0] + 50 * w[1] + 50 * w[2]; dots.push([w, paths.filter((q) => q.isPointInFill(p)).map((q) => q.getAttribute("fill"))]); }
      maps.push([n, dots]);
    }
    return { out, maps, first: every(".first .like li").map((e) => [txt(e.querySelector("a")), txt(e.querySelector("span"))]), title: txt(one("#first h2")) };`,
  moved: `
    const go = async (u) => { const f = document.createElement("iframe"); f.width = 900; f.height = 700; document.body.append(f); f.src = u; let last = "", same = 0; for (let i = 0; i < 80 && same < 8; i++) { await sl(100); let now = ""; try { now = f.contentWindow.location.pathname + f.contentWindow.location.search + f.contentWindow.location.hash } catch {} same = now === last && now !== "about:blank" && f.contentDocument?.readyState === "complete" ? same + 1 : 0; last = now; } const h = txt(f.contentDocument.querySelector("h1")), r = txt(f.contentDocument.querySelector(".result, #mix h2")); f.remove(); return [u, last, h, r]; };
    const all = JSON.parse(LINKS), res = []; for (let i = 0; i < all.length; i += 4) res.push(...await Promise.all(all.slice(i, i + 4).map(go)));
    return res;`,
  compare: `
    const out = [], type = async (n, t) => { const f = every(".slot input")[n]; f.value = t; f.dispatchEvent(new Event("change", { bubbles: true })); await sl(120); };
    const take = (step, want, said = "", named = true) => {
      const lane = (l) => { const r = l.querySelector(".line").getBoundingClientRect(), at = (q) => { const m = l.querySelector(q).getBoundingClientRect(); return (m.left + m.width / 2 - r.left) / r.width * 100; };
        return [txt(l.querySelector("span")), txt(l.querySelector("b")), txt(l.querySelector("small")), at(".m0,.m1,.m2,.m3"), at(".all")]; };
      out.push({ step, want, said, named, h1: txt(one(".versus h1")), search: location.search, paint: one(".room").dataset.region, note: txt(one(".versus > [role=status]")), fields: every(".slot").filter((e) => !e.hidden).map((e) => e.querySelector("input").value),
        rows: every(".against > li").map((r) => ({ name: txt(r.querySelector("p b")), gap: txt(r.querySelector("strong")), lanes: [...r.querySelectorAll(".lane")].map(lane) })),
        table: every("#numbers tbody tr").map((r) => [...r.children].map(txt)), csv: one("#numbers a[download]").href, citation: txt(one("#citation")) });
    };
    await sl(500);
    if (!location.search) {
      take("without names", ["United States", "China", "India"], "", false);
      await type(0, "turkey"); take("another first", ["Türkiye", "China", "India"]);
      await type(3, "Eritrea"); take("a fourth", ["Türkiye", "China", "India", "Eritrea"]);
      await type(1, "Atlantis"); take("nobody", ["Türkiye", "China", "India", "Eritrea"].map((n, i) => i === 1 ? "Atlantis" : n), "No government called “Atlantis” in the index.");
      out.at(-1).want = ["Türkiye", "China", "India", "Eritrea"]; out.at(-1).fields[1] = "China";
      await type(1, "india"); out.length; const twice = txt(one(".versus > [role=status]"));
      await type(1, "China"); take("twice, then back", ["Türkiye", "China", "India", "Eritrea"]); out.at(-1).said = ""; if (twice !== "India is already here.") out.at(-1).note = twice;
      every(".slot button")[0].click(); await sl(120); take("the first removed", ["China", "India", "Eritrea"]);
      every(".slot button")[1].click(); await sl(120); every(".slot button")[1].click(); await sl(120); take("one left", ["China"]);
    } else take("by link", location.search.slice(3).split(",").map((q) => q === "uk" ? "United Kingdom" : q === "cote-d-ivoire" ? "Côte d'Ivoire" : q === "dr-congo" ? "DR Congo" : q.split("-").map((w) => w[0].toUpperCase() + w.slice(1)).join(" ")));
    return out;`,
  sort: `
    await sl(300); const names = () => every("#table tbody tr").filter((r) => !r.hidden).map((r) => txt(r.querySelector("th"))), sorted = [], regions = [];
    for (let k = 0; k < 14; k++) for (let i = 0; i < 2; i++) { every("#table thead button")[k].click(); await sl(30); sorted.push({ column: k, aria: every("#table thead th")[k].getAttribute("aria-sort"), arrows: every("#table [aria-sort]").length, names: names() }); }
    for (const o of every("#only option")) { set(one("#only"), o.value); await sl(60); regions.push({ region: o.value, said: txt(one(".tools [role=status]")), names: names() }); }
    return { sorted, regions };`,
  ladder: `
    const out = [];
    let seed = 41; const rnd = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
    const name = txt(one("h1"));
    for (let i = 0; i < 8; i++) {
      const k = rnd(6), pick = one(".try select"), slide = one(".try input");
      set(pick, String(k)); await sl(60);
      if (i % 2) { set(slide, (Number(slide.min) + (100 - Number(slide.min)) * rnd(101) / 100).toFixed(2)); await sl(60); }
      await sl(450);
      const top = one(".ladder").getBoundingClientRect().top, rung = one(".ladder .self").getBoundingClientRect().height;
      const seen = every(".ladder li").filter((e) => !e.classList.contains("off")).map((e) => [Math.round((e.getBoundingClientRect().top - top) / rung), txt(e.querySelector("span")), txt(e.querySelector("b")), e.classList.contains("passed")]).sort((a, b) => a[0] - b[0]);
      out.push({ name, k, to: slide.value, result: txt(one(".result")), passed: txt(one(".result + p")), seen });
    }
    return out;`,
  world: `
    document.documentElement.style.scrollBehavior = "auto";
    const mid = (e) => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };
    const dots = every(".dot"), names = dots.map((d) => d.title), out = { names, halls: [], texts: [] };
    for (const [h, hall] of every(".hall").entries()) {
      hall.scrollIntoView(); await sl(400);
      const box = (q) => { const r = one(q).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; };
      // Two known points of the scale turn pixels into numbers.
      const frame = [
        () => { const l = one(".s1 .ruler").getBoundingClientRect(); return [l.left, 0, l.width, 0]; },
        () => { const w = every(".wall").map((e) => e.getBoundingClientRect()), l = one(".s2 .ruler").getBoundingClientRect(); return [l.left, w[0].top, l.width / 0.8, w[0].height]; },
        () => box(".row:nth-child(2) svg.is-wide"), () => box(".square"), () => box(".bars"),
      ][h]();
      out.halls.push({ hall: one(".museum").dataset.hall, frame, at: dots.map(mid), shown: dots.map((d) => +getComputedStyle(d).opacity > 0) });
      out.texts.push(txt(hall));
    }
    out.walls = every(".wall").map((w) => [txt(w.querySelector(".is-wide")), txt(w.querySelector("strong"))]);
    out.rows = every(".row").map((w) => [txt(w.querySelector("b")), txt(w.querySelector("strong")), w.querySelector("svg.is-wide path")?.getAttribute("d") ?? ""]);
    out.marks = every(".mark").map(txt);
    out.bars = every(".bars path").map((p) => p.getAttribute("d"));
    return out;`
};
const code = `(async()=>{try{${lib}${links}; ${"await sl(200);"} const r = await (async()=>{${jobs[what]}})(); return JSON.stringify(r)}catch(e){return "ERR "+e.stack}})()`;
execFile("node", ["tools/bench.mjs", what === "world" ? "http://127.0.0.1:4173/" : what === "compare" ? `http://127.0.0.1:4173/compare${process.argv[4]}` : what === "sort" ? "http://127.0.0.1:4173/data" : what === "moved" ? "http://127.0.0.1:4173/regions" : what === "ladder" ? `http://127.0.0.1:4173/country/${process.argv[4]}` : "http://127.0.0.1:4173/weights", "--size=1440x900", ...(what === "world" ? ["--reduced"] : []), "--dpr=1", `--run=${code}@@2500`], { maxBuffer: 1e8 }, (e, stdout) => {
  const line = stdout.split("\n").find((l) => l.startsWith("run ")) ?? "";
  writeFileSync(out, line.slice(4));
  console.log(what, line.length, line.startsWith("run ERR") ? line.slice(0, 400) : "ok", stdout.includes("exception") ? "EXCEPTION" : "");
});

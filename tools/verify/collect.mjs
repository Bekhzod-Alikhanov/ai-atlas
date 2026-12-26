// node collect.mjs <what> <out.json> : reads numbers off the live page, through clicks or through addresses.
import { execFile } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const here = dirname(fileURLToPath(import.meta.url));
const [what, out] = process.argv.slice(2);
const lib = readFileSync(join(here, "lib.js"), "utf8");
const json = (f) => readFileSync(join(here, f), "utf8");
const visible = `const seen = (q) => every(q).find((e) => e.getBoundingClientRect().height > 0);`;
const jobs = {
  weights: `
    const mixes = rows("table").filter((r) => r.length === 7 && r.slice(1).every((v) => /^\\d+$/.test(v))).map((r) => [r[0], r.slice(1).map(Number)]);
    const walks = [], live = [];
    for (const n of ["United States", "France", "Uzbekistan", "Kazakhstan", "Papua New Guinea", "Poland"]) {
      go("?c=" + n.toLowerCase().replaceAll(" ", "-")); await sl(350);
      const end = txt(every(".ends span")[1]);
      walks.push([n, end === "100% state" ? [1, 0, 0] : end === "100% engine" ? [0, 1, 0] : end === "100% resilience" ? [0, 0, 1] : end, rows(".passes").map((r) => [Number(r[0]), r[1]])]);
    }
    const names = every(".say select option").map(txt).filter((n, i, a) => a.indexOf(n) === i && !/, \\d/.test(n));
    const slug = (n) => n.normalize("NFD").replace(/[\\u0300-\\u036f]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    let seed = 5; const rnd = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
    for (let i = 0; i < 60; i++) {
      const n = names[rnd(names.length)], a = rnd(101), b = rnd(101 - a);
      go("?c=" + slug(n) + "&w=" + a + "-" + b + "-" + (100 - a - b)); await sl(120);
      live.push([n, [a / 100, b / 100, (100 - a - b) / 100], rank(), txt(seen(".say option:checked") ?? one(".say select option:checked"))]);
    }
    return { mixes, walks, live };`,
  reform: `
    mode(1); await sl(300); const res = [];
    for (const [n, ch] of ${what === "reform" ? json("cases.json") : "[]"}) {
      pick(one(".say select"), n); await sl(200);
      for (const [k, t] of ch) { set(every(".pillar input")[k], t); await sl(60); }
      await sl(300);
      res.push([n, ch, rank(), txt(one(".how")), txt(seen(".sum")).replace(/^\\D+/, ""), null, rows(".passes")]);
    }
    return res;`,
  goal: `
    mode(2); await sl(300); const res = [];
    const num = (t) => t.replace(/[\\u2212\\u2013]/g, "-");
    for (const [me, to] of ${what === "goal" ? json("gcases.json") : "[]"}) {
      pick(every(".say select")[0], me); await sl(200); pick(every(".say select")[1], to); await sl(200);
      const r = {};
      for (const [i, w] of ["short", "even"].entries()) {
        const track = one(".profile input"); set(track, 0); every(".ways button")[i].click(); await sl(200);
        const before = txt(one(".how")), way = txt(one(".plan-note")), table = rows(".gaps").map((x) => x.map(num));
        set(track, 1000); await sl(250); r[w] = { before, way, table, rank: rank() }; set(track, 0);
      }
      res.push([me, to, r]);
    }
    return res;`,
  rest: `
    const out = { weights: [], events: [], next: [], goal: [] };
    const seen2 = (q) => txt(seen(q)); const slug = (n) => n.normalize("NFD").replace(/[\\u0300-\\u036f]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    let seed = 77; const rnd = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
    const names = [...every(".say select")[0].options].map(txt);
    for (let i = 0; i < 30; i++) { const n = names[rnd(names.length)], a = rnd(101), b = rnd(101 - a);
      go("?c=" + slug(n) + "&w=" + a + "-" + b + "-" + (100 - a - b)); await sl(110);
      out.weights.push([n, [a, b, 100 - a - b], every(".side fieldset").filter((e) => e.getBoundingClientRect().height > 0).map(txt).join(" "), seen2(".sum"), txt(one(".walk-head"))]);
      out.events.push([n, [a, b, 100 - a - b], rows(".passes")]); }
    for (let i = 0; i < 30; i++) { const n = names[rnd(names.length)], k = rnd(6), v = 30 + rnd(70);
      go("?c=" + slug(n) + "&m=reforms&r=" + (k + 1) + ":" + v); await sl(330); out.next.push([n, k, v, txt(one(".walk-head"))]); }
    for (let i = 0; i < 20; i++) { const n = names[rnd(names.length)]; go("?c=" + slug(n) + "&m=goal"); await sl(200);
      out.goal.push([n, txt(every(".say select")[1].selectedOptions[0]), txt(one(".how")), every(".aim .chips button").map(txt), every(".goal .pillar").map(txt), seen2(".sum")]); }
    return out;`,
  leaders: `
    every('.views button')[2].click(); await sl(500);
    return { count: txt(one('.rank')), key: every('.key li').map(txt), note: txt(one('.how')) };`,
  story: `
    mode(3); await sl(400); const res = [];
    for (const d of every(".dots button")) {
      d.click(); await sl(700);
      res.push([rows(".numbers"), every(".seat").map(txt), every(".facts li a").map((a) => [txt(a), a.href])]);
    }
    return res;`,
};
const code = `(async()=>{try{${lib}${visible}; ${"await sl(200);"} const r = await (async()=>{${jobs[what]}})(); return JSON.stringify(r)}catch(e){return "ERR "+e.stack}})()`;
execFile("node", ["tools/bench.mjs", "http://127.0.0.1:4173/?flat", "--size=1440x900", "--dpr=1", `--run=${code}@@2500`], { maxBuffer: 1e8 }, (e, stdout) => {
  const line = stdout.split("\n").find((l) => l.startsWith("run ")) ?? "";
  writeFileSync(out, line.slice(4));
  console.log(what, line.length, line.startsWith("run ERR") ? line.slice(0, 400) : "ok", stdout.includes("exception") ? "EXCEPTION" : "");
});

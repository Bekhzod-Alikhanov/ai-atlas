// Throwaway script for choosing a direction. The numbers are real, the site will not use this file.
const D = window.DATA, W = [10, 30, 10, 10, 25, 15], INK = "#141414", root = document.documentElement;
const PILLARS = [
  ["Policy capacity", "Is there a plan, with money and people behind it?"],
  ["AI infrastructure", "Are there computers, networks and good data?"],
  ["Governance", "Are there clear rules that protect people?"],
  ["Public sector adoption", "Does the government use digital tools and AI itself?"],
  ["Development & diffusion", "Are there AI companies, skills and users?"],
  ["Resilience", "Can society handle the shocks and the risks?"],
];
// name, short name, paint and text of look 1, paint and text of look 2
const REGIONS = {
  "North America": ["N. America", "#F2B705", INK, "#D9A02B", INK],
  "Western Europe": ["W. Europe", "#2456D6", "#fff", "#2C3F94", "#fff"],
  "Eastern Europe": ["E. Europe", "#F39AC4", INK, "#DB93A8", INK],
  "East Asia": ["East Asia", "#E5482D", INK, "#B24A2E", "#fff"],
  "Middle East and North Africa": ["Middle East, N. Africa", "#CDB891", INK, "#CFC4AE", INK],
  "South and Central Asia": ["S. and Central Asia", "#37A9E1", INK, "#5BA9DB", INK],
  "Latin America and the Caribbean": ["Latin America, Caribbean", "#1F7A4D", "#fff", "#3B7A57", "#fff"],
  "Sub-Saharan Africa": ["Sub-Saharan Africa", "#7B3FA0", "#fff", "#5A2F63", "#fff"],
  "Pacific": ["Pacific", "#B5D335", INK, "#A7AC3E", INK],
};
const look = () => root.dataset.look, paint = (g) => REGIONS[g][look() === "a" ? 1 : 3], onPaint = (g) => REGIONS[g][look() === "a" ? 2 : 4];
const $ = (id) => document.getElementById(id), NS = "http://www.w3.org/2000/svg";
const el = (parent, name, attrs = {}, text) => { const e = document.createElementNS(NS, name); for (const k in attrs) e.setAttribute(k, attrs[k]); if (text != null) e.textContent = text; parent?.append(e); return e; };
const ord = (n) => n + (n % 100 > 10 && n % 100 < 14 ? "th" : ["th", "st", "nd", "rd"][n % 10] ?? "th");
const low = (t) => t.replace(/^(?!AI)./, (c) => c.toLowerCase());
const mean = (a) => a.reduce((x, y) => x + y, 0) / a.length;
const by = (n) => D.find((d) => d.n === n);
let me = by("Uzbekistan");

/** Offsets that keep circles of one row apart. */
function swarm(values, r, x, limit = 1e9) {
  const order = values.map((v, i) => [x(v), i]).sort((a, b) => a[0] - b[0]), put = [], out = [];
  for (const [cx, i] of order) {
    const near = put.filter((p) => cx - p[0] < 2 * r + 0.5);
    let best = 0;
    for (let k = 0; k < 400; k++) {
      best = (k % 2 ? 1 : -1) * Math.ceil(k / 2) * (r / 4);
      if (!near.some((p) => (p[0] - cx) ** 2 + (p[1] - best) ** 2 < (2 * r + 0.6) ** 2)) break;
    }
    put.push([cx, best]); out[i] = best;
  }
  const top = Math.max(1, ...out.map(Math.abs));
  return top > limit ? out.map((y) => (y * limit) / top) : out;
}

/* ---------- Home ---------- */
const stage = $("stage"), halls = [...document.querySelectorAll(".hall")];
let dots, clones, decos, step = 0;
function buildStage() {
  stage.replaceChildren();
  decos = halls.map((_, i) => el(stage, "g", { class: "deco", "data-step": i }));
  clones = PILLARS.map(() => D.map(() => el(stage, "circle", { class: "d", r: 0 })));
  const g = el(stage, "g");
  dots = D.map((d) => { const c = el(g, "circle", { class: "d", tabindex: -1 }); el(c, "title", {}, `${d.n}: ${ord(d.r)}, score ${d.s.toFixed(1)}`); c.style.cursor = "pointer"; c.onclick = () => choose(d, true); return c; });
  decos.push(el(stage, "g", { class: "tags" }));
}
const box = (i) => {
  const h = halls[i], r = h.getBoundingClientRect(), last = [...h.children].filter((e) => !e.matches(".plaque")).at(-1).getBoundingClientRect(), p = h.querySelector(".plaque").getBoundingClientRect();
  return { top: last.bottom - r.top + 18, bottom: p.top - r.top - 14, w: r.width, h: r.height, pad: h.querySelector("h1,h2").getBoundingClientRect().left - r.left, plaque: p.right - r.left, lead: last.right - r.left };
};
function layout() {
  if (!dots) buildStage();
  const small = innerWidth < 768, B = halls.map((_, i) => box(i)), w = B[0].w, h = B[0].h, pad = B[0].pad;
  stage.setAttribute("viewBox", `0 0 ${w} ${h}`);
  const P = [], C = [];
  root.style.setProperty("--wall", paint(me.g)); root.style.setProperty("--on", onPaint(me.g));
  const painted = look() === "b", on = painted ? onPaint(me.g) : INK, mine = painted ? "#fff" : paint(me.g), mate = painted ? on : paint(me.g), back = painted ? paint(me.g) : "var(--paper)";
  const clear = (g) => g.replaceChildren();
  decos.slice(0, 5).forEach(clear);

  // 1. One scale
  { const b = B[0], g = decos[0], x = (s) => pad + (s / 100) * (w - 2 * pad), tiers = small ? 1 : 2, room = b.bottom - b.top - 92 - tiers * 47; let r = Math.max(4.1, Math.min(9.6, (w - 2 * pad) / 136)), dy, hi;
    // In a low window the dots get smaller, so that names never touch the text above.
    for (;;) { dy = swarm(D.map((d) => d.s), r, x); hi = Math.max(...dy.map(Math.abs)); if (2 * hi <= room || r < 3) break; r *= 0.93; }
    const mid = Math.min(b.top + 30 + tiers * 25 + hi, b.bottom - hi - 62 - tiers * 22);
    g.style.color = on; g.style.setProperty("--back", back);
    const base = mid + hi + 18 + tiers * 24;
    el(g, "line", { x1: x(0), x2: x(100), y1: base, y2: base, stroke: on, "stroke-width": 1.5 });
    [0, 20, 40, 60, 80, 100].forEach((v) => { el(g, "line", { x1: x(v), x2: x(v), y1: base, y2: base + 6, stroke: on, "stroke-width": 1.5 }); el(g, "text", { x: x(v), y: base + 23, "text-anchor": v === 0 ? "start" : v === 100 ? "end" : "middle" }, v === 100 && !small ? "100 points" : v); });
    P[0] = D.map((d, i) => ({ x: x(d.s), y: mid + dy[i], r: d === me ? r * 1.35 : r, fill: d === me ? mine : d.g === me.g ? mate : on, op: d.g === me.g ? 1 : painted ? 0.3 : 0.86, stroke: d === me || (d.g === me.g && !painted) ? INK : "none", sw: d === me ? 3 : 1.5 }));
    // Names stand above and below the swarm, each on the first free line.
    const above = [me, by("United States"), by("Eritrea")], below = small ? [] : ["France", "China", "India", "Brazil", "Kenya", "Pakistan", "Nigeria"].map(by), taken = [];
    [...new Set([...above, ...below])].forEach((d) => { const p = P[0][D.indexOf(d)], big = d === me, up = above.includes(d), text = `${d.n}, ${ord(d.r)}`, half = text.length * (big ? 6.4 : 4), cx = Math.max(pad + half, Math.min(w - pad - half, p.x));
      let tier = 0; while (taken.some((t) => t[2] === tier && t[3] === up && Math.abs(t[0] - cx) < t[1] + half + 14)) tier++;
      if (tier >= tiers + (up ? 1 : 0)) return;
      taken.push([cx, half, tier, up]); const y = up ? mid - hi - 16 - tier * 26 : mid + hi + 20 + tier * 20;
      el(g, "line", { x1: p.x, x2: p.x, y1: up ? y + 6 : y - 13, y2: up ? p.y - p.r : p.y + p.r, stroke: on, "stroke-width": big ? 2.5 : 1 });
      el(g, "text", { x: cx, y, "text-anchor": "middle", class: "halo " + (big ? "h" : "") }, text); }); }

  // 2. Nine walls
  { const b = B[1], g = decos[1], names = Object.keys(REGIONS).sort((p, q) => mean(D.filter((d) => d.g === q).map((d) => d.s)) - mean(D.filter((d) => d.g === p).map((d) => d.s)));
    const H = (b.bottom - b.top - 40) / 9, y0 = b.top + 18, x0 = small ? pad : Math.max(270, w * 0.23), x1 = w - pad - (small ? 0 : 20), x = (s) => x0 + (s / 90) * (x1 - x0), r = Math.min(small ? 3.7 : 8, H / 6.4);
    P[1] = [];
    names.forEach((n, k) => { const y = y0 + k * H, set = D.filter((d) => d.g === n), m = mean(set.map((d) => d.s)), cy = small ? y + H * 0.66 : y + H / 2, dy = swarm(set.map((d) => d.s), r, x, (small ? H * 0.3 : H / 2) - r - 2);
      el(g, "rect", { x: 0, y, width: w, height: H + 0.6, fill: paint(n) });
      const t = el(g, "text", { x: pad, y: small ? y + 15 : cy + 6, class: "t" }, small ? REGIONS[n][0] : n); t.style.color = onPaint(n);
      el(g, "line", { x1: x(m), x2: x(m), y1: small ? y + H * 0.36 : y + 5, y2: y + H - 5, stroke: onPaint(n), "stroke-width": 3.5 });
      const a = el(g, "text", small ? { x: w - pad, y: y + 15, "text-anchor": "end", class: "t" } : { x: x1 + 14, y: cy + 6, "text-anchor": "end", class: "t" }, m.toFixed(0)); a.style.color = onPaint(n);
      set.forEach((d, i) => (P[1][D.indexOf(d)] = { x: x(d.s), y: cy + dy[i], r: d === me ? r * 1.35 : r, fill: d === me ? "#fff" : onPaint(n), op: d === me ? 1 : 0.62, stroke: d === me ? INK : "none", sw: 3 }));
      if (n === me.g && !small) { const q = P[1][D.indexOf(me)], t = el(g, "text", { x: q.x + q.r + 8, y: cy + 6, class: "t halo" }, me.n); t.style.color = onPaint(n); t.style.setProperty("--back", paint(n)); } });
    g.style.color = on; el(g, "text", { x: small ? w - pad : x1 + 14, y: b.top + 10, "text-anchor": "end", class: "s" }, "average");
    [0, 20, 40, 60, 80].forEach((v) => el(g, "text", { x: x(v), y: y0 + 9 * H + 17, "text-anchor": v ? "middle" : "start", class: "s" }, v)); }

  // 3. Six rows
  { const b = B[2], g = decos[2], H = (b.bottom - b.top) / 6, x0 = small ? pad : Math.max(400, w * 0.33), x1 = w - pad - 6, x = (s) => x0 + (s / 100) * (x1 - x0), r = Math.min(small ? 2.7 : 5.2, H / 9), rows = [2, 3, 5, 0, 4, 1];
    g.style.color = on; g.style.setProperty("--back", back); C.length = 0;
    rows.forEach((k, j) => { const y = b.top + j * H, cy = y + (small ? H * 0.68 : H * 0.52), vals = D.map((d) => d.p[k]), m = mean(vals), dy = swarm(vals, r, x, H * (small ? 0.24 : 0.4));
      if (j) el(g, "line", { x1: pad, x2: w - pad, y1: y, y2: y, class: "grid" });
      el(g, "text", { x: pad, y: small ? y + 17 : cy - 3, class: "t" }, PILLARS[k][0]);
      if (!small) el(g, "text", { x: pad, y: cy + 16, class: "s" }, PILLARS[k][1]);
      el(g, "line", { x1: x(m), x2: x(m), y1: cy - H * (small ? 0.24 : 0.42), y2: cy + H * (small ? 0.24 : 0.42), stroke: on, "stroke-width": 3.5 });
      el(g, "text", small ? { x: w - pad, y: y + 17, "text-anchor": "end", class: "t" } : { x: x(m) + 8, y: y + 15, class: "t halo" }, m.toFixed(1));
      const pos = D.map((d, i) => ({ x: x(d.p[k]), y: cy + dy[i], r: d === me ? r * 1.9 : r, fill: d === me ? mine : on, op: d === me ? 1 : 0.4, stroke: d === me ? INK : "none", sw: 2.5 }));
      if (j === 0) { const q = pos[D.indexOf(me)]; el(g, "text", { x: q.x, y: small ? q.y - 14 : cy - H * 0.36, "text-anchor": "middle", class: "t halo" }, me.n); }
      if (k === 1) P[2] = pos; else C[k] = pos; }); C[1] = null; }

  // 4. Two years
  { const b = B[3], g = decos[3], size = small ? Math.min(w - 2 * pad - 24, b.bottom - b.top - 44) : Math.min(w * 0.45, h - 150), X = small ? pad + 26 : w - pad - size, Y = small ? b.top + 6 : 84, f = (v) => ((v - 1) / 195) * size;
    g.style.color = on; g.style.setProperty("--back", back);
    el(g, "path", { d: `M${X} ${Y}h${size}v${size}z`, fill: on, "fill-opacity": 0.08 });
    el(g, "line", { x1: X, y1: Y, x2: X + size, y2: Y + size, stroke: on, "stroke-width": 1.5 });
    el(g, "text", { x: X + size - 10, y: Y + 26, "text-anchor": "end", class: "h" }, "Moved up"); el(g, "text", { x: X + 10, y: Y + size - 12, class: "h" }, "Moved down");
    [1, 50, 100, 150, 196].forEach((v) => { el(g, "text", { x: X + f(v), y: Y + size + 20, "text-anchor": "middle" }, v); el(g, "text", { x: X - 9, y: Y + f(v) + 5, "text-anchor": "end" }, v); });
    el(g, "text", { x: X + size / 2, y: Y + size + 40, "text-anchor": "middle" }, "Rank in 2025"); el(g, "text", { x: X, y: Y - 10 }, "Rank in 2026");
    const r = small ? 3.1 : Math.max(4, size / 125), far = (d) => d.r25 && Math.abs(d.r25 - d.r) >= 10;
    P[3] = D.map((d) => (d.r25 ? { x: X + f(d.r25), y: Y + f(d.r), r: d === me ? r * 1.8 : r, fill: d === me ? mine : d.g === me.g ? mate : on, op: d === me || (d.g === me.g && !painted) ? 1 : far(d) ? 0.9 : 0.25, stroke: d === me || (d.g === me.g && !painted) ? INK : "none", sw: d === me ? 2.5 : 1.2 } : { x: X + size, y: Y + f(d.r), r: 0, fill: INK, op: 0, stroke: "none", sw: 0 }));
    [me, ...(small ? ["Panama", "Fiji"] : ["Liechtenstein", "Panama", "Myanmar", "Fiji", "State of Palestine", "Bahrain", "Sri Lanka"]).map(by)].filter((d) => d.r25).forEach((d) => { const p = P[3][D.indexOf(d)], text = `${d.n} ${d.r25} → ${d.r}`, tight = p.x - X < text.length * 7.6, right = (d.r25 > d.r || tight) && p.x + 16 + text.length * 7.4 < w - 6;
      el(g, "text", { x: p.x + (right ? 1 : -1) * (p.r + 7), y: d.r25 > d.r && !right ? p.y - 12 : p.y + 5, "text-anchor": right ? "start" : d.r25 > d.r ? "middle" : "end", class: "halo " + (d === me ? "t" : "") }, text); }); }

  // 5. Ranges
  { const b = B[4], g = decos[4], x0 = pad + 34, x1 = w - pad, top = b.top + 26, bot = small ? b.bottom - 6 : h - 40, left = small ? x0 : Math.max(x0, b.plaque + 70), x = (i) => left + (i / 195) * (x1 - left), y = (v) => top + ((v - 1) / 195) * (bot - top), bw = Math.max(1.2, ((x1 - left) / 196) * 0.62);
    g.style.color = on; g.style.setProperty("--back", back);
    [1, 50, 100, 150, 196].forEach((v) => { el(g, "line", { x1: left - 6, x2: x1, y1: y(v), y2: y(v), class: "grid" }); el(g, "text", { x: left - 12, y: y(v) + 5, "text-anchor": "end" }, v === 1 ? "1st" : v); });
    D.forEach((d, i) => { const e = el(g, "line", { x1: x(i), x2: x(i), y1: y(d.lo), y2: y(d.hi) + 1, stroke: d === me ? (painted ? "#fff" : INK) : d.g === me.g ? mate : on, "stroke-opacity": d.g === me.g ? 1 : 0.32, "stroke-width": d === me ? bw * 2.4 : bw }); el(e, "title", {}, `${d.n}: ${ord(d.lo)} to ${ord(d.hi)}`); });
    P[4] = D.map((d, i) => ({ x: x(i), y: y(d.r), r: d === me ? 7 : Math.min(3.4, bw * 0.9), fill: d === me ? mine : on, op: 1, stroke: d === me ? INK : "none", sw: 2.5 }));
    [me, ...(small ? ["United Arab Emirates"] : ["United Arab Emirates", "Serbia", "France", "Namibia"]).map(by)].forEach((d) => { const i = D.indexOf(d), over = ["France", "Serbia", "Namibia"].includes(d.n);
      el(g, "text", { x: d.n === "France" ? x(i) - 4 : x(i), y: over ? y(d.lo) - 8 : y(d.hi) + 18, "text-anchor": d.n === "France" ? "start" : x(i) > x1 - 120 ? "end" : "middle", class: "halo " + (d === me ? "t" : "") }, `${d.n} ${d.lo}–${d.hi}`); }); }
  layout.P = P; layout.C = C; show();
}
function show() {
  root.dataset.step = step; halls.forEach((h, i) => h.classList.toggle("now", i === step)); decos.slice(0, 5).forEach((g, i) => g.classList.toggle("now", i === step));
  const put = (c, p, hidden) => { c.style.transform = `translate(${p.x}px,${p.y}px)`; c.style.r = hidden ? 0 : p.r; c.style.fill = p.fill; c.style.fillOpacity = p.op; c.style.stroke = p.stroke; c.style.strokeWidth = hidden ? 0 : p.sw; };
  dots.forEach((c, i) => put(c, layout.P[step][i])); const front = dots[D.indexOf(me)]; front.parentNode.append(front);
  clones.forEach((row, k) => row.forEach((c, i) => { const p = layout.C[k]?.[i]; if (p) put(c, step === 2 ? p : { ...p, x: layout.P[step][i].x, y: layout.P[step][i].y }, step !== 2); }));
  stage.setAttribute("aria-label", halls[step].querySelector("h1,h2").textContent);
}
function onScroll() {
  if (root.dataset.page !== "home") return;
  const mid = innerHeight / 2, k = halls.findIndex((h) => h.getBoundingClientRect().bottom > mid * 0.75);
  if (k !== -1 && k !== step) { step = k; show(); }
}
function choose(d, go) { me = d; $("find").value = d.n; country(); region(); compare(); if (root.dataset.page === "home") layout(); if (go) location.hash = "country"; }

/* ---------- Country ---------- */
const rankIn = (k, d = me) => 1 + D.filter((e) => e.p[k] > d.p[k]).length;
const colour = () => { const b = look() === "b", set = { "--wall": paint(me.g), "--on": onPaint(me.g), "--ground": b ? paint(me.g) : "#fff", "--mine": b ? "#fff" : paint(me.g), "--onmine": b ? INK : onPaint(me.g) }; for (const k in set) root.style.setProperty(k, set[k]); };
function country() {
  colour();
  const mates = D.filter((d) => d.g === me.g), place = 1 + mates.filter((d) => d.r < me.r).length, order = [0, 1, 2, 3, 4, 5].sort((a, b) => rankIn(a) - rankIn(b)), best = order[0], worst = order[5];
  $("c-region").textContent = me.g; $("c-name").textContent = me.n; document.querySelectorAll(".who").forEach((e) => (e.textContent = me.n));
  $("c-line").textContent = `${ord(me.r)} of 196 governments, ${ord(place)} of ${mates.length} in the region. Score ${me.s.toFixed(1)} out of 100.`;
  $("c-line2").textContent = `Strongest: ${low(PILLARS[best][0])}, ${ord(rankIn(best))} in the world. Weakest: ${low(PILLARS[worst][0])}, ${ord(rankIn(worst))}.`;
  $("c-page").textContent = `PDF page ${me.page}`;
  const above = order.filter((k) => me.p[k] > mean(mates.map((d) => d.p[k]))).length;
  $("c-h1").textContent = above === 6 ? `Above the average of its region in all six pillars` : `Above the average of its region in ${above} of six pillars`;
  rows($("c-rows"), order, me, mates);
  const lost = W.map((w, k) => (w * (100 - me.p[k])) / 100), top = lost.indexOf(Math.max(...lost)), all = lost.reduce((a, b) => a + b);
  $("c-h2").textContent = `${lost[top].toFixed(0)} of the ${all.toFixed(0)} missing points are in ${low(PILLARS[top][0])}`;
  tanks($("c-tanks"), lost, top);
  if (me.r25) { $("c-h3").textContent = me.r25 === me.r ? "The same rank as a year ago" : `${me.r25 > me.r ? "Up" : "Down"} ${Math.abs(me.r25 - me.r)} places in a year`; const w = me.m25 - me.r25; $("c-p3").textContent = w === 0 ? "The new weights did not change its rank." : w > 0 ? `The new weights worked against it: on their own they cost ${w} place${w > 1 ? "s" : ""}.` : `The new weights helped: on their own they give ${-w} place${w < -1 ? "s" : ""}.`; year($("c-year")); }
  else { $("c-h3").textContent = "New in the 2026 edition"; $("c-p3").textContent = ""; $("c-year").replaceChildren(); }
  $("c-pick").replaceChildren(...PILLARS.map((p, k) => new Option(p[0], k, k === top, k === top))); slider(true);
  const near = D.filter((d) => d !== me).map((d) => [Math.sqrt(W.reduce((a, w, k) => a + (w / 100) * (d.p[k] - me.p[k]) ** 2, 0)), d]).sort((a, b) => a[0] - b[0]).slice(0, 4);
  $("c-like").replaceChildren(...near.map(([q, d]) => { const e = document.createElement("p"); e.innerHTML = `<b></b><span></span>`; e.children[0].textContent = d.n; e.children[1].textContent = `${ord(d.r)}, score ${d.s.toFixed(1)}. ${d.g}`; return e; }));
}
const fresh = (host, w, h) => { host.replaceChildren(); const s = el(host, "svg", { viewBox: `0 0 ${w} ${h}` }); return s; };
const wide = (host) => Math.max(320, host.clientWidth || Math.min(innerWidth - 36, 1090));
function rows(host, order, d, mates) {
  const w = wide(host), small = w < 700, H = small ? 78 : 66, s = fresh(host, w, H * 6 + 30), x0 = small ? 6 : 330, x1 = small ? w - 8 : w - 130, x = (v) => x0 + (v / 100) * (x1 - x0);
  order.forEach((k, j) => { const y = j * H + (small ? 50 : 34), m = mean(mates.map((e) => e.p[k])), all = mean(D.map((e) => e.p[k]));
    el(s, "text", { x: small ? 0 : 0, y: small ? y - 24 : y - 2, class: "t" }, PILLARS[k][0]); if (!small) el(s, "text", { x: 0, y: y + 17, class: "s" }, PILLARS[k][1]);
    el(s, "text", { x: w, y: small ? y - 24 : y + 7, "text-anchor": "end", class: small ? "t" : "h" }, ord(rankIn(k, d)));
    el(s, "line", { x1: x(0), x2: x(100), y1: y, y2: y, stroke: "var(--thin)" });
    D.forEach((e) => el(s, "line", { x1: x(e.p[k]), x2: x(e.p[k]), y1: y - 9, y2: y + 9, stroke: "currentColor", "stroke-width": 1.4, "stroke-opacity": 0.3 }));
    el(s, "line", { x1: x(all), x2: x(all), y1: y - 17, y2: y + 17, stroke: "currentColor", "stroke-width": 3 });
    const q = x(m); el(s, "path", { d: `M${q} ${y - 8}l8 8l-8 8l-8 -8z`, fill: "var(--ground)", stroke: "currentColor", "stroke-width": 2 });
    el(s, "circle", { cx: x(d.p[k]), cy: y, r: small ? 10 : 12, fill: "var(--mine)", stroke: "currentColor", "stroke-width": 2.5 }); });
  [0, 50, 100].forEach((v) => el(s, "text", { x: x(v), y: H * 6 + 20, "text-anchor": v ? (v === 100 ? "end" : "middle") : "start", class: "s" }, v));
}
function tanks(host, lost, top) {
  const w = wide(host), small = w < 700, h = small ? 250 : 300, s = fresh(host, w, h + (small ? 186 : 78)), gap = small ? 5 : 12, full = w - gap * 5; let x = 0;
  W.forEach((v, k) => { const bw = (v / 100) * full, fill = (me.p[k] / 100) * h;
    el(s, "rect", { x, y: 0, width: bw, height: h, fill: "var(--empty)" }); el(s, "rect", { x, y: h - fill, width: bw, height: fill, fill: "var(--mine)" }); el(s, "line", { x1: x, x2: x + bw, y1: h - fill, y2: h - fill, stroke: "currentColor", "stroke-width": 2.5 });
    const room = h - fill > 34; el(s, "text", { x: x + bw / 2, y: room ? (h - fill) / 2 + 8 : h - fill + 24, "text-anchor": "middle", class: k === top || !small ? "h" : "t" }, "−" + lost[k].toFixed(small ? 0 : 1)).style.color = room ? "" : "var(--onmine)";
    if (small) { const t = el(s, "text", { transform: `translate(${x + bw / 2 + 5} ${h + 12}) rotate(90)`, class: "t" }, PILLARS[k][0]); void t; }
    else { const words = PILLARS[k][0].split(" "), a = words.length > 2 ? words.slice(0, -1).join(" ") : words[0], b = words.length > 1 ? words.at(-1) : ""; el(s, "text", { x, y: h + 22, class: "t" }, a); if (b) el(s, "text", { x, y: h + 41, class: "t" }, b); el(s, "text", { x, y: h + 62, class: "s" }, `weighs ${v}%`); }
    x += bw + gap; });
}
function year(host) {
  const w = wide(host), small = w < 700, s = fresh(host, w, small ? 210 : 230), v = [me.r25, me.m25, me.r], lo = Math.min(...v), hi = Math.max(...v), span = Math.max(6, hi - lo), y = (r) => 60 + ((r - lo) / span) * 90, X = [w * 0.06 + 20, w * 0.46, w * 0.88 - (small ? 14 : 30)], cap = small ? ["2025", "2025, new weights", "2026"] : ["Rank in 2025", "2025 scores with the weights of 2026", "Rank in 2026"];
  el(s, "path", { d: X.map((x, i) => `${i ? "L" : "M"}${x} ${y(v[i])}`).join(""), fill: "none", stroke: "currentColor", "stroke-width": 3 });
  X.forEach((x, i) => { el(s, "circle", { cx: x, cy: y(v[i]), r: i === 1 ? 9 : 14, fill: i === 1 ? "var(--ground)" : "var(--mine)", stroke: "currentColor", "stroke-width": 3 }); el(s, "text", { x, y: y(v[i]) - 24, "text-anchor": "middle", class: "h" }, ord(v[i])); el(s, "text", { x, y: small ? 200 : 214, "text-anchor": "middle" }, cap[i]); });
}
function slider(reset) {
  const k = +$("c-pick").value, input = $("c-slide"); input.min = me.p[k]; input.max = 100; if (reset === true) input.value = Math.min(100, me.p[k] + 10);
  const to = Math.max(me.p[k], +input.value), s = me.s + (W[k] * (to - me.p[k])) / 100, others = D.filter((d) => d !== me), rank = 1 + others.filter((d) => d.s > s + 1e-9).length;
  $("c-out").textContent = `${PILLARS[k][0]} from ${me.p[k].toFixed(1)} to ${to.toFixed(1)}: rank ${ord(rank)} instead of ${ord(me.r)}.`;
  const host = $("c-ladder"), w = wide(host), small = w < 700, list = [...others, { n: me.n, s, g: me.g, mine: true }].sort((a, b) => b.s - a.s), at = rank - 1, from = Math.max(0, Math.min(list.length - 12, at - 4)), show = list.slice(from, from + 12), svg = fresh(host, w, 12 * 30 + 6), x0 = small ? 190 : 300, lo = show.at(-1).s - 0.5, hi = show[0].s + 0.5, x = (v) => x0 + ((v - lo) / (hi - lo)) * (w - x0 - 60);
  show.forEach((d, i) => { const y = i * 30 + 20, passed = !d.mine && d.s < s && d.s > me.s; if (d.mine) el(svg, "rect", { x: 0, y: y - 19, width: w, height: 28, fill: "var(--mine)" });
    const t = [el(svg, "text", { x: 8, y, class: d.mine ? "t" : "" }, `${from + i + 1}`), el(svg, "text", { x: 48, y, class: d.mine ? "t" : "" }, d.n), el(svg, "text", { x: w - 8, y, "text-anchor": "end", class: d.mine ? "t" : "" }, d.s.toFixed(1))]; if (d.mine) t.forEach((e) => (e.style.color = "var(--onmine)"));
    el(svg, "circle", { cx: x(d.s), cy: y - 5, r: d.mine ? 9 : 6, fill: d.mine || passed ? "var(--ground)" : "currentColor", stroke: "currentColor", "stroke-width": 2 }); });
}

/* ---------- Region ---------- */
function region() {
  const set = D.filter((d) => d.g === me.g), m = mean(set.map((d) => d.s)), all = mean(D.map((d) => d.s)), host = $("r-rows");
  $("r-name").textContent = me.g; $("r-line").textContent = `${set.length} governments. Average score ${m.toFixed(1)}, ${Math.abs(m - all) < 1 ? "about the same as" : m > all ? "above" : "below"} the world average of ${all.toFixed(1)}.`;
  $("r-h1").textContent = `${set[0].n} leads, ${set.at(-1).n} is last`;
  const w = wide(host), small = w < 700, H = 36, s = fresh(host, w, set.length * H + 34), x0 = small ? 128 : 260, x1 = w - (small ? 44 : 110), x = (v) => x0 + (v / 90) * (x1 - x0);
  [[m, "region"], [all, "world"]].forEach(([v, t], i) => { el(s, "line", { x1: x(v), x2: x(v), y1: 0, y2: set.length * H + 4, stroke: "currentColor", "stroke-width": i ? 1.5 : 3, "stroke-dasharray": i ? "5 4" : "" }); });
  el(s, "text", { x: x(m), y: set.length * H + 24, "text-anchor": "middle" }, "averages of the region and the world");
  set.forEach((d, i) => { const y = i * H + 24; el(s, "text", { x: 0, y, class: "t" }, d.n); el(s, "line", { x1: x(0), x2: x(d.s), y1: y - 5, y2: y - 5, stroke: "var(--thin)", "stroke-width": 2 }); el(s, "circle", { cx: x(d.s), cy: y - 5, r: 10, fill: "var(--mine)", stroke: "currentColor", "stroke-width": 2 });
    if (!small) el(s, "text", { x: x(d.s) + 18, y, class: "halo" }, d.s.toFixed(1)); el(s, "text", { x: w, y, "text-anchor": "end", class: "t" }, ord(d.r)); });
  const over = [0, 1, 2, 3, 4, 5].filter((k) => mean(set.map((d) => d.p[k])) > mean(D.map((d) => d.p[k])));
  $("r-h2").textContent = over.length === 6 ? "Above the world average in all six pillars" : over.length === 0 ? "Below the world average in all six pillars" : `Above the world average in ${over.map((k) => low(PILLARS[k][0])).join(", ").replace(/, ([^,]*)$/, " and $1")}, below in the rest`;
  $("r-note").textContent = `Simple means of ${set.length} and of 196 governments, from the published pillar scores.`;
  $("r-story").hidden = me.g !== "South and Central Asia";
  const h2 = $("r-pillars"), w2 = wide(h2), sm = w2 < 700, R = sm ? 62 : 48, q = fresh(h2, w2, 6 * R + 10), a0 = sm ? 6 : 260, a1 = w2 - 70, X = (v) => a0 + (v / 100) * (a1 - a0);
  [0, 1, 2, 3, 4, 5].map((k) => [mean(set.map((d) => d.p[k])) - mean(D.map((d) => d.p[k])), k]).sort((p, c) => c[0] - p[0]).map((p) => p[1]).forEach((k, i) => { const y = i * R + (sm ? 42 : 28), a = mean(set.map((d) => d.p[k])), b = mean(D.map((d) => d.p[k])); el(q, "text", { x: 0, y: sm ? y - 18 : y + 5, class: "t" }, PILLARS[k][0]); el(q, "line", { x1: X(b), x2: X(a), y1: y, y2: y, stroke: "currentColor", "stroke-width": 5 }); el(q, "line", { x1: X(b), x2: X(b), y1: y - 14, y2: y + 14, stroke: "currentColor", "stroke-width": 3 }); el(q, "circle", { cx: X(a), cy: y, r: 11, fill: "var(--mine)", stroke: "currentColor", "stroke-width": 2.5 }); el(q, "text", { x: w2, y: sm ? y - 18 : y + 6, "text-anchor": "end", class: "t" }, (a > b ? "+" : "−") + Math.abs(a - b).toFixed(1)); });
}

/* ---------- Compare ---------- */
let trio = ["Uzbekistan", "Kazakhstan", "Viet Nam"];
const SHAPE = [(x, y) => ["circle", { cx: x, cy: y, r: 9 }], (x, y) => ["rect", { x: x - 8, y: y - 8, width: 16, height: 16 }], (x, y) => ["path", { d: `M${x} ${y - 11}l11 19h-22z` }], (x, y) => ["path", { d: `M${x} ${y - 11}l11 11l-11 11l-11 -11z` }]], TONE = ["#141414", "#ffffff", "#8b8b8b", "#d9d9d9"];
function compare() {
  const set = trio.map(by), who = $("m-who");
  $("m-pages").textContent = [...new Set(set.map((d) => +d.page))].sort((a, b) => a - b).join(", ").replace(/, ([^,]*)$/, " and $1");
  who.replaceChildren(...set.map((d, i) => { const l = document.createElement("label"), s = el(null, "svg", { viewBox: "0 0 30 30", width: 26, height: 26 }); const [n, a] = SHAPE[i](15, 15); el(s, n, { ...a, fill: i ? TONE[i] : "var(--mine)", stroke: "currentColor", "stroke-width": 2.5 }); s.style.cssText = "width:26px;margin:0"; const inp = Object.assign(document.createElement("input"), { value: d.n }); inp.setAttribute("list", "names"); inp.setAttribute("aria-label", "Government " + (i + 1)); inp.onchange = () => { if (by(inp.value)) { trio[i] = inp.value; compare(); } }; l.append(s, inp); return l; }));
  const gaps = [0, 1, 2, 3, 4, 5].map((k) => [Math.max(...set.map((d) => d.p[k])) - Math.min(...set.map((d) => d.p[k])), k]).sort((a, b) => b[0] - a[0]);
  $("m-h").textContent = `Most apart in ${low(PILLARS[gaps[0][1]][0])}, closest in ${low(PILLARS[gaps[5][1]][0])}`;
  const host = $("m-rows"), w = wide(host), small = w < 700, H = small ? 104 : 88, s = fresh(host, w, 6 * H + 26), x0 = small ? 14 : 330, x1 = small ? w - 14 : w - 90, x = (v) => x0 + (v / 100) * (x1 - x0);
  gaps.forEach(([g, k], j) => { const y = j * H + (small ? 66 : 42), v = set.map((d) => d.p[k]); el(s, "text", { x: 0, y: small ? y - 40 : y - 2, class: "t" }, PILLARS[k][0]); if (!small) el(s, "text", { x: 0, y: y + 17, class: "s" }, PILLARS[k][1]);
    el(s, "rect", { x: x(Math.min(...v)), y: y - 30, width: Math.max(2, x(Math.max(...v)) - x(Math.min(...v))), height: 60, fill: "var(--empty)" });
    set.forEach((d, i) => { const ly = y + (i - (set.length - 1) / 2) * 20; el(s, "line", { x1: x(0), x2: x(100), y1: ly, y2: ly, stroke: "var(--thin)" }); const [n, a] = SHAPE[i](x(d.p[k]), ly); el(s, n, { ...a, fill: i ? TONE[i] : "var(--mine)", stroke: "currentColor", "stroke-width": 2.5 }); }); el(s, "text", { x: w, y: small ? y - 40 : y + 6, "text-anchor": "end", class: small ? "t" : "h" }, g.toFixed(0) + (small ? " apart" : "")); });
  [0, 50, 100].forEach((v) => el(s, "text", { x: x(v), y: 6 * H + 18, "text-anchor": v ? (v === 100 ? "end" : "middle") : "start", class: "s" }, v)); if (!small) el(s, "text", { x: w, y: 6 * H + 18, "text-anchor": "end", class: "s" }, "gap");
  table($("m-table"), set);
}
function table(host, set) {
  const t = document.createElement("table"), head = t.createTHead().insertRow(), body = t.createTBody(); ["Government", "Rank", "Score", ...PILLARS.map((p) => p[0]), "Rank in 2025"].forEach((h) => { const c = document.createElement("th"); c.scope = "col"; c.textContent = h; head.append(c); });
  set.forEach((d) => { const r = body.insertRow(); [d.n, d.r, d.s.toFixed(2), ...d.p.map((v) => v.toFixed(2)), d.r25 ?? "new"].forEach((v) => (r.insertCell().textContent = v)); }); host.replaceChildren(t);
}

/* ---------- Start ---------- */
$("names").replaceChildren(...[...D].sort((a, b) => a.n.localeCompare(b.n)).map((d) => new Option(d.n)));
$("find").onchange = (e) => { const d = by(e.target.value) ?? D.find((q) => q.n.toLowerCase().startsWith(e.target.value.trim().toLowerCase())); if (d) choose(d); };
$("find").onfocus = (e) => e.target.select();
$("c-pick").onchange = () => slider(true); $("c-slide").oninput = () => slider(false);
function draw() { colour(); if (root.dataset.page === "home") layout(); country(); region(); compare(); }
function route() { root.dataset.page = ["home", "country", "region", "compare", "data"].includes(location.hash.slice(1)) ? location.hash.slice(1) : "home"; if (root.dataset.page === "data") table($("d-table"), D); draw(); scrollTo(0, 0); }
document.querySelectorAll("[data-set]").forEach((b) => (b.onclick = () => setLook(b.dataset.set)));
function setLook(l) { root.dataset.look = l; document.querySelectorAll("[data-set]").forEach((b) => b.setAttribute("aria-pressed", b.dataset.set === l)); draw(); }
const ask = new URLSearchParams(location.search);
if (by(ask.get("c"))) me = by(ask.get("c"));
$("find").value = me.n;
setLook(ask.get("look") === "b" ? "b" : "a"); route();
addEventListener("hashchange", route); addEventListener("scroll", onScroll, { passive: true });
let wait; addEventListener("resize", () => { clearTimeout(wait); wait = setTimeout(draw, 120); });
document.fonts.ready.then(draw);
if (ask.has("hall")) { root.style.scrollBehavior = "auto"; setTimeout(() => { halls[+ask.get("hall") - 1].scrollIntoView(); onScroll(); }, 300); }

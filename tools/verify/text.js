// Every piece of text of a page as the box of its ink, and pairs of them that share ink. Used by halls.js and overlaps.js.
const sl = (ms) => new Promise((r) => setTimeout(r, ms));
const pen = document.createElement("canvas").getContext("2d");
// `seen`: only what is in the window now. `faint`: text paler than this is not counted.
function pieces(d, W, seen, faint = 0.12) {
  const out = [], known = new Map();
  const opacity = (e) => {
    if (!e || e.nodeType !== 1) return 1;
    if (!known.has(e)) {
      const s = W.getComputedStyle(e);
      known.set(e, s.display === "none" || s.visibility === "hidden" || +s.opacity === 0 ? 0 : +s.opacity * opacity(e.parentElement));
    }
    return known.get(e);
  };
  const window_of = (e) => {
    let c = { l: -1e9, t: -1e9, r: 1e9, b: 1e9 };
    for (let x = e; x && x !== d.body && x !== d.documentElement; x = x.parentElement) {
      if (W.getComputedStyle(x).overflow === "visible") continue;
      const q = x.getBoundingClientRect();
      if (q.width) c = { l: Math.max(c.l, q.left), t: Math.max(c.t, q.top), r: Math.min(c.r, q.right), b: Math.min(c.b, q.bottom) };
    }
    return c;
  };
  const add = (el, name, q, font, trim) => {
    if (q.width < 2 || q.height < 2) return;
    pen.font = font;
    const m = pen.measureText(name), k = q.height / (m.fontBoundingBoxAscent + m.fontBoundingBoxDescent);
    const base = q.top + m.fontBoundingBoxAscent * k;
    // The box of a line is taller than its letters.
    const [top, bottom] = trim ? [base - m.actualBoundingBoxAscent * k, base + m.actualBoundingBoxDescent * k] : [q.top, q.bottom];
    const c = window_of(el), r = { l: Math.max(q.left, c.l), r: Math.min(q.right, c.r), t: Math.max(top, c.t), b: Math.min(bottom, c.b) };
    if (r.r - r.l < 2 || r.b - r.t < 2 || (seen && (r.b < 1 || r.t > W.innerHeight - 1))) return;
    out.push({ el, name: name.trim().replace(/\s+/g, " ").slice(0, 34), ...r });
  };
  const walk = d.createTreeWalker(d.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const n = walk.currentNode, e = n.parentElement;
    if (!n.textContent.trim() || /^(SCRIPT|STYLE|OPTION|NOSCRIPT)$/i.test(e.tagName) || e.closest(".sr,.skip") || opacity(e) < faint) continue;
    const s = W.getComputedStyle(e), r = d.createRange(), lines = [];
    r.selectNodeContents(n);
    for (const q of r.getClientRects()) {
      const p = lines.find((l) => Math.abs(l.top - q.top) < 2);
      if (p) Object.assign(p, { left: Math.min(p.left, q.left), right: Math.max(p.right, q.right) }), (p.width = p.right - p.left);
      else lines.push({ left: q.left, right: q.right, top: q.top, bottom: q.bottom, width: q.width, height: q.height });
    }
    const flat = s.writingMode === "horizontal-tb" && !e.namespaceURI.includes("svg");
    for (const q of lines) add(e, n.textContent, q, `${s.fontWeight} ${s.fontSize} ${s.fontFamily}`, flat);
  }
  // What is written in a field, and whether it fits there.
  for (const e of d.querySelectorAll("input:not([type=range])")) {
    const name = e.value || e.placeholder;
    if (!name || opacity(e) < faint) continue;
    const s = W.getComputedStyle(e), q = e.getBoundingClientRect(), font = `${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;
    pen.font = font;
    const m = pen.measureText(name), tall = m.fontBoundingBoxAscent + m.fontBoundingBoxDescent;
    const mid = q.top + (q.height + parseFloat(s.paddingTop) - parseFloat(s.paddingBottom) - parseFloat(s.borderBottomWidth)) / 2;
    add(e, name, { left: q.left, right: Math.min(q.right, q.left + m.width), width: Math.min(m.width, q.width), top: mid - tall / 2, bottom: mid + tall / 2, height: tall }, font, true);
    // The browser keeps a place for the arrow of the list, so it is asked itself whether the name fits.
    if (m.width > q.width + 1 || e.scrollWidth > e.clientWidth + 1) out.push({ el: e, name: `cut: ${name}`, l: q.left, r: q.left, t: mid, b: mid, cut: true });
  }
  return out;
}
// [how deep in pixels, the two names]. A filled box between the two hides one of them, that is as bad.
function clashes(P) {
  const out = [];
  for (let i = 0; i < P.length; i++) for (let j = i + 1; j < P.length; j++) {
    const a = P[i], b = P[j], x = Math.min(a.r, b.r) - Math.max(a.l, b.l), y = Math.min(a.b, b.b) - Math.max(a.t, b.t);
    if (x > 1.5 && y > 1.5) out.push([Math.round(Math.min(x, y)), `${a.name} / ${b.name}`]);
  }
  return out;
}

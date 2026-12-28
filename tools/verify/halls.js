// The first page: text on other text or off the page, in all five halls with every one of the 196 countries, and at every
// step of the way down. Run by run.sh on /data together with text.js; WIDTHS is replaced there.
(async () => {
  const bad = new Map(); let still = 0, way = 0;
  const say = (where, depth, what) => { const k = `${where} ${what}`, o = bad.get(k) ?? { n: 0, m: 0 }; o.n++; o.m = Math.max(o.m, depth); bad.set(k, o); };
  for (const [w, h] of WIDTHS) {
    const f = document.createElement("iframe"); f.width = w; f.height = h; f.style.cssText = "position:fixed;left:0;top:0;border:0"; document.body.append(f);
    await new Promise((r) => { f.onload = r; f.src = "/"; });
    const d = f.contentDocument, W = f.contentWindow, css = d.createElement("style");
    // A phone has no scrollbar. Dots are no text, and without them a view takes ten times less.
    css.textContent = `${w < 1000 ? "::-webkit-scrollbar{display:none}" : ""}*,::before,::after{transition:none!important;animation:none!important}html{scroll-behavior:auto!important}.dot{display:none}`;
    d.head.append(css); await d.fonts.ready;
    for (let i = 0; i < 80 && !d.documentElement.hasAttribute("data-ready"); i++) await sl(50);
    const wide = d.documentElement.clientWidth, field = d.querySelector("#find"), names = [...d.querySelectorAll(".dot")].map((e) => e.title);
    const look = (where, me) => {
      const P = pieces(d, W, true), short = (t) => (me ? t.replaceAll(me, "ME") : t);
      for (const [m, n] of clashes(P)) say(where, m, short(n));
      for (const p of P) if (p.cut || p.l < -1 || p.r > wide + 1) say(where, 0, (p.cut ? "" : "off the page: ") + short(p.name));
      return P;
    };
    // First the page as it comes, all the way down.
    for (let y = 0; y <= d.documentElement.scrollHeight - h; y += h * 0.04) { W.scrollTo(0, y); await sl(35); way++; look(`${w}x${h} on the way`, ""); }
    const halls = [...d.querySelectorAll(".hall")];
    for (const [k, hall] of halls.entries()) {
      hall.scrollIntoView(); await sl(90);
      if (d.querySelector(".museum").dataset.hall !== String(k + 1)) say(`${w}x${h}`, 0, `hall ${k + 1} did not open`);
      for (const [n, name] of names.entries()) {
        field.value = name; field.dispatchEvent(new W.Event("change", { bubbles: true })); if (n % 40 === 0) await sl(0);
        still++;
        // Standing still, all of the hall must be in the window.
        for (const p of look(`${w}x${h} hall ${k + 1}`, name)) if (p.b > h + 1) say(`${w}x${h} hall ${k + 1}`, Math.round(p.b - h), `below the window: ${p.name}`);
      }
    }
    f.remove();
  }
  const list = [...bad].sort((a, b) => b[1].n - a[1].n).map(([k, o]) => `${k} (${o.n} times, ${o.m}px)`);
  return `${still} views of the halls and ${way} on the way down, BAD ${list.length} ${list.slice(0, 40).join(" | ")}`;
})()

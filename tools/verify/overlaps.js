// Text that lies on other text, is cut in its field or leaves the page: all rooms of countries and regions, the story, the
// comparison, the table and the weights. Run by run.sh on /data together with text.js; WIDTHS is replaced there.
(async () => {
  const links = async (p, q) => [...new DOMParser().parseFromString(await (await fetch(p)).text(), "text/html").querySelectorAll(q)].map((a) => a.getAttribute("href"));
  const long = "saint-vincent-and-the-grenadines";
  const pages = [...new Set([...await links("/regions", ".band a"), "/regions", "/story/central-asia", "/data", "/404", "/compare", "/weights", `/weights?c=${long}&w=60-25-15`,
    `/compare?c=${long},bosnia-and-herzegovina,united-arab-emirates,central-african-republic`, ...await links("/data", 'th a[href^="/country/"]')])];
  const bad = []; let seen = 0;
  const one = async (f, u) => {
    await new Promise((r) => { f.onload = r; f.src = u; });
    const d = f.contentDocument, W = f.contentWindow, css = d.createElement("style"), wide = () => d.documentElement.clientWidth;
    css.textContent = `${f.width < 1000 ? "::-webkit-scrollbar{display:none}" : ""}*,::before,::after{transition:none!important}`; // a phone has no scrollbar
    d.head.append(css); await d.fonts.ready;
    if (/^.(compare|weights)/.test(u)) {
      for (let i = 0; i < 60 && !d.documentElement.hasAttribute("data-ready"); i++) await sl(50);
      await sl(150); // the names of the address are written a moment later
    }
    const say = (t) => bad.push(`${f.width} ${u} ${t}`);
    if (d.documentElement.scrollWidth > wide()) say(`wider than the window by ${d.documentElement.scrollWidth - wide()}`);
    // Tables scroll in their own window.
    const P = pieces(d, W, false).filter((p) => !p.el.closest(".scroll"));
    for (const [m, n] of clashes(P)) say(`${n} (${m}px)`);
    for (const p of P) if (p.cut || p.l < -1 || p.r > wide() + 1) say((p.cut ? "" : "off the page: ") + p.name);
    seen++;
  };
  for (const w of [WIDTHS]) await Promise.all([0, 1, 2, 3].map(async (k) => {
    const f = document.createElement("iframe"); f.width = w; f.height = 900; f.style.cssText = "position:fixed;left:0;top:0;border:0"; document.body.append(f);
    for (let i = k; i < pages.length; i += 4) await one(f, pages[i]);
    f.remove();
  }));
  return `${seen} pages, BAD ${bad.length} ${[...new Set(bad)].slice(0, 40).join(" | ")}`;
})()

const sl = (ms) => new Promise((r) => setTimeout(r, ms));
const one = (q) => document.querySelector(q);
const every = (q) => [...document.querySelectorAll(q)];
const set = (e, v) => {
  e.value = v;
  e.dispatchEvent(new Event("input", { bubbles: true }));
  e.dispatchEvent(new Event("change", { bubbles: true }));
};
const txt = (e) => (e ? e.textContent.replace(/\s+/g, " ").trim() : "");
const rows = (q) => every(q + " tbody tr").map((r) => [...r.children].map(txt));
const mode = (i) => every(".modes button")[i].click();
const pick = (sel, name) => {
  const o = [...sel.options].find((o) => txt(o) === name || txt(o).replace(/, \d+(st|nd|rd|th)$/, "") === name);
  if (!o) throw Error("no " + name);
  set(sel, o.value);
};
const go = (q) => {
  history.pushState(null, "", location.pathname + q);
  dispatchEvent(new PopStateEvent("popstate"));
};
const rank = () => parseInt(one(".rank").textContent);

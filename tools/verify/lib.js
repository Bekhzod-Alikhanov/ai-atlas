const sl = (ms) => new Promise((r) => setTimeout(r, ms));
const one = (q) => document.querySelector(q);
const every = (q) => [...document.querySelectorAll(q)];
const set = (e, v) => {
  e.value = v;
  e.dispatchEvent(new Event("input", { bubbles: true }));
  e.dispatchEvent(new Event("change", { bubbles: true }));
};
const txt = (e) => (e ? e.textContent.replace(/\s+/g, " ").trim() : "");

const sl = (ms) => new Promise((r) => setTimeout(r, ms));
// Until rows and dots have stopped moving, two seconds at most: a fixed wait is too short now and then.
const rest = async () => { for (let i = 0; i < 40 && document.getAnimations().some((a) => a.playState === "running" || a.pending); i++) await sl(50); };
const one = (q) => document.querySelector(q);
const every = (q) => [...document.querySelectorAll(q)];
const set = (e, v) => {
  e.value = v;
  e.dispatchEvent(new Event("input", { bubbles: true }));
  e.dispatchEvent(new Event("change", { bubbles: true }));
};
const txt = (e) => (e ? e.textContent.replace(/\s+/g, " ").trim() : "");

# The page of weights after clicks and moves, its map point by point, the leaders, and where old links lead.
import json, os
from atlas import *
D = json.load(open(sys.argv[1] + "/mixer.new.json", encoding="utf-8")); Q = {n: M.Q[M.N.index(n)] for n in N}
place = lambda n, w: rank[n] if near(w, (.30, .55, .15), 5e-4) else 1 + sum(float(Q[m] @ w) > float(Q[n] @ w) + 1e-9 for m in N if m != n)
MIX = {"As published in 2026": (.30, .55, .15), "As in 2025": (.40, .50, .10), "All three equal": (1 / 3,) * 3, "Only policy and governance": (1, 0, 0), "Only technology": (0, 1, 0), "Only resilience": (0, 0, 1)}
xy = lambda w: (500 * w[0] + 60 * w[1] + 940 * w[2], 812 * w[0] + 50 * w[1] + 50 * w[2])
back = lambda p: (lambda s_: (s_, 1 - s_ - (p[0] - 60 - s_ * 440) / 880, (p[0] - 60 - s_ * 440) / 880))((p[1] - 50) / 762)
for c in D["out"]:
    n, at = c["name"], c["step"]; w = back(c["you"]); w = tuple(max(0., x) for x in w); r = place(n, M.np.array(w)); lo, hi = span[n]
    want(at, "sentence", bare(c["big"]) == f"{n} is {nth(rank[n])} with the published weights. With other weights it could stand anywhere from {nth(lo)} to {nth(hi)}.", c["big"])
    ask = near(w, MIX["As published in 2026"], 5e-4)
    want(at, "result", c["h2"] == (f"{n}: {nth(rank[n])} with the published weights" if ask else f"{n}: still {nth(r)}" if r == rank[n] else f"{n}: {nth(r)} instead of {nth(rank[n])}"), (c["h2"], r, w))
    p = [int(x[:-1]) for x in c["share"]]; want(at, "percent", sum(p) == 100 and all(abs(a - 100 * b) <= 1.01 for a, b in zip(p, w)) and p == c["slide"], (p, w, c["slide"]))
    for name, own, on in c["ready"]: want(at, name, own == nth(place(n, M.np.array(MIX[name]))) and (on == "true") == near(w, MIX[name], 6e-4), (own, on))
    line = sorted(N, key=lambda m: rank[m] if ask else -float(Q[m] @ M.np.array(w))); i = line.index(n); top = min(max(i - 5, 0), 185); rows = c["rows"]
    want(at, "ladder", [x[0] for x in rows] == list(range(11)) and [x[2] for x in rows] == line[top:top + 11] and [x[2] for x in rows if x[4]] == [n], ([x[2] for x in rows], line[top:top + 11]))
    for _, own, m, arrow, _ in rows:
        q = place(m, M.np.array(w)); d = rank[m] - q; want(at, m, own == nth(q) and arrow == ("" if not d else f"↑{d}" if d > 0 else f"↓{-d}"), (own, arrow, q))
    want(at, "marks", near(c["flag"], xy(MIX["As published in 2026"]), .01) and near(c["split"], xy(MIX["As in 2025"]), .01)); want(at, "paint", c["paint"] == str(G.index(region[n])), c["paint"])
    q = dict(x.split("=") for x in c["search"].lstrip("?").split("&") if "=" in x); want(at, "address", q.get("c", "united-states") == slug(n) and (ask and "w" not in q or not ask and all(abs(float(a) - 100 * b) <= .0501 for a, b in zip(q["w"].split("-"), w))), c["search"])
AT, RAMP = (1, 20, 60, 120, 196), ((1.05, 1.04, 1.01), (.7, .685, .65), (.355, .345, .325), (.145, .14, .132), (.048, .046, .043))
def tone(r):
    i = next((k for k in range(1, 4) if r < AT[k]), 4); t = min(max((r - AT[i - 1]) / (AT[i] - AT[i - 1]), 0), 1); e = lambda x: 12.92 * x if x <= .0031308 else 1.055 * x ** (1 / 2.4) - .055
    return "#" + "".join(f"{round(255 * e(min(max((a + (b - a) * t) * .91, 0), 1))):02x}" for a, b in zip(RAMP[i - 1], RAMP[i]))
for n, dots in D["maps"]:
    miss = 0
    for w, fill in dots:
        w = M.np.array(w); r = 1 + sum(float(Q[m] @ w) > float(Q[n] @ w) for m in N if m != n); near_edge = min(w) < .002 or min(abs(float((Q[m] - Q[n]) @ w)) for m in N if m != n) < .01; ok = tone(r) in fill or near_edge
        miss += near_edge; want(n, "colour of the map", ok, (list(w), fill, tone(r), r))
    want(n, "points off the edges", miss < 45, miss)
g = 1500; a, b = M.np.meshgrid(M.np.arange(g) + 1 / 3, M.np.arange(g) + 1 / 3); w = M.np.column_stack([a.ravel() / g, b.ravel() / g]); w = M.np.column_stack([w, 1 - w.sum(1)]); w = w[w[:, 2] > 0]
lead = M.np.concatenate([(M.Q @ w[k:k + 100000].T).argmax(0) for k in range(0, len(w), 100000)]); u, k = M.np.unique(lead, return_counts=True); lead = sorted(((v_ / len(w), M.N[j]) for j, v_ in zip(u, k)), reverse=True)
want("first", "names", [x[0] for x in D["first"]] == [m for _, m in lead] and D["title"] == f"{['No', 'One', 'Two', 'Three', 'Four'][len(lead)]} governments could ever be first", D["first"])
for (m, t), (part, _) in zip(D["first"], lead): got = re.search(r"First on (\d+)% of the triangle\. Published rank: (\w+)\.", t); want("first", m, got and abs(int(got[1]) - 100 * part) <= .6 and got[2] == nth(rank[m]), (t, part))
moved = {l[0]: l for l in json.load(open(os.path.dirname(os.path.abspath(sys.argv[0])) + "/old-links.json", encoding="utf-8"))}; got = json.load(open(sys.argv[1] + "/moved.new.json", encoding="utf-8")); want("links", "all", len(got) == len(moved))
for u_, last, h1, res in got: want("link", u_, last == moved[u_][1] and h1.startswith(moved[u_][2]), (last, h1))
kept = {g_[0]: g_[3] for g_ in got}; want("link", "the scale is set", kept["/?c=uzbekistan&m=reforms&r=2:60"] == "AI infrastructure from 39.8 to 60.0: 38th instead of 52nd.", kept["/?c=uzbekistan&m=reforms&r=2:60"]); want("link", "the mix is set", kept["/?c=uzbekistan&w=65-27.5-7.5"].startswith(f"Uzbekistan: {nth(place('Uzbekistan', M.np.array((.65, .275, .075))))} "), kept["/?c=uzbekistan&w=65-27.5-7.5"])
done("weights, the map and old links")

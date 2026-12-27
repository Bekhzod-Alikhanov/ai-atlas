# The first page: where every dot really stands on the screen, and every number in its words, against the tables.
import csv, json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(sys.argv[0]))); sys.stdout.reconfigure(encoding="utf-8")
import map as M
d = json.load(open(sys.argv[1] + "/world.new.json", encoding="utf-8"))
read = lambda f: list(csv.DictReader(open("data/processed/" + f, encoding="utf-8"), delimiter=";"))
now = {r["name"]: r for r in read("gairi-2026.csv")}; region = {r["name"]: r["region"] for r in read("regions.csv")}
old = {"Naoero" if r["name"] == "Nauru" else r["name"]: r for r in read("gairi-2025.csv")}
P, W26 = M.P, list(M.W); s = lambda r: sum(float(r[p]) * w for p, w in zip(P, W26)); mean = lambda v: sum(v) / len(v)
bad, n = [], 0
def near(what, got, want, by):
    global n; n += 1
    if abs(got - want) > by: bad.append((what, round(got, 3), round(want, 3)))
total = {k: s(r) for k, r in now.items()}
means = {g: mean([total[k] for k in now if region[k] == g]) for g in set(region.values())}; order = sorted(means, key=lambda g: -means[g])
assert sorted(d["names"]) == sorted(now), "196 dots with the names of the table"
for h, hall in enumerate(d["halls"]):
    assert hall["hall"] == str(h + 1), "the hall turned"
    x0, y0, w, t = hall["frame"]
    for name, (x, y), shown in zip(d["names"], hall["at"], hall["shown"]):
        r = now[name]; rank = int(r["rank"]); X = (x - x0) / w
        if h == 0: near((1, name), X * 100, total[name], 0.03)
        if h == 1: near((2, name), X * 100, total[name], 0.03); near((2, name, "wall"), int((y - y0) // t), order.index(region[name]), 0)
        if h == 2: near((3, name), X * 100, float(r["governance"]), 0.03)
        if h == 3:
            if name in old: near((4, name), X * 195 + 1, int(old[name]["rank"]), 0.1); near((4, name, "2026"), (y - y0) / t * 195 + 1, rank, 0.1)
            near((4, name, "shown"), shown, name in old, 0)
        if h == 4: near((5, name), X * 195 + 1, rank, 0.1); near((5, name, "down"), (y - y0) / t * 195 + 1, rank, 0.1)
for (name, m), g in zip(d["walls"], order): n += 1; bad += [] if name == g and int(m) == round(means[g]) else [("wall", name, m, means[g])]
world = {p: mean([float(r[p]) for r in now.values()]) for p in P}
label = {"Policy capacity": P[0], "AI infrastructure": P[1], "Governance": P[2], "Public sector adoption": P[3], "Development & diffusion": P[4], "Resilience": P[5]}
rows = [label[r[0]] for r in d["rows"]]; assert rows == sorted(P, key=lambda p: -world[p]), "rows from the best to the worst"
for name, m, path in d["rows"]:
    near(("average", name), float(m), world[label[name]], 0.0501)
    if path:
        got = sorted(float(v) for v in re.findall(r"M(-?[\d.]+) ", path)); want = sorted(float(r[label[name]]) for r in now.values())
        assert len(got) == 196
        for a, b in zip(got, want): near(("row", name), a, b, 0.0501)
rng = {name: M.extremes(i) for i, name in enumerate(M.N)}
for k in range(3): 
    w = [0, 0, 0]; w[k] = 1
    for i, name in enumerate(M.N):
        alone = 1 + int((M.Q[:, k] > M.Q[i, k] + 1e-9).sum()); rng[name] = (min(rng[name][0], alone), rng[name][1])
drawn = {int(a): (int(b) + 1, int(c)) for p in d["bars"] for a, b, c in re.findall(r"M(\d+) (\d+)V(\d+)", p)}
for name in now:
    n += 2
    if drawn[int(now[name]["rank"])] != rng[name]: bad.append(("bar", name, drawn[int(now[name]["rank"])], rng[name]))
for m in d["marks"]:
    n += 2
    if a := re.fullmatch(r"(.+), (\d+)\w\w", m): ok = int(now[a[1]]["rank"]) == int(a[2])
    elif a := re.fullmatch(r"(.+) (\d+) \u2192 (\d+)", m): ok = (int(old[a[1]]["rank"]), int(now[a[1]]["rank"])) == (int(a[2]), int(a[3]))
    elif a := re.fullmatch(r"(.+) (\d+)\u2013(\d+)", m): ok = rng[a[1]] == (int(a[2]), int(a[3]))
    else: ok = False
    if not ok: bad.append(("mark", m))
v = sorted(total.values()); median = (v[97] + v[98]) / 2; b = [k for k in now if k in old]
s25 = {k: s(r) for k, r in old.items()}; again = {k: 1 + sum(z > s25[k] + 1e-9 for z in s25.values()) for k in s25}
moved = sum(abs(int(old[k]["rank"]) - int(now[k]["rank"])) >= 10 for k in b); rules = sum(abs(int(old[k]["rank"]) - again[k]) >= 10 for k in b)
width = sorted(hi - lo for lo, hi in rng.values())[98]; zero = sum(float(r["policy_capacity"]) == 0 for r in now.values())
spread = max(means, key=lambda g: max(total[k] for k in now if region[k] == g) - min(total[k] for k in now if region[k] == g)); of = sorted((k for k in now if region[k] == spread), key=lambda k: -total[k])
says = [
    (0, f"196 governments, scored from 0 to 100. The United States leads with {total['United States']:.1f}. Half of them score {median:.0f} or less."),
    (1, f"{order[0]} averages {means[order[0]]:.0f}, the {order[-1]} {means[order[-1]]:.0f}"),
    (1, f"{spread} runs from {of[0]} at {total[of[0]]:.0f} to {of[-1]} at {total[of[-1]]:.0f}."),
    (2, f"{world['governance']:.1f} for governance, {world['ai_infrastructure']:.1f} for AI infrastructure. {zero} governments score zero on policy capacity."),
    (3, f"{moved} governments moved ten places or more in one year"), (3, f"The new weights alone move {rules} governments that far."),
    (4, f"a range of {width} places"), (4, f"France barely moves: {rng['France'][0]}st to {rng['France'][1]}th."), (4, f"The United Arab Emirates runs from {rng['United Arab Emirates'][0]}th to {rng['United Arab Emirates'][1]}th."),
]
for h, text in says:
    n += len(re.findall(r"\d[\d.]*", text))
    if text not in d["texts"][h]: bad.append(("words", h + 1, text, d["texts"][h][:260]))
for x in bad[:10]: print("BAD", x)
print(n, "numbers, BAD", len(bad))

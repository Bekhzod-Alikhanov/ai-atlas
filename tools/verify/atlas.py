# What the checks of the new pages share. Read from the tables, counted here; no code of the project is used.
import csv, html, io, os, re, sys, unicodedata, urllib.parse
sys.path.insert(0, os.path.dirname(os.path.abspath(sys.argv[0]))); sys.stdout.reconfigure(encoding="utf-8")
import map as M
read = lambda f: list(csv.DictReader(open("data/processed/" + f, encoding="utf-8"), delimiter=";"))
T = read("gairi-2026.csv"); N = [r["name"] for r in T]; P, W = M.P, list(M.W)
v = {r["name"]: [float(r[p]) for p in P] for r in T}; rank = {r["name"]: int(r["rank"]) for r in T}; page = {r["name"]: r["pdf_page"] for r in T}
region = {r["name"]: r["region"] for r in read("regions.csv")}; chapter = {r["region"]: r for r in read("region-chapters.csv")}
old = {"Naoero" if r["name"] == "Nauru" else r["name"]: r for r in read("gairi-2025.csv")}
mean = lambda a: sum(a) / len(a); s = lambda x, w=W: sum(a * b for a, b in zip(x, w)); total = {n: s(x) for n, x in v.items()}
G = sorted(set(region.values()), key=lambda g: -mean([total[n] for n in N if region[n] == g])); of = {g: [n for n in N if region[n] == g] for g in G}
world = [mean([x[k] for x in v.values()]) for k in range(6)]; everybody = mean(list(total.values()))
LABEL = ["Policy capacity", "AI infrastructure", "Governance", "Public sector adoption", "Development & diffusion", "Resilience"]
low = lambda t: t if t.startswith("AI") else t[0].lower() + t[1:]
nth = lambda n: f"{n}{'th' if 10 < n % 100 < 14 else {1: 'st', 2: 'nd', 3: 'rd'}.get(n % 10, 'th')}"
slug = lambda n: re.sub("-+", "-", "".join(c if c.isalnum() else "-" for c in unicodedata.normalize("NFD", n.lower()) if not unicodedata.combining(c))).strip("-")
half = lambda x, d=1: {f"{x - 1e-7:.{d}f}", f"{x + 1e-7:.{d}f}"}
text = lambda h: re.sub(r"\s+", " ", html.unescape(re.sub(r"<!--.*?-->|<!>|<[^>]+>", "", h))).strip()
bare = lambda t: re.sub(r"\b[Tt]he (?=[A-Z])", "", t)
listed = lambda a: a[0] if len(a) == 1 else ", ".join(a[:-1]) + " and " + a[-1]
pillar_rank = lambda n, k: 1 + sum(y[k] > v[n][k] for y in v.values())
span = {}
for i, n in enumerate(M.N):
    lo, hi = M.extremes(i); span[n] = (min([lo] + [1 + int((M.Q[:, k] > M.Q[i, k] + 1e-9).sum()) for k in range(3)]), hi)
bad, count = [], [0]
def want(where, what, ok, got=None):
    count[0] += 1
    if not ok: bad.append((where, what, got))
def near(a, b, d=.0051): return len(a) == len(b) and all(abs(float(x) - y) <= d for x, y in zip(a, b))
def rows_of(file):
    """Rows of a CSV with the mark that Excel needs."""
    assert file.startswith("\ufeff"), "no mark at the beginning"
    return list(csv.DictReader(io.StringIO(file[1:])))
def linked(h): return urllib.parse.unquote(html.unescape(re.search(r'href="data:text/csv;charset=utf-8,([^"]+)"', h)[1]))
def row_ok(r, n):
    return (r["government"] == n and r["region"] == region[n] and int(r["rank_2026"]) == rank[n] and r["rank_2025"] == (old[n]["rank"] if n in old else "") and r["score_2026_calculated"] in half(total[n], 2)
            and [float(r[slug(l).replace("-", "_")]) for l in LABEL] == v[n] and (int(r["best_rank_any_weights_calculated"]), int(r["worst_rank_any_weights_calculated"])) == span[n] and r["pdf_page"] == page[n] and "Oxford Insights" in r["source"] and r["licence"] == "CC BY-SA 4.0")
def cells_ok(c, n):
    return c[0] == n and c[1] == str(rank[n]) and c[2] == (old[n]["rank"] if n in old else "new") and c[3] in half(total[n], 2) and c[4:10] == [f"{x:.2f}" for x in v[n]] and c[10:12] == [str(q) for q in span[n]] and c[12] == region[n] and c[13] == page[n]
def done(what):
    for b in bad[:12]: print("BAD", str(b)[:420])
    print(count[0], "checks of", what + ", BAD", len(bad))

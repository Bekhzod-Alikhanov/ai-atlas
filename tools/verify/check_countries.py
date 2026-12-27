# All 196 rooms, read from the finished pages, and the ladder, read from the live page. No code of the project is used.
import csv, glob, html, io, json, math, os, re, sys, unicodedata, urllib.parse
sys.path.insert(0, os.path.dirname(os.path.abspath(sys.argv[0]))); sys.stdout.reconfigure(encoding="utf-8")
import map as M
read = lambda f: list(csv.DictReader(open("data/processed/" + f, encoding="utf-8"), delimiter=";"))
T = read("gairi-2026.csv"); N = [r["name"] for r in T]; P, W = M.P, list(M.W)
v = {r["name"]: [float(r[p]) for p in P] for r in T}; rank = {r["name"]: int(r["rank"]) for r in T}; page = {r["name"]: r["pdf_page"] for r in T}
region = {r["name"]: r["region"] for r in read("regions.csv")}
old = {"Naoero" if r["name"] == "Nauru" else r["name"]: r for r in read("gairi-2025.csv")}
said = {l.split("\t")[0]: [int(p) for p in l.rstrip("\n").split("\t")[1].split(",") if p] for l in open("data/processed/mentions-2026.tsv", encoding="utf-8").readlines()[1:]}
s = lambda x: sum(a * b for a, b in zip(x, W)); total = {n: s(x) for n, x in v.items()}; mean = lambda a: sum(a) / len(a)
s25 = {n: s([float(r[p]) for p in P]) for n, r in old.items()}; again = {n: 1 + sum(z > x + 1e-9 for z in s25.values()) for n, x in s25.items()}
bare = lambda t: re.sub(r"\bthe (?=[A-Z])", "", t)  # articles before names are checked by a unit test
LABEL = ["Policy capacity", "AI infrastructure", "Governance", "Public sector adoption", "Development & diffusion", "Resilience"]; low = lambda t: t if t.startswith("AI") else t[0].lower() + t[1:]
nth = lambda n: f"{n}{'th' if 10 < n % 100 < 14 else {1: 'st', 2: 'nd', 3: 'rd'}.get(n % 10, 'th')}"
slug = lambda n: re.sub("-+", "-", "".join(c if c.isalnum() else "-" for c in unicodedata.normalize("NFD", n.lower()) if not unicodedata.combining(c))).strip("-")
half = lambda x, d=1: {f"{x - 1e-7:.{d}f}", f"{x + 1e-7:.{d}f}"}
text = lambda h: re.sub(r"\s+", " ", html.unescape(re.sub(r"<!--.*?-->|<[^>]+>", "", h))).strip()
rng = {}
for i, n in enumerate(M.N):
    lo, hi = M.extremes(i); rng[n] = (min([lo] + [1 + int((M.Q[:, k] > M.Q[i, k] + 1e-9).sum()) for k in range(3)]), hi)
def spans(p):
    out, i = [], 0
    while i < len(p):
        j = i
        while j + 1 < len(p) and p[j + 1] == p[j] + 1: j += 1
        out += [f"{p[i]}\u2013{p[j]}"] if j - i >= 2 else [str(x) for x in p[i:j + 1]]; i = j + 1
    return ", ".join(out)
WORD = ["none", "one", "two", "three", "four", "five", "six"]; places = lambda n: "1 place" if n == 1 else f"{n} places"
bad, count = [], 0
def want(n, what, ok, got=None):
    global count; count += 1
    if not ok: bad.append((n, what, got))
files = {os.path.basename(f)[:-5] for f in glob.glob(sys.argv[1] + "/*.html")}
want("all", "files", files == {slug(n) for n in N} and len(files) == 196, len(files))
for n in N:
    raw = open(f"{sys.argv[1]}/{slug(n)}.html", encoding="utf-8").read(); body = raw[raw.index('<main id="main"'):]
    part = lambda i: body[body.index(f'<section id="{i}"'):body.index("</section>", body.index(f'<section id="{i}"'))]
    x, mates = v[n], [m for m in N if region[m] == region[n]]; pr = [1 + sum(y[k] > x[k] for y in v.values()) for k in range(6)]; near = [mean([v[m][k] for m in mates]) for k in range(6)]; world = [mean([y[k] for y in v.values()]) for k in range(6)]
    head = text(body[:body.index("<section")]); place = 1 + sum(rank[m] < rank[n] for m in mates)
    want(n, "name", text(re.search(r"<h1[^>]*>(.*?)</h1>", body)[1]) == n and region[n] in head)
    want(n, "first line", any(f"{nth(rank[n])} of 196 governments, {nth(place)} of {len(mates)} in the region. Score {t} out of 100." in head for t in half(total[n])), head[:200])
    m = re.search(r"Strongest: (.+?), (\w+) in the world\. Weakest: (.+?), (\w+)\.", head); by = {low(l): k for k, l in enumerate(LABEL)}
    want(n, "strongest", pr[by[m[1]]] == min(pr) and m[2] == nth(min(pr))); want(n, "weakest", pr[by[m[3]]] == max(pr) and m[4] == nth(max(pr)), m[0])
    want(n, "colour", re.search(r'data-region="(\d)"', raw)[1] == str(sorted(set(region.values()), key=lambda g: -mean([total[q] for q in N if region[q] == g])).index(region[n])))
    a = part("pillars"); above = sum(x[k] > near[k] for k in range(6)); t = text(a)
    want(n, "against the region", {6: "Above the average of its region in all six pillars", 0: "Below the average of its region in all six pillars"}.get(above, f"Above the average of its region in {WORD[above]} of six pillars") in t, t[:90])
    want(n, "page", f"PDF page {page[n]}." in t)
    rows = a.split("<li")[1:]; want(n, "six rows", len(rows) == 6); seen = []
    for r in rows:
        k = next(k for k, l in enumerate(LABEL) if f"<b>{html.escape(l)}</b>" in r); seen.append(pr[k]); own = [float(q) for q in re.findall(r"--at:([\d.]+)%", r)]
        want(n, LABEL[k] + " places", abs(own[0] - world[k]) < .0051 and abs(own[1] - near[k]) < .0051 and abs(own[2] - x[k]) < .0051, own)
        want(n, LABEL[k] + " rank", f"<strong>{nth(pr[k])}" in r.replace("<!>", "") and any(f"{q} points" in text(r) for q in half(x[k])), text(r)[-80:])
        ticks = sorted(float(q) for q in re.findall(r"M([\d.]+) 0v1", r)); want(n, LABEL[k] + " ticks", len(ticks) == 196 and all(abs(p - q) < 1e-6 for p, q in zip(ticks, sorted(y[k] for y in v.values()))))
        want(n, LABEL[k] + " spoken", any(f"region {p}, of the world {q}." in text(r) for p in half(near[k]) for q in half(world[k])))
    want(n, "order of rows", seen == sorted(seen), seen)
    a = part("points"); lost = [w * (100 - q) for w, q in zip(W, x)]; top = lost.index(max(lost)); t = text(a)
    want(n, "missing points", any(f"{p} of the {q} missing points are in {low(LABEL[top])}" in t for p in half(lost[top], 0) for q in half(sum(lost), 0)), t[:90])
    for k, r in enumerate(a.split("<li")[1:]):
        want(n, "vessel", f"--weight:{W[k] * 100:.0f};" in r and any(f"--fill:{q}%" in r for q in half(x[k], 2)) and any(f"\u2212{q}" in r for q in half(lost[k])) and html.escape(LABEL[k]) in r, text(r))
    a = part("year"); t = text(a)
    if n in old:
        was, mid, now = int(old[n]["rank"]), again[n], rank[n]
        title = "The same rank as a year ago" if was == now else f"{'Up' if was > now else 'Down'} {places(abs(was - now))} in a year"
        one = "The new weights alone would not have moved it." if was == mid else f"The new weights alone would have {'cost' if mid > was else 'given'} it {places(abs(mid - was))}."
        two = "The new scores moved it no further." if mid == now else f"New scores {'brought' if mid > now else 'cost'} {places(abs(mid - now))}."
        want(n, "year", title in t and f"{one} {two}" in t, t[:200]); want(n, "steps", re.findall(r"<b>(\w+)</b>", a) == [nth(was), nth(mid), nth(now)])
        y = [float(q) for q in re.findall(r"--y:([\d.]+)%", a)]; d = max(was, mid, now) - min(was, mid, now); want(n, "no line between years", re.findall(r"[ML]([\d.]+) ([\d.]+)", re.search(r'<path d="([^"]+)"', a)[1]) == [("8", f"{y[0]:.1f}"), ("50", f"{y[1]:.1f}")]); want(n, "height", len(y) == 3 and all(abs(p - (100 * (q - min(was, mid, now)) / d if d else 0)) < .051 for p, q in zip(y, (was, mid, now))), y)
    else: want(n, "year", "New in the edition of 2026" in t)
    a = part("weights"); lo, hi = rng[n]; t = text(a); q = [float(z) for z in re.search(r"--lo:([\d.]+)%;--hi:([\d.]+)%;--at:([\d.]+)%", a).groups()]
    want(n, "range", f"from {nth(lo)} to {nth(hi)}" in t or lo == hi and f"{nth(lo)} under any" in t, t[:90]); want(n, "bar", all(abs(p - (z - 1) / 1.95) < .0051 for p, z in zip(q, (lo, hi, rank[n]))), q)
    a = part("similar"); far = lambda m: sum(w * (p - q) ** 2 for w, p, q in zip(W, v[m], x)); close = sorted((m for m in N if m != n), key=far)[:4]
    cards = a.split("<li")[1:]; want(n, "similar", [text(re.search(r"<a [^>]*>(.*?)</a>", c)[1]) for c in cards] == close, text(a)[:200])
    for c, m in zip(cards, close):
        g = sorted(((v[m][k] - x[k], k) for k in range(6)), reverse=True); t = text(c); want(n, "card", f'/country/{slug(m)}"' in c and any(f"{nth(rank[m])}, score {q}" in t for q in half(total[m])), t)
        up, down = g[0], g[-1]; words = [w for d, w, ok in ((up, "igher", up[0] >= .05), (down, "ower", down[0] <= -.05)) if ok for w in [[f"{w} on {low(LABEL[d[1]])} by {q}" for q in half(abs(d[0]))]]]
        want(n, "difference", all(any(q in t for q in w) for w in words), t)
    a = part("sources"); t = text(a); p = said[n]
    want(n, "pages of the report", (f"on PDF page{'s' if len(p) > 1 else ''} {spans(p)}." in t) if p else ("does not name" in t and f"PDF page {page[n]}." in t), t[:260]); want(n, "citation", f"p. {page[n]} of the PDF" in t and f"/country/{slug(n)}." in t)
    file = urllib.parse.unquote(html.unescape(re.search(r'href="data:text/csv;charset=utf-8,([^"]+)"', a)[1])); row = list(csv.DictReader(io.StringIO(file.removeprefix("\ufeff"))))
    want(n, "file", len(row) == 1 and row[0]["government"] == n and row[0]["region"] == region[n] and int(row[0]["rank_2026"]) == rank[n] and row[0]["rank_2025"] == (old[n]["rank"] if n in old else "") and row[0]["score_2026_calculated"] in half(total[n], 2)
         and [float(row[0][slug(l).replace("-", "_")]) for l in LABEL] == x and (int(row[0]["best_rank_any_weights_calculated"]), int(row[0]["worst_rank_any_weights_calculated"])) == rng[n] and row[0]["pdf_page"] == page[n], row)
    doors = re.findall(r'href="/country/([\w-]+)"', raw[raw.index('class="doors"'):raw.index("</nav>", raw.index('class="doors"'))]); i = N.index(n)
    want(n, "doors", doors == [slug(N[j]) for j in (i - 1, i + 1) if 0 <= j < 196], doors)
for f in sorted(glob.glob(sys.argv[2] + "/ladder-*.new.json")):
    for c in json.load(open(f, encoding="utf-8")):
        n, k, to = c["name"], c["k"], float(c["to"]); x = v[n][:]; x[k] = max(x[k], to); now = s(x); none = x == v[n]; r = rank[n] if none else 1 + sum(total[m] > now + 1e-9 for m in N if m != n)
        want(n, "result", any(c["result"].startswith(f"{LABEL[k]} from {p} to {q}: ") for p in half(v[n][k]) for q in half(x[k])) and (f"it stays {nth(r)}." in c["result"] if r == rank[n] else f"{nth(r)} instead of {nth(rank[n])}." in c["result"]), c["result"])
        gone = sorted((m for m in N if m != n and total[n] < total[m] <= now), key=lambda m: total[m]); t = c["passed"]
        want(n, "passed", bare(t) == bare("Nobody is passed." if not gone else f"It passes {gone[0]}." if len(gone) == 1 else f"It passes {', '.join(gone[:-1])} and {gone[-1]}." if len(gone) <= 9 else f"It passes {', '.join(gone[:5])} and {len(gone) - 5} more, the last one is {gone[-1]}."), t)
        line = sorted((m for m in N if m != n), key=lambda m: -total[m]); ahead = sum(total[m] > now + 1e-9 for m in line); names = [m for _, m, _, _ in c["seen"]]; own = min(ahead, 4)
        should = line[ahead - own:ahead] + [f"{nth(r)} {n}"] + line[ahead:ahead + 9 - own]; want(n, "rungs", names == should[:len(names)] and len(names) >= min(10, len(should)) - 0 and [q[0] for q in c["seen"]] == list(range(len(names))), (names, should))
        for _, m, q, _ in c["seen"]: want(n, "score on the ladder", q in half(now if m not in total else total[m]), (m, q))
for b in bad[:12]: print("BAD", str(b)[:420])
print(count, "checks of 196 pages, BAD", len(bad))

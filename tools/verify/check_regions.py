# The nine rooms of regions, the page with all of them, the story of Central Asia and the big table, read from the finished pages.
from atlas import *
site = sys.argv[1]; opened = lambda f: open(f"{site}/{f}", encoding="utf-8").read()
lanes = lambda h: [(text(re.search(r"<(a|span)[ >].*?</\1>", l, re.S)[0]), (re.search(r'^[^>]*><a href="([^"]+)"', l) or [0, ""])[1], re.findall(r'<i (?:style="--at:([\d.]+)%;?" class="(\w+)"|class="(\w+)" style="--at:([\d.]+)%;?")', l), re.search(r"--lo:([\d.]+)%;--hi:([\d.]+)%", l), text(re.search(r"<b>.*?</b>", l)[0]), text(re.search(r"<small>.*?</small>", l)[0])) for l in re.split(r'<li class="lane"', h)[1:]]
marks = lambda m: {(b or c): float(a or d) for a, b, c, d in m}
tick = lambda h: sorted(float(q) for q in re.findall(r"M([\d.]+) 0v1", h))
at = lambda h, c: float(re.search(rf'class="{c}"[^>]*--at:([\d.]+)|--at:([\d.]+)%;?" class="{c}"', h).group(1) or re.search(rf'--at:([\d.]+)%;?" class="{c}"', h)[1])
# All nine
h = opened("regions.html"); body = h[h.index('<main id="main"'):h.index("</main>")]
want("regions", "title", f"Nine regions, from {mean([total[n] for n in of[G[0]]]):.0f} points down to {mean([total[n] for n in of[G[-1]]]):.0f}" in text(body)); want("regions", "world", f"average of the world, {everybody:.1f}." in text(body))
bands = body.split('class="band"')[1:]; want("regions", "nine", len(bands) == 9)
for g, b in zip(G, bands):
    m = mean([total[n] for n in of[g]]); t = text("<" + b)
    want(g, "band", f'/region/{slug(g)}"' in b and g in t and f"{len(of[g])} governments. {of[g][0]} leads, {nth(rank[of[g][0]])}." in bare(t) and text(re.search(r"<strong>.*?</strong>", b)[0]) in half(m), t)
    want(g, "band ticks", near(tick(b), sorted(total[n] for n in of[g]), .0101) and abs(at(b, "near") - m) < .0051 and abs(at(b, "world") - everybody) < .0051)
want("regions", "chapters", f"PDF pages {chapter[G[0]]['first_page']}–{chapter[G[-1]]['last_page']}." in text(body))
# Facts of the report, as they are written down and looked up in the PDF by tools/check_story.py
facts = {}
for l in open("data/story/regions.tsv", encoding="utf-8"):
    if l.strip() and l[0] != "#": f = l.rstrip("\n").split("\t"); facts.setdefault(f[0], []).append((f[4], f[3]))
WORD = ["none", "one", "two", "three", "four", "five", "six"]
want("regions", "files", sorted(f[:-5] for f in os.listdir(site + "/region")) == sorted(slug(g) for g in G))
for i, g in enumerate(G):
    h = opened(f"region/{slug(g)}.html"); part = lambda q: h[h.index(f'<section id="{q}"'):h.index("</section>", h.index(f'<section id="{q}"'))]
    m = mean([total[n] for n in of[g]]); a, z = of[g][0], of[g][-1]; head = text(h[h.index('<main id="main"'):h.index("<section")])
    word = "about the same as" if abs(m - everybody) < 1 else "above" if m > everybody else "below"
    want(g, "first line", any(f"{len(of[g])} governments. Average score {q}, {word} the world average of {w}." in head for q in half(m) for w in half(everybody)) and f"{nth(i + 1)} of nine regions" in head, head)
    want(g, "ends", (f"{a} is {nth(rank[a])} in the world, {z} {nth(rank[z])}." if len(of[g]) == 2 else f"{a} leads, {nth(rank[a])} in the world. {z} is last, {nth(rank[z])}.") in bare(head), head)
    want(g, "paint", re.search(r'data-region="(\d)"', h)[1] == str(i))
    p = part("members"); t = bare(text(p)); want(g, "spread", any(f"{q} points lie between {a} and {z}" in t for q in half(total[a] - total[z], 0)), t[:90])
    L = lanes(p); want(g, "members", [l[0] for l in L] == of[g], [l[0] for l in L])
    for (name, link, mk, bar, val, extra), n in zip(L, of[g]):
        k = marks(mk); want(n, "lane", link == f"/country/{slug(n)}" and val in half(total[n]) and extra == nth(rank[n]) and abs(k["own"] - total[n]) < .0051 and abs(k["mean"] - m) < .0051 and abs(k["all"] - everybody) < .0051 and near(bar.groups(), (0, total[n])), (link, val, extra, k))
    want(g, "axis", any(f"region {q}" in t for q in half(m)) and any(f"world {q}" in t for q in half(everybody)))
    want(g, "printed average", f"printed in the report as {chapter[g]['average']} (PDF page {chapter[g]['first_page']})" in t and abs(m - float(chapter[g]["average"])) < .0101)
    p = part("pillars"); t = text(p); own = [mean([v[n][k] for n in of[g]]) for k in range(6)]; lead = sorted(range(6), key=lambda k: world[k] - own[k]); up = [k for k in lead if own[k] > world[k]]; name = lambda q: listed([low(LABEL[k]) for k in q])
    title = "Above the world average in all six pillars" if len(up) == 6 else "Below the world average in all six pillars" if not up else f"Above the world average in {WORD[len(up)]} of six pillars: {name(up)}" if len(up) <= 3 else f"Below the world average only in {name(lead[len(up):])}"
    want(g, "title of pillars", t.startswith(title + "Every"), t[:120]); rows = p.split("<li")[1:]; want(g, "six", len(rows) == 6)
    for r, k in zip(rows, lead):
        d = own[k] - world[k]; best = max(v[n][k] for n in of[g]); who = [n for n in of[g] if v[n][k] == best]; q = bare(text("<li" + r)); gap = re.search(r"--lo:([\d.]+)%;--hi:([\d.]+)%", r)
        want(g, LABEL[k], html.escape(LABEL[k]) in r and any(("+" if d >= 0 else "−") + x in q for x in half(abs(d))) and any(f"{x} points" in q for x in half(own[k])) and any(f"Average of the world {x}." in q for x in half(world[k])), q)
        want(g, "marks", near(tick(r), sorted(v[n][k] for n in of[g])) and abs(at(r, "near") - own[k]) < .0051 and abs(at(r, "world") - world[k]) < .0051 and near(gap.groups(), sorted((own[k], world[k]))))
        want(g, "leader", any((f"{who[0]} leads with {x}." if len(who) == 1 else f"{listed(who)} lead with {x}." if len(who) <= 3 else f"{len(who)} governments lead with {x}.") in q for x in half(best)), q)
    t = text(part("report")); want(g, "facts", all(f"{f} PDF page {q}" in t for f, q in facts[g]) and len(facts[g]) == 3 and f"fills PDF pages {chapter[g]['first_page']}–{chapter[g]['last_page']} of the report." in t, t)
    p = part("sources"); r = rows_of(linked(p)); want(g, "file", len(r) == len(of[g]) and all(row_ok(x, n) for x, n in zip(r, of[g])))
    want(g, "to compare", "/compare?c=" + ",".join(slug(n) for n in of[g][:4]) + '"' in p); want(g, "citation", f"pp. {chapter[g]['first_page']}–{chapter[g]['last_page']} of the PDF" in text(p) and f"/region/{slug(g)}." in text(p))
    doors = h[h.index('class="doors"'):]; doors = doors[:doors.index("</nav>")]; want(g, "doors", re.findall(r'href="/region/([\w-]+)"', doors) == [slug(G[j]) for j in (i - 1, i + 1) if 0 <= j < 9] and all(any(x in text(doors) for x in half(mean([total[n] for n in of[G[j]]]))) for j in (i - 1, i + 1) if 0 <= j < 9))
# Central Asia
C = ["Kazakhstan", "Uzbekistan", "Kyrgyzstan", "Tajikistan", "Turkmenistan"]; h = opened("story/central-asia.html"); S = re.split(r'<section [^>]*class="step"', h)[1:]; want("story", "eight steps", len(S) == 8 and re.findall(r'id="step-(\d)"', h) == list("12345678"))
old_v = {n: [float(r[p]) for p in P] for n, r in old.items()}; group = [[0, 2, 3], [1, 4], [5]]; alone = lambda g: [W[k] / sum(W[i] for i in group[g]) if k in group[g] else 0 for k in range(6)]
place = lambda D, x, w, me: 1 + sum(s(y, w) > s(x, w) + 1e-9 for n, y in D.items() if n != me)
now = [rank[c] for c in C]; only = lambda g: [place(v, v[c], alone(g), c) for c in C]; more = [place(v, [min(100, q + 10) if k == 1 else q for k, q in enumerate(v[c])], W, c) for c in C]
was = [int(old[c]["rank"]) for c in C]; mid = [place(old_v, old_v[c], W, c) for c in C]; X = lambda r: 100 * (196 - r) / 195
score = lambda k: ("score", [total[c] if k is None else v[c][k] for c in C], everybody if k is None else world[k]); ranks = lambda *a: ("rank", a)
plan = [[score(None), ranks(now)], [ranks(was, mid, now)], [score(0), ranks(now, only(0))], [score(1), ranks(now, only(1))], [("words",), score(1)], [("words",), score(2)], [score(5), ranks(now, only(2))], [ranks(now, more)]]
lines = [l.rstrip("\n").split("\t") for l in open("data/story/central-asia.tsv", encoding="utf-8") if l.strip() and l[0] != "#"]; steps = []
for l in lines:
    if l[0] == "step": steps.append([])
    elif steps: steps[-1].append(l)
for i, (h1, figs) in enumerate(zip(S, plan)):
    t = text("<" + h1); told = {l[0]: l[1] for l in steps[i] if l[0] in ("title", "lead", "note")}; want(f"step {i + 1}", "words", all(html.unescape(q) in t for q in told.values()) and f"{i + 1} of 8" in t, t[:200])
    want(f"step {i + 1}", "facts", all(f"{l[3]} {'Methodology 2026' if l[1] == '2026m' else 'Report ' + l[1]}, PDF page {l[2]}" in t for l in steps[i] if l[0] == "fact"), t[:400])
    F = h1.split("<figure")[1:]; want(f"step {i + 1}", "figures", len(F) == len(figs), len(F))
    for f, g in zip(F, figs):
        L = lanes(f); want(f"step {i + 1}", "names", [l[0] for l in L] == C and [l[1] for l in L] == ["/country/" + slug(c) for c in C], [l[:2] for l in L])
        for j, (_, _, mk, bar, val, extra) in enumerate(L):
            k = marks(mk); where = (f"step {i + 1}", C[j])
            if g[0] == "words": want(*where, val and not k, val)
            elif g[0] == "score": want(*where, val in half(g[1][j]) and abs(k["own"] - g[1][j]) < .0051 and abs(k["all"] - g[2]) < .0051 and near(bar.groups(), (0, g[1][j])), (val, k))
            else:
                r = [q[j] for q in g[1]]; names = {1: ["own"], 2: ["was", "own"], 3: ["was", "then", "own"]}[len(r)]
                want(*where, val == nth(r[-1]) and all(abs(k[c] - X(q)) < .0051 for c, q in zip(names, r)) and extra == ("" if len(r) == 1 else f"now {nth(r[0])}" if len(r) == 2 else f"from {nth(r[0])}, {nth(r[1])}"), (val, extra, k, r))
                want(*where, not bar if len(r) == 1 else near(bar.groups(), sorted((X(r[0]), X(r[1])))), bar and bar.groups())
        if g[0] != "words": want(f"step {i + 1}", "pages", {page[c] for c in C} <= set(re.findall(r"\d+", text(f[f.index('class="from"'):]))) or i == 7, text(f[f.index('class="from"'):]))
# The table and its file
h = opened("data.html"); R = [[text(c) for c in re.findall(r"<t[hd][^>]*>(.*?)</t[hd]>", r, re.S)] for r in re.findall(r"<tr[^>]*data-in[^>]*>.*?</tr>", h, re.S)]; want("table", "rows", len(R) == 196, len(R))
for c, n in zip(R, N): want(n, "row", cells_ok(c, n), c)
r = rows_of(open(site + "/ai-readiness-2026.csv", encoding="utf-8", newline="").read()); want("file", "rows", len(r) == 196)
for x, n in zip(r, N): want(n, "row of the file", row_ok(x, n), x)
t = text(h); want("table", "weights", all(f"{w * 100:.0f}%{l}" in t.replace("% ", "%") for w, l in zip(W, LABEL)), t[t.index("How the score is made"):][:300])
close = [total[n] for n in ("Singapore", "China", "South Korea")]; same = sum(1 + sum(b > total[n] + 1e-9 for b in total.values()) == rank[n] for n in N)
want("table", "limits", max(close) - min(close) <= .05 and f"repeats {same} of 196 printed ranks" in t, (close, same))
done("regions, the story and the table")

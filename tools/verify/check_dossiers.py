# Every dossier opened by another program: words, numbers, places of the marks, links, fonts, page count.
import pymupdf
from atlas import *
import goal as A
nums, sizes = 0, []
alone = lambda n, g: 1 + sum(M.Q[j][g] > M.Q[M.N.index(n)][g] + 1e-9 for j in range(196)); mixed = lambda n, w: 1 + sum(float(M.Q[j] @ w) > float(M.Q[M.N.index(n)] @ w) + 1e-9 for j in range(196) if M.N[j] != n)
sgn = lambda x: {"0.00"} if abs(x) < .0049 else {t.replace("-", "–") for t in (f"{x - 1e-7:+.2f}", f"{x + 1e-7:+.2f}")} | ({"0.00"} if abs(x) < .0050001 else set())
CSS = open("style/main.css", encoding="utf-8").read(); PAINT = [tuple(int(re.search(rf'\[data-region="{i}"\] {{ --paint: #(\w+);', CSS)[1][k:k + 2], 16) for k in (0, 2, 4)) for i in range(9)]
old_v = {n: [float(r[p]) for p in P] for n, r in old.items()}; old_s = {n: s(x) for n, x in old_v.items()}
facts = [l.rstrip("\n").split("\t") for f in ("central-asia", "regions") for l in open(f"data/story/{f}.tsv", encoding="utf-8") if l.strip() and l[0] != "#"]; facts = [(l[3], l[2]) if l[0] == "fact" else (l[4], l[3]) for l in facts if l[0] == "fact" or l[0] in G]
def lines(doc):
    out = {}
    for i, p in enumerate(doc):
        for w in p.get_text("words"): out.setdefault((i, round(w[3])), []).append((w[0], w[4]))
    return [(k[0], [t for _, t in sorted(r)]) for k, r in sorted(out.items())]
assert sorted(os.listdir(sys.argv[1])) == sorted(f"ai-readiness-2026-{slug(n)}.pdf" for n in N), "one file for every government"
for n in N:
    f = f"{sys.argv[1]}/ai-readiness-2026-{slug(n)}.pdf"; doc = pymupdf.open(f); sizes.append(os.path.getsize(f)); L = lines(doc); t = re.sub(r"\s+", " ", " ".join(p.get_text() for p in doc)); b = bare(t); x = v[n]; mates = of[region[n]]
    def row(start, size):
        a = start.split(); return [r[len(a):] for _, r in L if r[:len(a)] == a and len(r) == len(a) + size]
    def fits(r, w): return len(r) == len(w) and all(p in q for p, q in zip(r, w))
    pr = [pillar_rank(n, k) for k in range(6)]; near_ = [mean([v[m][k] for m in mates]) for k in range(6)]; lost = [w * (100 - q) for w, q in zip(W, x)]
    want(n, "first lines", any(f"{nth(rank[n])} of 196 governments, {nth(1 + mates.index(n))} of {len(mates)} in the region. Score {q} out of 100." in t for q in half(total[n])) and region[n] in t and n in t and "Government AI Readiness Index 2026" in t, t[:300])
    m = re.search(r"Strongest: (.+?), (\w+) in the world\. Weakest: (.+?), (\w+)\.", t); by = {low(l): k for k, l in enumerate(LABEL)}; want(n, "strong and weak", m and pr[by[m[1]]] == min(pr) and m[2] == nth(min(pr)) and pr[by[m[3]]] == max(pr) and m[4] == nth(max(pr)), m and m[0])
    # Rows with ticks: the rank, the points and the places of the marks.
    above = sum(a > q for a, q in zip(x, near_)); want(n, "against the region", {6: "Above the average of its region in all six pillars", 0: "Below the average of its region in all six pillars"}.get(above, f"Above the average of its region in {['', 'one', 'two', 'three', 'four', 'five'][above]} of six pillars" if above < 6 else "") in t)
    draw = doc[0].get_drawings(); words_ = doc[0].get_text("words")
    for k, l in enumerate(LABEL):
        y = next((w[3] + w[1]) / 2 for w in words_ if w[4] == l.split()[0] and w[1] > 225 and abs(w[0] - 44) < 1); at = lambda q: 190 + 262 * q / 100
        r = [w[4] for w in sorted(words_) if abs((w[1] + w[3]) / 2 - y) < 5 and w[0] > 455]; want(n, l, len(r) == 3 and r[0] == nth(pr[k]) and r[1] in half(x[k]) and r[2] == "points", r)
        here = [d for d in draw if d["rect"].y0 > y - 11 and d["rect"].y1 < y + 11 and d["rect"].x0 > 180 and d["rect"].x1 < 462]
        tick = sorted((d["rect"].x0 + d["rect"].x1) / 2 for d in here if d["type"] == "s" and d["width"] < .5); tall = [(d["rect"].x0 + d["rect"].x1) / 2 for d in here if d["type"] == "s" and d["width"] > 1.5]
        want(n, l + " ticks", len(tick) == 196 and all(abs(a - at(q)) < .03 for a, q in zip(tick, sorted(u[k] for u in v.values()))), len(tick)); want(n, l + " world", len(tall) == 1 and abs(tall[0] - at(world[k])) < .03, tall)
        shape = [((d["rect"].x0 + d["rect"].x1) / 2, d["type"], d.get("fill")) for d in here if d["type"] != "s"]; want(n, l + " region", any(z == "fs" and abs(q - at(near_[k])) < .03 for q, z, _ in shape), shape); want(n, l + " dot", sum(z == "f" and abs(q - at(x[k])) < .03 for q, z, _ in shape) == 2, shape)
    top = lost.index(max(lost)); want(n, "missing", any(f"{p} of the {q} missing points are in {low(LABEL[top])}" in t for p in half(lost[top], 0) for q in half(sum(lost), 0))); want(n, "vessels", all(any(f"–{q}" in t for q in half(z)) for z in lost))
    if n in old:
        was = int(old[n]["rank"]); mid = 1 + sum(q > old_s[n] + 1e-9 for q in old_s.values()); d = was - rank[n]; one = f"{abs(d)} place{'s' if abs(d) != 1 else ''}"; r = [q for _, q in L if q == [nth(was), nth(mid), nth(rank[n])]]
        want(n, "year", ("The same rank as a year ago" if not d else f"{'Up' if d > 0 else 'Down'} {one} in a year") in t and len(r) == 1, (was, mid))
    else: want(n, "year", "There is no rank of 2025 to compare with." in t)
    lo, hi = span[n]; want(n, "range", f"from {nth(lo)} to {nth(hi)}" in t)
    for name, w in (("As published in 2026", None), ("As in 2025", (.4, .5, .1)), ("All three equal", (1 / 3,) * 3), ("Only policy and governance", (1, 0, 0)), ("Only technology", (0, 1, 0)), ("Only resilience", (0, 0, 1))):
        want(n, name, f"{name} {nth(rank[n] if w is None else mixed(n, M.np.array(w)))}" in t, w)
    for k, l in enumerate(LABEL):
        up = x[:]; up[k] = min(100, x[k] + 10); w = [{f"{W[k] * 100:.0f}%"}, {f"{x[k]:.2f}"}, half(near_[k]), half(world[k]), {str(pr[k])}, half(lost[k], 2), {str(A.rank(up, n))}]; r = row(l, 7); want(n, l + " numbers", any(fits(q, w) for q in r), (r, w))
    want(n, "sum", any(fits(r, [half(total[n], 2), half(sum(lost), 2)]) for r in row("Overall score", 2)))
    c = A.suggest(n) if n != N[0] else []; to = (c[1] if len(c) > 1 else c[0])[0] if c else None
    if to is None: want(n, "nobody ahead", "Nobody is ahead" in t and "What it takes" not in t)
    else:
        m = re.search(r"What it takes to pass (.+?) \1 is (\w+), ([\d.]+) points ahead\. It stands higher under ([<>]?\d+)% of all possible weights", b); part = 100 * M.share(M.Q[M.N.index(to)] - M.Q[M.N.index(n)])
        want(n, "goal", m and m[1] == bare(to) and m[2] == nth(rank[to]) and m[3] in half(total[to] - total[n], 2) and (99.5 <= part < 100 if m[4] == ">99" else 0 < part < .5 if m[4] == "<1" else abs(float(m[4]) - part) <= .51), (m and m.groups(), to, part)); sh, ev = A.plan(n, to, "short"), A.plan(n, to, "even")
        for k, l in enumerate(LABEL):
            w = [{f"{W[k] * 100:.0f}%"}, {f"{x[k]:.2f}"}, {f"{v[to][k]:.2f}"}, sgn(W[k] * (v[to][k] - x[k])), half(sh[k], 2), half(ev[k], 2)]; r = row(l, 6); want(n, l + " goal", any(fits(q, w) for q in r), (r, w))
        want(n, "goal sum", any(fits(r, [half(total[n], 2), half(total[to], 2), sgn(total[to] - total[n]), half(s(sh), 2), half(s(ev), 2)]) for r in row("Overall score", 5)))
        for word, plan in (("Shortest way", sh), ("Even way", ev)):
            q = re.search(word + r"\. Add ([\d.]+) points in (\d) pillars?.*? Arrives at (\w+) place", t); want(n, word, q and q[1] in half(sum(plan) - sum(x)) and int(q[2]) == sum(a > z + 5e-4 for a, z in zip(plan, x)) and q[3] == nth(A.rank(plan, n)), q and q[0])
        passed = sorted((u for u in N if u != n and total[n] < total[u] <= s(sh)), key=lambda u: total[u]); q = re.search(r"Passed on the way: (.+?)\. A scenario", b); names = passed if len(passed) <= 14 else passed[:8] + passed[-4:]; want(n, "passed", q and all(bare(u) in q[1] for u in names) and (len(passed) <= 14 or f"{len(passed) - 12} more" in q[1]), q and q[1])
    far = lambda u: sum(w * (p - q) ** 2 for w, p, q in zip(W, v[u], x)); close = sorted((u for u in N if u != n), key=far)[:4]; want(n, "similar", all(any(f"{u} {nth(rank[u])}, score {q}" in t for q in half(total[u])) for u in close), close)
    named = lambda z: re.search(rf"(?<![^\W\d_]){re.escape(n)}(?![^\W\d_])", z); want(n, "facts", all(f"{z}" in t and f"PDF page {q}" in t for z, q in facts if named(z)), [z for z, _ in facts if named(z) and z not in t])
    want(n, "sources", f"{n}, PDF page {page[n]}" in t and (to is None or f"{to}, PDF page {page[to]}" in t) and "Oxford Insights has not endorsed it" in t and "PDF page 19" in t)
    links = [l["uri"] for p in doc for l in p.get_links()]; want(n, "links", sorted(set(links)) == sorted({"https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2026/", "https://creativecommons.org/licenses/by-sa/4.0/", f"https://ai-atlas-one-silk.vercel.app/country/{slug(n)}"}), links)
    wall = next(d for d in draw if d["rect"].width > 590); want(n, "paint", all(abs(a * 255 - q) < 1.01 for a, q in zip(wall["fill"], PAINT[G.index(region[n])])), wall["fill"])
    want(n, "form", len(doc) == 3 and n in doc.metadata["title"] and doc.metadata["creator"] == "AI Readiness Atlas" and "\ufffd" not in t and "?" not in t and "Terraces" not in t and [f"{i} of 3" in doc[i - 1].get_text() for i in (1, 2, 3)] == [True] * 3, (len(doc), doc.metadata["title"]))
print("KB", min(sizes) // 1024, "to", max(sizes) // 1024, "mean", sum(sizes) // len(sizes) // 1024); done("196 dossiers")

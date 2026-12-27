# The comparison and the sorting, read from the live page after clicks and typed names.
import glob, json
from atlas import *
for f in sorted(glob.glob(sys.argv[1] + "/compare-*.new.json")):
    for c in json.load(open(f, encoding="utf-8")):
        set_, where = c["want"], c["step"]; ids = [slug(n) for n in set_]; gaps = [max(v[n][k] for n in set_) - min(v[n][k] for n in set_) for k in range(6)]
        want(where, "names", [x for x in c["fields"] if x] == set_, c["fields"]); want(where, "address", c["search"] in ("?c=" + ",".join(ids), "") and (c["search"] or not c["named"]), c["search"])
        want(where, "paint", c["paint"] == str(G.index(region[set_[0]])), c["paint"]); want(where, "note", c["note"] == c["said"], c["note"])
        order = sorted(range(6), key=lambda k: -gaps[k]) if len(set_) > 1 else list(range(6))
        want(where, "headline", c["h1"] == ("Add a second government to compare" if len(set_) < 2 else f"Most apart on {low(LABEL[order[0]])}, closest on {low(LABEL[order[-1]])}") or len(set(round(g, 6) for g in gaps)) < 6, c["h1"])
        want(where, "rows", len(c["rows"]) == 7 and c["rows"][0]["name"] == "Overall score")
        shown = [r["name"] for r in c["rows"][1:]]; want(where, "order", sorted(shown) == sorted(LABEL) and all(a >= b - 1e-9 for a, b in zip([gaps[LABEL.index(q)] for q in shown], [gaps[LABEL.index(q)] for q in shown][1:])) or len(set_) == 1, shown)
        for r in c["rows"]:
            k = None if r["name"] == "Overall score" else LABEL.index(r["name"]); val = [total[n] if k is None else v[n][k] for n in set_]; avg = everybody if k is None else world[k]
            want(where, r["name"], [l[0] for l in r["lanes"]] == set_ and all(l[1] in half(x) for l, x in zip(r["lanes"], val)) and [l[2] for l in r["lanes"]] == [nth(rank[n] if k is None else pillar_rank(n, k)) for n in set_], r["lanes"])
            want(where, r["name"] + " places", all(abs(l[3] - x) < .15 and abs(l[4] - avg) < .15 for l, x in zip(r["lanes"], val)), r["lanes"])
            want(where, r["name"] + " gap", r["gap"] == "" if len(set_) == 1 else any(r["gap"].replace(" ", "") == f"{q}pointsapart" for q in half(max(val) - min(val))), r["gap"])
        want(where, "table", len(c["table"]) == len(set_) and all(cells_ok(x, n) for x, n in zip(c["table"], set_)), c["table"]); f_ = rows_of(urllib.parse.unquote(c["csv"].split(",", 1)[1])); want(where, "file", len(f_) == len(set_) and all(row_ok(x, n) for x, n in zip(f_, set_)))
        pages = sorted({int(page[n]) for n in set_}); want(where, "citation", f"{'p.' if len(pages) == 1 else 'pp.'} {listed([str(p) for p in pages])} of the PDF" in c["citation"] and "/compare?c=" + ",".join(ids) + "." in c["citation"], c["citation"])
S = json.load(open(sys.argv[1] + "/sort.new.json", encoding="utf-8")); key = {0: lambda n: slug(n), 1: lambda n: rank[n], 2: lambda n: int(old[n]["rank"]) if n in old else None, 3: lambda n: round(total[n], 2), 10: lambda n: span[n][0], 11: lambda n: span[n][1], 12: lambda n: slug(region[n]), 13: lambda n: int(page[n]), **{4 + k: (lambda n, k=k: v[n][k]) for k in range(6)}}
for x in S["sorted"]:
    k = key[x["column"]]; got = [k(n) for n in x["names"]]; full = [g for g in got if g is not None]; down = x["aria"] == "descending"
    want("sort", (x["column"], x["aria"]), sorted(x["names"]) == sorted(N) and all((a >= b if down else a <= b) if not isinstance(a, float) else (a >= b - .0101 if down else a <= b + .0101) for a, b in zip(full, full[1:])) and all(g is None for g in got[len(full):]) and x["arrows"] == 1, got[:5])
want("sort", "both ways", sorted((x["column"], x["aria"]) for x in S["sorted"]) == sorted((c, a) for c in range(14) for a in ("ascending", "descending")), len(S["sorted"]))
for x in S["regions"]: want("filter", x["region"], sorted(x["names"]) == sorted(of[x["region"]] if x["region"] else N) and x["said"] == f"{len(x['names'])} governments", x["said"])
want("filter", "all", len(S["regions"]) == 10); done("comparisons and sorting")

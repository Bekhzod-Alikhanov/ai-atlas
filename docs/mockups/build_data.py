"""Real numbers for the mockups. Usage: python docs/mockups/build_data.py (from the project folder)."""
import csv, json, os, statistics as st, sys
sys.path.insert(0, "tools/verify"); sys.dont_write_bytecode = True
import map as M  # independent geometry: ranks over all weights
sys.stdout.reconfigure(encoding="utf-8")
P = M.P
W = {2025: [.10, .25, .15, .15, .25, .10], 2026: [.10, .30, .10, .10, .25, .15]}
read = lambda f: list(csv.DictReader(open(f, encoding="utf-8"), delimiter=";"))
region = {r["name"]: r["region"] for r in read("data/processed/regions.csv")}
old = {("Naoero" if r["name"] == "Nauru" else r["name"]): r for r in read("data/processed/gairi-2025.csv")}
pages = {l.split("\t")[0]: l.rstrip("\n").split("\t")[1] for l in open("data/processed/mentions-2026.tsv", encoding="utf-8")}
s = lambda x, w: sum(a * b for a, b in zip(x, w))
v25 = {n: [float(r[p]) for p in P] for n, r in old.items()}
moved = {n: 1 + sum(s(y, W[2026]) > s(x, W[2026]) + 1e-9 for y in v25.values()) for n, x in v25.items()}
rows = []
for i, r in enumerate(M.R):
    n, x = r["name"], [float(r[p]) for p in P]
    lo, hi = M.extremes(i)
    rows.append(dict(n=n, g=region[n], r=int(r["rank"]), s=round(s(x, W[2026]), 3), p=x, lo=lo, hi=hi, page=r["pdf_page"], said=pages.get(n, ""),
                     r25=int(old[n]["rank"]) if n in old else None, m25=moved.get(n), p25=v25.get(n)))
json.dump(rows, open("docs/mockups/data.json", "w", encoding="utf-8", newline="\n"), ensure_ascii=False, separators=(",", ":"))
open("docs/mockups/data.js", "w", encoding="utf-8", newline="\n").write("window.DATA=" + json.dumps(rows, ensure_ascii=False, separators=(",", ":")) + ";\n")
os.remove("docs/mockups/data.json")
print(len(rows), "median score", st.median(r["s"] for r in rows), "median width", st.median(r["hi"] - r["lo"] for r in rows), "widest", sorted(((r["hi"] - r["lo"], r["n"], r["lo"], r["hi"]) for r in rows), reverse=True)[:5])
print("narrow", sorted((r["hi"] - r["lo"], r["n"], r["lo"], r["hi"]) for r in rows)[:6])
b = [r for r in rows if r["r25"]]
print("moved by weights", sum(abs(r["m25"] - r["r25"]) for r in b), "by the rest", sum(abs(r["r"] - r["m25"]) for r in b), "ten or more places", sum(abs(r["r"] - r["r25"]) >= 10 for r in b), "of", len(b), "ten by weights", sum(abs(r["m25"] - r["r25"]) >= 10 for r in b))
for k, p in enumerate(P): print(p, "mean", round(st.mean(r["p"][k] for r in rows), 2), "median", st.median(r["p"][k] for r in rows), "best", max(rows, key=lambda r: r["p"][k])["n"], "zeros", sum(r["p"][k] == 0 for r in rows))
print("above 50", sum(r["s"] >= 50 for r in rows)); means = {}
for r in rows: means.setdefault(r["g"], []).append(r["s"])
print({g: round(st.mean(x), 2) for g, x in means.items()})

"""Compare the processed tables with the PDF tables, read by another program than the one that made them.

extract_gairi.py reads the reports with MuPDF. This check reads them again with Xpdf (pdftotext -table),
which lays out the lines itself. It can also take word boxes from text recognition of page pictures,
so the comparison is with what a person sees on the page.

Usage: python -I tools/reconcile.py data/raw/oxford data/processed [words.json]
Needs: pdftotext 4 (it comes with Git for Windows). words.json: {"2026": {"118": [[x0, y0, x1, y1, "text"], ...]}}
with coordinates as shares of the page.
"""
import csv, json, re, subprocess, sys

EDITIONS = {2025: ("GAIRI-Report-2025.pdf", 59, 68), 2026: ("2026-Government-AI-Readiness-Index-Report.pdf", 118, 130)}
PILLARS = ["policy_capacity", "ai_infrastructure", "governance", "public_sector_adoption", "development_diffusion", "resilience"]
WEIGHTS = {2025: [10, 25, 15, 15, 25, 10], 2026: [10, 30, 10, 10, 25, 15]}
# Overall scores and gaps that the text of the 2026 report names itself: page, countries, number.
SAID = [
    (67, "Singapore", 75.28), (67, "China", 75.26), (67, "South Korea", 75.24), (67, "Timor-Leste", 16.03), (67, "North Korea", 10.61),
    (67, "Singapore-North Korea", 64.67), (62, "Bosnia and Herzegovina", 33.66), (73, "Israel-Yemen", 57.42), (78, "India", 68.70),
    (78, "Kazakhstan", 58.96), (78, "Uzbekistan", 57.03), (78, "Afghanistan", 15.38), (83, "Brazil", 67.54), (83, "Haiti", 10.92),
    (89, "Kenya", 52.26), (89, "Eritrea", 8.56), (89, "Kenya-Eritrea", 43.70), (78, "world", 42.17),
]
SCORE = re.compile(r"^\d{1,3}\.\d{1,2}$")


def xpdf(path, page):
    """Rows of a page as the program lays them out: (rank, words of the name, scores)."""
    cmd = ["pdftotext", "-table", "-enc", "UTF-8", "-f", str(page), "-l", str(page), path, "-"]
    text = subprocess.run(cmd, capture_output=True, check=True).stdout.decode("utf-8")
    lines = [l.strip() for l in text.splitlines() if l.strip()]
    line = re.compile(r"^(.*?)\s*\b(\d{1,3})\s+" + r"\s+".join([r"(\d{1,3}\.\d{1,2})"] * 6) + "$")
    out = []
    for i, l in enumerate(lines):
        if m := line.match(l):
            # A long name takes two or three lines; its other parts stand above and below.
            around = [t for t in lines[max(0, i - 1) : i] + lines[i + 1 : i + 2] if not re.search(r"\d", t)]
            out.append((int(m[2]), (m[1] + " " + " ".join(around)).split(), list(m.groups()[2:])))
    return out


def rows(words):
    """Lines that hold six scores: (rank or None, words of the name, scores)."""
    mid = lambda w: (w[1] + w[3]) / 2
    scores = sorted((w for w in words if SCORE.match(w[4])), key=mid)
    lines = []
    for w in scores:
        near = [l for l in lines if abs(mid(l[0]) - mid(w)) < 0.008]
        (near[0].append(w) if near else lines.append([w]))
    lines = [sorted(l) for l in lines if len(l) == 6]
    out = []
    for l in lines:
        y, left = sum(map(mid, l)) / 6, l[0][0]
        ranks = [w for w in words if re.fullmatch(r"\d{1,3}", w[4]) and abs(mid(w) - y) < 0.012]
        gap = min((abs(mid(o[0]) - y) for o in lines if o is not l), default=1) / 2
        near_name = [w for w in words if abs(mid(w) - y) < min(gap * 1.25, 0.03) and w[2] < left and not re.search(r"\d", w[4])]
        out.append((ranks and int(min(ranks, key=lambda w: abs(mid(w) - y))[4]), [w[4] for w in near_name], [w[4] for w in l]))
    return out


def letters(text):
    return set(re.findall(r"\w{3,}", text.lower()))


def compare(year, table, pages):
    """Every number of the table against the rows of its page."""
    numbers = bad = missing = 0
    for r in table:
        want = [r[p] for p in PILLARS]
        on_page = pages.get(int(r["pdf_page"]), [])
        # The row is found by its name, never by its numbers.
        name = letters(r["source_name"])
        best = max(on_page, key=lambda o: (len(name & letters(" ".join(o[1]))) / max(1, len(name | letters(" ".join(o[1])))), o[0] == int(r["rank"])), default=None)
        if not best or not name & letters(" ".join(best[1])):
            missing += 1
            print(f"{year} p. {r['pdf_page']} {r['source_name']}: no row with this name")
            continue
        got = [best[0]] + [float(v) for v in best[2]]
        diff = [(a, b) for a, b in zip([int(r["rank"])] + [float(v) for v in want], got) if a != b]
        numbers += 7
        bad += len(diff)
        if diff:
            print(f"{year} p. {r['pdf_page']} {r['source_name']}: table and page differ {diff}")
    print(f"{year}: {len(table)} countries, {numbers} numbers compared, {bad} differ, {missing} rows not found")
    return bad + missing


def said(raw, table):
    """Overall scores are not in the table, we count them. The report names some of them in words."""
    total = {r["name"]: sum(w * float(r[p]) for w, p in zip(WEIGHTS[2026], PILLARS)) / 100 for r in table}
    total["world"] = sum(total.values()) / len(total)
    bad = 0
    for page, who, value in SAID:
        cmd = ["pdftotext", "-enc", "UTF-8", "-f", str(page), "-l", str(page), f"{raw}/{EDITIONS[2026][0]}", "-"]
        there = f"{value:.2f}" in subprocess.run(cmd, capture_output=True, check=True).stdout.decode("utf-8")
        a, _, b = (who, "", "") if who in total else who.partition("-")
        counted = total[a] - (total[b] if b else 0)
        # A gap of two rounded scores may be off by a hundredth.
        if not there or abs(counted - value) > (0.0101 if b else 0.0051):
            bad += 1
            print(f"2026 p. {page} {who}: the text says {value}, counted {counted:.4f}, on the page: {there}")
    print(f"2026: {len(SAID) - bad} of {len(SAID)} scores named in the text agree with the count")
    return bad


def ranks(year, table):
    """Published ranks against the order of the weighted sums."""
    total = {r["name"]: sum(w * float(r[p]) for w, p in zip(WEIGHTS[year], PILLARS)) / 100 for r in table}
    off = [(r["name"], int(r["rank"]), 1 + sum(t > total[r["name"]] + 1e-9 for t in total.values())) for r in table]
    off = [o for o in off if o[1] != o[2]]
    print(f"{year}: {len(table) - len(off)} of {len(table)} published ranks repeat from the weighted sum; others (name, published, counted): {off}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    raw, processed = sys.argv[1:3]
    seen = json.load(open(sys.argv[3], encoding="utf-8")) if len(sys.argv) > 3 else None
    problems = 0
    for year, (file, first, last) in EDITIONS.items():
        table = list(csv.DictReader(open(f"{processed}/gairi-{year}.csv", encoding="utf-8"), delimiter=";"))
        if seen:
            pages = {int(k): rows(v) for k, v in seen[str(year)].items()}
        else:
            pages = {n: xpdf(f"{raw}/{file}", n) for n in range(first, last + 1)}
        problems += compare(year, table, pages)
        ranks(year, table)
    problems += said(raw, table)
    sys.exit(problems > 0)

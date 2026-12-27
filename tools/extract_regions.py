"""The nine regions of the index: Framework and Methodology Report 2026, annex, PDF page 70.
Their chapters in the main report: rank and average printed on the first page of each, and the pages it fills.

Usage: python -I tools/extract_regions.py data/raw/oxford data/processed
Needs: pymupdf
"""
import csv, re, sys
import pymupdf

FILE, PAGE = "2026-Framework-and-Methodology-Report.pdf", 70
SIZES = {
    "East Asia": 18, "Eastern Europe": 21, "Latin America and the Caribbean": 33, "Middle East and North Africa": 20, "North America": 2,
    "Pacific": 13, "South and Central Asia": 17, "Sub-Saharan Africa": 48, "Western Europe": 24,
}
# Spellings of the annex that differ from the table of ranks.
SAME = {
    "Bolivia (Plurinational State of)": "Bolivia", "Venezuela (Bolivarian Republic of)": "Venezuela", "Guinea-Bissau": "Guinea-Bissau",
}
plain = lambda s: re.sub(r"\s+", " ", s.replace("\u2019", "'").replace("\u200b", "")).strip()
key = lambda s: re.sub(r"[^a-z]", "", plain(s).lower())


def main(raw, processed):
    sys.stdout.reconfigure(encoding="utf-8")
    table = list(csv.DictReader(open(f"{processed}/gairi-2026.csv", encoding="utf-8"), delimiter=";"))
    known = {key(n): r["name"] for r in table for n in (r["name"], r["source_name"])}
    words = [(w[0], w[1], w[4]) for w in pymupdf.open(f"{raw}/{FILE}")[PAGE - 1].get_text("words")]
    # The number of countries starts each row; names stand to the right of it.
    starts = sorted((y, x, int(t)) for x, y, t in words if re.fullmatch(r"\d+", t) and int(t) in SIZES.values() and x < 200)
    assert [n for _, _, n in starts] == [SIZES[r] for r in sorted(SIZES)], starts
    left = max(x for _, x, _ in starts) + 8
    out = {}
    for region, (y, _, size), after in zip(sorted(SIZES), starts, starts[1:] + [(1e9, 0, 0)]):
        row = sorted((round(wy), x, t) for x, wy, t in words if x > left and y - 6 <= wy < after[0] - 6)
        names = [plain(n) for n in " ".join(t for _, _, t in row).split(",")]
        found = [known.get(key(SAME.get(n, n))) for n in names if n]
        assert None not in found and len(found) == size, (region, size, [n for n in names if n and not known.get(key(SAME.get(n, n)))], len(found))
        out.update(dict.fromkeys(found, region))
    assert len(out) == len(table), len(out)
    with open(f"{processed}/regions.csv", "w", encoding="utf-8", newline="\n") as fh:
        w = csv.writer(fh, delimiter=";", lineterminator="\n")
        w.writerow(["name", "region"])
        w.writerows((r["name"], out[r["name"]]) for r in table)
    print(len(out), "countries in", len(set(out.values())), "regions")
    chapters(raw, processed)


def chapters(raw, processed):
    doc = pymupdf.open(f"{raw}/2026-Government-AI-Readiness-Index-Report.pdf")
    found = []
    for n in range(1, len(doc) + 1):
        text = plain(doc[n - 1].get_text())
        if m := re.match(r"(?:The )?(.+?) Rank: (\d) Average Score: (\d\d\.\d\d) (\d+)$", text):
            assert int(m[4]) == n, (m[4], n)
            found.append((m[1], int(m[2]), m[3], n))
    end = next(n for n in range(found[-1][3], len(doc) + 1) if plain(doc[n - 1].get_text()).startswith("Interpreting this report"))
    assert sorted(f[0] for f in found) == sorted(SIZES) and [f[1] for f in found] == list(range(1, 10)), found
    with open(f"{processed}/region-chapters.csv", "w", encoding="utf-8", newline="\n") as fh:
        w = csv.writer(fh, delimiter=";", lineterminator="\n")
        w.writerow(["region", "rank", "average", "first_page", "last_page"])
        w.writerows((r, k, a, p, q - 1) for (r, k, a, p), q in zip(found, [f[3] for f in found[1:]] + [end]))
    print(len(found), "chapters")


if __name__ == "__main__":
    main(*sys.argv[1:3])

"""Extract the ranking table of a GAIRI report by word coordinates.

Plain text extraction shifts rows in these PDFs, so every number is taken from
its position on the page. Offline tool: the site only reads the CSV it writes.

Usage: python -I tools/extract_gairi.py data/raw/oxford data/processed
Needs: pymupdf
"""
import csv, re, sys
import pymupdf

NUM = re.compile(r"^\d{1,3}\.\d{1,3}$")
INT = re.compile(r"^\d{1,3}$")
EDITIONS = {
    2025: dict(
        file="GAIRI-Report-2025.pdf",
        pages=range(59, 69), name=(25, 190), rank=(192, 214), y=(60, 725),
        cols=[257, 315, 373, 431, 489, 547], expect=195,
        fields=["policy_capacity", "ai_infrastructure", "governance",
                "public_sector_adoption", "development_diffusion", "resilience"],
    ),
    2026: dict(
        file="2026-Government-AI-Readiness-Index-Report.pdf",
        pages=range(118, 131), name=(70, 210), rank=(220, 240), y=(100, 540),
        cols=[293, 371, 452, 533, 613, 692], expect=196,
        fields=["policy_capacity", "ai_infrastructure", "governance",
                "public_sector_adoption", "development_diffusion", "resilience"],
    ),
}
# Only names that are long or typeset inconsistently in the source are shortened for display.
DISPLAY = {
    "Bolivia (Plurinational State of)": "Bolivia",
    "Democratic People's Republic of Korea": "North Korea",
    "Democratic Republic of the Congo": "DR Congo",
    "Gambia (Republic of The)": "Gambia",
    "Guinea Bissau": "Guinea-Bissau",
    "Iran (Islamic Republic of)": "Iran",
    "Lao People's Democratic Republic": "Laos",
    "Micronesia (Federated States of)": "Micronesia",
    "Republic of Korea": "South Korea",
    "Republic of Moldova": "Moldova",
    "Russian Federation": "Russia",
    "Syrian Arab Republic": "Syria",
    "United Kingdom of Great Britain and Northern Ireland": "United Kingdom",
    "United Republic of Tanzania": "Tanzania",
    "United States of America": "United States",
    "Venezuela, Bolivarian Republic of": "Venezuela",
    "Viet nam": "Viet Nam",
    "Côte D'Ivoire": "Côte d'Ivoire",
}


def extract(root, cfg):
    doc, out = pymupdf.open(f"{root}/{cfg['file']}"), []
    cols, (y0, y1) = cfg["cols"], cfg["y"]
    for page in cfg["pages"]:
        words = [(w[0], (w[1] + w[3]) / 2, w[2], w[4]) for w in doc[page - 1].get_text("words")]
        cells = []
        for x0, y, x1, t in words:
            if NUM.match(t) and y0 <= y <= y1:
                cx = (x0 + x1) / 2
                k = min(range(len(cols)), key=lambda i: abs(cols[i] - cx))
                assert abs(cols[k] - cx) < 22, (page, t, cx)
                cells.append((y, k, t))
        rows = []
        for y, k, t in sorted(cells):
            if rows and abs(rows[-1]["y"] - y) < 7 and k not in rows[-1]["v"]:
                rows[-1]["v"][k] = t
            else:
                rows.append(dict(y=y, v={k: t}, n=[], r=None))
        for x0, y, x1, t in words:
            if not rows or not y0 - 15 <= y <= y1:
                continue
            row = min(rows, key=lambda r: abs(r["y"] - y))
            d = abs(row["y"] - y)
            if cfg["rank"][0] <= x0 and x1 <= cfg["rank"][1] + 2 and INT.match(t) and d < 8:
                row["r"] = int(t)
            elif cfg["name"][0] <= x0 and x1 <= cfg["name"][1] + 6 and d < 21 and t != "Country" and not NUM.match(t):
                row["n"].append((round(y), x0, t))
        for row in rows:
            name = " ".join(t for _, _, t in sorted(row["n"]))
            assert row["r"] and name and len(row["v"]) == len(cols), (page, row)
            out.append([row["r"], DISPLAY.get(name, name), name] + [row["v"][i] for i in range(len(cols))] + [page])
    assert len(out) == cfg["expect"], len(out)
    assert sorted(r[0] for r in out) == list(range(1, cfg["expect"] + 1)), "rank gaps"
    assert len({r[2] for r in out}) == len(out), "duplicate names"
    return sorted(out)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    raw, dest = sys.argv[1:3]
    for year, cfg in EDITIONS.items():
        rows = extract(raw, cfg)
        with open(f"{dest}/gairi-{year}.csv", "w", newline="\n", encoding="utf-8") as fh:
            w = csv.writer(fh, delimiter=";", lineterminator="\n")
            w.writerow(["rank", "name", "source_name"] + cfg["fields"] + ["pdf_page"])
            w.writerows(rows)
        print(year, len(rows), "rows")

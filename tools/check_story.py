"""Every fact of a story must stand on the page it cites.

Looks up the control words of each fact on its PDF page, and the page of every country in the rows.
Usage: python -I tools/check_story.py data/raw/oxford data/story/central-asia.tsv
       python -I tools/check_story.py data/raw/oxford data/story/regions.tsv
"""
import csv, re, sys
import pymupdf

FILES = {
    "2023": "2023-Government-AI-Readiness-Index-2.pdf",
    "2024": "2024-Government-AI-Readiness-Index.pdf",
    "2025": "GAIRI-Report-2025.pdf",
    "2026": "2026-Government-AI-Readiness-Index-Report.pdf",
    "2026m": "2026-Framework-and-Methodology-Report.pdf",
}
flat = lambda s: re.sub(r"\s+", " ", s.replace("\u200b", "").replace("\u2019", "'").replace("\u2018", "'").replace("\u201c", '"').replace("\u201d", '"')).lower()


def main(raw, story):
    sys.stdout.reconfigure(encoding="utf-8")
    docs, bad, facts = {}, 0, 0
    page = lambda ed, n: flat(docs.setdefault(ed, pymupdf.open(f"{raw}/{FILES[ed]}"))[n - 1].get_text())
    lines = [l.rstrip("\n").split("\t") for l in open(story, encoding="utf-8") if l.strip() and not l.startswith("#")]
    if not any(l[0] == "countries" for l in lines):
        # Facts about regions: the chapter of the region must hold the page.
        chapter = {r["region"]: range(int(r["first_page"]), int(r["last_page"]) + 1) for r in csv.DictReader(open("data/processed/region-chapters.csv", encoding="utf-8"), delimiter=";")}
        assert [(r, k) for r in chapter for k in ("strong", "weak", "new")] == [(l[0], l[1]) for l in lines], "three facts for each region, in order"
        for l in lines:
            assert int(l[3]) in chapter[l[0]], l
        lines = [["fact", *l[2:]] for l in lines]
    names = next((l for l in lines if l[0] == "countries"), ["", ""])[1].split("|")
    pages = {y: {r["name"]: r["pdf_page"] for r in csv.DictReader(open(f"data/processed/gairi-{y}.csv", encoding="utf-8"), delimiter=";")} for y in ("2025", "2026")}
    for l in lines:
        if l[0] == "fact":
            _, ed, n, text, words = l
            facts += 1
            missing = [w for w in words.split("|") if flat(w) not in page(ed, int(n))]
            # Figures of the text itself must be on the page too.
            for num in re.findall(r"\d[\d,.]*\d|\d", text):
                if num not in page(ed, int(n)):
                    missing.append(num)
            bad += bool(missing)
            print("ok " if not missing else "BAD", ed, "p.", n, text[:70], missing or "")
        if l[0] == "row" and l[4]:
            for src in l[4].split(";"):
                ed, nums = src.split(":")
                nums = nums.split(",")
                average = re.search(r"world ([\d.]+)", l[2])
                if ed in pages and l[1] != "text" or l[2].startswith("Rank in"):
                    need = {pages[ed][n] for n in names}
                    gone = need - set(nums)
                    bad += bool(gone)
                    if gone:
                        print("BAD", l[2], "lacks pages", gone)
                for n in nums:
                    page(ed, int(n))
                extra = [n for n in nums if n not in {pages.get(ed, {}).get(c) for c in names}]
                if average and extra:
                    want = float(average[1])
                    found = any(abs(float(x) - want) <= 0.0501 for x in re.findall(r"\d+\.\d\d", page(ed, int(extra[0]))))
                    bad += not found
                    print("ok " if found else "BAD", ed, "p.", extra[0], "world average", want)
    print(f"{facts} facts, {bad} problems")
    return bad


if __name__ == "__main__":
    sys.exit(bool(main(*sys.argv[1:3])))

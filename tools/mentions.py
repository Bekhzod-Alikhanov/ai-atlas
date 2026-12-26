"""On which pages the text of the 2026 report names each country.

Only the body is searched: the contents, the references and the annex with the tables are left out.
Longer names are taken first, so "Guinea" does not count inside "Papua New Guinea".

Usage: python -I tools/mentions.py data/raw/oxford data/processed
"""
import csv, re, sys
import pymupdf

FILE = "2026-Government-AI-Readiness-Index-Report.pdf"
BODY = [p for p in range(4, 99)]  # references start on page 99
# Other spellings that the report may use. The display name and the name in the table are always searched.
ALSO = {
    "Bahamas": ["The Bahamas"], "Bolivia": [], "Bosnia and Herzegovina": ["Bosnia & Herzegovina", "Bosnia"],
    "Brunei Darussalam": ["Brunei"], "Cabo Verde": ["Cape Verde"], "Congo": ["Republic of the Congo", "Republic of Congo"],
    "Czechia": ["Czech Republic"], "DR Congo": ["DRC", "Democratic Republic of Congo"], "Côte d'Ivoire": ["Ivory Coast"],
    "Eswatini": ["Swaziland"], "Kyrgyzstan": ["Kyrgyz Republic"], "Laos": ["Lao PDR"], "Micronesia": ["FSM"],
    "Myanmar": ["Burma"], "North Korea": ["DPRK"], "Russia": [], "Sao Tome and Principe": ["São Tomé and Príncipe"],
    "Slovakia": ["Slovak Republic"], "South Korea": ["Korea", "ROK"], "State of Palestine": ["Palestine"],
    "Syria": [], "Timor-Leste": ["East Timor"], "Türkiye": ["Turkey", "Turkiye"],
    "United Arab Emirates": ["UAE"], "United Kingdom": ["UK", "Britain", "Great Britain", "Northern Ireland"],
    "United States": ["US", "U.S.", "USA"], "Viet Nam": ["Vietnam"], "Naoero": ["Nauru"],
}
# Names that are not the country: masked before the search.
NOT = ["Latin America and the Caribbean", "American Samoa", "South China Sea", "New South Wales", "Gulf of Oman", "Republic of the Union"]


def flat(s):
    s = s.replace("\u200b", "").replace("\u2019", "'").replace("\u2018", "'").replace("\u00ad", "")
    return re.sub(r"\s+", " ", s)


def patterns(rows):
    out = [(n, None) for n in NOT]
    for r in rows:
        for n in {r["name"], r["source_name"], *ALSO.get(r["name"], [])}:
            out.append((n, r["name"]))
    return sorted(out, key=lambda p: -len(p[0]))


def scan(text, pats, hit):
    """Calls hit(country, spelling, context) for every name in a text."""
    for spelling, country in pats:
        rx = re.compile(r"(?<![\w])" + re.escape(spelling) + r"(?![\w])" if not spelling.endswith(".") else r"(?<![\w])" + re.escape(spelling))
        for m in rx.finditer(text):
            if country:
                hit(country, spelling, text[max(0, m.start() - 50) : m.end() + 40])
        text = rx.sub(lambda m: "\u25a1" * len(m[0]), text)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    raw, dest = sys.argv[1:3]
    rows = list(csv.DictReader(open(f"{dest}/gairi-2026.csv", encoding="utf-8"), delimiter=";"))
    doc, pats = pymupdf.open(f"{raw}/{FILE}"), patterns(rows)
    pages = {r["name"]: set() for r in rows}
    log = open(sys.argv[3], "w", encoding="utf-8") if len(sys.argv) > 3 else None
    for p in BODY:
        def hit(country, spelling, context):
            pages[country].add(p)
            if log:
                log.write(f"{country}\t{spelling}\t{p}\t{context}\n")
        scan(flat(doc[p - 1].get_text()), pats, hit)
    with open(f"{dest}/mentions-2026.tsv", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("name\tpages of the PDF where the text of the 2026 report names the country\n")
        for r in rows:
            fh.write(r["name"] + "\t" + ",".join(map(str, sorted(pages[r["name"]]))) + "\n")
    print(sum(bool(v) for v in pages.values()), "of", len(pages), "countries are named;", sum(map(len, pages.values())), "pairs")

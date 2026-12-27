# What a screen reader and a search engine meet: every finished page, read as HTML.
import glob, os, sys
from html.parser import HTMLParser
sys.stdout.reconfigure(encoding="utf-8")
root = sys.argv[1]; pages = sorted(glob.glob(root + "/**/*.html", recursive=True)); names = {os.path.relpath(p, root).replace("\\", "/") for p in pages}
bad, count, titles, abouts = [], 0, {}, {}
VOID = {"meta", "link", "input", "br", "img", "hr", "path", "circle", "line"}
class Page(HTMLParser):
    def __init__(self):
        super().__init__(); self.stack, self.heads, self.ids, self.fields, self.labels, self.links, self.buttons, self.svgs, self.regions, self.lang, self.title, self.about = [], [], [], [], set(), [], [], [], [], "", "", ""
        self.open = []; self.main = 0; self.tables = []
    def handle_starttag(self, t, a):
        a = dict(a); hidden = "hidden" in a or a.get("aria-hidden") == "true" or any(h for _, h in self.stack)
        if a.get("id"): self.ids.append(a["id"])
        if t == "html": self.lang = a.get("lang", "")
        if t == "meta" and a.get("name") == "description": self.about = a.get("content", "")
        if t == "main": self.main += 1
        if t == "label" and a.get("for"): self.labels.add(a["for"])
        inside_label = any(n == "label" for n, _ in self.stack)
        if t in ("input", "select") and not hidden: self.fields.append((a.get("id"), a.get("aria-label") is not None or inside_label))
        if t == "svg" and not hidden: self.svgs.append(a.get("role") == "img" and bool(a.get("aria-label")))
        if t == "table": self.tables.append([0, 0])
        if t == "th" and self.tables: self.tables[-1][0] += 1; self.tables[-1][1] += a.get("scope") in ("col", "row")
        if t in ("h1", "h2", "h3", "a", "button", "title", "option"): self.open.append([t, a, "", hidden])
        if t not in VOID: self.stack.append((t, hidden))
    def handle_startendtag(self, t, a):
        self.handle_starttag(t, a)
        if t not in VOID: self.handle_endtag(t)
    def handle_endtag(self, t):
        if t in VOID: return
        while self.stack:
            n, _ = self.stack.pop()
            if n == t: break
        if self.open and self.open[-1][0] == t:
            n, a, text, hidden = self.open.pop(); text = " ".join(text.split())
            if n == "title": self.title = text
            elif hidden: pass
            elif n[0] == "h" and n[1:].isdigit(): self.heads.append((int(n[1]), text))
            elif n == "a": self.links.append((a.get("href", ""), text or a.get("aria-label", "")))
            elif n == "button": self.buttons.append(text or a.get("aria-label", ""))
    def handle_data(self, d):
        for o in self.open: o[2] += d
def want(page, what, ok, got=None):
    global count; count += 1
    if not ok: bad.append((page, what, got))
found = {}
for f in pages:
    n = os.path.relpath(f, root).replace("\\", "/"); p = Page(); p.feed(open(f, encoding="utf-8").read()); found[n] = p
    want(n, "language", p.lang == "en", p.lang); want(n, "one main", p.main == 1 and "main" in p.ids, p.main)
    want(n, "one first heading", [h[0] for h in p.heads].count(1) == 1 and p.heads[0][0] == 1, p.heads[:3]); want(n, "no jump in headings", all(b[0] - a[0] <= 1 for a, b in zip(p.heads, p.heads[1:])), p.heads); want(n, "headings have words", all(h[1] for h in p.heads))
    want(n, "ids are single", len(p.ids) == len(set(p.ids)), [i for i in p.ids if p.ids.count(i) > 1][:3]); want(n, "fields have names", all(named or i in p.labels for i, named in p.fields), p.fields)
    want(n, "links have words", all(t for _, t in p.links), [l for l in p.links if not l[1]][:3]); want(n, "buttons have words", all(p.buttons), p.buttons); want(n, "drawings are named or hidden", all(p.svgs), p.svgs); want(n, "headings of tables", all(a == b for a, b in p.tables), p.tables)
    want(n, "title", p.title and titles.setdefault(p.title, n) == n, (p.title, titles.get(p.title))); want(n, "description", 40 < len(p.about) < 220 and abouts.setdefault(p.about, n) == n, (len(p.about), p.about))
for n, p in found.items():
    for href, text in p.links:
        if href.startswith(("http", "data:")): want(n, "outside link", href.startswith(("https://oxfordinsights.com/", "https://creativecommons.org/", "data:text/csv")), href); continue
        path, _, mark = href.partition("#"); path = path.partition("?")[0]; there = n if not path else "index.html" if path == "/" else path.lstrip("/")
        if there.endswith(".csv"): want(n, "file", os.path.exists(f"{root}/{there}"), href); continue
        there = there if there in names else there + ".html"; want(n, "link leads somewhere", there in names and (not mark or mark in found[there].ids), href)
for b in bad[:15]: print("BAD", str(b)[:300])
print(count, "checks of", len(pages), "pages, BAD", len(bad))

"""Puts the mockup into one file that can be sent by mail. Usage: python docs/mockups/bundle.py"""
h = lambda f: open("docs/mockups/" + f, encoding="utf-8").read()
page = h("index.html").replace('<link rel="stylesheet" href="mockup.css">', "<style>\n" + h("mockup.css") + "</style>")
page = page.replace('<script src="data.js"></script>', "<script>" + h("data.js") + "</script>").replace('<script src="mockup.js"></script>', "<script>\n" + h("mockup.js") + "</script>")
assert "src=" not in page.split("<body>")[1]
open("docs/mockups/atlas-mockup.html", "w", encoding="utf-8", newline="\n").write(page)
print(len(page.encode()) // 1024, "KB")

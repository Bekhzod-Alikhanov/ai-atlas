# A separate check of the numbers

`bash tools/verify/run.sh` reads the numbers from the live page and from all 196 dossiers and compares them with a calculation in Python. That calculation uses no code of the project: it takes only the tables from `data/processed`.

You need: the built site at `http://127.0.0.1:4173` (`node tools/serve.mjs`), Chrome, Python 3.15 with the packages from `tools/requirements.txt` in the folder `.venv` (the file says how to make it), and `pdftotext`.

| File | What it checks |
|---|---|
| `check_world.py` | home: where each of the 196 dots really stands in the five halls, and all numbers in the texts |
| `check_countries.py` | all 196 country pages: every number, the conclusion in the heading, the places of the dots, the CSV, the links to the neighbours; the slider on four countries |
| `check_regions.py` | the nine region pages and the common one, the story of Central Asia step by step, the large table and its CSV |
| `check_weights.py` | the page of weights after moving sliders and pressing buttons, the colour of the map point by point, who could ever be first, the old links from `old-links.json` |
| `check_dossiers.py` | 196 dossiers: numbers, words, the place of every tick, links, the colour of the wall |
| `check_compare.py` | the comparison after typing names, removing them and opening a link; sorting of all 14 columns both ways, the choice of a region |
| `check_structure.py` | all 212 pages the way a screen reader sees them: headings, names of fields and links, where every link leads |
| `atlas.py` | common calculations for these checks |
| `halls.js` | home: the labels of the five halls in ten window sizes with seven different countries: do they run into each other, the ruler or the caption |
| `overlaps.js` | all country pages and the others at nine widths, from 320 to 1920: is there text on top of text or past the edge of the page |

`tools/reconcile.py` compares the tables with the original PDFs, `tools/check_story.py` the facts of the stories.

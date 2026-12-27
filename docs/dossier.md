# Country dossier, PDF

> On 26 December 2026 the dossier was redone together with the site: three pages in the colour of the region, example [ai-readiness-2026-uzbekistan.pdf](samples/ai-readiness-2026-uzbekistan.pdf), description in [redesign.md](redesign.md). Below is the first version.

25 December 2026. Stage 3, fourth function. Nothing published at that time.

## What it does

The button "Dossier, PDF" at the top right downloads a file about the chosen country. The file is put together in the browser; no server and no print window are needed. Example: [terraces-uzbekistan-2026.pdf](samples/terraces-uzbekistan-2026.pdf).

| Section | What is inside |
|---|---|
| Cover | rank, overall score, the relief with a mark at the published weights |
| How much of the rank is the weights | the rank under six sets of weights, the best and the worst on the map |
| Six pillars | score, world average, rank by the pillar, points lost, rank with +10 points |
| Way to a goal | gaps to the goal, a short and an even plan, the relief after the short plan, whom the country will pass |
| Your scenario | appears if something is raised in the mode "Reforms" |
| What the reports say | facts with pages for the five countries of Central Asia; for all countries an index of pages of the 2026 report |
| Sources, What this is not | PDF pages, the licence, what we calculated, the limits |

The goal is the one chosen in the mode "Goal". All numbers hold for the published weights, even if the weights on the screen were moved.

## How it is built

- **The relief is a vector drawing.** It is not a picture of the screen but a drawing made of polygons. The order from far to near is exact: on a map cut by straight lines, the first line between two cells tells which one is in front. No graphics card is needed.
- **The font Helvetica** exists in every PDF program, so the file is light: from 11 to 167 KB. It has no Cyrillic and no Uzbek letters; those would need a font of our own.
- **The PDF maker** is a separate file of 61 KB that loads at the first click. The first file is ready after about half a second, the next ones after 0.2 s.
- **The index of pages** is collected by `tools/mentions.py`: the text of the 2026 report names 129 of 196 countries. The contents, the references and the tables do not count.

## Checks

- 74 tests passed, no remarks from the linter.
- The relief was compared with an independent ray tracing for three countries: no differences.
- Dossiers of all 196 countries: exactly two pages, no text leaves the margins or runs into other text.
- All 196 files were opened with another program: 16,227 numbers match a separate calculation in Python.
- The file downloaded in Chrome equals the checked one byte by byte.
- The index of pages was made with two different ways of extracting text, no differences.
- The download works without a graphics card, in the flat view and in a window of the size of a phone. If the maker did not load, the page says so and the button can be pressed again.

## An error found

With all weight on the technology pillars, Papua New Guinea and Tonga have exactly equal scores, but the page gave places 163 and 162. Now equal scores share one place, 162. The former modes were checked again after the correction.

## Caveats

- **Licence.** The reports are published under CC BY-SA 4.0, which demands the same licence for adapted works. So the dossier says that it is shared under the same terms.
- The PDF has no tags for screen readers.
- The download was not tested in Safari, in Firefox or on a real phone.

## Screenshots

| | |
|---|---|
| ![1](screens/23-dossier-1.png) | ![2](screens/24-dossier-2.png) |

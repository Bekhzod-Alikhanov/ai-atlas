# The new version of the site

The plan was approved on 26 December 2026, the look is "painted rooms". The work was done in the branch `redesign`.

## Done

**Step 1. Mockups**: [docs/mockups](mockups/README.md).

**Step 2. Home**

| Hall | Question | Screenshot |
|---|---|---|
| 1 | Who is ahead | ![](screens/30-world-score.png) |
| 2 | How regions differ | ![](screens/31-world-regions.png) |
| 3 | What governments are good at | ![](screens/32-world-pillars.png) |
| 4 | What changed in a year | ![](screens/33-world-year.png) |
| 5 | How firm a rank is | ![](screens/34-world-weights.png) |

- One dot, one country. The dots do not disappear, they move between the halls.
- The walls have the paint of the region of the chosen country. The search understands former and short names: Turkey, UK, Ivory Coast.
- The choice is stored in the address: `/?c=kenya`.
- Under every chart is a caption: what is shown, the source, the pages, a caveat.
- `/data`: all 196 countries in one table. `/weights`: the weights and the relief, see step 5.

**Step 3. The country page**: `/country/uzbekistan` and 195 more ready addresses.

| What is on the page | Which question it answers |
|---|---|
| Six rows with all countries | Where the country is strong and weak, is it above its region |
| Six vessels | Where the points are missing |
| Year to year | What the new weights did, and what the new scores did |
| Range of ranks | How much the rank depends on the weights |
| Slider and ladder | Whom the country passes if one pillar rises |
| Similar countries | Whom to compare it with, and how they differ |
| Facts, dossier, CSV, citation | What to take along |

At the bottom are doors to the neighbours in the ranking. The link under the search field and the table of all countries lead here from the home page.

Screenshots: [all of Uzbekistan](screens/36-country-uzbekistan.png), [phone](screens/37-country-phone.png), [Kenya](screens/38-country-kenya.png).

**Step 4. Regions, comparison, data**

| Address | What is there | Screenshot |
|---|---|---|
| `/regions` | Nine walls one after another, all countries on one scale | [39](screens/39-regions.png) |
| `/region/south-and-central-asia` and 8 more | All countries of the region, six pillars against the world, three facts from the report, a file with the numbers | [40](screens/40-region-south-and-central-asia.png) |
| `/story/central-asia` | Central Asia in eight steps: words, a chart and pages side by side | [41](screens/41-story-central-asia.png) |
| `/compare?c=uzbekistan,kazakhstan` | Up to four countries side by side, the choice is stored in the address | [42](screens/42-compare.png), [phone](screens/44-compare-phone.png) |
| `/data` | A table with sorting and a choice of region, `ai-readiness-2026.csv`, the method, what is printed and what we counted, a citation | [43](screens/43-data.png) |

- 27 facts about the regions are in `data/story/regions.tsv`. `tools/check_story.py` found each of them on the named page of the report.
- The averages of the nine regions match the printed ones to 0.01. The home page used to say that the report has no average for Sub-Saharan Africa. It has one on PDF page 88, the caption was corrected.
- The words State and Engine in the story were replaced by the names of the pillars.

**Step 5. Weights, relief, dossier, old links**

| What | How it is now | Screenshot |
|---|---|---|
| `/weights` | Three sliders, six ready mixes with the rank of the country under each, a ladder of ranks around it | [45](screens/45-weights.png) |
| Map of all weights | The flat map is visible at once, the relief rises from it by button. White plaster on a wall in the colour of the region | [46](screens/46-weights-relief.png) |
| Who could be first | France on 58% of the triangle, the United States on 26%, Germany on 15% | |
| Dossier | Three pages in the colour of the region: the same charts as on the country page, then numbers, a goal and sources | [47](screens/47-dossier.png), [file](samples/ai-readiness-2026-uzbekistan.pdf) |
| Old links | The modes of the former site lead to the pages that answer the same question | |

- The words State and Engine and the name Terraces are gone everywhere, also from the names of files and programs. The groups are called Policy and governance, Technology, Resilience.
- The modes Reforms and Goal no longer exist. The slider on the country page replaces the first, the second lives on as the section "What it takes to pass…" of the dossier.
- The second picture of the relief, with the plan, left the dossier. Year to year, the region and similar countries came instead.
- The former laboratory (1409 lines), the calculation in a separate thread and the old styles were removed. They remain in the history of git.
- A small script at the start of the page reads the old links. The list with the expected answers: `tools/verify/old-links.json`.

## Measurements

| What | Value |
|---|---|
| Compressed weight | home 273 KB, country 317, region 263, comparison 315, data 270, story 251, weights 347, of which fonts 69 KB. The relief by button is 743 KB more. Before, 1,168 KB at once |
| First text, 1.6 Mbit/s and processor ×4 | home 1.3 s, country page 1.5 s, comparison 1.7 s, data 1.9 s, weights 2.1 s, no layout shift |
| There, the search starts to work | after 3.1 s, the slider on the country page after 3.7 s, the comparison after 4.2 s, sorting after 3.4 s, weights after 4.8 s |
| Slider of weights | 12 ms per frame, with the relief 12 too, with the processor ×4 22 |
| Dots moving | 89 frames per second, with the processor ×4 79, ×6 62 |

The measurements come from one laptop in Chrome; the slow processor and network were simulated, and our own server sent the files uncompressed, so the real times are shorter. Newer measurements are in [publishing.md](publishing.md#speed). At the start of each move one frame is longer: up to 0.11 s at ×4.

## Checks

- 105 tests (some left together with the old code), no remarks from the linter.
- `tools/verify/check_world.py` reads the place of every dot in every hall and all numbers in the texts from the screen: 3208 numbers match a separate calculation. Four errors planted on purpose were found.
- `tools/verify/check_countries.py` reads all 196 country pages and the slider on four of them: 11,958 checks, no differences. Four planted errors were found.
- `tools/verify/check_regions.py`: regions, story, table and CSV, 1054 checks, no differences. Six planted errors were found.
- `tools/verify/check_compare.py`: the comparison after typing names, removing them and by link, sorting of all 14 columns both ways, 381 checks, no differences.
- `tools/verify/check_weights.py`: the page of weights after 17 changes, the colour of the map in 240 points, the old links, 675 checks. `check_dossiers.py`: all 196 dossiers opened with another program, 13,122 checks, including the place of every tick. No differences, planted errors were found.
- `tools/verify/overlaps.js` looks for text on top of text and past the edge of the page: 212 pages at nine widths, from 320 to 1920. It found collisions with long names, on a tablet and for countries without a move; all were corrected.
- After the audit of 27 December 2026 the text of a hall no longer moves over the exhibits: it rests on the stage and changes together with them. In a low window (a phone on its side, a large zoom) the words stand beside the exhibits. The halls turn without the program too, and without scripts their texts follow one another. `tools/verify/halls.js` looks at every hall with every country in 24 window sizes and at every step of the way down. On the old page it found 127 to 489 kinds of collisions in each window, now none.
- The line in the picture "year to year" joins only what can be compared: the same scores of 2025 under the old and the new weights. No line leads to the rank of 2026.
- Text on all nine walls is not paler than the norm of 4.5:1. Colour blindness: a region always has its name and its place.

## Before the release

**Step 6. Full check, 26 December 2026**

| What | Result |
|---|---|
| Tables 2025 and 2026 against the PDFs, a second reading program | 1365 and 1372 numbers, no differences |
| Regions, printed averages, pages of the chapters | read again, match |
| Facts | 46 of 46 stand on the named pages |
| Structure of 212 pages for a screen reader | 7869 checks: one main heading, names on all fields, every link leads somewhere |
| Keyboard, six pages | the focus is always visible and never covered |
| Windows high contrast, colour blindness, no colour at all | simulated in Chrome, all marks are visible |
| Printing | the walls are not printed, the charts can be read |
| Build from a clean copy, only the 182 files for GitHub | passed, 105 tests, styles and CSV equal the main build byte by byte |
| Personal data, keys and original reports among these files | none |
| Full run on the last build | not a single difference, the check of the package in Chrome passed |

Found and corrected in this step:

- The lower half of the link to the region above the country name could not be clicked: the heading covered it.
- In high contrast the chosen dot, the marks of the comparison and the filling of the vessels disappeared.
- An inexact phrase about the licence came back in the dossier: the 2026 methodology names no licence.
- An unknown address got a page of its own with a search field.

**Not tested:** Safari, Firefox, a real phone, a real screen reader, live visitors. The PDF dossier still has no tags for reading aloud.

**Waiting for others:** the licence of the 2026 methodology (ask Oxford Insights).

## Release

The owner agreed on 26 December 2026. The steps and the way back to the previous version are in [publishing.md](publishing.md).

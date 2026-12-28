# AI Readiness Atlas

[![Site](https://github.com/Bekhzod-Alikhanov/ai-atlas/actions/workflows/site.yml/badge.svg)](https://github.com/Bekhzod-Alikhanov/ai-atlas/actions/workflows/site.yml)

**An interactive atlas of how ready 196 governments are to use AI.** It shows who leads, where each country is strong and weak, what changed in a year, and how much a rank depends on the chosen weights.

**Website: https://ai-atlas-one-silk.vercel.app**

![The home page: 196 governments on a scale from 0 to 100](docs/screens/30-world-score.png)

| | |
|---|---|
| Data | Oxford Insights, Government AI Readiness Index 2026, with the ranks and scores of 2025 for comparison |
| Coverage | 196 governments, 9 regions, 6 pillars |
| Pages | 212 ready-made pages, 196 of them about countries |
| Technology | Rust, Leptos, WebAssembly, WebGPU. No server, no database |
| Checks | more than 38,000 comparisons with a separate calculation in every full run |

**Contents:** [key findings](#key-findings) · [about](#about) · [features](#features) · [tools](#tools) · [links that keep your choice](#links-that-keep-your-choice) · [data](#data) · [how the numbers are made](#how-the-numbers-are-made) · [limits](#limits) · [how it is built](#how-it-is-built) · [run it](#run-it) · [checks](#checks) · [release](#release) · [repository](#repository) · [documents](#documents) · [rights](#rights-and-citation)

## Key findings

1. **The United States leads, and far ahead in AI infrastructure.** It has 82.7 points out of 100 overall. In AI infrastructure it scores 94.1, China comes second with 71.7. Half of all governments score 40 or less overall.
2. **The world is better at rules than at machines.** The average government gets 57.8 points for governance and 35.2 for AI infrastructure. 16 governments score zero on policy capacity.
3. **Averages of regions hide a lot.** East Asia averages 50, but it runs from Singapore at 75 to North Korea at 11.
4. **First place depends on the weights.** Only three governments could ever be first: France under 58% of all mixes of weights, the United States under 26%, Germany under 15%. The United States could stand anywhere from 1st to 60th, France never falls below 8th.
5. **86 governments moved ten places or more in a year.** The new weights alone would have moved only 5 that far. The rest comes from new scores, which also contain new indicators, so it is not pure progress.
6. **Two countries of Central Asia climbed in spite of the new weights.** Kazakhstan rose from 58th to 48th and Uzbekistan from 62nd to 52nd. The new weights alone would have cost them one and two places.

Ranks and scores of the pillars are those of Oxford Insights, 2025 and 2026. Overall scores, averages of pillars, mixes of weights and the effect of the new weights are our calculation, see [how the numbers are made](#how-the-numbers-are-made). A share of the mixes is not a probability.

## About

Every year Oxford Insights publishes an index of how ready governments are for AI: a PDF report with a table of 196 rows. The table makes it hard to see how countries differ and why a rank has moved. The atlas turns it into pages that show this at a glance.

**Who it is for:** researchers and analysts first, and also government teams, journalists and teachers.

**The rules it follows:**

- Nothing is invented or filled in. What the report does not have, the site does not have either.
- Every chart names its source, year, report pages and caveat.
- Numbers that we calculated are marked and explained.
- Years that cannot be compared directly are never joined by a line.

## Features

### Home: the world in five halls

One dot is always one government. As you scroll, the dots do not disappear, they move into the next hall, and the text changes with them. The walls take the colour of the region of the chosen country.

| Hall | The question | What you see |
|---|---|---|
| Score | Who is ahead? | The United States with 82.7 out of 100; half of all countries score 40 or less |
| Regions | How do regions differ? | Averages from 79 in North America down to 27 in the Pacific |
| Pillars | What are governments good at? | Best at rules (57.8), worst at infrastructure (35.2) |
| Year | What changed in a year? | 86 governments moved ten places or more |
| Weights | How firm is a rank? | With other weights, a typical rank could sit anywhere in a range of 34 places |

| Regions | Year to year |
|---|---|
| ![The nine regions](docs/screens/31-world-regions.png) | ![Ranks of 2025 and 2026](docs/screens/33-world-year.png) |

### A page for every country

Each of the 196 countries has a page of its own, for example [Uzbekistan](https://ai-atlas-one-silk.vercel.app/country/uzbekistan) or [Kenya](https://ai-atlas-one-silk.vercel.app/country/kenya).

| Section | What it tells you |
|---|---|
| Six pillars | Where the country stands among all others, above or below its region and the world |
| Missing points | How many points are missing to 100, and in which pillars |
| Year to year | What the new weights did, and what the new scores did |
| Range of ranks | The best and the worst rank under any weights |
| What if | The rank the country would take if one pillar rose |
| Similar countries | Who has the closest set of scores |
| In the report | The pages on which the report names the country |
| Take it with you | A PDF dossier, a CSV row, a ready citation |

![A country page](docs/screens/38-country-kenya.png)

### The other pages

| Page | What is there |
|---|---|
| [`/regions`](https://ai-atlas-one-silk.vercel.app/regions) | The nine regions one after another on the same scale |
| [`/region/south-and-central-asia`](https://ai-atlas-one-silk.vercel.app/region/south-and-central-asia) and 8 more | All countries of a region, its six pillars against the world, three facts from the report |
| [`/compare`](https://ai-atlas-one-silk.vercel.app/compare?c=uzbekistan,kazakhstan,viet-nam) | Up to four countries side by side, as charts and as a table |
| [`/story/central-asia`](https://ai-atlas-one-silk.vercel.app/story/central-asia) | Central Asia in eight steps, with charts and report pages |
| [`/weights`](https://ai-atlas-one-silk.vercel.app/weights) | What other weights would do: sliders, a map and a 3D relief |
| [`/data`](https://ai-atlas-one-silk.vercel.app/data) | The whole table, the CSV file, the method and its limits |

| Comparison | The relief of all weights |
|---|---|
| ![Three countries compared](docs/screens/42-compare.png) | ![The relief of all weights](docs/screens/46-weights-relief.png) |

## Tools

| Tool | Where | What it does |
|---|---|---|
| **Country search** | almost everywhere | Understands former and short names: Turkey, UK, Ivory Coast |
| **What if** | country page | Raise one pillar with a slider: the site works out the new score and shows whom the country would pass. A scenario, not a forecast |
| **Your own weights** | `/weights` | Three sliders that always add up to 100%. Six ready mixes, such as "As in 2025" and "All three equal" |
| **Map of all weights** | `/weights` | Every point of the triangle is one mix of weights, the shade shows the rank of the country |
| **3D relief** | `/weights`, by button | The same map in three dimensions: the higher, the better the rank. You can turn it |
| **Comparison** | `/compare` | Up to four countries, the widest gaps come first |
| **Sorting and filter** | `/data` | By any of the 14 columns, filter by region |
| **PDF dossier** | country page | Three A4 pages with charts, numbers and sources. The file is made in the browser. [Example](docs/samples/ai-readiness-2026-uzbekistan.pdf) |
| **CSV** | data, country, region, comparison | Opens in Excel, every row carries its source and licence |
| **Ready citation** | data, country, region, comparison | Copied with one button, with the report pages |

![A country dossier, three pages](docs/screens/47-dossier.png)

## Links that keep your choice

Your choice is stored in the address of the page, so any view can be sent as a link.

| Link | What opens |
|---|---|
| `/?c=kenya` | The home page with Kenya chosen |
| `/compare?c=uzbekistan,kazakhstan,viet-nam` | A comparison of three countries |
| `/country/uzbekistan?r=2:60#what-if` | "What if" with the second pillar raised to 60 points |
| `/weights?c=uzbekistan&w=50-30-20` | The weights of the three groups in percent: policy and governance, technology, resilience |
| `/weights?c=uzbekistan&relief` | The page with the 3D relief already up |

Pillar numbers for `r`: 1 policy capacity, 2 AI infrastructure, 3 governance, 4 public sector adoption, 5 development & diffusion, 6 resilience.

## Data

### Source

The reports of the [Oxford Insights Government AI Readiness Index](https://oxfordinsights.com/ai-readiness/). Ranks and scores were read directly from the tables of the PDFs. The full list of reports with licences and checksums: [data/SOURCES.md](data/SOURCES.md).

### Six pillars

Each pillar is scored from 0 to 100. The authors changed the weights in 2026.

| Pillar | In plain words | Weight 2025 | Weight 2026 | World average |
|---|---|---|---|---|
| Policy capacity | Is there a plan, with money and people behind it? | 10% | 10% | 41.6 |
| AI infrastructure | Are there computers, networks and good data? | 25% | 30% | 35.2 |
| Governance | Are there clear rules that protect people? | 15% | 10% | 57.8 |
| Public sector adoption | Does the government use digital tools and AI itself? | 15% | 10% | 54.5 |
| Development & diffusion | Are there AI companies, skills and users? | 25% | 25% | 35.3 |
| Resilience | Can society handle the shocks and the risks? | 10% | 15% | 49.3 |

### Nine regions

| Region | Governments | Average score | Leader |
|---|---|---|---|
| North America | 2 | 79.16 | United States, 1st |
| Western Europe | 24 | 66.01 | France, 2nd |
| Eastern Europe | 21 | 53.71 | Poland, 24th |
| East Asia | 18 | 50.02 | Singapore, 6th |
| Middle East and North Africa | 20 | 42.63 | Israel, 21st |
| South and Central Asia | 17 | 42.62 | India, 23rd |
| Latin America and the Caribbean | 33 | 36.67 | Brazil, 27th |
| Sub-Saharan Africa | 48 | 28.38 | Kenya, 66th |
| Pacific | 13 | 26.60 | Australia, 14th |

### Tables in this repository

| File | Rows | What is inside |
|---|---|---|
| [`gairi-2026.csv`](data/processed/gairi-2026.csv) | 196 | Rank, six scores, report page |
| [`gairi-2025.csv`](data/processed/gairi-2025.csv) | 195 | The same for 2025 |
| [`regions.csv`](data/processed/regions.csv) | 196 | The region of every country |
| [`region-chapters.csv`](data/processed/region-chapters.csv) | 9 | Printed averages and the pages of the chapters |
| [`mentions-2026.tsv`](data/processed/mentions-2026.tsv) | 196 | The pages on which the report names a country |
| [`central-asia.tsv`](data/story/central-asia.tsv), [`regions.tsv`](data/story/regions.tsv) | 46 facts | Facts for the stories, each with its report page |

### The file for download

[`ai-readiness-2026.csv`](https://ai-atlas-one-silk.vercel.app/ai-readiness-2026.csv): 196 rows, 16 columns, UTF-8.

| Columns | Where they come from |
|---|---|
| `government`, `region`, `rank_2026`, `rank_2025`, `pdf_page` | the reports |
| `policy_capacity`, `ai_infrastructure`, `governance`, `public_sector_adoption`, `development_diffusion`, `resilience` | the 2026 report |
| `score_2026_calculated`, `best_rank_any_weights_calculated`, `worst_rank_any_weights_calculated` | our calculation |
| `source`, `licence` | source and licence |

## How the numbers are made

| Number | Whose | How |
|---|---|---|
| Rank 2025 and 2026 | report | Printed |
| Scores of the six pillars | report | Printed with two decimals |
| Overall score | **ours** | The six scores multiplied by their weights and added up. The table of the report has none |
| Rank by one pillar | **ours** | From the printed scores |
| Missing points | **ours** | Weight of the pillar × points missing to 100 |
| Best and worst rank | **ours** | Over all possible weights of three groups of pillars. Inside a group the proportions stay as in the report |
| Year to year | **ours** | The scores of 2025 under the weights of 2026. This separates the effect of the new weights from that of the new scores |
| Similar countries | **ours** | The smallest difference in the six pillars, taking the weights into account |
| What if | **ours** | One score changes, all other countries stay where they are |

**Found an error?** Tell us with the [form for errors in the data](https://github.com/Bekhzod-Alikhanov/ai-atlas/issues/new?template=data-error.yml): country, number and page of the report.

**How exact is it:** our overall score repeats 192 of the 196 printed ranks. The other four (Poland and Belgium, Antigua and Barbuda and Nicaragua) differ by one place, because the scores are printed rounded.

**The range of ranks is exact, not sampled on a grid.** Every rival divides the triangle of weights with a straight line: ahead on one side, behind on the other. All the lines together give the exact map of ranks.

## Limits

- **A better rank is not the same as progress.** The weights and some of the indicators changed between 2025 and 2026. The report itself asks to compare years with caution (PDF page 98).
- **Close neighbours are not really apart.** Singapore, China and South Korea are within 0.05 points.
- **Some of the data are estimates.** The authors of the index estimated 6.6% of the data points of 2026 (PDF page 8).
- **The index compares, it does not measure.** It ranks countries by the criteria of one edition, not by readiness in general.
- **The three groups of pillars on the page of weights are ours**, not a division by Oxford Insights.

## How it is built

All pages are prepared in advance and stored on the hosting as ordinary files. A program runs in the browser only where the visitor changes something.

```mermaid
flowchart TD
  A["Oxford Insights reports, PDF"] -->|"Python, PyMuPDF"| B["Tables, CSV and TSV"]
  B --> C["crates/core: ranks, regions, calculations"]
  C --> D["src: pages in Leptos"]
  C --> E["crates/relief: 3D relief in wgpu"]
  D --> F["212 ready-made HTML pages"]
  D --> G["Parts of the program, WebAssembly"]
  E --> G
  F --> H["GitHub Actions: tests and a check in Chrome"]
  G --> H
  H --> I["Vercel"]
  B -->|"separate calculation in Python"| J["Comparison of all numbers"]
  F --> J
```

### What it is made of

| Part | Made with |
|---|---|
| Language | Rust 1.101, edition 2024 |
| Pages and interactivity | Leptos 0.9.0-rc2, ready-made pages with interactive "islands" |
| 3D | wgpu 31: WebGPU, and WebGL 2 where it is missing |
| PDF dossier | pdf-writer 0.16 |
| Design | one CSS file, no third-party libraries |
| Fonts | Piazzolla and Commissioner, served by the site itself |
| Build | cargo-leptos 0.3.14, wasm-opt, Node.js 26 |
| Data checks | Python 3.15, PyMuPDF 2.3, NumPy 2.5 |
| Hosting | Vercel, released through GitHub Actions |

About 9,500 lines of Rust. All programs and all 311 libraries with their versions: [docs/versions.md](docs/versions.md).

### How a page works

- **Text and charts do not need the program.** They are already written into the HTML, the charts are SVG.
- **Each page loads only its own parts of the program.** The page lists them itself, so they load at once.
- **The 3D part loads by button.** It is about 0.7 MB more and is not downloaded without a click.
- **Files stay in the browser for a year.** The folder name carries a fingerprint of the contents, so a new version always has a new address.
- **The next page loads early**, while the mouse rests on its link. This works in Chrome and Edge.

### Speed

Weight of a page on the first visit, live site, 27 December 2026:

| Home | Country | Region | Comparison | Data | Weights |
|---|---|---|---|---|---|
| 277 KB | 321 KB | 270 KB | 337 KB | 278 KB | 352 KB |

On a simulated slow phone (processor four times slower, network 1.6 Mbit/s), going from the home page to the page of weights shows text after about 0.6 seconds and has everything loaded after about one second. Measurements and conditions: [docs/publishing.md](docs/publishing.md#speed).

### Security and privacy

- The site sets no cookies, writes nothing into the browser's storage and collects no statistics.
- The pages contact no other servers: fonts, program and data are on the site itself.
- A strict content security policy forbids everything that is not explicitly allowed. Inline scripts are allowed by their hash.
- Search engines are kept out for now by a `noindex` tag.

### Accessibility

- Works with the keyboard, the focus is always visible.
- Colour is never the only sign: a region always has its name and its own place.
- Text on all nine wall colours has a contrast of at least 4.5:1.
- Reduced motion, Windows high contrast and printing are supported.
- The layout is checked at widths from 320 to 1920 pixels.

## Run it

**You need:** Rust 1.101.0 with the target `wasm32-unknown-unknown`, cargo-leptos 0.3.14, Node.js 22 or newer. On Windows, use Git Bash.

```bash
rustup target add wasm32-unknown-unknown
bash tools/build.sh      # builds into target/site
node tools/serve.mjs     # http://localhost:4173
```

No environment variables, keys or database are needed.

## Checks

```bash
cargo test --workspace --features ssr                 # 107 tests
node tools/package.mjs && node tools/smoke.mjs --3d   # 23 checks in a real Chrome
bash tools/verify/run.sh                              # all numbers against a separate calculation
```

The last command reads the numbers from the finished pages and compares them with a calculation in Python that uses no code of the project. It needs Chrome, `pdftotext` and the packages from [tools/requirements.txt](tools/requirements.txt).

| What is compared | Checks |
|---|---|
| Home: the place of every dot and the numbers in the text | 3,208 |
| 196 country pages | 11,958 |
| 196 PDF dossiers | 13,122 |
| Regions, story, table | 1,054 |
| Comparison and sorting | 381 |
| Weights, map, old links | 675 |
| Structure of 212 pages: headings, labels, links | 7,869 |

Text on top of other text is looked for separately: in 23,520 views of the halls of the home page (every country, 24 window sizes), at every step of the way down, and in 2,130 views of the other pages.

The tables themselves were read from the PDFs with two different programs: 1,365 numbers for 2025 and 1,372 for 2026, no differences. How to repeat it: [docs/reconciliation.md](docs/reconciliation.md).

**Not tested yet:** Safari, Firefox, a real phone, a real screen reader.

## Release

[GitHub Actions](.github/workflows/site.yml) runs the tests, builds the site and opens it in Chrome on every push to `main`. A version reaches the live site only by button: Actions → Site → Run workflow → `production`. If a single check fails, nothing is released.

The steps, and how to go back to the previous version: [docs/publishing.md](docs/publishing.md).

## Repository

| Folder | What is inside |
|---|---|
| [`crates/core`](crates/core) | Data, ranks, regions and all calculations. No browser, no graphics |
| [`crates/relief`](crates/relief) | The relief of weights, for the screen and for paper |
| [`src/pages`](src/pages) | The pages |
| [`src/dossier`](src/dossier) | The PDF dossier |
| [`src`](src) | The interactive parts: search, sliders, comparison, sorting |
| [`style`](style), [`public`](public) | Design, fonts, icon |
| [`data`](data) | Tables, facts and the list of sources |
| [`tools`](tools) | Build, packaging, data extraction, checks |
| [`docs`](docs) | Decisions, measurements, checks, screenshots |

## Documents

| Document | About |
|---|---|
| [The new version of the site](docs/redesign.md) | What the redesign did, with screenshots and measurements |
| [How to publish](docs/publishing.md) | Release, going back, speed |
| [Versions of all software](docs/versions.md) | Programs and libraries, ours and the latest |
| [Checking the numbers](docs/reconciliation.md) | How the numbers were checked and what was found |
| [Data audit](docs/data-audit.md) | What the reports of 2019–2026 contain and what can be compared |
| [Sources](data/SOURCES.md) | Reports, licences, checksums |

The other files in `docs` describe the first version of the site and are kept as history.

## Rights and citation

- **Code:** [MIT](LICENSE). Use it freely, also in products, and keep the copyright notice.
- **Data:** Oxford Insights, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), transformed by us. The tables in the folder `data`, the CSV files, the dossiers and the screenshots are shared under the same licence: name Oxford Insights, say what you changed, keep the licence. The MIT licence does not cover them.
- **The 2026 methodology** names no licence, so the file itself is not included here.
- **Fonts:** SIL Open Font License 1.1.
- Oxford Insights has not endorsed this project and took no part in it.

To cite the atlas, use the button **Cite this repository** at the top right of this page. To cite the data:

> Grau, G., Brouwer, J., Teather, N., Slack, O., Williamson, H. and Avelar, B. (2026), *Government AI Readiness Index 2026*, Oxford Insights. Overall scores, ranges and table: AI Readiness Atlas, https://ai-atlas-one-silk.vercel.app/data.

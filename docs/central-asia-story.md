# The story of Central Asia

25 December 2026. Stage 3, third function. Nothing published at that time.

Since December 2026 the story lives on its own page `/story/central-asia`, without the relief: words, a chart and pages side by side. Below is the former look, which no longer exists.

## What it does

The fourth mode on the right, "Story". The relief of one country sinks into a sheet, the sheet parts into five, and five reliefs rise on the same scale: Kazakhstan, Uzbekistan, Kyrgyzstan, Tajikistan, Turkmenistan. On each of them the mark walks to the corner of the map that the step speaks about.

| Step | About | Main number |
|---|---|---|
| 1. Two neighbours near the top quarter, three far below | Two heights in one region | 48, 52, 107, 122, 171 |
| 2. Four of the five rose in a year, Turkmenistan fell | A rise in spite of the new weights | Kazakhstan 58 → 59 → 48, Uzbekistan 62 → 64 → 52 |
| 3. The government pillars lift the leaders | If only the government pillars counted | Uzbekistan 15, Kazakhstan 23 |
| 4. The technology pillars pull them down | If only the technology pillars counted | four of the five stand lower |
| 5. Large data centres are promised | Promises, not capacity yet | 45,000 GPUs, 6 billion dollars |
| 6. One law, two strategies, two announcements | A law in Kazakhstan, strategies of the neighbours | the first AI law of the region |
| 7. Big training plans, few digital skills | Training plans and digital skills | none of the five among the first hundred |
| 8. The same ten points lift the lowest most | +10 points of infrastructure for each | Kazakhstan +6 places, Turkmenistan +16 |

The name of a country in the table opens it in the mode "Goal". Direct link to the story: `/?story`.

## Where the facts come from

- The story is stored in [data/story/central-asia.tsv](../data/story/central-asia.tsv). Every fact names the report, the PDF page and the words that must stand on it.
- `tools/check_story.py` opens the PDF and looks for these words and all numbers of the fact on the named page. Now: 19 facts, 0 errors.
- Sources: the reports of 2023, 2024, 2025 and 2026 and the 2026 methodology.
- Lines marked "our count" were calculated by us from the published tables.
- The link leads to the official page of the edition, the PDF page is named beside it. Oxford Insights hands out the files through a form, so there are no direct links to the PDFs.

## Caveats

- 2025 and 2026 are not joined into a trend. Step 2 separates the effect of the weights and says that the rest is not pure progress.
- Step 5 calls promises promises. "Not named" only means that the country is not mentioned on pages 79 and 80.
- Step 8 is a scenario, not a forecast.
- The arrangement on the stage is not a map. This is written below the stage.

## Screenshots

| | |
|---|---|
| ![1](screens/14-story-1.png) | ![2](screens/15-story-2.png) |
| ![3](screens/16-story-3.png) | ![4](screens/17-story-4.png) |
| ![5](screens/18-story-5.png) | ![6](screens/19-story-6.png) |
| ![7](screens/20-story-7.png) | ![8](screens/21-story-8.png) |

Phone: [screenshot](screens/22-story-phone.png).

## Checks

- 59 tests passed, no remarks from the linter. A test compares the numbers in the sentences with the table.
- 115 numbers on the screen match a separate calculation in Python.
- The three former modes were checked again, no differences.
- The keyboard, the mode without animation, WebGL2 and the flat view work: five small maps instead of the reliefs.

## Speed

| What was measured | Result |
|---|---|
| Six moves between steps, WebGPU | middle frame 11.1 ms (90 per second), the longest 14 ms |
| The same, WebGL2 | middle 11.1 ms, the longest 12 ms |
| Entering the story | one frame of 22 ms |
| Script and WASM of the page, gzip | 264 KB (was 243) |
| 3D, gzip | 746 KB |

## Open points

- **A line one pixel wide.** In WebGPU, at some window sizes (for example 1200×850 and 1202×850), a thin broken line shows on the left of the screenshots. It is an exact copy of pixels from another place of the frame, shifted by whole tiles of 32 pixels; WebGL2 does not have it. It looks like a fault of the graphics driver or of the screen capture, but this is not proven. It should be looked at on another computer.
- Safari, Firefox, a real phone, a screen reader and a weak laptop were not tested.
- The text of the story is only in English.

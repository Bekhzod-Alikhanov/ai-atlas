# A critical review

25 December 2026. Stage 4, about the first version of the site. The role: a strict jury of a design award that sees the product for the first time.

## How it was looked at

Four modes on screens of 1440×900, 1920×1080, 820×1180 and 390×844. Measurements with a processor slowed down 4 and 6 times and with a weak mobile network (1.6 Mbit/s, delay 150 ms). An automatic check of contrast, sizes of buttons and headings. The behaviour of an impatient user: quick clicks one after another.

## Weak points

### Critical

| No. | What is wrong | Evidence |
|---|---|---|
| 1 | The relief loses the reform if the country is changed quickly and a pillar is raised | The rank on the screen is 38th, but the relief has no new sheets |
| 2 | If a file did not load, the page breaks silently | The buttons are visible but do not work, there is no message |

### Serious

| No. | What is wrong | Evidence |
|---|---|---|
| 3 | The first screen does not say what this is and what for | Neither the question of the product nor the source of the data; "State" and "Engine" without an explanation |
| 4 | The hero is small | The relief takes about a third of the width of a 1440 screen, with emptiness around it |
| 5 | Jerks on a weak processor | Reform slider: 21 frames per second when slowed down ×4, 11 at ×6 |
| 6 | On a slow network the buttons are dead for 5 seconds | The page is visible after 0.9 s, the buttons work after 4.5–5 s, nothing shows that it is loading |
| 7 | The layout jumps while loading on a phone | A shift of 0.192, up to 0.1 is considered good |
| 8 | The result cannot be shared | The address does not change, "Back" leaves the site |

### Minor

| No. | What is wrong |
|---|---|
| 9 | The dossier button stands among the switches of the view |
| 10 | The reset button "Published weights" reads like a label |
| 11 | After `?flat` the button "Flat map" does not bring the relief back |
| 12 | The 3D loads even when data saving is on |
| 13 | The label "Published weights" touches the mark in the view from above |
| 14 | Country names in the table of the story are lower than 24 pixels, hard to hit with a finger |

## What was corrected

| No. | Before | After |
|---|---|---|
| 1 | The reform got lost | The logic of movement moved to [motion.rs](../src/motion.rs) and is covered by tests. The relief after quick clicks equals that of the page opened by its address: 0 different pixels out of 1,296,000 |
| 2 | Silent breakage | A red line "Part of the page did not load…", the buttons are dimmed ([screenshot](screens/28-failed-load.png)) |
| 3 | Unclear what this is | The question of the product at the top, the question of every mode under the buttons, explanations at the corners of the relief, a line with the source and a caveat ([screenshot](screens/25-first-screen-after-review.png)) |
| 4 | The relief is small | 16% wider in a 1440 window (495 → 573 pixels). The camera works out the space from the real edges of the panels |
| 5 | Jerks | A Web Worker cuts the geometry. Reform slider: 56 frames per second at ×4 (was 21), 33 at ×6 (was 11). Flat map at ×4: 84 (was 12) |
| 6 | Dead buttons on a slow network | The buttons are dimmed, with the line "Loading the controls" beside them. The time itself did not get shorter: 4.9 s |
| 7 | Jumping layout | A shift of 0.023 (was 0.192) |
| 8 | Cannot be shared | The address keeps the country, mode, weights, reforms, goal, step of the story and view. "Back" returns to the previous step, there is a button "Copy link" |
| 9 | The dossier among the switches | The dossier and the link stand apart, at the top right |
| 10 | The reset looks like a label | "Back to published weights", hidden while there is nothing to reset |
| 11 | `?flat` did not bring the relief back | The 3D loads when the flat map is switched off for the first time |
| 12 | Data saving | The 3D waits for a click, with an explanation beside it |
| 13 | Labels touched marks | Moved apart. The circle "2025 split" stands exactly at its point on three screen sizes |
| 14 | Small targets | Buttons in the table of the story are at least 24 pixels high. Only links inside text are lower |

## Check after the corrections

- 84 tests pass, no remarks from clippy.
- The numbers on the screen were compared with a separate calculation in Python: 60 random countries with weights, 6 walks, 16 reforms, 18 goals with two plans, 8 steps of the story. No differences.
- 196 dossiers: 16,227 numbers, no differences.
- No contrast below 4.5:1, no buttons without a name, no text smaller than 12 pixels.
- The story on the full screen: 11.1 ms per frame (90 Hz), at ×4 the longest frame is 22 ms.

All measurements come from one laptop in Chrome. The browser emulates the slow processor; this is not a real weak computer.

## What was left

1. **Font.** Bahnschrift exists only in Windows. On a Mac and on phones the page looks different. A font file of our own with Cyrillic is needed.
2. **Russian and Uzbek.** The place for translations exists, the texts do not. The section "How to read it" is still written directly into [app.rs](../src/app.rs).
3. **Other indexes.** The core knows only the 2026 table of Oxford Insights. UN EGDI and CAIDP need adapters.
4. **Slow network.** The relief appears after 15.7 s (1.6 Mbit/s, processor ×4). Until then the flat map works.
5. **Not tested:** Safari, Firefox, a real phone, a screen reader.
6. **The PDF has no tags** for screen readers.
7. **The licence of the 2026 methodology** is not named in the source.
8. **A line one pixel wide** in WebGPU at some window widths, for example 1202×850. The cause was not found.

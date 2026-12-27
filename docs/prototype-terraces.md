# The prototype "Terraces": the cliff of the United States and the plateau of France

24 December 2026. Stage 2. Data: 2026, 196 countries. Nothing was published. The first version of the site grew out of this prototype; the redesign replaced it.

## What it shows

A point on the ground is a set of weights, the height shows the rank of the country under these weights. One sheet of the model equals one place.

| Step | What you see | Number |
|---|---|---|
| 1. Summit | The United States with the published weights 30 / 55 / 15 | 1st |
| 2. Cliff | A walk to the corner "only the government" | 60th; on the way 59 countries pass the United States, not one place is won back |
| 3. Plateau | The relief melts into that of France | from 1st to 8th on the whole map |
| 4. First places | Who is first at every point of the map | France 58%, United States 26%, Germany 15% |

Besides these two, any of the 196 countries works.

## How it is built

**The relief is exact, not approximate.** Every rival draws one straight line across the map: on one side it is ahead, on the other behind. All the lines together cut the map into flat pieces, and every piece has one rank. So every edge of a terrace belongs to a certain country, and the interface names it.

**Melting.** For a pair of countries a common division of the map is built. Every point has both heights, and the movement goes from one to the other without tears. The wave runs from the mark of the user.

**The three groups are ours**, not those of Oxford Insights: the state (policy capacity, governance, public sector adoption), the engine (AI infrastructure, development & diffusion), resilience. Inside a group the published proportions are kept.

**Accessibility.** Before any script runs, the page already has a flat map. It also serves as a full replacement for the 3D. There are a profile of the walk, sliders, keyboard control and a table of all overtakings. With animation switched off the mark is at its place at once.

## Screenshots

| | |
|---|---|
| ![Summit](screens/1-summit.png) | ![Cliff](screens/2-drop.png) |
| ![Plateau](screens/3-plateau.png) | ![First places](screens/4-first-places.png) |

## Measurements

Computer: Snapdragon X Elite, Adreno X1-85, 90 Hz screen. Chrome in the background, the whole scenario in 13 seconds. Size of the picture 2850×1352 pixels.

| Mode | Middle frame | 99% of frames not longer than | Longest frame |
|---|---:|---:|---:|
| WebGPU | 11.1 ms (90 per second, the limit of the screen) | 11.4 ms | 14 ms |
| WebGL2 | 11.1 ms (90 per second, the limit of the screen) | 11.3 ms | 300 ms, once |
| WebGPU without a frame limit | 2.5 ms | 7.1 ms | 252 ms, once |
| Window of the size of a phone, same computer | 11.1 ms | 11.5 ms | 22 ms |

Building the relief of one country takes 1–3 ms, the move between two countries up to 12 ms in the worst pair that was checked. With such numbers a separate Web Worker is not needed. (In stage 4 it came after all: on a processor slowed down four times the reform slider gave 21 frames per second.)

| What is loaded | Compressed (gzip) |
|---|---:|
| HTML with the ready map and tables | 23 KB |
| Styles | 3 KB |
| Script and WASM of the page | 198 KB |
| 3D, a separate file after the first picture | 816 KB |

First picture after 0.35–0.39 s. The server was local, so the network is not part of this number.

## Checks

- 20 tests passed, no remarks from the linter.
- The height of every piece was compared with the rank counted over all 196 countries.
- The numbers on the screen were compared with a separate calculation in Python: 48 ranks in the table, 15 tables of overtakings, 15 values after moving sliders. No differences.
- With the published weights 192 of 196 ranks match. The other four differ by one; the mark always shows the published rank.
- Works without scripts, without a graphics card (flat map), with the keyboard and with animation switched off.

## What the prototype does not prove

- **Safari and Firefox were not tested.** Only Chrome was.
- **A real phone was not tested**, only a window of that size.
- **60 frames on a weak laptop are not proven.** The graphics card of this computer is stronger than average.
- **A screen reader was not tested.** Labels and tables exist, nobody has listened to them.
- **The font Bahnschrift exists only in Windows.** Other systems show a similar one. The product needs a font of its own with Cyrillic and Uzbek Latin letters.
- **There is no Russian or Uzbek text.** The place for it is ready, but some labels are still written directly into the markup.
- **The file of the 2026 methodology names no licence.** The weights are used as facts; this has to be cleared up before publishing.
- **Leptos 0.9 is still rc2.** The versions are pinned.

## Running it

Build (Git Bash): `bash tools/build.sh`. The result, the folder `target/site`, is ordinary files without a server.

Addresses for checking: `/?webgl` switches on the fallback, `/?flat` shows the flat map, `/?bench` plays the scenario and records measurements. To repeat the measurements: `node tools/bench.mjs`.

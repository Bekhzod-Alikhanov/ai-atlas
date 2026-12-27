# The reform simulator

25 December 2026. Stage 3, first function. Nothing published at that time. The mode no longer exists; the slider "What if" on the country page replaced it.

## What it does

The switch "Weights / Reforms" on the right. The user raises any of the six pillars of the chosen country, and new sheets of another colour settle on the relief.

| Element | What it shows |
|---|---|
| New sheets | how many places were gained and under which weights |
| Notches below the scale | every notch is one more country passed |
| Large number | the rank in the scenario, with the former rank beside it |
| "Higher on 89% of the map" | the share of the map of weights where the country gains at least one place |
| Chart below | how the rank changes while the chosen pillar rises, and who is next |
| Table | all countries passed, the score needed and how many points to add |

Example. Uzbekistan, AI infrastructure 39.8 → 49.8: score 57.03 → 60.03, rank 52 → 45. The last country passed is Uruguay, the next is Viet Nam at 50.3.

## Rules of the calculation

- The new score of a pillar is multiplied by its weight. There are no other assumptions.
- The other countries stand still. In reality they change too.
- A pillar cannot be lowered below the published score or raised above 100.
- It is a scenario, not a forecast. The index does not say which policy brings the gain, how soon and at what price. The page says so.
- The mode "Who is first" shows only the published scores, so it is hidden in a scenario.

## Screenshots

| | |
|---|---|
| ![Start](screens/5-reform-start.png) | ![Infrastructure](screens/6-reform-infrastructure.png) |
| ![Resilience](screens/7-reform-resilience.png) | ![Phone](screens/8-reform-phone.png) |

## Checks

- 40 tests passed, 20 of them new. No remarks from the linter.
- 16 scenarios for 16 countries were compared on the screen with a separate calculation in Python: rank, score, former rank and the table of overtakings. No differences. Eritrea with 100 points in all pillars (1st place) is one of them.
- The mode of weights was checked again: 48 ranks, 15 tables, 15 live values, no differences.
- The keyboard, the mode without animation, WebGL2 and the flat map work.

## Speed

The same computer: Snapdragon X Elite, 90 Hz screen, picture 2850×1352.

| What was measured | Result |
|---|---|
| Dragging the slider for 4 seconds, first version | 172 frames, about 43 per second |
| The same, final version | 336–344 frames, about 85 per second; at most 5% of the frames are twice as long |
| Processor time per frame while the relief is rebuilt | was 8–10 ms, now 5–6 ms |

The reasons for the slowness: needless memory allocation while cutting the map, and redrawing the invisible flat map. Both were removed.

| What is loaded | Compressed (gzip) |
|---|---:|
| HTML | 24 KB |
| Script and WASM of the page | 212 KB |
| 3D, a separate file | 741 KB (was 816) |

## Not tested

Safari, Firefox, a real phone, a screen reader. Dragging was not measured on a weak laptop.

To repeat the measurement: `node tools/bench.mjs --drag "http://127.0.0.1:4173/?a"`.

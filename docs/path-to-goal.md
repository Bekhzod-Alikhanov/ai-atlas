# The way to a goal

25 December 2026. Stage 3, second function. Nothing published at that time. The mode no longer exists; its idea lives on in the dossier.

## What it does

The third mode on the right, "Goal". The user chooses a country to aim at. Its relief stands as clear glass above the relief of the user's own country, and new sheets fill the space under the glass.

| Element | What it shows |
|---|---|
| Three suggestions: near, middle, far | the most similar countries ahead; any country that stands higher can be chosen |
| Diamond on the scale | the score of the goal in this pillar |
| Outline on the scale | how much to raise by the plan; the filling shows how much is done |
| "2.67 points behind" | how many points of the overall score are lost in this pillar |
| Shortest / Even | two plans: a short one and an even one |
| "the goal still leads on 64% of the map" | where the goal stays ahead under other weights |
| Table | all numbers and both plans side by side |

The plan can be continued by hand: it is kept when moving to "Reforms".

## Example: Uzbekistan and Viet Nam

Viet Nam is 44th and leads by 3.16 points. AI infrastructure accounts for 2.67 of them. In governance Uzbekistan is ahead by 1.20.

| | Short | Even |
|---|---|---|
| What to raise | infrastructure 39.8 → 48.7; development 47.4 → 49.4 | infrastructure → 46.0; public sector → 85.2; development → 49.8; resilience → 51.8 |
| Sum of points | 10.9 | 13.7 |
| Rank | 44 | 44 |
| Viet Nam still leads on | 64% of the map of weights | 50% of the map of weights |

The short plan costs fewer points but depends more on the published weights.

## Rules

- **The gap** in a pillar is the difference of the scores times the weight. The sum of the six gaps is exactly the difference of the overall scores.
- **A plan** raises only pillars that lag behind, and not above the level of the goal: somebody has already reached that level. Exception: a fraction of a point, to pass and not only to draw level. A plan ends 0.01 above the goal.
- **The short** plan begins with the pillars that weigh most. **The even** one closes the same share of every gap.
- **Suggestions** are looked for among countries up to 3, 8 and 15 points ahead. The one whose six pillars differ least is taken (weighted root mean square). The measure and the limits are ours, not those of Oxford Insights.
- The goal stands still. Points say nothing about cost, time and difficulty. The page says so.
- The United States has no goal: with the published weights nobody is ahead.

## Screenshots

| | |
|---|---|
| ![Viet Nam](screens/9-goal-viet-nam.png) | ![Czechia](screens/10-goal-czechia.png) |
| ![On the way](screens/11-goal-on-the-way.png) | ![Flat map](screens/12-goal-flat.png) |

Phone: [screenshot](screens/13-goal-phone.png).

## Checks

- 50 tests passed, no remarks from the linter.
- For each of the 196 countries and every suggested goal both plans pass the goal by exactly 0.01.
- The short plan was compared with a random search: no set with a smaller sum of points was found.
- 18 pairs of countries with two plans each were compared on the screen with a separate calculation in Python: gaps, scores of the plan, sum of points, rank, shares of the map. No differences.
- The modes "Weights" and "Reforms" were checked again, no differences.
- The keyboard, the mode without animation, WebGL2 and the flat map work.

## Speed

| What was measured | Result |
|---|---|
| Moving along the way for 4 seconds, WebGPU | 362 frames, 90 per second |
| The same, WebGL2 | 356 frames, 89 per second |
| Script and WASM of the page, gzip | 243 KB (was 212) |
| 3D, gzip | 742 KB |

## Not tested

Safari, Firefox, a real phone, a screen reader, a weak laptop.

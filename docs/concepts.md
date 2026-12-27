# Three concepts for an AI readiness laboratory

24 December 2026. Based on the [data audit](data-audit.md).

**Decision: "Terraces" was chosen.** Next: the [prototype](prototype-terraces.md). The text below is kept as the reasoning; its own recommendation was a different one. In December 2026 the redesign replaced this idea too, see [redesign.md](redesign.md).

## What the data say about the idea

Four facts from which the concepts grew. All were calculated from the tables of 2025 and 2026.

1. **The overall score is made of six pillars without a remainder.** So it can honestly be taken apart and put together again.
2. **The rank depends on the chosen weights.** The United States is first with the official weights, but under other combinations it falls to 60th.
3. **The ruler changed.** Replacing the weights of 2025 by those of 2026 alone moves 50 of 195 countries by 5 places or more, although their scores are the same.
4. **Countries differ mainly in their general level.** The first principal component of the six pillars of 2026 explains 83% of the differences, the shape of the profile is left with 17%.

Each concept answers a main question of its own:

| | Question | Metaphor | Space |
|---|---|---|---|
| **1. Spectrum** | What is the score made of, and what changed: the country or the ruler? | Light and a spectroscope | Beams and bands |
| **2. Terraces** | Did the country earn its rank, or did the weights give it? | A mountain relief | A 3D landscape of weights |
| **3. Constellations** | Who is really like us, and whom should we follow? | A starry sky | A universe of profiles |

---

## Concept 1. "Spectrum"

### Metaphor

A country gives off light, the index is a spectroscope. The overall score is seen as a white beam. Behind the prism the beam splits into six bands, one for each pillar.

Every element means something:

- **width of a band**: how many points the pillar adds to the total;
- **dark gap**: how many points are lost in it;
- **pattern of the bands**: a recognisable sign of the country, built from its data;
- **grating of the device**: the methodology of the year. For 2021–2024 it gives three bands, for 2025–2026 six. That the years cannot be compared is visible at once, without a footnote.

### The main moment: "Changing the grating"

195 white beams stand on the screen in the order of the ranks of 2025. One movement, and all of them open into six bands.

Then the user replaces the grating of 2025 by that of 2026. The scores of the countries stay the same, but the bands change their width and the beams rearrange. Mali loses 14 places, Libya rises by 11, and neither of them has done anything.

The last step: the scores of 2026 are put in, and the 196th beam appears, Kosovo. Uzbekistan goes 62 → 64 → 52, Kazakhstan 58 → 59 → 48. It is visible what the ruler did and what everything else did.

**The question it answers:** which part of a move in the ranking was made by the methodology.

### Scenarios

**An official in Tashkent.** Opens the spectrum of Uzbekistan. The widest dark gap is in AI infrastructure: 18.07 points lost. In governance only 1.52. Raises infrastructure by 10 points: overall score 60.03, 45th instead of 52nd, with the note "scenario, not a forecast". The nearest similar country higher up: Viet Nam, 44th. Of the gap of 3.16 points, 2.67 are in infrastructure. One button saves the dossier as a PDF.

**A researcher.** Takes the change 2025→2026 apart into the effect of the weights and the rest. Changes the weights and looks which ranks are stable. Exports a table with formulas, source pages and caveats.

**An investor.** Lays the spectra of Kazakhstan, Uzbekistan and Viet Nam over each other. The digital services of the state are almost equal (84.51, 84.13 and 85.68), but infrastructure differs: 43.43, 39.77 and 48.68. Gets a list of questions for their own research. The product gives no investment advice.

### How the other functions fit in

| Function | In "Spectrum" |
|---|---|
| Reform simulator | a dimmer for one band |
| Way to a goal | laying one's own spectrum over that of the goal |
| Comparison | two spectra on top of each other, the difference is visible |
| DNA of a country | the spectrum itself; it is there from the start |
| Story of Central Asia | five beams, step by step, with facts from the reports |
| Other indexes | a new grating with its own number of bands |
| Questions in ordinary language | read on the device with a dictionary of countries, pillars and actions |

### Technical risks

| Risk | How to lower it |
|---|---|
| 195 beams on a phone: 3–4 pixels for each | A magnifier around the chosen country, the others as a background; the same view as a table |
| Glow makes it hard to read the width | The width is set by geometry, the glow does not leave the edge of the band; numbers are always beside it |
| Six colours are hard to tell apart with colour blindness | A constant order of the bands, a label and hatching; colour only repeats |
| "Beautiful but unclear" | First screen: one country and one sentence, the general view afterwards |
| Users take "the rest of the change" for progress | A constant note that it contains new indicators and a new method |

**Difficulty:** medium. The geometry is simple: 196 × 6 bands. The main work is in movement and legibility.

---

## Concept 2. "Terraces"

### Metaphor

The rank of a country is shown as a relief. Every point of the ground is a set of weights: what counts more. The corners of the map: **the state** (policy, governance, public services), **the engine** (infrastructure, development and diffusion), **resilience**. The height shows the rank under these weights, every step equals one place.

A flag stands where the official weights of 2026 are: 30 / 55 / 15. A second flag marks 2025: 40 / 50 / 10.

### The main moment: "The cliff of the leader"

The camera stands on the summit of the United States beside the flag. The user walks towards the corner "the state", and the summit breaks off in terraces down to 60th. Then the relief melts into that of France: an almost even plateau, from 1st to 8th on the whole map.

From above, the map of first places opens: France leads on 58% of the map, the United States on 26%, Germany on 15%.

**The question it answers:** how firmly the rank of a country stands against the choice of weights.

### Scenarios

**An official.** The relief of Uzbekistan rises to 15th at the corner "the state" and falls to 80th at "resilience". It is visible which strength holds the rank and where it is vulnerable.

**A researcher.** Looks for countries with an even and with a steep relief, checks how stable conclusions are, exports the ranges of ranks.

**An investor.** Puts the flag on their own priorities, for example 80% on "the engine", and sees the order of countries under their own weights.

### Technical risks

| Risk | Why it matters |
|---|---|
| One has to explain what a map of weights is | An official may not understand the main screen in 30 seconds |
| Six weights are pressed into three groups | The grouping is ours and will have to be defended |
| 3D hides part of the data, hard on a phone and with a keyboard | A complete flat view is needed, that is a second interface |
| Calculating the rank at every point of the map | Not measured at the time of the choice. Later it turned out that the exact calculation takes milliseconds, see the prototype |
| Other indexes with another number of parts | Three corners would have to be invented anew for each |

**Difficulty:** high.

---

## Concept 3. "Constellations"

### Metaphor

Countries are shown as stars. The brightness of a star is the overall score, the distance between stars shows how similar the six pillars are. Close profiles attract each other and form constellations.

### The main moment: "The ranking falls apart"

196 countries stand in a strict line by rank. The line breaks up, and the countries fly to those they really resemble. Ukraine, Kazakhstan, Türkiye and Serbia turn up beside Uzbekistan, Viet Nam beside Kazakhstan. From one's own star a route leads to the goals: Viet Nam, then Thailand.

**The question it answers:** whom a country should rightly be compared with.

### Scenarios

**An official.** Finds countries with a similar profile and a higher rank, and chooses whose experience to study.

**A researcher.** Compares the groups with the six types of the 2026 report and looks for exceptions.

**An investor.** Starts from a country they know and finds similar markets they had not thought of.

### Technical risks

| Risk | Why it matters |
|---|---|
| The axes have no units | The place of a star cannot be read as a number, but people will try |
| One axis, the general level, explains 83% of the differences | The map will stretch into a band and partly repeat the ranking |
| Similarity can be false | The gaps of 2026 were filled by GDP and region, so small countries may move together because of the method. We do not have the shares by country |
| A flat projection distorts distances | Constant caveats are needed |
| The image is familiar | A "galaxy of dots" is common, it is harder to stand out |

**Difficulty:** medium, but the risk of a beautiful inexactness is high.

---

## Comparison

The marks are mine, from 1 to 5.

| | Spectrum | Terraces | Constellations |
|---|:-:|:-:|:-:|
| Honesty: every element reads as a number | 5 | 4 | 2 |
| Clear within 30 seconds | 4 | 2 | 4 |
| Novelty | 4 | 5 | 2 |
| All needed functions in one language | 5 | 3 | 3 |
| Other indexes without rework | 5 | 2 | 4 |
| Phone, keyboard, table | 4 | 2 | 3 |
| Low technical risk | 4 | 2 | 3 |

## Recommendation: "Spectrum"

1. **The metaphor is the formula.** The overall score is the sum of the bands, so the picture cannot drift away from the calculation.
2. **The main weakness of the data becomes the main discovery.** A change of methodology usually hides in a footnote, here it is the strongest moment of the product.
3. **One language for everything.** The simulator, the comparison, the way to a goal and the sign of a country look like actions with the same light.
4. **A fast first screen.** The spectrum of one country can be sent as a ready picture in the HTML, the graphics can load later.

**Where it is weaker:** "Terraces" is stronger in novelty. Its main idea, how firm a rank is against the weights, can be added to "Spectrum" later as a separate tool. If impressing a jury matters most and you are ready for longer work and a difficult explanation, choose "Terraces".

## What the prototype would contain if "Spectrum" were chosen

Only "Changing the grating" with the real data of 2025 and 2026:

- 195 beams, opening into bands, changing the weights, putting in the scores of 2026;
- choosing a country, with a magnifier around it;
- keyboard control, a mode without animation, the same view as a table;
- WebGPU, and WebGL2 where it is missing;
- measurements: frame rate, size of the download, time to the first screen.

Nothing would be published, it would be shown on the owner's computer.

---

## Appendix. Check of the technology on 24 December 2026

| Component | Version | What was checked |
|---|---|---|
| Leptos | **0.9.0-rc2** of 04.12.2026 | There is no final 0.9, the latest stable one is 0.8.23. Islands: the flag `islands`. Delayed loading of code now needs the flag `lazy` |
| Static generation | `leptos_axum` 0.9.0-rc2 | `SsrMode::Static` and `generate_route_list_with_ssg`; the official example `static_routing` is in the tag rc2 |
| cargo-leptos | 0.3.14 of 23.12.2026 | Needs Rust 1.82 |
| wgpu | **31.0.1** of 05.12.2026 | WebGPU is on by default, WebGL2 needs the flag `webgl`. `new_instance_with_webgpu_detection` chooses between them |
| Rust | at least 1.88 | Demanded by Leptos rc2. **Rust was not installed on the computer at that time** |

What follows from this:

- **rc2 is not final.** The versions are pinned exactly and updated in a separate step after a check.
- **WebGL2 has no compute shaders.** Heavy calculations go into Web Workers, so that both modes give the same result.
- **WebGPU does not exist everywhere.** By the data of web.dev it is available in Chrome and Edge, in Safari 26, and in Firefox only on some systems so far. A fallback is a must.
- **The size of the WASM with wgpu was not measured.** This is the main risk for the first screen, to be checked first in the prototype.
- **The first publication of a new Vercel project counts as the live one, even without `--prod`.** So the first `vercel deploy` also needs the owner's consent.

Sources: [leptos on crates.io](https://crates.io/crates/leptos), [Leptos releases](https://github.com/leptos-rs/leptos/releases), [leptos_axum rc2](https://docs.rs/leptos_axum/0.9.0-rc2/leptos_axum/), [wgpu 31.0.1](https://docs.rs/wgpu/31.0.1/wgpu/), [WebGPU in browsers](https://web.dev/blog/webgpu-supported-major-browsers), [Vercel and external builds](https://vercel.com/kb/guide/how-can-i-use-github-actions-with-vercel).

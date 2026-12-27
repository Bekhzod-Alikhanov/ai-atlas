# Data audit: Government AI Readiness Index, 2019–2026

Date of the audit: 24 December 2026. Source: 10 PDF files of Oxford Insights from `data/raw/oxford/`, read in full.

## The main points

1. **There are 8 editions (2019–2026), but they are not one series.** The methodology changed so much that there are four regimes that cannot be compared: 2019, 2020, 2021–2024, 2025–2026. The product must have no line running from 2019 to 2026.
2. **The most detailed data for all countries exist for 2025 and 2026**: the rank and six pillars. Below the pillars (14 dimensions, 67 indicators) the PDFs give no scores by country.
3. **The tables of 2025 and 2026 have no overall score.** We calculate it from the published weights. Check: 27 of 27 scores named in the text of the 2026 report match. The ranks match for 192 of 196 countries; the other four differ by one place because of rounding.
4. **A simulator by pillars can be exact**, because the overall score is linear in the pillars. A simulator by single indicators is impossible with these files.
5. **The weights changed between 2025 and 2026.** If the scores of 2025 simply get the weights of 2026, 50 of 195 countries move by 5 places or more. Whenever a change of rank is shown, this effect has to be separated.
6. **The licence** is mostly CC BY-SA 4.0: publishing is allowed with the name of the author, a note about changes and the same licence for derived data. Two exceptions are described below.

## 1. Files

| File | What it is | Pages | Date and version by the text |
|---|---|---|---|
| `ai-gov-readiness-report_2019.pdf` | Report 2019 | 41 | 2019 |
| `AIReadinessReport 2020.pdf` | Report 2020 | 146 | 2020 |
| `Government_AI_Readiness_21.pdf` | Report 2021 | 76 | 21.01.2022, with small corrections to the version of 19.01.2022 |
| `Government_AI_Readiness_2022_FV.pdf` | Report 2022 | 61 | 12.12.2022 |
| `2023-Government-AI-Readiness-Index-2.pdf` | Report 2023 | 53 | 20.12.2023, with small corrections to the version of 06.12.2023 |
| `2024-Government-AI-Readiness-Index.pdf` | Report 2024 | 51 | 20.12.2024 |
| `GAIRI-Report-2025.pdf` | Report 2025 | 68 | May 2026; **replaces** the version of December 2025, which had wrong scores and ranks (footnote 6, page 59) |
| `Methodology-Report-2025-1.pdf` | Methodology 2025 | 33 | 2026 |
| `2026-Framework-and-Methodology-Report.pdf` | Methodology 2026 | 70 | a month before the 2026 report |
| `2026-Government-AI-Readiness-Index-Report.pdf` | Report 2026 | 130 | December 2026 |

There was an edition of 2017 (OECD countries, 9 indicators), we do not have the file. There was no edition of 2018. The checksums are in section 10.

## 2. What each year has

| Year | Countries | Rank | Overall score | Detail for all countries | PDF pages |
|---|---:|---|---|---|---|
| 2019 | 194 | yes, with three pairs of equal places | yes, on the scale of a sum of 11 indicators (max. 9.186) | none | 32–37 |
| 2020 | 172 | yes | yes, 0–100, 3 decimals | none; 3 pillars and 10 dimensions only for 25 countries with profiles | 129–135 |
| 2021 | 160 | yes | yes, 0–100 | 3 pillars; 10 dimensions only for 9 countries | 61–68 |
| 2022 | 181 | yes | yes | 3 pillars | 53–60 |
| 2023 | 193 | yes | yes | 3 pillars | 47–53 |
| 2024 | 188 | **no column** | yes | 3 pillars | 44–51 |
| 2025 | 195 | yes | **no column** | 6 pillars | 59–68 |
| 2026 | 196 | yes | **no column** | 6 pillars | 118–130 |

In addition, 2020 has a pilot sub-index of responsible use of AI (34 countries, 9 indicators, not repeated in our files) and estimated scores of 22 countries that are not in the ranking.

**How the tables were extracted.** Ordinary text extraction (`pdftotext`) mixes up the rows: ranks and scores slip to neighbouring countries. Example: in such text the row of Viet Nam stands beside Uzbekistan 2026. So all tables were read by the coordinates of the words on the page. Result: 0 empty cells, 0 duplicates, ranks without gaps (except the equal places of 2019), and the number of rows matches the stated one in all eight editions.

## 3. Four regimes of the methodology

| | A: 2019 | B: 2020 | C: 2021–2024 | D: 2025–2026 |
|---|---|---|---|---|
| Question of the index | use of AI in public services | the same | the same | use of AI by the government **for the public good** |
| Structure | 4 clusters | 3 pillars, 10 dimensions | 3 pillars, 10 dimensions | 6 pillars, 14 dimensions |
| Indicators | 11 | 33 | 42 / 39 / 39 / 40 | 63 / 67 |
| Total | sum of normalised indicators | mean of three pillars | mean of three pillars | weighted sum of six pillars |
| Weights | equal | equal | equal | set, **different in 2025 and 2026** |
| Gaps | not filled, they lower the score | group mean, regression for one indicator | group mean; in 2021 also regression for one indicator | 2025: group mean; 2026: regression on GDP, GDP per head and region |
| Threshold for a country | none: all UN countries and Taiwan | more than 50% of the data | more than 50% of the data | 2025: at most 50% estimated values; 2026: no threshold for countries found in the text, 50% is required of an indicator |

### Inside regime C

The formula is the same, but the set of indicators changed every year. The authors of 2021 write that a direct comparison with the previous edition is difficult and advise comparing countries within a year. In 2022 new indicators lowered the average score of data availability by 10 points. In 2024 the normalisation changed too: the minimum became the smallest observed value instead of zero.

**Conclusion:** the values of 2021–2024 may be shown side by side as separate snapshots. They must not be joined by a line.

### Inside regime D

Weights of the pillars in percent:

| Pillar | 2025 | 2026 |
|---|---:|---:|
| Policy capacity | 10 | 10 |
| AI infrastructure | 25 | **30** |
| Governance | 15 | **10** |
| Public sector adoption | 15 | **10** |
| Development & diffusion | 25 | 25 |
| Resilience | 10 | **15** |

Besides the weights, 2026 added 9 indicators, changed the criteria and sources of some old ones and the method of filling gaps.

The authors say two things: the framework was kept to allow a meaningful comparison from year to year, but years should be compared "with caution" (report 2026, PDF page 98).

**Conclusion:** the pair 2025–2026 may be shown, but always with the change taken apart (section 6) and a caveat. Do not use the word "progress" without checking the indicators. The reason: the world average of infrastructure fell by 8.96 points in a year, which is hard to explain by a real decline in all countries.

## 4. Countries

- 196 countries and territories appear in the 8 editions. 156 are in all eight.
- 2020: 22 dropped out (threshold of 50% of the data). 2021: 16 dropped out, 4 came back. 2024: 5 dropped out (North Korea, Dominica, Monaco, Nauru, Tuvalu). 2026: Kosovo was added.
- **A missing country means "too little data", not "a low score".** The product has to show it as a gap.
- **Turkmenistan** is missing in 2020 and 2021. The other countries of Central Asia are always there.
- **Names differ** between editions: Turkey / Türkiye, Czech Republic / Czechia, Nauru / Naoero, Viet Nam / Viet nam, Cape Verde / Cabo Verde and about 15 more. A directory with ISO codes is needed; Kosovo has no ISO 3166-1 code.
- **The regions change.** The official list of 9 regions is in the 2026 methodology (PDF page 70). In 2022 Syria belonged to South and Central Asia, in 2026 to the Middle East. Regional averages of different years cannot be compared without counting them again.

### Central Asia

| Country | 2019 | 2020 | 2021 | 2022 | 2023 | 2024* | 2025 | 2026 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Kazakhstan | 65 | 64 | 66 | 72 | 72 | 76 | 58 | 48 |
| Uzbekistan | 158 | 95 | 93 | 79 | 87 | 70 | 62 | 52 |
| Kyrgyzstan | 97 | 102 | 100 | 119 | 131 | 134 | 119 | 107 |
| Tajikistan | 98 | 112 | 98 | 109 | 111 | 131 | 130 | 122 |
| Turkmenistan | 182 | – | – | 128 | 148 | 153 | 159 | 171 |
| All countries | 194 | 172 | 160 | 181 | 193 | 188 | 195 | 196 |

\* The table of 2024 has no rank; here we calculated it from the overall score. **These are eight separate snapshots, not a trend.**

Pillars 2026:

| Country | Policy | Infra | Gov | Public sector | Develop. | Resilience | Overall (calculated) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Kazakhstan | 92.00 | 43.43 | 78.96 | 84.51 | 48.96 | 54.31 | 58.96 |
| Uzbekistan | 92.00 | 39.77 | 84.81 | 84.13 | 47.39 | 47.74 | 57.03 |
| Kyrgyzstan | 30.00 | 32.46 | 66.77 | 41.82 | 25.10 | 51.18 | 37.55 |
| Tajikistan | 74.67 | 23.61 | 29.08 | 36.83 | 23.00 | 41.20 | 33.07 |
| Turkmenistan | 8.67 | 25.41 | 23.10 | 6.29 | 15.63 | 32.84 | 20.26 |

## 5. Gaps

| What is missing | What follows |
|---|---|
| Scores of the 14 dimensions and 67 indicators for all countries | Nothing below the pillars can be shown, only single quotes from the text |
| Share of estimated values by country | Only the total is known: in 2026 about 7% of all values, more than 20% in 20 countries, 0% in 40 countries. The reliability of a single country cannot be shown. The authors warn that for countries with weak institutions such an estimate rather raises the score (methodology 2026, PDF page 26) |
| Margins of error | Oxford Insights does not publish them. Neighbours that differ by hundredths of a point must not be presented as clearly better or worse |
| Pillars of all countries for 2019 and 2020 | Only the rank and the overall score for these years |
| Original values of the indicators | The normalisation cannot be recalculated |

**Known biases of 2026 that the authors name themselves:**

- China is underrated: some sources (GitHub, Microsoft telemetry, Epoch's count of chips) see it poorly.
- The strategies of Sri Lanka, Palestine and Iraq were not available, so the indicators that depend on them are 0.
- Taiwan, Kosovo and Palestine have a high share of estimated values.
- The data on cloud regions are of 2024.
- In 2023 more than 40% of the data of 26 countries were filled by estimates; the report has the list.

## 6. Derived metrics

Everything that is not in the source gets the mark "calculated" in the interface and a link to the formula.

| Metric | Formula | Check and limit |
|---|---|---|
| Overall score 2025, 2026 | Σ weight × pillar | Exact to ±0.005. 2026: 27 of 27 match. 2025: 14 of 16, the reason is in section 7 |
| Rank 2024 | order by the overall score | Matches the ranks checked in the text: United States, Canada, India, Türkiye, Uzbekistan. Indonesia and Slovenia share place 37 |
| Contribution and loss | weight × score; weight × (100 − score) | Exact breakdown of the overall score |
| Effect of the new weights | score 2025 with the weights of 2026 minus score 2025 | Exact arithmetic |
| Rest of the change 2025→2026 | score 2026 minus score 2025 with the weights of 2026 | **Not the same as progress**: it contains new indicators and a new method of filling gaps |
| Scenario | new score of a pillar × weight | The other countries are taken as unchanged; it is a scenario, not a forecast |
| Sensitivity to weights | rank under other weights | Our experiment, not a position of Oxford Insights |
| Closeness of profiles | weighted distance over the six pillars | The choice of the measure is ours |

The official rank is always taken from the table, never from the calculation. Four places where the calculation differs by one: Poland and Belgium (24–25), Antigua and Barbuda and Nicaragua (163–164). 2025 has one such pair: Sao Tome and Principe and Suriname (180–181).

### The change 2025→2026 taken apart, in points

| Country | Score 2025 | Effect of weights | Rest | Score 2026 | Rank 2025 → with the weights of 2026 → 2026 |
|---|---:|---:|---:|---:|---|
| Uzbekistan | 56.11 | −2.92 | +3.85 | 57.03 | 62 → 64 → 52 |
| Kazakhstan | 56.70 | −2.35 | +4.61 | 58.96 | 58 → 59 → 48 |

Sums may differ by 0.01 because of rounding.

## 7. Contradictions inside the sources

Rule: where the text and the table disagree, the table is right.

| Year | What does not fit |
|---|---|
| 2025 | Australia: 73.11 in the text, 75.73 by the table. New Zealand: 61.23 and place 38 in the text, 62.70 and place 37 by the table. It looks like remains of the December version; this is an assumption |
| 2025 | Average of South and Central Asia: 42.08 in the text, 42.12 by the table |
| 2024 | World average of the pillar Data & Infrastructure: 64.9 on page 26 and 59.62 by the table. Average of East Asia in the pillar Government: 84.71 in the text, 60.20 by the table |
| 2023 | It says that 2022 had 183 countries; the report and the table of 2022 have 181 |
| 2020 | The rank in the profile is one less than in the table: India, Kazakhstan, Türkiye, South Africa. The score of the UAE is 74.39 in the profile and 72.395 in the table; Israel 68.60 and 68.825 |

## 8. Licence

| Files | Terms |
|---|---|
| Reports 2020–2026, methodology 2025 | CC BY-SA 4.0 |
| Report 2019 | **CC BY 4.0**, without the demand of the same licence |
| Methodology 2026 | **The file names no licence.** We use the weights and the list of indicators as facts with a reference; tables and text are not copied word for word until Oxford Insights confirms the terms |

What this means for us:

- On every chart and in the dossier: Oxford Insights, the year, a link, the licence, the note "data transformed".
- Our cleaned data set is published under CC BY-SA 4.0. The code can have a licence of its own.
- We do not use the logo and design of Oxford Insights and do not suggest their endorsement.

This is a working reading of the terms, not a legal opinion.

## 9. Demands on the data model

So that UN EGDI, the CAIDP AI Index and others can be connected by a separate adapter, every value keeps:

- the source, the edition and the **regime of comparability**;
- the country (our own code, the ISO code, the name in the source);
- the node of the index tree: overall score, pillar, dimension or indicator;
- the value and its status: published, calculated, estimated by the source, missing;
- the file and the page.

The tree of the index with its weights and rule of adding up is kept separately. The interface is built from this tree, not from six fixed pillars. A chart with a line between years is possible only if the regime is the same and the adapter explicitly allows the comparison.

## 10. SHA-256 checksums

```text
23fe30d3ac693da06f53acfca81ac4c656dbd47b28e74b32bdc2f13c3e3fa635  ai-gov-readiness-report_2019.pdf
c842852a2a9d56b6626b41719d018a111fdd20f85d8d2006c587db261b1fde54  AIReadinessReport 2020.pdf
f127c6b2a1b77e9485ed19271f041323cce7335e7efd66c2e954f4e1b5dd6aa7  Government_AI_Readiness_21.pdf
4679bad0e50af1d08fb1275995c5214bdee71fd073885acad46cdd8d9998f0fd  Government_AI_Readiness_2022_FV.pdf
3fa67e7b54e5d443493e5f0121d7eb2c4ca61b9fb2611367a2feed8476ab4732  2023-Government-AI-Readiness-Index-2.pdf
02d5757f7bdeec6167f7ec57b921e9d8cad5fe86d39180d5a9bc302404851a1c  2024-Government-AI-Readiness-Index.pdf
1f950b702025908c97f0fce32897d151f61387d5976b9747f64c2a1ae648a702  GAIRI-Report-2025.pdf
27a6c8a0747b8956d27b88a4bd8e3812855649880c4c145754e690f06eee0707  Methodology-Report-2025-1.pdf
c91110975f72f3d4f501bec750c0ad47732a287a0103da1100670bdf5ed6dc39  2026-Framework-and-Methodology-Report.pdf
a4bc0b238c699be33914201f98c7867c394ddc1c07ae6f57d975a8a46840660b  2026-Government-AI-Readiness-Index-Report.pdf
```

## 11. Open questions

1. **The full data set of 2025.** Oxford Insights offers it as `2025-Government-AI-Readiness-Index-data-1.xlsx`. On 25 December the file was read for a check: ranks, scores of the six pillars and the overall score of all 195 countries match the corrected report of May 2026. It also has 14 dimensions. The file was not added to the project, the owner decides.
2. **The full data set of 2026.** The authors promised to publish, together with the results, the share of estimated values by country and to mark every such value (methodology 2026, PDF page 27). Whether the file is on their site was not checked. It would bring the 14 dimensions and an honest view of reliability by country.
3. **The licence of the 2026 methodology**: to be asked of Oxford Insights.

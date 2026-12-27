# Checking the numbers, and what is unfinished

> **26 December 2026, the new version of the site.** The tables, the regions and 46 facts were compared with the PDFs again: no differences. The results and the list of what is not tested are in the section "Before the release" of [redesign.md](redesign.md). Below is the check of the first version. Items 7 (font), 8 (slow network) and 10 (line on the relief) do not apply to the new version.

25 December 2026, stage 5. The check was made before the site was released and repeated on the live site on 26 December.

## Result

No differences were found between the site, the dossiers and the sources. On the way one inexact sentence, one line about a licence and one fault in links were corrected.

## What was compared with what

| Numbers | Source | How | Result |
|---|---|---|---|
| Table 2026: rank and 6 scores of 196 countries | Report 2026, PDF pages 118–130 | Read in three ways: MuPDF, Xpdf, recognition of the page picture. 12 rows that the recognition missed were read by eye | 1372 of 1372 |
| Table 2025: the same for 195 countries | Report 2025, PDF pages 59–68 | The same three ways, 10 rows by eye. Also compared with the Excel file of Oxford Insights | 1365 of 1365 |
| Weights of the pillars 2026 and 2025 | Methodology 2026, PDF page 19 | Read by eye | match |
| Overall score. The table has none, it is our calculation | Scores named in the text of the 2026 report | 18 scores and gaps from pages 62, 67, 73, 78, 83, 89 | 18 of 18 |
| Rank by our calculation | Published ranks | Weighted sum against the table | 2026: 192 of 196, 2025: 193 of 195. The others differ by one place, the site says so |
| World averages: 41.6; 35.2; 49.3; 42.17 | Report 2026, pages 73, 90, 74, 78 | Text against table | match |
| 19 facts of the story | Reports 2023–2026 and methodology 2026 | Every passage read together with the sentences around it | 19 of 19 are exact. One introductory phrase above them was corrected |
| Numbers on the page in all modes | Table 2026 | Separate calculation in Python without code of the project | no differences |
| 196 dossiers | Table 2026 | The same | 21,230 numbers, no differences |
| Index of pages in the dossier | Report 2026 | Second reading with another program | 346 pairs of country and page match |
| Data audit: Central Asia over 8 editions, effect of the weights | All eight reports | Second reading with another program | match |

The checksums of the ten PDFs are those of the audit. The source pages on the site of Oxford Insights open.

The code after the corrections: 85 tests pass, no remarks from the linter. Colour blindness was simulated in Chrome (four kinds, including no colour at all): the new sheets and the countries on the map of first places can be told apart.

To check the check itself, I shifted scores on purpose: it rejected 38 of 40 dossiers.

## What was corrected

1. **A phrase of the story.** It said: "Kazakhstan and Uzbekistan plan to train people by the million". For Uzbekistan the report names 500,000 programmers this year; five million appear only in the name of the programme. Now both numbers of the reports are named.
2. **The licence in the dossier.** It said: "The reports are published under CC BY-SA 4.0". The 2026 methodology names no licence, so it now says "The index reports".
3. **The link to a reform.** A link with the sixth pillar raised opened the chart of infrastructure. Now it opens the chart of the raised pillar.

## How to repeat it

```bash
python -I tools/reconcile.py data/raw/oxford data/processed
python -I tools/check_story.py data/raw/oxford data/story/central-asia.tsv
node tools/serve.mjs          # in a separate window
bash tools/verify/run.sh
```

## Unfinished

### Asked for, not done

1. **Publishing.** Done on 26 December 2026: https://ai-atlas-one-silk.vercel.app, see [publishing.md](publishing.md).
2. **Russian and Uzbek.** The site and the dossier are only in English. Most labels are collected in one place, but the section "How to read it" is written into the code of the page, and the story is stored in English only.
3. **Other indexes.** UN EGDI and CAIDP cannot be connected without changing the core: one table, six pillars and three groups are fixed in it. The requirement "without rewriting the interface" is not met yet.
4. **Questions in ordinary language.** This was one of the ideas, it was not built.

### Not tested

5. **Safari, Firefox, a real phone, a screen reader.** The phone was tested only as a window size in Chrome.
6. **60 frames on an ordinary laptop.** The measurements come from one powerful laptop (Snapdragon X Elite, 90 Hz screen). With a processor slowed down four times the reform slider gives 56 frames, six times 33. A weak graphics card was not tested.

### Known weaknesses

7. **Font.** Bahnschrift exists only in Windows. On a Mac and on phones the look differs. The dossier uses Helvetica without Cyrillic.
8. **Slow network.** At 1.6 Mbit/s with a slowed processor the buttons work after 4.9 s, the relief appears after 15.7 s.
9. **The dossier has no tags** for screen readers.
10. **A line one pixel wide** on the relief in WebGPU at some window widths, for example 1202×850. The cause was not found.
11. **Leptos 0.9 is not final.** On 25 December 2026 the latest version was 0.9.0-rc2, which is the one in use.

### Limits of the data themselves

12. The report has no scores below the six pillars, so the site has none either.
13. The authors estimated 6.6% of the values of 2026, they did not measure them. Our files do not say how large this share is by country.
14. The authors publish no margins of error. Neighbours that differ by hundredths of a point are almost equal.
15. 2025 and 2026 used different weights and indicators. A better rank is not the same as progress, the story says so.

### Decisions of the owner

16. **The original PDFs.** Decided: they are not in the repository. It holds only the list of files, licences and checksums: [SOURCES.md](../data/SOURCES.md).
17. **The Excel file of 2025.** It matched the corrected report and contains 14 dimensions. It was not added to the project.
18. **The licence of the 2026 methodology.** Oxford Insights should be asked.

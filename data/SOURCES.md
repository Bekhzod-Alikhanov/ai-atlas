# Sources

All data come from the reports of Oxford Insights: https://oxfordinsights.com/ai-readiness/

The PDFs themselves are not in the repository: they take about 70 MB, and the 2026 methodology names no licence. To repeat the extraction and the checks, put them into `data/raw/oxford/` under these names and compare the SHA-256 checksums.

| File | Licence | SHA-256 |
|---|---|---|
| `ai-gov-readiness-report_2019.pdf` | CC BY 4.0 | `23fe30d3ac693da06f53acfca81ac4c656dbd47b28e74b32bdc2f13c3e3fa635` |
| `AIReadinessReport 2020.pdf` | CC BY-SA 4.0 | `c842852a2a9d56b6626b41719d018a111fdd20f85d8d2006c587db261b1fde54` |
| `Government_AI_Readiness_21.pdf` | CC BY-SA 4.0 | `f127c6b2a1b77e9485ed19271f041323cce7335e7efd66c2e954f4e1b5dd6aa7` |
| `Government_AI_Readiness_2022_FV.pdf` | CC BY-SA 4.0 | `4679bad0e50af1d08fb1275995c5214bdee71fd073885acad46cdd8d9998f0fd` |
| `2023-Government-AI-Readiness-Index-2.pdf` | CC BY-SA 4.0 | `3fa67e7b54e5d443493e5f0121d7eb2c4ca61b9fb2611367a2feed8476ab4732` |
| `2024-Government-AI-Readiness-Index.pdf` | CC BY-SA 4.0 | `02d5757f7bdeec6167f7ec57b921e9d8cad5fe86d39180d5a9bc302404851a1c` |
| `GAIRI-Report-2025.pdf` | CC BY-SA 4.0 | `1f950b702025908c97f0fce32897d151f61387d5976b9747f64c2a1ae648a702` |
| `Methodology-Report-2025-1.pdf` | CC BY-SA 4.0 | `27a6c8a0747b8956d27b88a4bd8e3812855649880c4c145754e690f06eee0707` |
| `2026-Framework-and-Methodology-Report.pdf` | not stated | `c91110975f72f3d4f501bec750c0ad47732a287a0103da1100670bdf5ed6dc39` |
| `2026-Government-AI-Readiness-Index-Report.pdf` | CC BY-SA 4.0 | `a4bc0b238c699be33914201f98c7867c394ddc1c07ae6f57d975a8a46840660b` |

## Our tables

| File | What it is | What was changed |
|---|---|---|
| `processed/gairi-2025.csv`, `processed/gairi-2026.csv` | ranks and scores of the six pillars | read from the tables of the PDFs; long country names were shortened, the original name is kept in the column `source_name` |
| `processed/mentions-2026.tsv` | the pages on which the 2026 report names a country | collected by a program |
| `processed/regions.csv`, `processed/region-chapters.csv` | the nine regions, the printed averages and the pages of their chapters | read from the PDF by `tools/extract_regions.py` |
| `story/regions.tsv` | three facts about each region with their pages | retold in our own words |
| `story/central-asia.tsv` | facts of the story with their pages | retold in our own words |

This folder is shared under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), source: Oxford Insights, Government AI Readiness Index.

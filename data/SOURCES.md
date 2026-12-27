# Источники

Все данные взяты из отчётов Oxford Insights: https://oxfordinsights.com/ai-readiness/

Сами PDF в репозиторий не входят: это около 70 МБ, и у методологии 2026 года не указана лицензия. Чтобы повторить извлечение и сверку, положите их в `data/raw/oxford/` под этими именами и проверьте контрольные суммы SHA-256.

| Файл | Лицензия | SHA-256 |
|---|---|---|
| `ai-gov-readiness-report_2019.pdf` | CC BY 4.0 | `23fe30d3ac693da06f53acfca81ac4c656dbd47b28e74b32bdc2f13c3e3fa635` |
| `AIReadinessReport 2020.pdf` | CC BY-SA 4.0 | `c842852a2a9d56b6626b41719d018a111fdd20f85d8d2006c587db261b1fde54` |
| `Government_AI_Readiness_21.pdf` | CC BY-SA 4.0 | `f127c6b2a1b77e9485ed19271f041323cce7335e7efd66c2e954f4e1b5dd6aa7` |
| `Government_AI_Readiness_2022_FV.pdf` | CC BY-SA 4.0 | `4679bad0e50af1d08fb1275995c5214bdee71fd073885acad46cdd8d9998f0fd` |
| `2023-Government-AI-Readiness-Index-2.pdf` | CC BY-SA 4.0 | `3fa67e7b54e5d443493e5f0121d7eb2c4ca61b9fb2611367a2feed8476ab4732` |
| `2024-Government-AI-Readiness-Index.pdf` | CC BY-SA 4.0 | `02d5757f7bdeec6167f7ec57b921e9d8cad5fe86d39180d5a9bc302404851a1c` |
| `GAIRI-Report-2025.pdf` | CC BY-SA 4.0 | `1f950b702025908c97f0fce32897d151f61387d5976b9747f64c2a1ae648a702` |
| `Methodology-Report-2025-1.pdf` | CC BY-SA 4.0 | `27a6c8a0747b8956d27b88a4bd8e3812855649880c4c145754e690f06eee0707` |
| `2026-Framework-and-Methodology-Report.pdf` | не указана | `c91110975f72f3d4f501bec750c0ad47732a287a0103da1100670bdf5ed6dc39` |
| `2026-Government-AI-Readiness-Index-Report.pdf` | CC BY-SA 4.0 | `a4bc0b238c699be33914201f98c7867c394ddc1c07ae6f57d975a8a46840660b` |

## Наши таблицы

| Файл | Что это | Что изменено |
|---|---|---|
| `processed/gairi-2025.csv`, `processed/gairi-2026.csv` | места и баллы шести столпов | сняты с таблиц PDF, длинные названия стран укорочены, исходное название сохранено в столбце `source_name` |
| `processed/mentions-2026.tsv` | на каких страницах отчёт 2026 называет страну | собрано программой |
| `processed/regions.csv`, `processed/region-chapters.csv` | девять регионов, напечатанные средние и страницы их глав | сняты с PDF программой `tools/extract_regions.py` |
| `story/regions.tsv` | по три факта о каждом регионе со страницами | пересказаны своими словами |
| `story/central-asia.tsv` | факты истории со страницами | пересказаны своими словами |

Эта папка распространяется под [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), источник: Oxford Insights, Government AI Readiness Index.

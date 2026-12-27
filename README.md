# AI Readiness Atlas

Атлас готовности 196 правительств к ИИ по данным Oxford Insights Government AI Readiness Index 2026.

Сайт: https://ai-atlas-one-silk.vercel.app

![Первый экран](docs/screens/30-world-score.png)

| Страница | Что можно узнать |
|---|---|
| `/` | Кто впереди: одна точка, одна страна, пять залов подряд |
| `/regions`, `/region/pacific` | Девять регионов и все страны каждого |
| `/country/uzbekistan` | Сильные и слабые стороны, что изменилось за год, что если поднять один столп, досье в PDF |
| `/compare?c=uzbekistan,kazakhstan` | До четырёх стран рядом |
| `/story/central-asia` | Центральная Азия в восемь шагов |
| `/weights` | Каким было бы место при других весах, карта и рельеф всех весов сразу |
| `/data` | Вся таблица, CSV, метод и ограничения |

## Запуск

Нужны Rust 1.101.0 с целью `wasm32-unknown-unknown`, cargo-leptos 0.3.14 и Node 22 или новее.

```bash
bash tools/build.sh      # сборка в target/site
node tools/serve.mjs     # http://localhost:4173
```

## Проверки

```bash
cargo test --workspace --features ssr
node tools/package.mjs && node tools/smoke.mjs --3d   # пакет для Vercel в настоящем браузере
bash tools/verify/run.sh                              # все числа против отдельного расчёта
```

## Устройство

Готовые статические страницы на Leptos 0.9 (rc2), без сервера и базы данных. Скрипты нужны только поиску, ползункам, сравнению и сортировке. Рельеф рисует wgpu (WebGPU, а где его нет, WebGL2), он загружается по кнопке.

| Папка | Что внутри |
|---|---|
| `crates/core` | данные, места, регионы, расчёты |
| `crates/relief` | рельеф весов для экрана и для бумаги |
| `src/pages` | страницы |
| `src/dossier` | досье в PDF |
| `data` | таблицы, факты и источники, см. [SOURCES.md](data/SOURCES.md) |
| `docs` | [новая версия](docs/redesign.md), решения, замеры, [сверка](docs/reconciliation.md) |

Как публиковать: [docs/publishing.md](docs/publishing.md).

## Права

Данные: Oxford Insights, CC BY-SA 4.0, преобразованы нами. Oxford Insights этот проект не одобряла. Лицензия на код пока не выбрана.

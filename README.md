# Terraces

Лаборатория готовности государств к ИИ по данным Oxford Insights Government AI Readiness Index 2026. Главный вопрос: какая часть места страны зависит от самой страны, а какая от весов индекса.

![Первый экран](docs/screens/25-first-screen-after-review.png)

| Режим | Что можно узнать |
|---|---|
| Weights | Каким было бы место при других весах. Высота рельефа и есть место |
| Reforms | Что изменится, если поднять столп. Сценарий, не прогноз |
| Goal | Кого реально обогнать и что для этого поднять |
| Story | Центральная Азия в восьми шагах, каждый факт со страницей отчёта |

Ещё есть досье любой из 196 стран в PDF и ссылка на любой вид.

## Запуск

Нужны Rust 1.101.0 с целью `wasm32-unknown-unknown`, cargo-leptos 0.3.14 и Node 22 или новее.

```bash
bash tools/build.sh      # сборка в target/site
node tools/serve.mjs     # http://localhost:4173
```

## Проверки

```bash
cargo test --workspace --features ssr
node tools/package.mjs && node tools/smoke.mjs   # пакет для Vercel в настоящем браузере
bash tools/verify/run.sh                         # все числа против отдельного расчёта
```

## Устройство

Готовая статическая страница на Leptos 0.9 (rc2), без сервера и базы данных. Рельеф рисует wgpu: WebGPU, а где его нет, WebGL2. Геометрию режет Web Worker.

| Папка | Что внутри |
|---|---|
| `crates/core` | данные, места, реформы, цели |
| `crates/relief` | 3D-рельеф |
| `crates/worker` | расчёт геометрии рядом со страницей |
| `src` | страница, история, досье |
| `data` | таблицы и источники, см. [SOURCES.md](data/SOURCES.md) |
| `docs` | аудит данных, решения, замеры, [сверка и недоделки](docs/reconciliation.md) |

Как публиковать: [docs/publishing.md](docs/publishing.md).

## Права

Данные: Oxford Insights, CC BY-SA 4.0, преобразованы нами. Oxford Insights этот проект не одобряла. Лицензия на код пока не выбрана.

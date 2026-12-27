# Версии всего софта сайта

Состояние на 27 декабря 2026 года, после обновления 12 библиотек, шрифта и программ сборки. Что именно изменилось, показано в следующем разделе. Наши версии прочитаны из `Cargo.lock`, `.github/workflows/site.yml`, журнала выпуска на GitHub и самих установленных программ. Последние версии взяты в тот же день из официальных источников, их список в конце.

«Та же» значит, что у нас уже последняя версия. **Жирным** выделено то, где вышла более новая. Если не сказано иное, последняя версия это окончательный выпуск, без предварительных.

## Что обновлено 27 декабря 2026 года

| Что | Было, коммит `a858d6f` | Стало |
|---|---|---|
| async-trait | 0.1.92 | 0.1.95 |
| glam | 0.30.10 | 0.34.4 |
| js-sys | 0.3.107 | 0.3.108 |
| pastey | 0.2.3 | 0.2.4 |
| prettyplease | 0.3.0 | 0.3.1 |
| proc-macro2 | 1.0.107 | 1.0.112 |
| wasm-bindgen | 0.2.130 | 0.2.131 |
| wasm-bindgen-futures | 0.4.80 | 0.4.81 |
| wasm-bindgen-macro | 0.2.130 | 0.2.131 |
| wasm-bindgen-macro-support | 0.2.130 | 0.2.131 |
| wasm-bindgen-shared | 0.2.130 | 0.2.131 |
| web-sys | 0.3.107 | 0.3.108 |
| Шрифт Commissioner | 1.001 | 1.012 |
| wasm-opt (Binaryen) | 123 | 134.a |
| Node.js на GitHub | 22.23.5 | 26.15.1 |
| Ubuntu на GitHub | 24.04.5 | 26.04.1 |
| Python, для сверки | 3.14.6 | 3.15.3 |
| PyMuPDF, для сверки | 1.28.2 | 2.3 |

Программы сборки заданы в `tools/build.sh` и `.github/workflows/site.yml`, пакеты Python в `tools/requirements.txt`.

## 1. Главное, на чём сделан сайт

| Что | У нас | Последняя | Зачем |
|---|---|---|---|
| Rust | 1.101.0 | та же | язык, на котором написан сайт |
| Редакция языка Rust | 2024 | та же | набор правил языка |
| Leptos | 0.9.0-rc2 | та же (окончательная 0.8.23) | фреймворк: страницы и интерактивные части |
| leptos_router | 0.9.0-rc2 | та же (окончательная 0.8.17) | адреса страниц |
| leptos_meta | 0.9.0-rc2 | та же (окончательная 0.8.7) | заголовки и описания страниц |
| leptos_axum | 0.9.0-rc2 | та же (окончательная 0.8.10) | готовит страницы заранее, при сборке |
| axum | 0.8.9 | та же | нужен leptos_axum, только при сборке |
| tokio | 1.55.0 | та же | то же, только при сборке |
| wgpu | 31.0.1 | та же | 3D-рельеф, через WebGPU или WebGL 2 |
| glam | 0.34.4 | та же | геометрия рельефа |
| bytemuck | 1.25.2 | та же | передаёт данные рельефа видеокарте |
| pdf-writer | 0.16.0 | та же | создаёт PDF-досье |
| miniz_oxide | 0.9.1 | та же | сжимает содержимое PDF |
| serde | 1.0.230 | та же | передаёт данные интерактивным частям |
| wasm-bindgen | 0.2.131 | та же | связывает Rust с браузером |
| wasm-bindgen-futures | 0.4.81 | та же | то же, для ожидания |
| js-sys | 0.3.108 | та же | доступ к JavaScript |
| web-sys | 0.3.108 | та же | доступ к функциям браузера |
| console_error_panic_hook | 0.1.7 | та же | понятные сообщения об ошибках |
| atlas, atlas-core, relief | 0.1.0 | наш код, нигде не публикуется | сам сайт |

`rc2` значит, что Leptos взят в предварительном выпуске. Новее его нет, но версия 0.9 ещё не окончательная. Последняя окончательная относится к ветке 0.8.

## 2. Шрифты

| Шрифт | У нас | Последняя | Лицензия |
|---|---|---|---|
| Piazzolla | 2.005 | та же | SIL Open Font License 1.1 |
| Commissioner | 1.012 | та же | SIL Open Font License 1.1 |
| Helvetica, только в PDF-досье | номера нет | номера нет | стандартный шрифт PDF, в файл не вложен, его подставляет программа просмотра |

Commissioner 1.012 взят из хранилища Google Fonts на GitHub (`google/fonts`), потому что сама служба Google Fonts пока раздаёт версию 1.001. Из него вырезаны те же буквы и та же толщина, от 400 до 800, что были раньше.

## 3. Сборка

Здесь жирным выделено то, что новее хотя бы одного из двух столбцов. Столбец GitHub описывает новые настройки: образ Ubuntu 26.04 от 14 декабря 2026 года по его описанию и Node.js, который ставит сама сборка. Образ GitHub обновляет сам, поэтому часть версий к запуску может измениться.

| Программа | На GitHub, откуда выпускается сайт | На этом компьютере | Последняя |
|---|---|---|---|
| rustc | 1.101.0 | 1.101.0 | та же |
| Cargo | из набора Rust 1.101.0 | 1.101.0 | та же |
| Clippy | из набора Rust 1.101.0 | 0.1.101 | та же |
| rustfmt | из набора Rust 1.101.0 | 1.12.0 | та же |
| rustup | 1.29.3 | 1.29.4 | **1.29.4** |
| cargo-leptos | 0.3.14 | 0.3.14 | та же |
| wasm-bindgen, программа | 0.2.131 | 0.2.131 | та же |
| wasm-opt (Binaryen) | 134.a | 134.a | та же |
| LLVM внутри Rust | 23.1.8 | 23.1.8 | та же |
| Компилятор C, собирает программу воедино | GCC из образа, в нём стоят 13.4.0, 14.3.0 и 15.2.0 | Clang 23.1.8 (llvm-mingw) | **GCC 16.2**, Clang та же |
| Node.js | 26.15.1 | 26.15.1 | та же |
| npm | 11.21.3, приходит вместе с Node.js | 12.2.3 | **12.2.3** |
| Git | 2.56.1 | 2.56.1.windows.2 | **2.98.0**, для Windows последняя 2.56.1.windows.2 |
| Bash | 5.3.9 | 5.3.20 | **5.3.20** |
| Google Chrome, для проверок | 159.0.8154.58 | 159.0.8154.113 | **159.0.8154.112** для Linux, для Windows 159.0.8154.113 |
| Ubuntu | 26.04.1 | нет | та же среди выпусков с долгой поддержкой, самая новая **26.10** |
| Образ Ubuntu 26.04 на GitHub | 20261214.36 | нет | та же |
| Windows 11 | нет | 26H2, 26300.10253 | та же |

Chrome 160 для Windows уже начали раздавать, но пока меньше чем одному проценту пользователей.

Внутри cargo-leptos 0.3.14 работают:

| Что | Внутри cargo-leptos | Последняя |
|---|---|---|
| lightningcss, стили | 1.0.0-alpha.72 | та же, окончательной ещё не было |
| swc, JavaScript | 79.0.0 | **85.0.0** |
| wasm_split_cli_support, делит код на части | 0.2.5 | та же |

Пакетов npm в проекте нет: файла `package.json` нет, скрипты в `tools/` пользуются только самим Node.js.

## 4. Выпуск и хостинг

| Что | У нас | Последняя |
|---|---|---|
| Vercel CLI | 69.10.0 | та же |
| Vercel Build Output API | 3 | та же |
| actions/checkout | 7.0.1 | та же |
| actions/cache | 6.1.0 | та же |
| actions/setup-node | 7.2.0 | та же |
| actions/upload-artifact | 7.0.2 | та же |
| actions/download-artifact | 8.0.2 | та же |
| GitHub Actions Runner | 2.338.2 | **2.339.1**, её ставит сам GitHub |
| Хостинг Vercel | номера нет | облачная служба, обновляется сама |
| GitHub | номера нет | облачная служба, обновляется сама |

## 5. Извлечение и сверка данных

Работают только на этом компьютере, на сайт не попадают. Python 3.14 остаётся рядом: на нём работают другие проекты.

PyMuPDF 2.3 поставлен без пакета onnxruntime, которого для Python 3.15 ещё нет. Он нужен только для распознавания вёрстки, скрипты им не пользуются. После обновления все пять таблиц прочитаны из отчётов заново и совпали с прежними до байта.

| Программа | У нас | Последняя | Зачем |
|---|---|---|---|
| Python | 3.15.3, в папке проекта `.venv` | та же | скрипты сверки |
| PyMuPDF | 2.3 | та же | читает отчёты и досье в PDF |
| NumPy | 2.5.5 | та же | независимый расчёт карты весов |
| pdftotext (Xpdf) | 4.06 | та же | второе, независимое чтение PDF |
| Windows.Media.Ocr | часть Windows, номера нет | обновляется вместе с Windows | третье чтение: распознавание картинок страниц |
| GitHub CLI | 2.108.0 | та же | запуск выпуска |
| curl | 8.23.0 | **8.24.0** | проверка живых адресов |

## 6. Все библиотеки Rust

В `Cargo.lock` записано 314 пакетов: 3 наших и 311 чужих. Последняя версия стоит у 259, более новая вышла у 52. Если одно имя стоит дважды, значит, используются две версии сразу.

Из этих 52:

- 1 можно обновить сразу: syn 3.0.11 вышла в тот же день, уже после обновления.
- 2 держат на месте другие библиотеки: generic-array и matchit.
- У 49 новая версия относится к следующей, несовместимой ветке. Их приводят с собой Leptos, wgpu и другие библиотеки, и перейти на новую ветку должны сначала они.

### 6.1. Код для браузера: 158, более новая есть у 12

| Библиотека | У нас | Последняя | Библиотека | У нас | Последняя |
|---|---|---|---|---|---|
| adler2 | 2.0.1 | та же | miniz_oxide | 0.9.1 | та же |
| any_spawner | 0.3.0 | та же | naga | 31.0.1 | та же |
| anyhow | 1.0.105 | та же | naga-types | 31.0.1 | та же |
| arrayvec | 0.7.9 | та же | next_tuple | 0.1.0 | та же |
| async-lock | 3.5.0 | та же | num-traits | 0.2.19 | та же |
| async-once-cell | 0.5.4 | та же | oco_ref | 0.2.1 | та же |
| base64 | 0.23.1 | та же | once_cell | 1.21.4 | та же |
| bit-set | 0.11.1 | та же | or_poisoned | 0.1.0 | та же |
| bit-vec | 0.10.2 | та же | parking_lot | 0.12.5 | **0.13.0** |
| bitflags | 2.13.2 | та же | parking_lot_core | 0.9.12 | **0.10.0** |
| bytemuck | 1.25.2 | та же | pathdiff | 0.2.3 | та же |
| bytes | 1.12.2 | та же | pdf-writer | 0.16.0 | та же |
| camino | 1.2.6 | та же | percent-encoding | 2.3.2 | та же |
| cfg-if | 1.0.5 | та же | pin-project | 1.2.0 | та же |
| codee | 0.3.5 | та же | pin-project-lite | 0.2.19 | та же |
| codespan-reporting | 0.13.1 | та же | potential_utf | 0.1.6 | та же |
| concurrent-queue | 2.5.0 | та же | proc-macro2 | 1.0.112 | та же |
| config | 0.15.27 | та же | proc-macro2-diagnostics | 0.11.0 | та же |
| console_error_panic_hook | 0.1.7 | та же | profiling | 1.0.18 | та же |
| const-str | 1.1.0 | та же | quote | 1.0.47 | та же |
| const_format | 0.2.37 | та же | raw-window-handle | 0.6.2 | та же |
| const_str_slice_concat | 0.1.0 | та же | reactive_graph | 0.3.0-rc2 | та же (окончательная 0.2.16) |
| convert_case | 0.6.0 | **0.12.0** | reactive_stores | 0.5.0-rc2 | та же (окончательная 0.4.4) |
| crossbeam-utils | 0.8.23 | та же | rstml | 0.13.1 | та же |
| drain_filter_polyfill | 0.1.3 | та же | rustc-hash | 1.1.0 | **2.1.5** |
| either | 1.19.0 | та же | rustc-hash | 2.1.5 | та же |
| either_of | 0.1.9 | та же | ryu | 1.0.23 | та же |
| equivalent | 1.0.3 | та же | same-file | 1.0.6 | та же |
| erased | 0.1.2 | та же | scopeguard | 1.2.0 | та же |
| event-listener | 5.4.2 | та же | send_wrapper | 0.6.0 | та же |
| event-listener-strategy | 0.5.4 | та же | serde | 1.0.230 | та же |
| foldhash | 0.2.0 | та же | serde_core | 1.0.230 | та же |
| form_urlencoded | 1.2.3 | та же | serde_json | 1.0.157 | та же |
| futures | 0.3.34 | та же | serde_qs | 1.1.3 | та же |
| futures-channel | 0.3.34 | та же | serde_spanned | 1.1.3 | та же |
| futures-core | 0.3.34 | та же | server_fn | 0.9.0-rc2 | та же (окончательная 0.8.13) |
| futures-executor | 0.3.34 | та же | slab | 0.4.12 | та же |
| futures-io | 0.3.34 | та же | slotmap | 1.1.1 | та же |
| futures-sink | 0.3.34 | та же | smallvec | 1.16.7 | **2.0.0** |
| futures-task | 0.3.34 | та же | stable_deref_trait | 1.2.1 | та же |
| futures-util | 0.3.34 | та же | static_assertions | 1.1.0 | та же |
| glam | 0.34.4 | та же | syn | 3.0.10 | **3.0.11** |
| gloo-net | 0.7.0 | **0.8.0** | tachys | 0.3.0-rc2 | та же (окончательная 0.2.19) |
| gloo-utils | 0.3.1 | та же | thiserror | 2.0.24 | та же |
| glow | 0.18.0 | та же | throw_error | 0.4.0-rc2 | та же (окончательная 0.3.1) |
| guardian | 1.3.0 | та же | tinystr | 0.8.5 | та же |
| half | 2.7.1 | та же | toml | 1.2.3+spec-1.1.0 | та же |
| hashbrown | 0.17.2 | та же | toml_datetime | 1.1.3+spec-1.1.0 | та же |
| html-escape | 0.3.1 | та же | toml_parser | 1.1.7+spec-1.1.0 | та же |
| http | 1.6.0 | та же | typed-builder | 0.23.2 | **0.24.1** |
| hydration_context | 0.4.0-rc2 | та же (окончательная 0.3.2) | unicode-ident | 1.0.27 | та же |
| icu_collections | 2.4.0 | та же | unicode-segmentation | 1.14.0 | та же |
| icu_locale_core | 2.4.0 | та же | unicode-width | 0.2.3 | та же |
| icu_normalizer | 2.4.0 | та же | url | 2.5.9 | та же |
| icu_normalizer_data | 2.4.0 | та же | utf8_iter | 1.1.0 | та же |
| icu_properties | 2.4.0 | та же | utf_types | 1.0.0 | та же |
| icu_properties_data | 2.4.0 | та же | walkdir | 2.5.1 | **3.1.1** |
| icu_provider | 2.4.0 | та же | wasm-bindgen | 0.2.131 | та же |
| idna | 1.1.0 | та же | wasm-bindgen-futures | 0.4.81 | та же |
| idna_adapter | 1.2.2 | та же | wasm-bindgen-shared | 0.2.131 | та же |
| indexmap | 2.15.0 | та же | wasm-streams | 0.7.1 | та же |
| itertools | 0.15.0 | **0.16.0** | wasm_split_helpers | 0.2.3 | та же |
| itoa | 1.0.19 | та же | web-sys | 0.3.108 | та же |
| js-sys | 0.3.108 | та же | wgpu | 31.0.1 | та же |
| konst | 0.2.20 | **0.4.3** | wgpu-core | 31.0.1 | та же |
| konst_macro_rules | 0.2.19 | та же | wgpu-core-deps-wasm | 31.0.1 | та же |
| leptos | 0.9.0-rc2 | та же (окончательная 0.8.23) | wgpu-hal | 31.0.1 | та же |
| leptos_config | 0.9.0-rc2 | та же (окончательная 0.8.10) | wgpu-naga-bridge | 31.0.1 | та же |
| leptos_dom | 0.9.0-rc2 | та же (окончательная 0.8.8) | wgpu-sync | 31.0.1 | та же |
| leptos_hot_reload | 0.9.0-rc2 | та же (окончательная 0.8.7) | wgpu-types | 31.0.1 | та же |
| leptos_meta | 0.9.0-rc2 | та же (окончательная 0.8.7) | winnow | 1.0.5 | та же |
| leptos_router | 0.9.0-rc2 | та же (окончательная 0.8.17) | writeable | 0.6.4 | та же |
| leptos_server | 0.9.0-rc2 | та же (окончательная 0.8.8) | xxhash-rust | 0.8.21 | та же |
| libm | 0.2.16 | та же | yoke | 0.8.4 | та же |
| litemap | 0.8.3 | та же | zerocopy | 0.8.66 | та же |
| lock_api | 0.4.14 | **0.5.0** | zerofrom | 0.1.8 | та же |
| log | 0.4.35 | та же | zerotrie | 0.2.5 | та же |
| macro_rules_attribute | 0.2.3 | та же | zerovec | 0.11.9 | та же |
| memchr | 2.8.4 | та же | zmij | 1.0.23 | та же |

### 6.2. Только сборка и проверки: 113, более новая есть у 22

| Библиотека | У нас | Последняя | Библиотека | У нас | Последняя |
|---|---|---|---|---|---|
| async-trait | 0.1.95 | та же | paste | 1.0.15 | та же |
| atomic-waker | 1.1.2 | та же | pastey | 0.2.4 | та же |
| attribute-derive | 0.11.0 | та же | pin-project-internal | 1.2.0 | та же |
| attribute-derive-macro | 0.11.0 | та же | ppv-lite86 | 0.2.21 | та же |
| autocfg | 1.5.2 | та же | prettyplease | 0.3.1 | та же |
| axum | 0.8.9 | та же | proc-macro-utils | 0.10.0 | та же |
| axum-core | 0.5.6 | та же | quote-use | 0.9.0 | та же |
| base16 | 0.2.1 | та же | quote-use-macros | 0.9.0 | та же |
| base64 | 0.22.1 | **0.23.1** | rand | 0.10.5 | та же |
| block-buffer | 0.10.4 | **0.12.3** | rand | 0.9.5 | **0.10.5** |
| bumpalo | 3.20.4 | та же | rand_chacha | 0.9.0 | **0.10.1** |
| bytemuck_derive | 1.12.1 | та же | rand_core | 0.10.1 | та же |
| cfg_aliases | 0.2.2 | та же | rand_core | 0.9.5 | **0.10.1** |
| chacha20 | 0.10.2 | та же | reactive_stores_macro | 0.5.0-rc2 | та же (окончательная 0.4.4) |
| collection_literals | 1.0.3 | та же | rustc_version | 0.4.1 | та же |
| const_format_proc_macros | 0.2.37 | та же | rustversion | 1.0.23 | та же |
| convert_case | 0.12.0 | та же | semver | 1.0.28 | та же |
| core_detect | 1.0.0 | та же | serde_derive | 1.0.230 | та же |
| cpufeatures | 0.2.17 | **0.3.2** | serde_path_to_error | 0.1.20 | та же |
| cpufeatures | 0.3.2 | та же | serde_urlencoded | 0.7.1 | та же |
| crypto-common | 0.1.7 | **0.2.2** | server_fn_macro | 0.9.0-rc2 | та же (окончательная 0.8.12) |
| data-encoding | 2.11.1 | та же | sha1 | 0.10.7 | **0.11.0** |
| derive-where | 1.7.0 | та же | sha2 | 0.10.9 | **0.11.3** |
| digest | 0.10.7 | **0.11.3** | simdutf8 | 0.1.5 | та же |
| displaydoc | 0.2.7 | та же | socket2 | 0.6.7 | та же |
| document-features | 0.2.12 | та же | spin | 0.9.9 | **0.12.3** |
| encoding_rs | 0.8.44 | та же | syn | 2.0.119 | **3.0.11** |
| futures-macro | 0.3.34 | та же | sync_wrapper | 1.0.3 | та же |
| generic-array | 0.14.7 | **1.4.5** | synstructure | 0.14.0 | та же |
| getrandom | 0.3.4 | **0.4.4** | thiserror-impl | 2.0.24 | та же |
| getrandom | 0.4.4 | та же | tokio | 1.55.0 | та же |
| http-body | 1.1.0 | та же | tokio-macros | 2.7.2 | та же |
| http-body-util | 0.1.5 | та же | tokio-tungstenite | 0.29.0 | **0.30.0** |
| http-range-header | 0.4.2 | **1.1.0** | tokio-util | 0.7.20 | та же |
| httparse | 1.10.1 | та же | tower | 0.5.3 | та же |
| httpdate | 1.0.4 | та же | tower-http | 0.7.1 | та же |
| hyper | 1.13.1 | та же | tower-layer | 0.3.3 | та же |
| hyper-util | 0.1.22 | та же | tower-service | 0.3.3 | та же |
| interpolator | 0.5.0 | та же | tracing | 0.1.45 | та же |
| inventory | 0.3.29 | та же | tracing-core | 0.1.37 | та же |
| leptos_axum | 0.9.0-rc2 | та же (окончательная 0.8.10) | tungstenite | 0.29.0 | **0.30.0** |
| leptos_integration_utils | 0.9.0-rc2 | та же (окончательная 0.8.9) | typed-builder-macro | 0.23.2 | **0.24.1** |
| leptos_macro | 0.9.0-rc2 | та же (окончательная 0.8.20) | typenum | 1.20.1 | та же |
| leptos_router_macro | 0.9.0-rc2 | та же (окончательная 0.8.7) | unicase | 2.10.0 | та же |
| libc | 0.2.192 | та же | unicode-xid | 0.2.6 | та же |
| litrs | 1.1.0 | та же | version_check | 0.9.5 | та же |
| lru | 0.18.5 | **0.19.2** | wasm-bindgen-macro | 0.2.131 | та же |
| macro_rules_attribute-proc_macro | 0.2.3 | та же | wasm-bindgen-macro-support | 0.2.131 | та же |
| manyhow | 0.14.1 | та же | wasm_split_macros | 0.2.2 | та же |
| manyhow-macros | 0.14.1 | та же | winapi-util | 0.1.11 | та же |
| matchit | 0.8.4 | **0.9.2** | windows-link | 0.2.1 | **0.101.0** |
| mime | 0.3.18 | та же | windows-sys | 0.61.2 | **0.101.0** |
| mime_guess | 2.0.5 | та же | yoke-derive | 0.8.4 | та же |
| mio | 1.2.6 | та же | zerocopy-derive | 0.8.66 | та же |
| multer | 3.1.0 | та же | zerofrom-derive | 0.1.8 | та же |
| multiversion_no_op | 1.0.0 | та же | zerovec-derive | 0.11.7 | та же |
| parking | 2.2.1 | та же |  |  |  |

### 6.3. Записаны для других систем: 40, более новая есть у 18

Они нужны Windows, Android, macOS и другим системам или отключённым возможностям. В сборку на GitHub и в браузер не входят, то есть на живом сайте их нет.

| Библиотека | У нас | Последняя | Библиотека | У нас | Последняя |
|---|---|---|---|---|---|
| crunchy | 0.2.4 | та же | termcolor | 1.4.1 | та же |
| dlib | 0.5.3 | та же | toml_writer | 1.2.0+spec-1.1.0 | та же |
| gl_generator | 0.14.0 | та же | wasi | 0.11.1+wasi-snapshot-preview1 | **0.14.7+wasi-0.2.4** |
| glutin_wgl_sys | 0.6.1 | та же | wasip2 | 1.0.4+wasi-0.2.12 | **2.0.2+wasi-0.2.12** |
| jni-sys | 0.3.1 | **0.4.1** | wayland-sys | 0.31.11 | та же |
| jni-sys | 0.4.1 | та же | wgpu-core-deps-linux-android-bsd | 31.0.1 | та же |
| jni-sys-macros | 0.4.1 | та же | wgpu-core-deps-windows | 31.0.1 | та же |
| khronos-egl | 6.0.0 | та же | windows | 0.62.2 | **0.101.0** |
| khronos_api | 3.1.0 | та же | windows-collections | 0.3.2 | **0.101.0** |
| libloading | 0.8.9 | **0.9.1** | windows-core | 0.62.2 | **0.101.0** |
| ndk-sys | 0.6.0+11769913 | та же | windows-future | 0.3.2 | **0.101.0** |
| objc2 | 0.6.5 | та же | windows-implement | 0.60.2 | **0.101.0** |
| objc2-encode | 4.1.0 | та же | windows-interface | 0.59.3 | **0.101.0** |
| pkg-config | 0.3.34 | та же | windows-link | 0.101.0 | та же |
| portable-atomic | 1.15.0 | та же | windows-numerics | 0.3.1 | **0.101.0** |
| portable-atomic-util | 0.2.8 | та же | windows-result | 0.4.1 | **0.101.0** |
| r-efi | 5.3.0 | **7.2.0** | windows-strings | 0.5.1 | **0.101.0** |
| r-efi | 7.2.0 | та же | windows-threading | 0.2.1 | **0.101.0** |
| redox_syscall | 0.5.18 | **0.10.0** | wit-bindgen | 0.57.1 | **0.64.1** |
| renderdoc-sys | 1.1.0 | та же | xml-rs | 0.8.29 | **1.0.0** |

## 7. Откуда взяты последние версии

- Библиотеки Rust, cargo-leptos, wasm-bindgen, lightningcss, swc: реестр crates.io, без отозванных выпусков.
- Rust и rustup: static.rust-lang.org.
- Node.js: nodejs.org. npm и Vercel CLI: registry.npmjs.org.
- Python: python.org. PyMuPDF и NumPy: pypi.org.
- Binaryen, LLVM, Git для Windows, GitHub CLI, действия и образы GitHub: страницы выпусков на github.com.
- Git: git-scm.com. Bash: ftp.gnu.org. GCC: gcc.gnu.org. curl: curl.se. Xpdf: xpdfreader.com.
- Chrome: versionhistory.googleapis.com. Ubuntu: changelogs.ubuntu.com. Windows: learn.microsoft.com.
- Шрифты: файлы в хранилище Google Fonts, github.com/google/fonts.
- Build Output API: vercel.com/docs.

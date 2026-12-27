# Versions of all software of the site

As of 27 December 2026, after an update of 12 libraries, a font and the build programs. The next section shows what changed. Our versions were read from `Cargo.lock`, `.github/workflows/site.yml`, the release log on GitHub and the installed programs themselves. The latest versions were taken from official sources on the same day; the list is at the end.

"Same" means that we already have the latest version. **Bold** marks a newer one. Unless stated otherwise, the latest version is a final release, not a preview.

## Updated on 27 December 2026

| What | Before, commit `a858d6f` | After |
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
| Font Commissioner | 1.001 | 1.012 |
| wasm-opt (Binaryen) | 123 | 134.a |
| Node.js on GitHub | 22.23.5 | 26.15.1 |
| Ubuntu on GitHub | 24.04.5 | 26.04.1 |
| Python, for the checks | 3.14.6 | 3.15.3 |
| PyMuPDF, for the checks | 1.28.2 | 2.3 |

The build programs are set in `tools/build.sh` and `.github/workflows/site.yml`, the Python packages in `tools/requirements.txt`.

## 1. The main parts of the site

| What | Ours | Latest | What for |
|---|---|---|---|
| Rust | 1.101.0 | same | the language of the site |
| Edition of Rust | 2024 | same | the rules of the language |
| Leptos | 0.9.0-rc2 | same (final 0.8.23) | framework: pages and interactive parts |
| leptos_router | 0.9.0-rc2 | same (final 0.8.17) | addresses of the pages |
| leptos_meta | 0.9.0-rc2 | same (final 0.8.7) | titles and descriptions of the pages |
| leptos_axum | 0.9.0-rc2 | same (final 0.8.10) | prepares the pages in advance, during the build |
| axum | 0.8.9 | same | needed by leptos_axum, only during the build |
| tokio | 1.55.0 | same | the same, only during the build |
| wgpu | 31.0.1 | same | 3D relief, through WebGPU or WebGL 2 |
| glam | 0.34.4 | same | geometry of the relief |
| bytemuck | 1.25.2 | same | passes the relief to the graphics card |
| pdf-writer | 0.16.0 | same | makes the PDF dossier |
| miniz_oxide | 0.9.1 | same | compresses the contents of the PDF |
| serde | 1.0.230 | same | passes data to the interactive parts |
| wasm-bindgen | 0.2.131 | same | connects Rust with the browser |
| wasm-bindgen-futures | 0.4.81 | same | the same, for waiting |
| js-sys | 0.3.108 | same | access to JavaScript |
| web-sys | 0.3.108 | same | access to the functions of the browser |
| console_error_panic_hook | 0.1.7 | same | readable error messages |
| atlas, atlas-core, relief | 0.1.0 | our code, not published anywhere | the site itself |

`rc2` means that Leptos is a preview release. There is nothing newer, but version 0.9 is not final yet. The latest final one belongs to the 0.8 branch.

## 2. Fonts

| Font | Ours | Latest | Licence |
|---|---|---|---|
| Piazzolla | 2.005 | same | SIL Open Font License 1.1 |
| Commissioner | 1.012 | same | SIL Open Font License 1.1 |
| Helvetica, only in the PDF dossier | no number | no number | a standard PDF font, not embedded, supplied by the viewer |

Commissioner 1.012 comes from the Google Fonts repository on GitHub (`google/fonts`), because the Google Fonts service still serves version 1.001. It was cut to the same letters and the same weights, 400 to 800, as before.

## 3. Build

Here bold marks what is newer than at least one of the two columns. The GitHub column describes the current settings: the Ubuntu 26.04 image of 14 December 2026 by its own description, and the Node.js that the build installs. GitHub updates the image itself, so some versions may change.

| Program | On GitHub, where the site is released | On this computer | Latest |
|---|---|---|---|
| rustc | 1.101.0 | 1.101.0 | same |
| Cargo | from the Rust 1.101.0 toolchain | 1.101.0 | same |
| Clippy | from the Rust 1.101.0 toolchain | 0.1.101 | same |
| rustfmt | from the Rust 1.101.0 toolchain | 1.12.0 | same |
| rustup | 1.29.3 | 1.29.4 | **1.29.4** |
| cargo-leptos | 0.3.14 | 0.3.14 | same |
| wasm-bindgen, the program | 0.2.131 | 0.2.131 | same |
| wasm-opt (Binaryen) | 134.a | 134.a | same |
| LLVM inside Rust | 23.1.8 | 23.1.8 | same |
| C compiler, links the program | GCC of the image, which has 13.4.0, 14.3.0 and 15.2.0 | Clang 23.1.8 (llvm-mingw) | **GCC 16.2**, Clang same |
| Node.js | 26.15.1 | 26.15.1 | same |
| npm | 11.21.3, comes with Node.js | 12.2.3 | **12.2.3** |
| Git | 2.56.1 | 2.56.1.windows.2 | **2.98.0**, for Windows the latest is 2.56.1.windows.2 |
| Bash | 5.3.9 | 5.3.20 | **5.3.20** |
| Google Chrome, for the checks | 159.0.8154.58 | 159.0.8154.113 | **159.0.8154.112** for Linux, 159.0.8154.113 for Windows |
| Ubuntu | 26.04.1 | none | same among long-term releases, the newest is **26.10** |
| Ubuntu 26.04 image on GitHub | 20261214.36 | none | same |
| Windows 11 | none | 26H2, 26300.10253 | same |

Chrome 160 for Windows has begun to roll out, but to less than one percent of users.

Inside cargo-leptos 0.3.14:

| What | Inside cargo-leptos | Latest |
|---|---|---|
| lightningcss, styles | 1.0.0-alpha.72 | same, there has been no final one yet |
| swc, JavaScript | 79.0.0 | **85.0.0** |
| wasm_split_cli_support, divides the program into parts | 0.2.5 | same |

The project has no npm packages: there is no `package.json`, the scripts in `tools/` use only Node.js itself.

## 4. Release and hosting

| What | Ours | Latest |
|---|---|---|
| Vercel CLI | 69.10.0 | same |
| Vercel Build Output API | 3 | same |
| actions/checkout | 7.0.1 | same |
| actions/cache | 6.1.0 | same |
| actions/setup-node | 7.2.0 | same |
| actions/upload-artifact | 7.0.2 | same |
| actions/download-artifact | 8.0.2 | same |
| GitHub Actions Runner | 2.338.2 | **2.339.1**, installed by GitHub itself |
| Vercel hosting | no number | cloud service, updates itself |
| GitHub | no number | cloud service, updates itself |

## 5. Extracting and checking the data

They run only on this computer and never reach the site. Python 3.14 stays beside: other projects run on it.

PyMuPDF 2.3 is installed without the package onnxruntime, which does not exist for Python 3.15 yet. It only serves the recognition of page layouts, which the scripts do not use. After the update all five tables were read from the reports again and are the same to the byte.

| Program | Ours | Latest | What for |
|---|---|---|---|
| Python | 3.15.3, in the project folder `.venv` | same | the scripts of the checks |
| PyMuPDF | 2.3 | same | reads the reports and dossiers in PDF |
| NumPy | 2.5.5 | same | independent calculation of the map of weights |
| pdftotext (Xpdf) | 4.06 | same | second, independent reading of the PDFs |
| Windows.Media.Ocr | part of Windows, no number | updated with Windows | third reading: recognition of page pictures |
| GitHub CLI | 2.108.0 | same | starting a release |
| curl | 8.23.0 | **8.24.0** | checking live addresses |

## 6. All Rust libraries

`Cargo.lock` lists 314 packages: 3 of ours and 311 of others. 259 have the latest version, a newer one exists for 52. A name that appears twice is used in two versions at once.

Of these 52:

- 1 can be updated at once: syn 3.0.11 came out on the same day, after the update.
- 2 are held in place by other libraries: generic-array and matchit.
- For 49 the new version belongs to the next, incompatible branch. Leptos, wgpu and other libraries bring them in and have to move first.

### 6.1. Code for the browser: 158, a newer version exists for 12

| Library | Ours | Latest | Library | Ours | Latest |
|---|---|---|---|---|---|
| adler2 | 2.0.1 | same | miniz_oxide | 0.9.1 | same |
| any_spawner | 0.3.0 | same | naga | 31.0.1 | same |
| anyhow | 1.0.105 | same | naga-types | 31.0.1 | same |
| arrayvec | 0.7.9 | same | next_tuple | 0.1.0 | same |
| async-lock | 3.5.0 | same | num-traits | 0.2.19 | same |
| async-once-cell | 0.5.4 | same | oco_ref | 0.2.1 | same |
| base64 | 0.23.1 | same | once_cell | 1.21.4 | same |
| bit-set | 0.11.1 | same | or_poisoned | 0.1.0 | same |
| bit-vec | 0.10.2 | same | parking_lot | 0.12.5 | **0.13.0** |
| bitflags | 2.13.2 | same | parking_lot_core | 0.9.12 | **0.10.0** |
| bytemuck | 1.25.2 | same | pathdiff | 0.2.3 | same |
| bytes | 1.12.2 | same | pdf-writer | 0.16.0 | same |
| camino | 1.2.6 | same | percent-encoding | 2.3.2 | same |
| cfg-if | 1.0.5 | same | pin-project | 1.2.0 | same |
| codee | 0.3.5 | same | pin-project-lite | 0.2.19 | same |
| codespan-reporting | 0.13.1 | same | potential_utf | 0.1.6 | same |
| concurrent-queue | 2.5.0 | same | proc-macro2 | 1.0.112 | same |
| config | 0.15.27 | same | proc-macro2-diagnostics | 0.11.0 | same |
| console_error_panic_hook | 0.1.7 | same | profiling | 1.0.18 | same |
| const-str | 1.1.0 | same | quote | 1.0.47 | same |
| const_format | 0.2.37 | same | raw-window-handle | 0.6.2 | same |
| const_str_slice_concat | 0.1.0 | same | reactive_graph | 0.3.0-rc2 | same (final 0.2.16) |
| convert_case | 0.6.0 | **0.12.0** | reactive_stores | 0.5.0-rc2 | same (final 0.4.4) |
| crossbeam-utils | 0.8.23 | same | rstml | 0.13.1 | same |
| drain_filter_polyfill | 0.1.3 | same | rustc-hash | 1.1.0 | **2.1.5** |
| either | 1.19.0 | same | rustc-hash | 2.1.5 | same |
| either_of | 0.1.9 | same | ryu | 1.0.23 | same |
| equivalent | 1.0.3 | same | same-file | 1.0.6 | same |
| erased | 0.1.2 | same | scopeguard | 1.2.0 | same |
| event-listener | 5.4.2 | same | send_wrapper | 0.6.0 | same |
| event-listener-strategy | 0.5.4 | same | serde | 1.0.230 | same |
| foldhash | 0.2.0 | same | serde_core | 1.0.230 | same |
| form_urlencoded | 1.2.3 | same | serde_json | 1.0.157 | same |
| futures | 0.3.34 | same | serde_qs | 1.1.3 | same |
| futures-channel | 0.3.34 | same | serde_spanned | 1.1.3 | same |
| futures-core | 0.3.34 | same | server_fn | 0.9.0-rc2 | same (final 0.8.13) |
| futures-executor | 0.3.34 | same | slab | 0.4.12 | same |
| futures-io | 0.3.34 | same | slotmap | 1.1.1 | same |
| futures-sink | 0.3.34 | same | smallvec | 1.16.7 | **2.0.0** |
| futures-task | 0.3.34 | same | stable_deref_trait | 1.2.1 | same |
| futures-util | 0.3.34 | same | static_assertions | 1.1.0 | same |
| glam | 0.34.4 | same | syn | 3.0.10 | **3.0.11** |
| gloo-net | 0.7.0 | **0.8.0** | tachys | 0.3.0-rc2 | same (final 0.2.19) |
| gloo-utils | 0.3.1 | same | thiserror | 2.0.24 | same |
| glow | 0.18.0 | same | throw_error | 0.4.0-rc2 | same (final 0.3.1) |
| guardian | 1.3.0 | same | tinystr | 0.8.5 | same |
| half | 2.7.1 | same | toml | 1.2.3+spec-1.1.0 | same |
| hashbrown | 0.17.2 | same | toml_datetime | 1.1.3+spec-1.1.0 | same |
| html-escape | 0.3.1 | same | toml_parser | 1.1.7+spec-1.1.0 | same |
| http | 1.6.0 | same | typed-builder | 0.23.2 | **0.24.1** |
| hydration_context | 0.4.0-rc2 | same (final 0.3.2) | unicode-ident | 1.0.27 | same |
| icu_collections | 2.4.0 | same | unicode-segmentation | 1.14.0 | same |
| icu_locale_core | 2.4.0 | same | unicode-width | 0.2.3 | same |
| icu_normalizer | 2.4.0 | same | url | 2.5.9 | same |
| icu_normalizer_data | 2.4.0 | same | utf8_iter | 1.1.0 | same |
| icu_properties | 2.4.0 | same | utf_types | 1.0.0 | same |
| icu_properties_data | 2.4.0 | same | walkdir | 2.5.1 | **3.1.1** |
| icu_provider | 2.4.0 | same | wasm-bindgen | 0.2.131 | same |
| idna | 1.1.0 | same | wasm-bindgen-futures | 0.4.81 | same |
| idna_adapter | 1.2.2 | same | wasm-bindgen-shared | 0.2.131 | same |
| indexmap | 2.15.0 | same | wasm-streams | 0.7.1 | same |
| itertools | 0.15.0 | **0.16.0** | wasm_split_helpers | 0.2.3 | same |
| itoa | 1.0.19 | same | web-sys | 0.3.108 | same |
| js-sys | 0.3.108 | same | wgpu | 31.0.1 | same |
| konst | 0.2.20 | **0.4.3** | wgpu-core | 31.0.1 | same |
| konst_macro_rules | 0.2.19 | same | wgpu-core-deps-wasm | 31.0.1 | same |
| leptos | 0.9.0-rc2 | same (final 0.8.23) | wgpu-hal | 31.0.1 | same |
| leptos_config | 0.9.0-rc2 | same (final 0.8.10) | wgpu-naga-bridge | 31.0.1 | same |
| leptos_dom | 0.9.0-rc2 | same (final 0.8.8) | wgpu-sync | 31.0.1 | same |
| leptos_hot_reload | 0.9.0-rc2 | same (final 0.8.7) | wgpu-types | 31.0.1 | same |
| leptos_meta | 0.9.0-rc2 | same (final 0.8.7) | winnow | 1.0.5 | same |
| leptos_router | 0.9.0-rc2 | same (final 0.8.17) | writeable | 0.6.4 | same |
| leptos_server | 0.9.0-rc2 | same (final 0.8.8) | xxhash-rust | 0.8.21 | same |
| libm | 0.2.16 | same | yoke | 0.8.4 | same |
| litemap | 0.8.3 | same | zerocopy | 0.8.66 | same |
| lock_api | 0.4.14 | **0.5.0** | zerofrom | 0.1.8 | same |
| log | 0.4.35 | same | zerotrie | 0.2.5 | same |
| macro_rules_attribute | 0.2.3 | same | zerovec | 0.11.9 | same |
| memchr | 2.8.4 | same | zmij | 1.0.23 | same |

### 6.2. Build and checks only: 113, a newer version exists for 22

| Library | Ours | Latest | Library | Ours | Latest |
|---|---|---|---|---|---|
| async-trait | 0.1.95 | same | paste | 1.0.15 | same |
| atomic-waker | 1.1.2 | same | pastey | 0.2.4 | same |
| attribute-derive | 0.11.0 | same | pin-project-internal | 1.2.0 | same |
| attribute-derive-macro | 0.11.0 | same | ppv-lite86 | 0.2.21 | same |
| autocfg | 1.5.2 | same | prettyplease | 0.3.1 | same |
| axum | 0.8.9 | same | proc-macro-utils | 0.10.0 | same |
| axum-core | 0.5.6 | same | quote-use | 0.9.0 | same |
| base16 | 0.2.1 | same | quote-use-macros | 0.9.0 | same |
| base64 | 0.22.1 | **0.23.1** | rand | 0.10.5 | same |
| block-buffer | 0.10.4 | **0.12.3** | rand | 0.9.5 | **0.10.5** |
| bumpalo | 3.20.4 | same | rand_chacha | 0.9.0 | **0.10.1** |
| bytemuck_derive | 1.12.1 | same | rand_core | 0.10.1 | same |
| cfg_aliases | 0.2.2 | same | rand_core | 0.9.5 | **0.10.1** |
| chacha20 | 0.10.2 | same | reactive_stores_macro | 0.5.0-rc2 | same (final 0.4.4) |
| collection_literals | 1.0.3 | same | rustc_version | 0.4.1 | same |
| const_format_proc_macros | 0.2.37 | same | rustversion | 1.0.23 | same |
| convert_case | 0.12.0 | same | semver | 1.0.28 | same |
| core_detect | 1.0.0 | same | serde_derive | 1.0.230 | same |
| cpufeatures | 0.2.17 | **0.3.2** | serde_path_to_error | 0.1.20 | same |
| cpufeatures | 0.3.2 | same | serde_urlencoded | 0.7.1 | same |
| crypto-common | 0.1.7 | **0.2.2** | server_fn_macro | 0.9.0-rc2 | same (final 0.8.12) |
| data-encoding | 2.11.1 | same | sha1 | 0.10.7 | **0.11.0** |
| derive-where | 1.7.0 | same | sha2 | 0.10.9 | **0.11.3** |
| digest | 0.10.7 | **0.11.3** | simdutf8 | 0.1.5 | same |
| displaydoc | 0.2.7 | same | socket2 | 0.6.7 | same |
| document-features | 0.2.12 | same | spin | 0.9.9 | **0.12.3** |
| encoding_rs | 0.8.44 | same | syn | 2.0.119 | **3.0.11** |
| futures-macro | 0.3.34 | same | sync_wrapper | 1.0.3 | same |
| generic-array | 0.14.7 | **1.4.5** | synstructure | 0.14.0 | same |
| getrandom | 0.3.4 | **0.4.4** | thiserror-impl | 2.0.24 | same |
| getrandom | 0.4.4 | same | tokio | 1.55.0 | same |
| http-body | 1.1.0 | same | tokio-macros | 2.7.2 | same |
| http-body-util | 0.1.5 | same | tokio-tungstenite | 0.29.0 | **0.30.0** |
| http-range-header | 0.4.2 | **1.1.0** | tokio-util | 0.7.20 | same |
| httparse | 1.10.1 | same | tower | 0.5.3 | same |
| httpdate | 1.0.4 | same | tower-http | 0.7.1 | same |
| hyper | 1.13.1 | same | tower-layer | 0.3.3 | same |
| hyper-util | 0.1.22 | same | tower-service | 0.3.3 | same |
| interpolator | 0.5.0 | same | tracing | 0.1.45 | same |
| inventory | 0.3.29 | same | tracing-core | 0.1.37 | same |
| leptos_axum | 0.9.0-rc2 | same (final 0.8.10) | tungstenite | 0.29.0 | **0.30.0** |
| leptos_integration_utils | 0.9.0-rc2 | same (final 0.8.9) | typed-builder-macro | 0.23.2 | **0.24.1** |
| leptos_macro | 0.9.0-rc2 | same (final 0.8.20) | typenum | 1.20.1 | same |
| leptos_router_macro | 0.9.0-rc2 | same (final 0.8.7) | unicase | 2.10.0 | same |
| libc | 0.2.192 | same | unicode-xid | 0.2.6 | same |
| litrs | 1.1.0 | same | version_check | 0.9.5 | same |
| lru | 0.18.5 | **0.19.2** | wasm-bindgen-macro | 0.2.131 | same |
| macro_rules_attribute-proc_macro | 0.2.3 | same | wasm-bindgen-macro-support | 0.2.131 | same |
| manyhow | 0.14.1 | same | wasm_split_macros | 0.2.2 | same |
| manyhow-macros | 0.14.1 | same | winapi-util | 0.1.11 | same |
| matchit | 0.8.4 | **0.9.2** | windows-link | 0.2.1 | **0.101.0** |
| mime | 0.3.18 | same | windows-sys | 0.61.2 | **0.101.0** |
| mime_guess | 2.0.5 | same | yoke-derive | 0.8.4 | same |
| mio | 1.2.6 | same | zerocopy-derive | 0.8.66 | same |
| multer | 3.1.0 | same | zerofrom-derive | 0.1.8 | same |
| multiversion_no_op | 1.0.0 | same | zerovec-derive | 0.11.7 | same |
| parking | 2.2.1 | same |  |  |  |

### 6.3. Listed for other systems: 40, a newer version exists for 18

They serve Windows, Android, macOS and other systems, or features that are switched off. They are part of neither the build on GitHub nor the browser code, so they are not on the live site.

| Library | Ours | Latest | Library | Ours | Latest |
|---|---|---|---|---|---|
| crunchy | 0.2.4 | same | termcolor | 1.4.1 | same |
| dlib | 0.5.3 | same | toml_writer | 1.2.0+spec-1.1.0 | same |
| gl_generator | 0.14.0 | same | wasi | 0.11.1+wasi-snapshot-preview1 | **0.14.7+wasi-0.2.4** |
| glutin_wgl_sys | 0.6.1 | same | wasip2 | 1.0.4+wasi-0.2.12 | **2.0.2+wasi-0.2.12** |
| jni-sys | 0.3.1 | **0.4.1** | wayland-sys | 0.31.11 | same |
| jni-sys | 0.4.1 | same | wgpu-core-deps-linux-android-bsd | 31.0.1 | same |
| jni-sys-macros | 0.4.1 | same | wgpu-core-deps-windows | 31.0.1 | same |
| khronos-egl | 6.0.0 | same | windows | 0.62.2 | **0.101.0** |
| khronos_api | 3.1.0 | same | windows-collections | 0.3.2 | **0.101.0** |
| libloading | 0.8.9 | **0.9.1** | windows-core | 0.62.2 | **0.101.0** |
| ndk-sys | 0.6.0+11769913 | same | windows-future | 0.3.2 | **0.101.0** |
| objc2 | 0.6.5 | same | windows-implement | 0.60.2 | **0.101.0** |
| objc2-encode | 4.1.0 | same | windows-interface | 0.59.3 | **0.101.0** |
| pkg-config | 0.3.34 | same | windows-link | 0.101.0 | same |
| portable-atomic | 1.15.0 | same | windows-numerics | 0.3.1 | **0.101.0** |
| portable-atomic-util | 0.2.8 | same | windows-result | 0.4.1 | **0.101.0** |
| r-efi | 5.3.0 | **7.2.0** | windows-strings | 0.5.1 | **0.101.0** |
| r-efi | 7.2.0 | same | windows-threading | 0.2.1 | **0.101.0** |
| redox_syscall | 0.5.18 | **0.10.0** | wit-bindgen | 0.57.1 | **0.64.1** |
| renderdoc-sys | 1.1.0 | same | xml-rs | 0.8.29 | **1.0.0** |

## 7. Where the latest versions come from

- Rust libraries, cargo-leptos, wasm-bindgen, lightningcss, swc: the registry crates.io, without withdrawn releases.
- Rust and rustup: static.rust-lang.org.
- Node.js: nodejs.org. npm and the Vercel CLI: registry.npmjs.org.
- Python: python.org. PyMuPDF and NumPy: pypi.org.
- Binaryen, LLVM, Git for Windows, GitHub CLI, GitHub actions and images: the release pages on github.com.
- Git: git-scm.com. Bash: ftp.gnu.org. GCC: gcc.gnu.org. curl: curl.se. Xpdf: xpdfreader.com.
- Chrome: versionhistory.googleapis.com. Ubuntu: changelogs.ubuntu.com. Windows: learn.microsoft.com.
- Fonts: the files in the Google Fonts repository, github.com/google/fonts.
- Build Output API: vercel.com/docs.

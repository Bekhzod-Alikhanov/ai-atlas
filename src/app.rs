use crate::i18n::{Lang, text};
use crate::lab::Laboratory;
use leptos::prelude::*;
use leptos_meta::{MetaTags, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::static_routes::StaticRoute;
use leptos_router::{SsrMode, path};
use terraces_core::{OFFICIAL, OFFICIAL_2025, countries, find, rank_at};

/// Runs before everything else: if a file of the page fails, the page says so instead of staying mute.
const WATCH: &str = "(()=>{const d=document.documentElement;if(/[?&](c|m|w|v|story)\\b/.test(location.search))d.setAttribute('data-linked','');const f=()=>{if(!d.hasAttribute('data-ready'))d.setAttribute('data-failed','')};addEventListener('unhandledrejection',f);addEventListener('error',f,true)})()";

pub fn shell(options: LeptosOptions) -> impl IntoView {
    let tx = text(Lang::default());
    view! {
        <!DOCTYPE html>
        <html lang=Lang::default().tag()>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{tx.title}</title>
                <meta name="description" content=tx.description/>
                <meta name="robots" content="noindex"/>
                <meta name="theme-color" content="#12292e"/>
                <link rel="icon" href="/icon.svg" type="image/svg+xml"/>
                <link rel="stylesheet" href="/pkg/terraces.css"/>
                <script inner_html=WATCH></script>
                <HydrationScripts options islands=true/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Router>
            <Routes fallback=|| "Not found">
                <Route path=path!("/") view=Home ssr=SsrMode::Static(StaticRoute::new())/>
            </Routes>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    let tx = text(Lang::default());
    view! {
        <header class="bar">
            <h1>"Terraces"</h1>
            <p class="tagline">{tx.tagline}</p>
            <p class="booting">{tx.booting}</p>
            <p class="boot-failed" role="alert">{tx.boot_failed}</p>
        </header>
        <main>
            <Laboratory/>
            <Reading/>
        </main>
    }
}

/// Static text. It never reaches the WASM bundle.
#[component]
fn Reading() -> impl IntoView {
    let all = countries();
    let third = 1.0 / 3.0;
    let mixes = [
        ("Published 2026", OFFICIAL),
        ("2025 split", OFFICIAL_2025),
        ("Equal thirds", [third; 3]),
        ("Only state", [1.0, 0.0, 0.0]),
        ("Only engine", [0.0, 1.0, 0.0]),
        ("Only resilience", [0.0, 0.0, 1.0]),
    ];
    let names =
        ["United States", "France", "United Kingdom", "China", "Singapore", "India", "Kazakhstan", "Uzbekistan"];
    view! {
        <section class="read">
            <h2>"How to read it"</h2>
            <div class="cols">
                <p>
                    <b>"A point on the ground is a mix of weights. "</b>
                    "The closer to a corner, the more that group of pillars counts. The flag marks the mix Oxford Insights published for 2026: 30% state, 55% engine, 15% resilience."
                </p>
                <p>
                    <b>"Height is rank. "</b>
                    "One sheet is one place, equally thick for every country, and every tenth sheet is dark. The ground is cut at the 80th place; for countries that fall lower it is cut lower, and the rod shows where."
                </p>
                <p>
                    <b>"Every edge is a country. "</b>
                    "Along an edge two countries have equal scores. Step over it and one passes the other. The edges are computed exactly, not sampled."
                </p>
            </div>
            <h2>"Rank under six mixes"</h2>
            <div class="scroll">
                <table>
                    <thead>
                        <tr>
                            <th scope="col">"Country"</th>
                            {mixes.iter().map(|(n, _)| view! { <th scope="col">{*n}</th> }).collect_view()}
                        </tr>
                    </thead>
                    <tbody>
                        {names
                            .iter()
                            .filter_map(|n| find(n))
                            .map(|i| {
                                view! {
                                    <tr>
                                        <th scope="row">{all[i].name}</th>
                                        {mixes.iter().map(|(_, w)| view! { <td>{rank_at(all, i, *w)}</td> }).collect_view()}
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
            <h2>"What this is not"</h2>
            <ul>
                <li>"It is an experiment with weights, not a forecast and not a position of Oxford Insights."</li>
                <li>"A reform here is only a higher pillar score. Which policy would bring it, how long it takes and what it costs, the index does not say. Other countries keep their published scores, though in reality they move too."</li>
                <li>"A goal is suggested by likeness: among countries up to 3, 8 and 15 points ahead we take the one whose six pillars differ least, by weighted mean square. The plan ends one hundredth of a point above the goal. It counts points of the index and knows nothing about how hard they are to earn."</li>
                <li>"The story of Central Asia quotes the reports and names the page of the PDF file for every fact. Rows marked as our count are calculated from the published tables. A plan or a promise named in a report is not a result."</li>
                <li>"The three groups are ours. Oxford Insights publishes six pillars; inside each group we keep the published proportions."</li>
                <li>"Ranks away from the flag are calculated from published pillar scores, which are rounded to 0.01. At the flag the calculation repeats 192 of 196 published ranks; the other four differ by one place."</li>
                <li>"The 2025 split moves only the weights between the groups. The scores stay those of 2026, so it does not give the 2025 ranks."</li>
            </ul>
            <p class="source">
                "Source: Oxford Insights, "
                <cite>"Government AI Readiness Index 2026"</cite>
                ", pillar scores and ranks from PDF pages 118 to 130; weights from "
                <cite>"Framework and Methodology Report 2026"</cite>
                ", PDF page 19. Pillar data: "
                <a href="https://creativecommons.org/licenses/by-sa/4.0/">"CC BY-SA 4.0"</a>
                ", transformed by us. Not endorsed by Oxford Insights."
            </p>
        </section>
    }
}

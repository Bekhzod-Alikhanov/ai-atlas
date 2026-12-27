//! The whole table, and how the numbers are made. Every chart of the atlas can be read here as numbers.

use super::{Foot, Head, LICENCE, PILLARS, REPORT, SITE_URL, Sign, Top};
use crate::papers::Cite;
use crate::sheet;
use crate::sorter::Sorter;
use atlas_core::{PILLAR_WEIGHTS, REGIONS, countries, overall, past, rank_range, region_of, slug};
use leptos::prelude::*;

/// Headings of the table: the name, whether the best is the highest number, whether the cells are words.
const HEADS: [(&str, bool, bool); 14] = [
    ("Government", false, true),
    ("Rank 2026", false, false),
    ("Rank 2025", false, false),
    ("Score*", true, false),
    (PILLARS[0].0, true, false),
    (PILLARS[1].0, true, false),
    (PILLARS[2].0, true, false),
    (PILLARS[3].0, true, false),
    (PILLARS[4].0, true, false),
    (PILLARS[5].0, true, false),
    ("Best rank*", false, false),
    ("Worst rank*", false, false),
    ("Region", false, true),
    ("PDF page", false, false),
];

pub fn heads(sorted: bool) -> impl IntoView {
    let cells = HEADS
        .iter()
        .enumerate()
        .map(|(n, (name, down, words))| {
            if sorted {
                view! {
                    <th scope="col" aria-sort=(n == 1).then_some("ascending")>
                        <button type="button" data-down=down.then_some("") data-words=words.then_some("")>{*name}</button>
                    </th>
                }
                .into_any()
            } else {
                view! { <th scope="col">{*name}</th> }.into_any()
            }
        })
        .collect_view();
    view! { <tr>{cells}</tr> }
}

pub fn row(i: usize) -> impl IntoView {
    let c = &countries()[i];
    let (lo, hi) = rank_range(i);
    let region = REGIONS[region_of(i)];
    view! {
        <tr data-in=region>
            <th scope="row"><a href=format!("/country/{}", slug(c.name))>{c.name}</a></th>
            <td>{c.published_rank}</td>
            <td>{past(i).map_or("new".to_string(), |p| p.rank.to_string())}</td>
            <td>{format!("{:.2}", overall(c))}</td>
            {c.pillars.iter().map(|p| view! { <td>{format!("{p:.2}")}</td> }).collect_view()}
            <td>{lo}</td>
            <td>{hi}</td>
            <td class="text">{region}</td>
            <td>{c.pdf_page}</td>
        </tr>
    }
}

fn citation() -> String {
    format!(
        "Grau, G., Brouwer, J., Teather, N., Slack, O., Williamson, H. and Avelar, B. (2026), Government AI Readiness Index 2026, Oxford Insights. Overall scores, ranges and table: AI Readiness Atlas, {SITE_URL}/data."
    )
}

#[component]
pub fn Data() -> impl IntoView {
    let weights = (0..6)
        .map(|k| {
            let share = PILLAR_WEIGHTS[k] * 100.0;
            view! { <li style=format!("--weight:{share:.0}")><Sign k/> <b>{format!("{share:.0}%")}</b> <span>{PILLARS[k].0}</span></li> }
        })
        .collect_view();
    view! {
        <Head title="All 196 governments. AI Readiness Atlas" about="Ranks and scores of 196 governments in the Government AI Readiness Index 2026: a table to sort, a CSV file, the method and its limits."/>
        <div class="paper">
            <Top here="/data"/>
            <main id="main" class="wide">
                <h1>"All 196 governments"</h1>
                <p class="lead">"Click a heading to sort. Columns with a star are our calculation, everything else is printed in the report."</p>
                <div class="bar">
                    <Sorter/>
                    <div class="take">
                        <a download=sheet::FILE href=format!("/{}", sheet::FILE)>"Whole table as CSV"</a>
                        <a href="#method">"How the numbers are made"</a>
                    </div>
                </div>
                <div class="scroll" id="table" tabindex="0" role="region" aria-label="Table of 196 governments">
                    <table>
                        <thead>{heads(true)}</thead>
                        <tbody>{(0..countries().len()).map(row).collect_view()}</tbody>
                    </table>
                </div>

                <section id="method">
                    <h2>"How the score is made"</h2>
                    <p class="lead">"Six pillars from 0 to 100 are added up by these weights. The authors changed them in 2026."</p>
                    <ol class="shares">{weights}</ol>
                    <p class="fineprint"><small>"Framework and Methodology Report 2026, PDF page 19."</small></p>
                </section>

                <section class="two">
                    <div>
                        <h2>"Printed in the report"</h2>
                        <ul class="notes">
                            <li>"Ranks of 2026 and 2025."</li>
                            <li>"Scores of the six pillars, with two digits."</li>
                            <li>"The weights of the pillars and the nine regions."</li>
                            <li>"The average score of each region."</li>
                        </ul>
                    </div>
                    <div>
                        <h2>"Counted by us"</h2>
                        <ul class="notes">
                            <li>"Overall scores. The table of the report has none, so we add up the pillars. Our order repeats 192 of 196 printed ranks, the other four differ by one place."</li>
                            <li>"Ranks by a single pillar, and averages of single pillars."</li>
                            <li>"The best and the worst rank. We change the weights between three groups: policy, governance and adoption; infrastructure and development; resilience. Inside a group the printed proportions stay."</li>
                            <li>"The scores of 2025 under the weights of 2026."</li>
                            <li>"Similar governments: the smallest differences in the six pillars, weighted like the score."</li>
                        </ul>
                    </div>
                </section>

                <section>
                    <h2>"What the numbers cannot say"</h2>
                    <ul class="notes">
                        <li>"A better rank is not the same as progress. Between 2025 and 2026 the weights and some of the indicators changed. The report asks to compare years with caution (PDF page 98)."</li>
                        <li>"Close neighbours are not really apart: Singapore, China and South Korea are within 0.05 points."</li>
                        <li>"6.6 percent of the data points of 2026 are estimates of the authors (PDF page 8)."</li>
                        <li>"The index is no absolute measure of how prepared a government is. It compares governments by the criteria of one edition (PDF page 98)."</li>
                    </ul>
                </section>

                <section id="sources">
                    <h2>"Citation and licence"</h2>
                    <blockquote id="citation">{citation()}</blockquote>
                    <div class="take"><Cite/></div>
                    <p class="lead">
                        "The scores come from the " <a href=REPORT>"report of Oxford Insights"</a> ". They and this table are shared under "
                        <a href=LICENCE>"CC BY-SA 4.0"</a> ": use them freely, name the source, keep the licence."
                    </p>
                </section>
            </main>
            <Foot/>
        </div>
    }
}

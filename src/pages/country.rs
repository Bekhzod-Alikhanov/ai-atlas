//! One room for one country: where it is strong, where its points are lost, what changed, what could change.

use super::{Foot, Head, LICENCE, Names, PILLARS, REPORT, SITE_URL, Sign, Top, count_word, low, ordinal, the};
use crate::guide::Guide;
use crate::ladder::Ladder;
use crate::papers::{Cite, Papers};
use crate::versus::to_query;
use crate::{mentions, sheet, story};
use atlas_core::{
    PILLAR_WEIGHTS, Past, REGIONS, countries, lost_points, overall, past, pillar_rank, rank_range, region_members,
    region_of, region_pillar, region_rank, similar, slug, world_pillar,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use std::fmt::Write;

pub fn slugs() -> Vec<String> {
    countries().iter().map(|c| slug(c.name)).collect()
}

/// Pillars from the best rank in the world to the worst.
pub fn by_rank(who: usize) -> [usize; 6] {
    let mut order = [0, 1, 2, 3, 4, 5];
    order.sort_by_key(|&k| pillar_rank(who, k));
    order
}

pub fn against_region(who: usize) -> String {
    let above = (0..6).filter(|&k| countries()[who].pillars[k] > region_pillar(region_of(who), k)).count();
    match above {
        6 => "Above the average of its region in all six pillars".to_string(),
        0 => "Below the average of its region in all six pillars".to_string(),
        n => format!("Above the average of its region in {} of six pillars", count_word(n)),
    }
}

pub fn lost_words(who: usize) -> String {
    let lost = lost_points(who);
    let top = most_lost(who);
    format!("{:.0} of the {:.0} missing points are in {}", lost[top], lost.iter().sum::<f64>(), low(PILLARS[top].0))
}

/// The pillar that leaves out most points of the overall score.
pub fn most_lost(who: usize) -> usize {
    let lost = lost_points(who);
    (0..6).max_by(|&a, &b| lost[a].total_cmp(&lost[b])).unwrap_or(0)
}

fn places(n: u16) -> String {
    if n == 1 { "1 place".to_string() } else { format!("{n} places") }
}

pub fn year_title(was: u16, now: u16) -> String {
    match was.cmp(&now) {
        std::cmp::Ordering::Equal => "The same rank as a year ago".to_string(),
        std::cmp::Ordering::Greater => format!("Up {} in a year", places(was - now)),
        std::cmp::Ordering::Less => format!("Down {} in a year", places(now - was)),
    }
}

pub fn year_words(p: Past, now: u16) -> String {
    let weights = match p.rank.cmp(&p.reweighted) {
        std::cmp::Ordering::Equal => "The new weights alone would not have moved it.".to_string(),
        std::cmp::Ordering::Less => {
            format!("The new weights alone would have cost it {}.", places(p.reweighted - p.rank))
        }
        std::cmp::Ordering::Greater => {
            format!("The new weights alone would have given it {}.", places(p.rank - p.reweighted))
        }
    };
    let rest = match p.reweighted.cmp(&now) {
        std::cmp::Ordering::Equal => "The new scores moved it no further.".to_string(),
        std::cmp::Ordering::Greater => format!("New scores brought {}.", places(p.reweighted - now)),
        std::cmp::Ordering::Less => format!("New scores cost {}.", places(now - p.reweighted)),
    };
    format!("{weights} {rest}")
}

/// How a similar country differs most: one pillar where it is higher, one where it is lower.
pub fn differs(who: usize, other: usize) -> String {
    let all = countries();
    let mut gaps: Vec<(f64, usize)> = (0..6).map(|k| (all[other].pillars[k] - all[who].pillars[k], k)).collect();
    gaps.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (up, down) = (gaps[0], gaps[5]);
    let part = |(d, k): (f64, usize), word: &str| format!("{word} on {} by {:.1}", low(PILLARS[k].0), d.abs());
    match (up.0 >= 0.05, down.0 <= -0.05) {
        (true, true) => format!("{}, {}.", part(up, "Higher"), part(down, "lower")),
        (true, false) => format!("{}.", part(up, "Higher")),
        (false, true) => format!("{}.", part(down, "Lower")),
        (false, false) => "The same in every pillar.".to_string(),
    }
}

pub fn citation(who: usize) -> String {
    let c = &countries()[who];
    format!(
        "Grau, G., Brouwer, J., Teather, N., Slack, O., Williamson, H. and Avelar, B. (2026), Government AI Readiness Index 2026, Oxford Insights, p. {} of the PDF. Overall score and comparisons: AI Readiness Atlas, {SITE_URL}/country/{}.",
        c.pdf_page,
        slug(c.name)
    )
}

/// The two sentences under the name.
pub fn summary(who: usize) -> [String; 2] {
    let (all, order) = (countries(), by_rank(who));
    let (c, best, worst) = (&all[who], order[0], order[5]);
    [
        format!(
            "{} of {} governments, {} of {} in the region. Score {:.1} out of 100.",
            ordinal(c.published_rank),
            all.len(),
            ordinal(region_rank(who)),
            region_members(region_of(who)).len(),
            overall(c)
        ),
        format!(
            "Strongest: {}, {} in the world. Weakest: {}, {}.",
            low(PILLARS[best].0),
            ordinal(pillar_rank(who, best)),
            low(PILLARS[worst].0),
            ordinal(pillar_rank(who, worst))
        ),
    ]
}

pub fn range_title(who: usize) -> String {
    let (lo, hi) = rank_range(who);
    if lo == hi {
        format!("{} under any weights", ordinal(lo))
    } else {
        format!("With other weights it could stand anywhere from {} to {}", ordinal(lo), ordinal(hi))
    }
}

/// Where the text of the report names the country.
pub fn named(who: usize) -> String {
    let c = &countries()[who];
    let pages = mentions::pages(c.name);
    match pages.len() {
        0 => format!(
            "The text of the report does not name {}. Its scores stand in the annex, PDF page {}.",
            the(c.name),
            c.pdf_page
        ),
        1 => format!("The text of the report names {} on PDF page {}.", the(c.name), mentions::ranges(&pages)),
        _ => format!("The text of the report names {} on PDF pages {}.", the(c.name), mentions::ranges(&pages)),
    }
}

/// The country and the three closest ones side by side.
fn compare_link(who: usize) -> String {
    let set: Vec<usize> = std::iter::once(who).chain(similar(who, 3)).collect();
    format!("/compare{}", to_query(&set))
}

#[component]
pub fn Country() -> impl IntoView {
    let wanted = use_params_map().read_untracked().get("slug").unwrap_or_default();
    match countries().iter().position(|c| slug(c.name) == wanted) {
        Some(who) => view! { <Room who/> }.into_any(),
        None => view! { <p>"No such government in the index."</p> }.into_any(),
    }
}

#[component]
fn Room(who: usize) -> impl IntoView {
    let all = countries();
    let c = &all[who];
    let region = region_of(who);
    let order = by_rank(who);
    let [first, second] = summary(who);
    // A long name gets smaller letters.
    let size = if c.name.chars().count() > 14 { "long" } else { "" };
    let word = c.name.split(' ').map(|w| w.chars().count()).max().unwrap_or(1);
    let door = |i: usize, word: &'static str| {
        let c = &all[i];
        view! { <a href=format!("/country/{}", slug(c.name))><small>{word}</small> <b>{c.name}</b> <span>{ordinal(c.published_rank)}</span></a> }
    };
    view! {
        <Head title=format!("{}: {} of {}. AI Readiness Atlas", c.name, ordinal(c.published_rank), all.len()) about=format!("{first} {second}")/>
        <div class="room" data-region=region>
            <Top/>
            <main id="main">
                <header class="entry">
                    <div>
                        <p class="where"><a href=format!("/region/{}", slug(REGIONS[region]))>{REGIONS[region]}</a></p>
                        <h1 class=size style=format!("--word:{word}")>{c.name}</h1>
                        <p class="big">{first}</p>
                        <p class="big">{second}</p>
                    </div>
                    <Guide museum=false/>
                </header>
                {pillars(who, &order)}
                {vessels(who)}
                {year(who)}
                {firmness(who)}
                <section id="what-if">
                    <h2>"What if one pillar were higher?"</h2>
                    <Ladder who start=most_lost(who)/>
                    <div class="plaque">
                        <small>"A scenario, not a forecast. Only the published formula is used, all other governments stand still. What it costs to raise a pillar, the index does not say."</small>
                    </div>
                </section>
                <section id="similar">
                    <h2>"Governments with the most similar profile"</h2>
                    <ul class="like">
                        {similar(who, 4)
                            .into_iter()
                            .map(|i| {
                                let o = &all[i];
                                view! {
                                    <li>
                                        <a href=format!("/country/{}", slug(o.name))>{o.name}</a>
                                        <span>{format!("{}, score {:.1}", ordinal(o.published_rank), overall(o))}</span>
                                        <span>{differs(who, i)}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <div class="plaque">
                        <p><a href=compare_link(who)>"Compare the first three with it"</a></p>
                        <small>"Our measure: the smallest differences in the six pillars, weighted like the score. The report does not group governments this way."</small>
                    </div>
                </section>
                {papers(who)}
            </main>
            <nav class="doors" aria-label="Neighbours in the ranking">
                {(who > 0).then(|| door(who - 1, "One place up"))} {(who + 1 < all.len()).then(|| door(who + 1, "One place down"))}
            </nav>
            <Foot/>
            <Names/>
        </div>
    }
}

fn pillars(who: usize, order: &[usize; 6]) -> impl IntoView + use<> {
    let all = countries();
    let c = &all[who];
    let rows = order
        .iter()
        .map(|&k| {
            let ticks = all.iter().fold(String::new(), |mut d, o| {
                let _ = write!(d, "M{} 0v1", o.pillars[k]);
                d
            });
            let near = region_pillar(region_of(who), k);
            view! {
                <li>
                    <p><Sign k/> <b>{PILLARS[k].0}</b> <span>{PILLARS[k].1}</span></p>
                    <div class="track" aria-hidden="true">
                        <svg viewBox="0 0 100 1" preserveAspectRatio="none"><path d=ticks></path></svg>
                        <i class="world" style=format!("--at:{:.2}%", world_pillar(k))></i>
                        <i class="near" style=format!("--at:{near:.2}%")></i>
                        <i class="own" style=format!("--at:{:.2}%", c.pillars[k])></i>
                    </div>
                    <strong>{ordinal(pillar_rank(who, k))} <small>{format!("{:.1} points", c.pillars[k])}</small></strong>
                    <p class="sr">{format!("Average of the region {near:.1}, of the world {:.1}.", world_pillar(k))}</p>
                </li>
            }
        })
        .collect_view();
    view! {
        <section id="pillars">
            <h2>{against_region(who)}</h2>
            <p class="lead">
                "Every tick is a government, from 0 to 100 points. The large dot is " {the(c.name)}
                ". The diamond is the average of its region, the tall line the average of the world."
            </p>
            <ol class="six">{rows}</ol>
            <div class="plaque">
                <small><a href=REPORT>"Oxford Insights, 2026"</a> {format!(", PDF page {}. Ranks of single pillars are our count from the published scores.", c.pdf_page)}</small>
            </div>
        </section>
    }
}

fn vessels(who: usize) -> impl IntoView {
    let (c, lost) = (&countries()[who], lost_points(who));
    view! {
        <section id="points">
            <h2>{lost_words(who)}</h2>
            <p class="lead">"Each vessel is a pillar. The wider the vessel, the more it weighs in the score. The empty part is what is missing."</p>
            <ol class="vessels">
                {(0..6)
                    .map(|k| {
                        let class = if c.pillars[k] > 84.0 { "glass full" } else { "glass" };
                        view! {
                            <li style=format!("--weight:{:.0};--fill:{:.2}%", PILLAR_WEIGHTS[k] * 100.0, c.pillars[k])>
                                <div class=class><b>{format!("\u{2212}{:.1}", lost[k])}</b></div>
                                <p><Sign k/> <b>{PILLARS[k].0}</b> <span>{format!("weighs {:.0}%", PILLAR_WEIGHTS[k] * 100.0)}</span></p>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            <div class="plaque">
                <small>"Our calculation: the weight of a pillar times the points missing to 100. Weights: Framework and Methodology Report 2026, PDF page 19."</small>
            </div>
        </section>
    }
}

fn year(who: usize) -> impl IntoView {
    let c = &countries()[who];
    let now = c.published_rank;
    match past(who) {
        None => view! {
            <section id="year">
                <h2>"New in the edition of 2026"</h2>
                <p class="lead">"There is no rank of 2025 to compare with."</p>
            </section>
        }
        .into_any(),
        Some(p) => {
            let v = [p.rank, p.reweighted, now];
            let (lo, hi) = (v.iter().min().copied().unwrap_or(1), v.iter().max().copied().unwrap_or(1));
            // Small moves stay small: ten places take the full height, and no move takes none.
            let moved = f64::from(hi - lo);
            let y = v.map(|r| if moved > 0.0 { 100.0 * f64::from(r - lo) / moved } else { 0.0 });
            let tall = (moved / 10.0).min(1.0);
            let x = [8.0, 50.0, 92.0];
            let words = ["Rank in 2025", "Scores of 2025, weights of 2026", "Rank in 2026"];
            view! {
                <section id="year">
                    <h2>{year_title(p.rank, now)}</h2>
                    <p class="lead">{year_words(p, now)}</p>
                    <div class="steps" style=format!("--tall:{tall:.2}")>
                        <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
                            // Only the weights differ between these two. The next step has new indicators, so no line leads there.
                            <path d=format!("M{} {:.1}L{} {:.1}", x[0], y[0], x[1], y[1])></path>
                        </svg>
                        {(0..3)
                            .map(|i| {
                                view! {
                                    <p class=if i == 1 { "between" } else { "" } style=format!("--x:{}%;--y:{:.1}%", x[i], y[i])>
                                        <b>{ordinal(v[i])}</b>
                                        <span>{words[i]}</span>
                                    </p>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="plaque">
                        <small>"The line joins only what can be compared: the same scores under the old and the new weights. That middle step is our calculation. The scores of 2026 also contain new indicators, so the rest of the change is not pure progress. The report asks to compare years with caution (PDF page 98)."</small>
                    </div>
                </section>
            }
            .into_any()
        }
    }
}

fn firmness(who: usize) -> impl IntoView {
    let c = &countries()[who];
    let (lo, hi) = rank_range(who);
    let at = |r: u16| 100.0 * f64::from(r - 1) / 195.0;
    view! {
        <section id="weights">
            <h2>{range_title(who)}</h2>
            <div class="reach" style=format!("--lo:{:.2}%;--hi:{:.2}%;--at:{:.2}%", at(lo), at(hi), at(c.published_rank))>
                <i class="bar"></i>
                <i class="own"></i>
                {[1u16, 50, 100, 150, 196].map(|r| view! { <span style=format!("--at:{:.2}%", at(r))>{ordinal(r)}</span> }).collect_view()}
            </div>
            <div class="plaque">
                <p><a href=format!("/weights?c={}", slug(c.name))>"Try your own weights"</a></p>
                <small>"Our calculation. We vary the weights between three groups of pillars and keep the published proportions inside each group."</small>
            </div>
        </section>
    }
}

fn papers(who: usize) -> impl IntoView {
    let c = &countries()[who];
    let facts = story::facts_about(c.name);
    view! {
        <section id="sources">
            <h2>"What the reports say, and what to take along"</h2>
            {(!facts.is_empty())
                .then(|| {
                    view! {
                        <ul class="facts">
                            {facts
                                .into_iter()
                                .map(|f| {
                                    let word = if f.source.pages.len() == 1 { "PDF page" } else { "PDF pages" };
                                    view! { <li>{f.text} " " <a href=f.source.url()>{format!("{}, {word} {}", f.source.title(), mentions::ranges(&f.source.pages))}</a></li> }
                                })
                                .collect_view()}
                        </ul>
                    }
                })}
            <p class="lead">{named(who)}</p>
            {story::central_asia()
                .countries
                .contains(&who)
                .then(|| view! { <p class="lead"><a href="/story/central-asia">"Central Asia in eight steps"</a></p> })}
            <div class="take">
                <Papers who/>
                <Cite/>
                <a download=format!("{}-ai-readiness-2026.csv", slug(c.name)) href=sheet::as_link(&sheet::csv([who]))>"Numbers as CSV"</a>
                <a href="/data">"All 196 governments"</a>
            </div>
            <blockquote id="citation">{citation(who)}</blockquote>
            <p class="lead">"Scores and this page are shared under " <a href=LICENCE>"CC BY-SA 4.0"</a> "."</p>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    fn id(name: &str) -> usize {
        find(name).unwrap()
    }

    #[test]
    fn every_country_has_an_address_of_its_own() {
        let mut s = slugs();
        assert_eq!(s.len(), 196);
        assert!(s.iter().all(|a| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase() || c == '-')), "{s:?}");
        s.sort_unstable();
        s.dedup();
        assert_eq!(s.len(), 196);
    }

    #[test]
    fn headlines_of_uzbekistan() {
        let uz = id("Uzbekistan");
        assert_eq!(against_region(uz), "Above the average of its region in all six pillars");
        assert_eq!(lost_words(uz), "18 of the 43 missing points are in AI infrastructure");
        assert_eq!(year_title(62, 52), "Up 10 places in a year");
        assert_eq!(
            year_words(past(uz).unwrap(), 52),
            "The new weights alone would have cost it 2 places. New scores brought 12 places."
        );
        assert_eq!(differs(uz, id("Kazakhstan")), "Higher on resilience by 6.6, lower on governance by 5.9.");
    }

    #[test]
    fn words_bend_with_the_numbers() {
        assert_eq!(year_title(5, 6), "Down 1 place in a year");
        assert_eq!(year_title(7, 7), "The same rank as a year ago");
        let p = |rank, reweighted| Past { rank, reweighted };
        assert_eq!(
            year_words(p(9, 9), 9),
            "The new weights alone would not have moved it. The new scores moved it no further."
        );
        assert_eq!(
            year_words(p(9, 8), 10),
            "The new weights alone would have given it 1 place. New scores cost 2 places."
        );
    }
}

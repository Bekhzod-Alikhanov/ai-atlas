//! The nine regions: one page with all of them, and a room for each.

use super::lane::Lane;
use super::{Foot, Head, LICENCE, Names, PILLARS, REPORT, Sign, Top, count_word, list, low, ordinal, the};
use crate::guide::Guide;
use crate::papers::Cite;
use crate::versus::to_query;
use crate::{sheet, story};
use atlas_core::{
    REGIONS, chapter, countries, find_region, overall, region_mean, region_members, region_pillar, slug, world_mean,
    world_pillar,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use std::fmt::Write;

pub fn slugs() -> Vec<String> {
    REGIONS.iter().map(|r| slug(r)).collect()
}

/// A region inside a sentence.
fn in_words(r: usize) -> String {
    if REGIONS[r].starts_with("Middle") || REGIONS[r] == "Pacific" {
        format!("the {}", REGIONS[r])
    } else {
        REGIONS[r].to_string()
    }
}

fn first_letter(s: &str) -> String {
    s[..1].to_uppercase() + &s[1..]
}

fn against_world(r: usize) -> String {
    let (own, world) = (region_mean(r), world_mean());
    let word = match own - world {
        d if d.abs() < 1.0 => "about the same as",
        d if d > 0.0 => "above",
        _ => "below",
    };
    format!("{} governments. Average score {own:.1}, {word} the world average of {world:.1}.", region_members(r).len())
}

fn ends(r: usize) -> String {
    let (all, of) = (countries(), region_members(r));
    let (first, last) = (&all[of[0]], &all[of[of.len() - 1]]);
    if of.len() == 2 {
        let (a, b) = (first_letter(&the(first.name)), the(last.name));
        return format!("{a} is {} in the world, {b} {}.", ordinal(first.published_rank), ordinal(last.published_rank));
    }
    format!(
        "{} leads, {} in the world. {} is last, {}.",
        first_letter(&the(first.name)),
        ordinal(first.published_rank),
        first_letter(&the(last.name)),
        ordinal(last.published_rank)
    )
}

fn spread(r: usize) -> String {
    let (all, of) = (countries(), region_members(r));
    let (first, last) = (&all[of[0]], &all[of[of.len() - 1]]);
    format!("{:.0} points lie between {} and {}", overall(first) - overall(last), the(first.name), the(last.name))
}

/// Pillars from the largest lead over the world to the largest lag.
fn by_lead(r: usize) -> [usize; 6] {
    let mut order = [0, 1, 2, 3, 4, 5];
    let lead = |k: usize| region_pillar(r, k) - world_pillar(k);
    order.sort_by(|&a, &b| lead(b).total_cmp(&lead(a)));
    order
}

fn pillars_title(r: usize) -> String {
    let order = by_lead(r);
    let above = order.iter().filter(|&&k| region_pillar(r, k) > world_pillar(k)).count();
    let names = |of: &[usize]| list(&of.iter().map(|&k| low(PILLARS[k].0)).collect::<Vec<_>>());
    match above {
        6 => "Above the world average in all six pillars".to_string(),
        0 => "Below the world average in all six pillars".to_string(),
        1..=3 => format!("Above the world average in {} of six pillars: {}", count_word(above), names(&order[..above])),
        _ => format!("Below the world average only in {}", names(&order[above..])),
    }
}

/// Who has the highest score of the region in a pillar. Equal scores share the lead.
fn leaders(r: usize, k: usize) -> String {
    let (all, of) = (countries(), region_members(r));
    let top = of.iter().map(|&i| all[i].pillars[k]).fold(0.0, f64::max);
    let names: Vec<String> = of.iter().filter(|&&i| all[i].pillars[k] == top).map(|&i| the(all[i].name)).collect();
    match names.len() {
        1 => format!("{} leads with {top:.1}.", first_letter(&names[0])),
        2 | 3 => format!("{} lead with {top:.1}.", first_letter(&list(&names))),
        n => format!("{n} governments lead with {top:.1}."),
    }
}

fn citation(r: usize) -> String {
    let c = chapter(r);
    format!(
        "Grau, G., Brouwer, J., Teather, N., Slack, O., Williamson, H. and Avelar, B. (2026), Government AI Readiness Index 2026, Oxford Insights, pp. {}\u{2013}{} of the PDF. Comparisons: AI Readiness Atlas, {}/region/{}.",
        c.first_page,
        c.last_page,
        super::SITE_URL,
        slug(REGIONS[r])
    )
}

/// All members as ticks on a scale from 0 to 100.
fn ticks(values: impl Iterator<Item = f64>) -> String {
    values.fold(String::new(), |mut d, v| {
        let _ = write!(d, "M{v:.2} 0v1");
        d
    })
}

/// `/regions`: nine painted bands, the highest average first.
#[component]
pub fn Regions() -> impl IntoView {
    let all = countries();
    let last = REGIONS.len() - 1;
    let bands = (0..REGIONS.len())
        .map(|r| {
            let of = region_members(r);
            let line = format!(
                "{} governments. {} leads, {}.",
                of.len(),
                first_letter(&the(all[of[0]].name)),
                ordinal(all[of[0]].published_rank)
            );
            view! {
                <li class="band" data-region=r>
                    <h2><a href=format!("/region/{}", slug(REGIONS[r]))>{REGIONS[r]}</a></h2>
                    <p>{line}</p>
                    <div class="track" aria-hidden="true">
                        <svg viewBox="0 0 100 1" preserveAspectRatio="none"><path d=ticks(of.iter().map(|&i| overall(&all[i])))></path></svg>
                        <i class="world" style=format!("--at:{:.2}%", world_mean())></i>
                        <i class="near" style=format!("--at:{:.2}%", region_mean(r))></i>
                    </div>
                    <strong>{format!("{:.1}", region_mean(r))}</strong>
                </li>
            }
        })
        .collect_view();
    view! {
        <Head
            title="Nine regions. AI Readiness Atlas"
            about="Average AI readiness of governments in nine regions of the world, with every government on the same scale."
        />
        <div class="paper">
            <Top here="/regions"/>
            <main id="main" class="wide nine">
                <h1>{format!("Nine regions, from {:.0} points down to {:.0}", region_mean(0), region_mean(last))}</h1>
                <p class="lead">
                    {format!("Every tick is a government on a scale from 0 to 100. The diamond is the average of the region, the tall line the average of the world, {:.1}.", world_mean())}
                </p>
                <ol class="bands">{bands}</ol>
                <p class="fineprint">
                    <small>
                        <a href=REPORT>"Oxford Insights, 2026"</a>
                        ", PDF pages 47–97. The regions are those of the Framework and Methodology Report 2026, PDF page 70. The averages are our count and repeat the printed ones."
                    </small>
                </p>
            </main>
            <Foot/>
        </div>
    }
}

/// `/region/pacific`
#[component]
pub fn Region() -> impl IntoView {
    let wanted = use_params_map().read_untracked().get("slug").unwrap_or_default();
    match find_region(&wanted) {
        Some(r) => view! { <Room r/> }.into_any(),
        None => view! { <p>"No such region in the index."</p> }.into_any(),
    }
}

#[component]
fn Room(r: usize) -> impl IntoView {
    let name = REGIONS[r];
    let of = region_members(r);
    let word = name.split([' ', '-']).map(|w| w.chars().count()).max().unwrap_or(1);
    let size = if name.len() > 14 { "long" } else { "" };
    let door = |r: usize, word: &'static str| {
        view! { <a href=format!("/region/{}", slug(REGIONS[r]))><small>{word}</small> <b>{REGIONS[r]}</b> <span>{format!("{:.1}", region_mean(r))}</span></a> }
    };
    let set: Vec<usize> = of.iter().copied().take(4).collect();
    let compare = match set.len() {
        2 => "Compare the two".to_string(),
        n => format!("Compare the first {}", count_word(n)),
    };
    view! {
        <Head title=format!("{name}. AI Readiness Atlas") about=format!("{} {}", against_world(r), ends(r))/>
        <div class="room" data-region=r>
            <Top/>
            <main id="main">
                <header class="entry">
                    <div>
                        <p class="where"><a href="/regions">{format!("{} of nine regions", ordinal(r as u16 + 1))}</a></p>
                        <h1 class=size style=format!("--word:{word}")>{name}</h1>
                        <p class="big">{against_world(r)}</p>
                        <p class="big">{ends(r)}</p>
                    </div>
                    <Guide museum=false/>
                </header>
                {members(r)}
                {pillars(r)}
                {report(r)}
                {(r == 5)
                    .then(|| {
                        view! {
                            <section id="story">
                                <h2>"Central Asia in eight steps"</h2>
                                <p class="lead">"Kazakhstan, Uzbekistan, Kyrgyzstan, Tajikistan and Turkmenistan: who rose, what holds them back and what they have announced. Every fact has its page."</p>
                                <div class="take"><a href="/story/central-asia">"Read the story"</a></div>
                            </section>
                        }
                    })}
                <section id="sources">
                    <h2>"What to take along"</h2>
                    <div class="take">
                        <a href=format!("/compare{}", to_query(&set))>{compare}</a>
                        <a download=format!("{}-ai-readiness-2026.csv", slug(name)) href=sheet::as_link(&sheet::csv(of))>"Numbers as CSV"</a>
                        <Cite/>
                    </div>
                    <blockquote id="citation">{citation(r)}</blockquote>
                    <p class="lead">"Scores and this page are shared under " <a href=LICENCE>"CC BY-SA 4.0"</a> "."</p>
                </section>
            </main>
            <nav class="doors" aria-label="Neighbouring regions">
                {(r > 0).then(|| door(r - 1, "Higher average"))} {(r + 1 < REGIONS.len()).then(|| door(r + 1, "Lower average"))}
            </nav>
            <Foot/>
            <Names/>
        </div>
    }
}

fn members(r: usize) -> impl IntoView {
    let all = countries();
    let (own, world) = (region_mean(r), world_mean());
    let lanes = region_members(r)
        .into_iter()
        .map(|i| {
            let (c, s) = (&all[i], overall(&all[i]));
            Lane {
                name: c.name.to_string(),
                link: Some(format!("/country/{}", slug(c.name))),
                marks: vec![("all", world), ("mean", own), ("own", s)],
                bar: Some((0.0, s)),
                value: format!("{s:.1}"),
                extra: ordinal(c.published_rank),
            }
            .view()
        })
        .collect_view();
    view! {
        <section id="members">
            <h2>{spread(r)}</h2>
            <p class="lead">"Overall score from 0 to 100, and the rank in the world."</p>
            <div class="lanes tight">
                <p class="axis" aria-hidden="true"><span style=format!("--at:{own:.2}%")>{format!("region {own:.1}")}</span></p>
                <ol>{lanes}</ol>
                <p class="axis" aria-hidden="true"><span style=format!("--at:{world:.2}%")>{format!("world {world:.1}")}</span></p>
            </div>
            <div class="plaque">
                <small>
                    <a href=REPORT>"Oxford Insights, 2026"</a>
                    {format!(", PDF pages 118–130. Ranks are published. Overall scores are our sum of the six published pillars; the average of the region is printed in the report as {:.2} (PDF page {}).", chapter(r).average, chapter(r).first_page)}
                </small>
            </div>
        </section>
    }
}

fn pillars(r: usize) -> impl IntoView {
    let all = countries();
    let of = region_members(r);
    let rows = by_lead(r)
        .into_iter()
        .map(|k| {
            let (own, world) = (region_pillar(r, k), world_pillar(k));
            let sign = if own < world { "\u{2212}" } else { "+" };
            view! {
                <li>
                    <p><Sign k/> <b>{PILLARS[k].0}</b> <span>{PILLARS[k].1}</span></p>
                    <div class="track" aria-hidden="true">
                        <svg viewBox="0 0 100 1" preserveAspectRatio="none"><path d=ticks(of.iter().map(|&i| all[i].pillars[k]))></path></svg>
                        <i class="gap" style=format!("--lo:{:.2}%;--hi:{:.2}%", own.min(world), own.max(world))></i>
                        <i class="world" style=format!("--at:{world:.2}%")></i>
                        <i class="near" style=format!("--at:{own:.2}%")></i>
                    </div>
                    <strong>{format!("{sign}{:.1}", (own - world).abs())} <small>{format!("{own:.1} points")}</small></strong>
                    <p class="best">{leaders(r, k)}</p>
                    <p class="sr">{format!("Average of the world {world:.1}.")}</p>
                </li>
            }
        })
        .collect_view();
    view! {
        <section id="pillars">
            <h2>{pillars_title(r)}</h2>
            <p class="lead">"Every tick is a government of the region. The diamond is their average, the tall line the average of the world. The number on the right is the distance between the two."</p>
            <ol class="six">{rows}</ol>
            <div class="plaque">
                <small>{format!("Oxford Insights, 2026, PDF pages 118–130. Simple means of {} and of {} governments, our count.", of.len(), all.len())}</small>
            </div>
        </section>
    }
}

fn report(r: usize) -> impl IntoView {
    let c = chapter(r);
    let facts = ["Strong side", "Weak side", "In 2026"]
        .into_iter()
        .zip(story::region_facts(r))
        .map(|(head, f)| {
            view! {
                <li>
                    <b>{head}</b>
                    <span>{f.text} " " <a href=f.source.url()>{format!("PDF page {}", f.source.pages[0])}</a></span>
                </li>
            }
        })
        .collect_view();
    view! {
        <section id="report">
            <h2>"What the report says"</h2>
            <ul class="like three">{facts}</ul>
            <p class="lead">{format!("The chapter about {} fills PDF pages {}\u{2013}{} of the report.", in_words(r), c.first_page, c.last_page)}</p>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headlines_say_what_the_numbers_say() {
        assert_eq!(
            against_world(5),
            "17 governments. Average score 42.6, about the same as the world average of 42.2."
        );
        assert_eq!(ends(5), "India leads, 23rd in the world. Afghanistan is last, 185th.");
        assert_eq!(spread(5), "53 points lie between India and Afghanistan");
        assert_eq!(
            pillars_title(5),
            "Above the world average in two of six pillars: policy capacity and public sector adoption"
        );
        assert_eq!(pillars_title(1), "Above the world average in all six pillars");
        assert_eq!(pillars_title(8), "Below the world average in all six pillars");
        assert_eq!(ends(0), "The United States is 1st in the world, Canada 5th.");
    }

    #[test]
    fn every_region_has_a_whole_page_of_words() {
        for (r, name) in REGIONS.iter().enumerate() {
            let title = pillars_title(r);
            assert!(!title.contains("pillars: ,") && title.len() < 140, "{title}");
            assert!(citation(r).contains(&slug(name)));
        }
        assert_eq!(slugs().len(), 9);
        assert_eq!(in_words(4), "the Middle East and North Africa");
    }
}

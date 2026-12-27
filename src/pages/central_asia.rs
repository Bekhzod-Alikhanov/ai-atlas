//! `/story/central-asia`: five neighbours in eight steps. The words and the facts live in `data/story/central-asia.tsv`.

use super::lane::{Lane, rank_place};
use super::{Foot, Head, Names, Top, ordinal};
use crate::guide::Guide;
use crate::mentions::ranges;
use crate::story::{Fact, Kind, Row, Source, Step, central_asia};
use atlas_core::{countries, slug, world_mean, world_pillar};
use leptos::prelude::*;

/// One picture of a step: five lanes with a caption, a key and the pages of the numbers.
struct Figure {
    title: String,
    /// Class of a mark and what it stands for.
    key: Vec<(&'static str, String)>,
    lanes: Vec<Lane>,
    ends: Option<(&'static str, &'static str)>,
    sources: Vec<Source>,
    /// Some of the numbers are ours.
    counted: bool,
}

fn capital(s: &str) -> String {
    s[..1].to_uppercase() + &s[1..]
}

/// Ranks of a row, if it holds nothing else. Ranks of 2025 are written into the file of the story.
fn ranks(row: &Row, who: &[usize]) -> Option<Vec<u16>> {
    if matches!(row.kind, Kind::Overall | Kind::Pillar(_)) {
        return None;
    }
    row.cells(countries(), who).iter().map(|c| c.parse().ok()).collect()
}

fn name_and_link(i: usize) -> (String, Option<String>) {
    let name = countries()[i].name;
    (name.to_string(), Some(format!("/country/{}", slug(name))))
}

/// All rows with ranks of a step share one scale, so the moves can be seen.
fn rank_figure(rows: &[(&Row, Vec<u16>)], who: &[usize]) -> Figure {
    let now: Vec<u16> = who.iter().map(|&i| countries()[i].published_rank).collect();
    let label = |row: &Row| row.label.trim_end_matches(", calculated").to_string();
    let mut marks: Vec<(&'static str, String, Vec<u16>)> = Vec::new();
    match rows {
        [(row, v)] if row.kind == Kind::Rank => marks.push(("own", label(row), v.clone())),
        [(row, v)] => {
            marks.push(("was", "Rank in 2026".to_string(), now));
            marks.push(("own", label(row), v.clone()));
        }
        _ => {
            for (n, (row, v)) in rows.iter().enumerate() {
                let class = match n {
                    n if n + 1 == rows.len() => "own",
                    0 => "was",
                    _ => "then",
                };
                marks.push((class, label(row), v.clone()));
            }
        }
    }
    let lanes = who
        .iter()
        .enumerate()
        .map(|(j, &i)| {
            let (name, link) = name_and_link(i);
            let at: Vec<f64> = marks.iter().map(|(_, _, v)| rank_place(v[j])).collect();
            let before: Vec<String> = marks[..marks.len() - 1].iter().map(|(_, _, v)| ordinal(v[j])).collect();
            Lane {
                name,
                link,
                marks: marks.iter().zip(&at).map(|((class, _, _), at)| (*class, *at)).collect(),
                // A line joins the first two marks: they always differ in one thing only.
                bar: (at.len() > 1).then(|| (at[0], at[1])),
                value: marks.last().map(|(_, _, v)| ordinal(v[j])).unwrap_or_default(),
                extra: match before.as_slice() {
                    [] => String::new(),
                    [now] => format!("now {now}"),
                    more => format!("from {}", more.join(", ")),
                },
            }
        })
        .collect();
    Figure {
        title: "Rank in the world".to_string(),
        counted: rows.iter().any(|(r, _)| r.label.ends_with("calculated")),
        key: marks.iter().map(|(class, label, _)| (*class, label.clone())).collect(),
        lanes,
        ends: Some(("196th", "1st")),
        sources: rows.iter().flat_map(|(r, _)| r.sources.clone()).collect(),
    }
}

fn score_figure(row: &Row, who: &[usize]) -> Figure {
    let all = countries();
    let (title, world) = match row.kind {
        Kind::Pillar(k) => (super::PILLARS[k].0.to_string(), world_pillar(k)),
        _ => ("Overall score".to_string(), world_mean()),
    };
    let lanes = who
        .iter()
        .zip(row.cells(all, who))
        .map(|(&i, cell)| {
            let (name, link) = name_and_link(i);
            let v: f64 = cell.parse().unwrap_or_default();
            Lane {
                name,
                link,
                marks: vec![("all", world), ("own", v)],
                bar: Some((0.0, v)),
                value: format!("{v:.1}"),
                extra: String::new(),
            }
        })
        .collect();
    Figure {
        title,
        counted: row.kind == Kind::Overall,
        key: vec![("own", "The government".to_string()), ("all", format!("Average of the world, {world:.1}"))],
        lanes,
        ends: Some(("0", "100")),
        sources: row.sources.clone(),
    }
}

fn word_figure(row: &Row, who: &[usize]) -> Figure {
    let lanes = who
        .iter()
        .zip(row.cells(countries(), who))
        .map(|(&i, cell)| {
            let (name, link) = name_and_link(i);
            Lane { name, link, value: capital(&cell), ..Lane::default() }
        })
        .collect();
    Figure {
        title: row.label.to_string(),
        key: vec![],
        lanes,
        ends: None,
        sources: row.sources.clone(),
        counted: false,
    }
}

fn figures(step: &Step, who: &[usize]) -> Vec<Figure> {
    let mut out = Vec::new();
    let ranked: Vec<(&Row, Vec<u16>)> = step.rows.iter().filter_map(|r| Some((r, ranks(r, who)?))).collect();
    for row in &step.rows {
        match row.kind {
            Kind::Overall | Kind::Pillar(_) => out.push(score_figure(row, who)),
            Kind::Text if ranks(row, who).is_none() => out.push(word_figure(row, who)),
            _ => {}
        }
    }
    if !ranked.is_empty() {
        out.push(rank_figure(&ranked, who));
    }
    out
}

fn source_link(s: &Source) -> impl IntoView + use<> {
    let word = if s.pages.len() == 1 { "PDF page" } else { "PDF pages" };
    let mut pages = s.pages.clone();
    pages.sort_unstable();
    view! { <a href=s.url()>{format!("{}, {word} {}", s.title(), ranges(&pages))}</a> }
}

fn picture(f: Figure) -> impl IntoView {
    let class = if f.ends.is_some() { "lanes" } else { "lanes words" };
    let note = f.counted.then_some(if f.title.starts_with("Overall") {
        "The score is our sum of the six pillars."
    } else {
        "Ranks with other weights or scores are our count."
    });
    // Rows of one edition often cite the same pages.
    let mut sources: Vec<Source> = Vec::new();
    for s in f.sources {
        match sources.iter_mut().find(|o| o.edition == s.edition) {
            Some(o) => o.pages.extend(s.pages.iter().filter(|p| !o.pages.contains(p)).copied().collect::<Vec<_>>()),
            None => sources.push(s),
        }
    }
    // Our own numbers come from the pillar scores, which stand on the page of each country in the annex.
    if sources.is_empty() {
        let pages = central_asia()
            .countries
            .iter()
            .map(|&i| countries()[i].pdf_page)
            .collect::<std::collections::BTreeSet<_>>();
        sources.push(Source { edition: "2026", pages: pages.into_iter().collect() });
    }
    view! {
        <figure>
            <figcaption>{f.title}</figcaption>
            {(!f.key.is_empty())
                .then(|| view! { <p class="key">{f.key.into_iter().map(|(class, words)| view! { <span><i class=class></i> {words}</span> }).collect_view()}</p> })}
            <div class=class>
                <ol>{f.lanes.into_iter().map(Lane::view).collect_view()}</ol>
                {f.ends.map(|(a, b)| view! { <p class="axis" aria-hidden="true"><span style="--at:0%">{a}</span> <span style="--at:100%">{b}</span></p> })}
            </div>
            <small class="from">
                {sources.iter().map(|s| view! { {source_link(s)} ". " }).collect_view()}
                {note}
            </small>
        </figure>
    }
}

fn fact(f: &'static Fact) -> impl IntoView {
    view! { <li>{f.text} " " {source_link(&f.source)}</li> }
}

#[component]
pub fn CentralAsia() -> impl IntoView {
    let story = central_asia();
    let who = &story.countries;
    let steps = story
        .steps
        .iter()
        .enumerate()
        .map(|(n, step)| {
            view! {
                <section class="step" id=format!("step-{}", n + 1)>
                    <div class="told">
                        <p class="count">{format!("{} of {}", n + 1, story.steps.len())}</p>
                        <h2>{step.title}</h2>
                        <p class="lead">{step.lead}</p>
                        {(!step.facts.is_empty()).then(|| view! { <ul class="facts">{step.facts.iter().map(fact).collect_view()}</ul> })}
                        {step.note.map(|n| view! { <p class="facts">{n}</p> })}
                    </div>
                    <div class="shown">{figures(step, who).into_iter().map(picture).collect_view()}</div>
                </section>
            }
        })
        .collect_view();
    view! {
        <Head
            title="Central Asia in eight steps. AI Readiness Atlas"
            about="Kazakhstan, Uzbekistan, Kyrgyzstan, Tajikistan and Turkmenistan in the Government AI Readiness Index: who rose, what holds them back, what they have announced."
        />
        <div class="room" data-region="5">
            <Top/>
            <main id="main">
                <header class="entry">
                    <div>
                        <p class="where"><a href="/region/south-and-central-asia">"South and Central Asia"</a></p>
                        <h1 class="long" style="--word:7">"Central Asia in eight steps"</h1>
                        <p class="big">"Five neighbours, one index. Who rose, what holds them back and what they have announced."</p>
                    </div>
                    <Guide museum=false/>
                </header>
                {steps}
            </main>
            <nav class="doors" aria-label="Go on">
                <a href="/region/south-and-central-asia"><small>"The whole region"</small> <b>"South and Central Asia"</b> <span>"17 governments"</span></a>
                <a href=format!("/compare{}", crate::versus::to_query(&who[..4]))><small>"Side by side"</small> <b>"Compare"</b> <span>"the first four"</span></a>
            </nav>
            <Foot/>
            <Names/>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_has_its_pictures() {
        let s = central_asia();
        let kinds: Vec<Vec<(usize, usize)>> = s
            .steps
            .iter()
            .map(|st| figures(st, &s.countries).iter().map(|f| (f.lanes.len(), f.key.len())).collect())
            .collect();
        // Two for a score (the dot and the world), one to three for ranks, none for words.
        assert_eq!(
            kinds,
            [
                vec![(5, 2), (5, 1)],
                vec![(5, 3)],
                vec![(5, 2), (5, 2)],
                vec![(5, 2), (5, 2)],
                vec![(5, 0), (5, 2)],
                vec![(5, 0), (5, 2)],
                vec![(5, 2), (5, 2)],
                vec![(5, 2)],
            ]
        );
    }

    /// 2025 and 2026 are not joined: the line ends at the scores of 2025 under the weights of 2026.
    #[test]
    fn the_line_joins_only_what_can_be_compared() {
        let s = central_asia();
        let year = &figures(&s.steps[1], &s.countries)[0];
        let uz = &year.lanes[1];
        assert_eq!(uz.bar, Some((rank_place(62), rank_place(64))));
        assert_eq!((uz.value.as_str(), uz.extra.as_str()), ("52nd", "from 62nd, 64th"));
    }
}

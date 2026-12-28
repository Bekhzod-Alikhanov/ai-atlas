//! The comparison: it reads the names from the address, answers to the fields and draws the rows again.

use crate::pages::lane::Lane;
use crate::pages::{PILLARS, SITE_URL, Sign, data, list, low, ordinal};
use crate::sheet;
use atlas_core::{countries, find, overall, pillar_rank, search, slug, world_mean, world_pillar};
use leptos::prelude::*;

pub const MOST: usize = 4;
const MARKS: [&str; MOST] = ["m0", "m1", "m2", "m3"];

/// What the page shows without a choice.
pub fn usual() -> Vec<usize> {
    ["United States", "China", "India"].into_iter().filter_map(find).collect()
}

pub fn to_query(set: &[usize]) -> String {
    let names: Vec<String> = set.iter().map(|&i| slug(countries()[i].name)).collect();
    format!("?c={}", names.join(","))
}

/// Governments named in the address, each once, four at most.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn from_query(query: &str) -> Vec<usize> {
    let Some(named) = query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("c=")) else {
        return vec![];
    };
    let mut out = Vec::new();
    for i in named.replace("%2C", ",").split(',').filter_map(search) {
        if !out.contains(&i) && out.len() < MOST {
            out.push(i);
        }
    }
    out
}

/// Distance between the highest and the lowest value.
fn gap(values: impl Iterator<Item = f64>) -> f64 {
    let (lo, hi) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
    hi - lo
}

fn pillar_gap(set: &[usize], k: usize) -> f64 {
    gap(set.iter().map(|&i| countries()[i].pillars[k]))
}

/// Pillars from the largest distance to the smallest.
fn by_gap(set: &[usize]) -> [usize; 6] {
    let mut order = [0, 1, 2, 3, 4, 5];
    if set.len() > 1 {
        order.sort_by(|&a, &b| pillar_gap(set, b).total_cmp(&pillar_gap(set, a)));
    }
    order
}

fn headline(set: &[usize]) -> String {
    if set.len() < 2 {
        return "Add a second government to compare".to_string();
    }
    let order = by_gap(set);
    format!("Most apart on {}, closest on {}", low(PILLARS[order[0]].0), low(PILLARS[order[5]].0))
}

fn title(set: &[usize]) -> String {
    let names: Vec<String> = set.iter().map(|&i| countries()[i].name.to_string()).collect();
    format!("{}. AI Readiness Atlas", list(&names))
}

fn citation(set: &[usize]) -> String {
    let mut pages: Vec<u16> = set.iter().map(|&i| countries()[i].pdf_page).collect();
    pages.sort_unstable();
    pages.dedup();
    let pages: Vec<String> = pages.iter().map(ToString::to_string).collect();
    format!(
        "Grau, G., Brouwer, J., Teather, N., Slack, O., Williamson, H. and Avelar, B. (2026), Government AI Readiness Index 2026, Oxford Insights, {} {} of the PDF. Overall scores and comparison: AI Readiness Atlas, {SITE_URL}/compare{}.",
        if pages.len() == 1 { "p." } else { "pp." },
        list(&pages),
        to_query(set)
    )
}

/// One row of the picture. Without a pillar it is the overall score.
fn row(set: &[usize], pillar: Option<usize>) -> impl IntoView + use<> {
    let all = countries();
    let value = |i: usize| pillar.map_or_else(|| overall(&all[i]), |k| all[i].pillars[k]);
    let world = pillar.map_or_else(world_mean, world_pillar);
    let lanes = set
        .iter()
        .enumerate()
        .map(|(n, &i)| {
            Lane {
                name: all[i].name.to_string(),
                link: None,
                marks: vec![("all", world), (MARKS[n], value(i))],
                bar: None,
                value: format!("{:.1}", value(i)),
                extra: ordinal(pillar.map_or(all[i].published_rank, |k| pillar_rank(i, k))),
            }
            .view()
        })
        .collect_view();
    let (name, question) = pillar.map_or(("Overall score", "All six pillars, by their weights"), |k| PILLARS[k]);
    let far = (set.len() > 1).then(|| {
        let g = gap(set.iter().map(|&i| value(i)));
        view! { <strong>{format!("{g:.1}")} <small>"points apart"</small></strong> }
    });
    view! {
        <li>
            <p>{pillar.map(|k| view! { <Sign k/> })} <b>{name}</b> <span>{question}</span></p>
            <ol class="lanes">{lanes}</ol>
            {far}
        </li>
    }
}

#[island(lazy)]
pub fn Versus() -> impl IntoView {
    let chosen = RwSignal::new(usual());
    let note = RwSignal::new(String::new());
    Effect::new(move |_| {
        let named = named();
        if !named.is_empty() {
            chosen.set(named);
        }
        ready();
    });
    // Without a choice the address stays short; after one it follows the choice.
    Effect::new(move |_| {
        let now = chosen.get();
        if now != usual() || !named().is_empty() {
            show(&now, &title(&now));
        }
    });
    let set_name = move |n: usize, text: String| {
        let now = chosen.get_untracked();
        let old = now.get(n).copied();
        match search(&text) {
            Some(i) if old == Some(i) => note.set(String::new()),
            Some(i) if now.contains(&i) => note.set(format!("{} is already here.", countries()[i].name)),
            Some(i) => {
                note.set(String::new());
                chosen.update(|v| if n < v.len() { v[n] = i } else { v.push(i) });
            }
            None if text.trim().is_empty() => {
                note.set(String::new());
                if old.is_some() && now.len() > 1 {
                    chosen.update(|v| {
                        v.remove(n);
                    });
                }
            }
            None => note.set(format!("No government called \u{201c}{}\u{201d} in the index.", text.trim())),
        }
    };
    let name_of = move |n: usize| chosen.with(|v| v.get(n).map_or("", |&i| countries()[i].name));
    let slots = (0..MOST)
        .map(|n| {
            let hidden = move || chosen.with(|v| n > v.len());
            let filled = move || chosen.with(|v| n < v.len() && v.len() > 1);
            view! {
                <p class="slot" hidden=hidden>
                    <i class=MARKS[n] aria-hidden="true"></i>
                    <input
                        type="text"
                        list="names"
                        autocomplete="off"
                        spellcheck="false"
                        aria-label=format!("Government {}", n + 1)
                        placeholder="Add a government"
                        value=usual().get(n).map_or("", |&i| countries()[i].name)
                        prop:value=move || name_of(n)
                        style=move || format!("--len:{}", name_of(n).chars().count().max(16))
                        on:change=move |e| set_name(n, event_target_value(&e))
                    />
                    <button type="button" hidden=move || !filled() aria-label=move || format!("Remove {}", name_of(n)) on:click=move |_| {
                            set_name(n, String::new());
                            focus(n);
                        }>
                        "\u{d7}"
                    </button>
                </p>
            }
        })
        .collect_view();
    let copied = RwSignal::new(None::<bool>);
    view! {
        <div class="versus">
            <h1>{move || headline(&chosen.get())}</h1>
            <p class="lead">"Up to four governments side by side. The address of this page keeps your choice."</p>
            <div class="chosen">{slots}</div>
            <p role="status">{note}</p>
            <section id="rows">
                <ol class="against">
                    {move || row(&chosen.get(), None)}
                    {move || {
                        let set = chosen.get();
                        by_gap(&set).map(|k| row(&set, Some(k))).collect_view()
                    }}
                </ol>
                <div class="plaque">
                    <small>"Oxford Insights, 2026, PDF pages 118–130. Every scale runs from 0 to 100, the thin line is the average of the world. Small numbers are ranks among 196; ranks of single pillars are our count. The overall score is our sum of the six published pillars: 10 points apart on AI infrastructure count for 3 points of it, on policy capacity for 1."</small>
                </div>
            </section>
            <section id="numbers">
                <h2>"The same in numbers"</h2>
                <div class="scroll" tabindex="0" role="region" aria-label="Table of the chosen governments">
                    <table>
                        <thead>{data::heads(false)}</thead>
                        <tbody>{move || chosen.get().into_iter().map(data::row).collect_view()}</tbody>
                    </table>
                </div>
                <div class="take">
                    <a download="ai-readiness-2026-comparison.csv" href=move || sheet::as_link(&sheet::csv(chosen.get()))>"Numbers as CSV"</a>
                    <button type="button" class="cite" on:click=move |_| crate::client::copy_text("#citation", copied)>
                        {move || match copied.get() {
                            None => "Copy the citation",
                            Some(true) => "Citation copied",
                            Some(false) => "Select the text below and copy it",
                        }}
                    </button>
                </div>
                <blockquote id="citation">{move || citation(&chosen.get())}</blockquote>
            </section>
        </div>
    }
}

#[cfg(not(feature = "hydrate"))]
mod page {
    pub fn named() -> Vec<usize> {
        vec![]
    }
    pub fn ready() {}
    pub fn focus(_: usize) {}
    pub fn show(_: &[usize], _: &str) {}
}

#[cfg(feature = "hydrate")]
mod page {
    use atlas_core::region_of;
    use leptos::prelude::*;

    pub fn named() -> Vec<usize> {
        super::from_query(&window().location().search().unwrap_or_default())
    }

    pub fn ready() {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
    }

    /// The button that was pressed may be gone, so the keyboard goes on in the field beside it.
    pub fn focus(n: usize) {
        use wasm_bindgen::JsCast;
        let field = document().query_selector_all(".slot input").ok().and_then(|l| l.item(n as u32));
        if let Some(f) = field.and_then(|f| f.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = f.focus();
        }
    }

    /// The wall takes the paint of the first government, the address and the title take all of them.
    pub fn show(set: &[usize], title: &str) {
        if let Some(room) = document().query_selector(".room").ok().flatten() {
            let _ = room.set_attribute("data-region", &region_of(set[0]).to_string());
        }
        document().set_title(title);
        let url = window().location().pathname().unwrap_or_default() + &super::to_query(set);
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
        }
    }
}
use page::{focus, named, ready, show};

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(names: &[&str]) -> Vec<usize> {
        names.iter().map(|n| find(n).unwrap()).collect()
    }

    #[test]
    fn the_address_keeps_the_choice() {
        let set = ids(&["Uzbekistan", "Kazakhstan", "Côte d'Ivoire"]);
        assert_eq!(to_query(&set), "?c=uzbekistan,kazakhstan,cote-d-ivoire");
        assert_eq!(from_query(&to_query(&set)), set);
        assert_eq!(from_query("?c=uzbekistan%2Ckazakhstan&x=1"), ids(&["Uzbekistan", "Kazakhstan"]));
        assert_eq!(from_query("?c=kenya,atlantis,kenya,uk"), ids(&["Kenya", "United Kingdom"]));
        assert_eq!(from_query("?c=kenya,chad,mali,togo,ghana").len(), MOST);
        assert!(from_query("").is_empty());
    }

    #[test]
    fn every_government_comes_back_from_its_address() {
        assert!((0..countries().len()).all(|i| from_query(&to_query(&[i])) == [i]));
    }

    #[test]
    fn headline_names_the_widest_and_the_closest_pillar() {
        let set = ids(&["Uzbekistan", "Kazakhstan", "Viet Nam"]);
        assert_eq!(headline(&set), "Most apart on governance, closest on public sector adoption");
        assert_eq!(headline(&set[..1]), "Add a second government to compare");
        assert_eq!(title(&set), "Uzbekistan, Kazakhstan and Viet Nam. AI Readiness Atlas");
        assert!(
            citation(&set).contains("pp. 123, 130 of the PDF") || citation(&set).contains("pp. 123 and 130 of the PDF")
        );
    }
}

//! The big table: a click on a heading sorts it, a list leaves one region. The rows stand in the page already.

use atlas_core::{REGIONS, slug};
use leptos::prelude::*;
use std::cmp::Ordering;

/// Order of two cells. Words follow the alphabet without accents; an empty place, such as "new", always goes to the end.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn compare(a: &str, b: &str, words: bool, down: bool) -> Ordering {
    let turn = |o: Ordering| if down { o.reverse() } else { o };
    if words {
        return turn(slug(a).cmp(&slug(b)));
    }
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(a), Ok(b)) => turn(a.total_cmp(&b)),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => Ordering::Equal,
    }
}

#[island]
pub fn Sorter() -> impl IntoView {
    let said = RwSignal::new("196 governments".to_string());
    Effect::new(move |_| start(said));
    view! {
        <div class="tools">
            <label for="only">"Show"</label>
            <select id="only" on:change=move |e| only(&event_target_value(&e), said)>
                <option value="">"All regions"</option>
                {REGIONS.iter().map(|r| view! { <option value=*r>{*r}</option> }).collect_view()}
            </select>
            <p role="status">{said}</p>
        </div>
    }
}

#[cfg(not(feature = "hydrate"))]
mod page {
    use leptos::prelude::*;
    pub fn start(_: RwSignal<String>) {}
    pub fn only(_: &str, _: RwSignal<String>) {}
}

#[cfg(feature = "hydrate")]
mod page {
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::Element;

    fn every(q: &str) -> Vec<Element> {
        let Ok(list) = document().query_selector_all(q) else { return vec![] };
        (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect()
    }

    fn cell(row: &Element, n: u32) -> String {
        row.children().item(n).and_then(|c| c.text_content()).unwrap_or_default()
    }

    fn sort(button: &Element) {
        let Some(head) = button.closest("th").ok().flatten() else { return };
        let heads = every("#table thead th");
        let Some(n) = heads.iter().position(|h| *h == head) else { return };
        // The first click shows the best on top: small ranks, high scores, the beginning of the alphabet.
        let down = match head.get_attribute("aria-sort").as_deref() {
            Some("ascending") => true,
            Some("descending") => false,
            _ => button.has_attribute("data-down"),
        };
        let words = button.has_attribute("data-words");
        for h in &heads {
            let _ = h.remove_attribute("aria-sort");
        }
        let _ = head.set_attribute("aria-sort", if down { "descending" } else { "ascending" });
        let mut rows: Vec<(String, Element)> =
            every("#table tbody tr").into_iter().map(|r| (cell(&r, n as u32), r)).collect();
        rows.sort_by(|a, b| super::compare(&a.0, &b.0, words, down));
        if let Some(body) = document().query_selector("#table tbody").ok().flatten() {
            for (_, row) in rows {
                let _ = body.append_child(&row);
            }
        }
    }

    pub fn only(region: &str, said: RwSignal<String>) {
        let mut left = 0;
        for row in every("#table tbody tr") {
            let here = region.is_empty() || row.get_attribute("data-in").as_deref() == Some(region);
            left += u32::from(here);
            let _ = if here { row.remove_attribute("hidden") } else { row.set_attribute("hidden", "") };
        }
        said.set(format!("{left} governments"));
    }

    pub fn start(said: RwSignal<String>) {
        let click = window_event_listener(leptos::ev::click, move |e| {
            let button = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|t| t.closest("#table thead button").ok().flatten());
            if let Some(b) = button {
                sort(&b);
            }
        });
        std::mem::forget(click);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
        said.set(format!("{} governments", every("#table tbody tr").len()));
    }
}
use page::{only, start};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_words_and_gaps_find_their_order() {
        assert_eq!(compare("9", "10", false, false), Ordering::Less);
        assert_eq!(compare("9.50", "10.00", false, true), Ordering::Greater);
        assert_eq!(compare("new", "195", false, false), Ordering::Greater);
        assert_eq!(compare("new", "195", false, true), Ordering::Greater, "the gap stays at the end both ways");
        assert_eq!(compare("Côte d'Ivoire", "Croatia", true, false), Ordering::Less);
        assert_eq!(compare("Türkiye", "Tuvalu", true, false), Ordering::Less);
    }
}

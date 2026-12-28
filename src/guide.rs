//! The search. On the first page it also repaints the walls and puts the name of the country on its dot. The halls are
//! turned by a short script in the page itself, see `pages/world.rs`.

use atlas_core::{countries, search, slug};
use leptos::prelude::*;

#[island]
pub fn Guide(museum: bool) -> impl IntoView {
    let note = RwSignal::new(String::new());
    // The museum opens with the leader; in a room of a country the search only leads to other rooms.
    let chosen = RwSignal::new(museum.then_some(0));
    let field = NodeRef::<leptos::html::Input>::new();
    let pick = move |text: String| match search(&text) {
        Some(i) => {
            note.set(String::new());
            write(field, i);
            if choose(i) {
                chosen.set(Some(i));
            } else {
                open(i);
            }
        }
        None if text.trim().is_empty() => note.set(String::new()),
        None => note.set(format!("No government called \u{201c}{}\u{201d} in the index.", text.trim())),
    };
    Effect::new(move |_| {
        if museum {
            match start(field, chosen) {
                Some(i) => {
                    choose(i);
                    chosen.set(Some(i));
                }
                None => make_room(0),
            }
        }
    });
    view! {
        <form
            class="find"
            role="search"
            on:submit=move |e| {
                e.prevent_default();
                pick(field.get_untracked().map(|f| f.value()).unwrap_or_default());
            }
        >
            <label for="find">"Find a country"</label>
            <input
                id="find"
                type="text"
                list="names"
                autocomplete="off"
                spellcheck="false"
                placeholder="for example, Kenya"
                node_ref=field
                // A name taken from the list is whole at once.
                on:input=move |e| {
                    let text = event_target_value(&e);
                    if countries().iter().any(|c| c.name == text) {
                        pick(text);
                    }
                }
                on:change=move |e| pick(event_target_value(&e))
            />
            <p role="status">
                {note}
                {move || {
                    chosen
                        .get()
                        .filter(|_| note.read().is_empty())
                        .map(|i| {
                            let name = countries()[i].name;
                            view! { <a href=format!("/country/{}", slug(name))>{name} " in detail"</a> }
                        })
                }}
            </p>
        </form>
    }
}

/// When the stylesheet takes the narrow drawing of the stage. The same words stand there.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
const NARROW: &str = "(max-width: 48rem), (max-height: 40rem) and (min-aspect-ratio: 4/3)";

/// Left, top, right, bottom in pixels from the corner of a plot.
type Area = [f64; 4];

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn touch(a: Area, b: Area) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// The halls where names stand inside the plot.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Clone, Copy)]
enum Plot {
    /// Rank in 2025, rank in 2026.
    Years([f64; 2]),
    /// Published rank, worst rank under any weights.
    Weights([f64; 2]),
}

/// Where the name of the chosen country will stand, `letters` long. It walks there for a second, so it cannot be measured
/// at the moment of the choice. The places are those of `.tag p` in the stylesheet, the width is a careful guess.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn name_area(plot: Plot, [w, h]: [f64; 2], letters: usize, rem: f64, narrow: bool) -> Area {
    let most = if narrow { 10.0 * rem } else { f64::INFINITY };
    let whole = letters as f64 * 0.58 * rem;
    let long = whole.min(most);
    // Lines break between words, so they are not filled to the end.
    let lines = if whole > most { (whole / (most * 0.8)).ceil() } else { 1.0 };
    let tall = lines * 1.1 * rem;
    let (left, bottom) = match plot {
        Plot::Years([x, y]) => {
            let left = if x > 0.45 { x * w - 0.8 * rem - long } else { x * w + 0.8 * rem };
            (left, y * h + if narrow { (1.0 - y) * 2.1 * rem } else { 0.55 * rem })
        }
        Plot::Weights([x, worst]) => (x * (w - long), worst * h + 1.7 * rem),
    };
    let air = 0.2 * rem;
    [left - air, bottom - tall - air, left + long + air, bottom + air]
}

#[cfg(not(feature = "hydrate"))]
mod page {
    use leptos::prelude::*;
    pub fn choose(_: usize) -> bool {
        false
    }
    pub fn make_room(_: usize) {}
    pub fn open(_: usize) {}
    pub fn write(_: NodeRef<leptos::html::Input>, _: usize) {}
    pub fn start(_: NodeRef<leptos::html::Input>, _: RwSignal<Option<usize>>) -> Option<usize> {
        None
    }
}

#[cfg(feature = "hydrate")]
mod page {
    use super::{NARROW, Plot, name_area, touch};
    use atlas_core::{countries, region_of, search, slug};
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Element, HtmlElement};

    fn one(q: &str) -> Option<Element> {
        document().query_selector(q).ok().flatten()
    }

    fn every(q: &str) -> Vec<Element> {
        let Ok(list) = document().query_selector_all(q) else { return vec![] };
        (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect()
    }

    /// Paints the walls in the colour of the country's region and puts the label on its dot.
    /// False when the page has no dots.
    pub fn choose(i: usize) -> bool {
        let (Some(museum), Some(dot)) = (one(".museum"), one(&format!(".dot[data-i='{i}']"))) else { return false };
        let _ = museum.set_attribute("data-region", &region_of(i).to_string());
        if let Some(old) = one(".dot.me") {
            let _ = old.class_list().remove_1("me");
        }
        let _ = dot.class_list().add_1("me");
        let style = dot.get_attribute("style").unwrap_or_default();
        for q in [".tag", ".mine"] {
            if let Some(e) = one(q) {
                let _ = e.set_attribute("style", &style);
            }
        }
        let say = |q: &str, text: &str| {
            if let Some(e) = one(q) {
                e.set_text_content(Some(text));
            }
        };
        say(".tag strong", countries()[i].name);
        for (q, name) in [(".tag .in1", "data-rank"), (".tag .in4", "data-year"), (".tag .in5", "data-range")] {
            say(q, &dot.get_attribute(name).unwrap_or_default());
        }
        // The chosen dot shows itself in the other rows too.
        for (j, pin) in every(".pin").into_iter().enumerate() {
            if let (Ok(pin), Some(dot)) = (pin.dyn_into::<HtmlElement>(), dot.dyn_ref::<HtmlElement>()) {
                let at = dot.style().get_property_value(&format!("--p{j}")).unwrap_or_default();
                let _ = pin.style().set_property("--x", &at);
            }
        }
        make_room(i);
        remember(i);
        true
    }

    /// A name that stands in a plot anyway would be written twice, and one close by would be written over: both step aside.
    pub fn make_room(i: usize) {
        let Some(dot) = one(&format!(".dot[data-i='{i}']")) else { return };
        let number = |name: &str| -> Option<f64> {
            dot.dyn_ref::<HtmlElement>()?.style().get_property_value(name).ok()?.parse().ok()
        };
        let all = every(".square :is(.mark, .up, .down, .tx, .ty), .s1 .mark, .bars .mark");
        for m in &all {
            let _ = m.remove_attribute("hidden");
        }
        let rem = document()
            .document_element()
            .and_then(|e| window().get_computed_style(&e).ok().flatten())
            .and_then(|s| s.get_property_value("font-size").ok()?.trim_end_matches("px").parse().ok())
            .unwrap_or(16.0);
        let narrow = window().match_media(NARROW).ok().flatten().is_some_and(|m| m.matches());
        let letters = |label: &str| countries()[i].name.len() + 1 + dot.get_attribute(label).map_or(0, |t| t.len());
        let k = number("--k").unwrap_or_default();
        // A country that is new stands at the right edge, as in the stylesheet.
        let places = [
            (".square", Plot::Years([number("--q").unwrap_or(1.0), k]), letters("data-year")),
            (".bars", Plot::Weights([k, number("--hi").unwrap_or_default()]), letters("data-range")),
        ];
        let taken = places.map(|(q, plot, letters)| {
            let r = one(q)?.get_bounding_client_rect();
            Some((r.left(), r.top(), name_area(plot, [r.width(), r.height()], letters, rem, narrow)))
        });
        // In the first hall a line leads from the name down to its dot, through whatever stands there.
        let line = one(".s1 .ruler").map(|r| r.get_bounding_client_rect());
        let line = line.zip(number("--a")).map(|(r, a)| r.left() + a * r.width());
        let me = i.to_string();
        let away: Vec<bool> = all
            .iter()
            .map(|m| {
                let plot = places.iter().position(|p| m.closest(p.0).ok().flatten().is_some());
                let covered = plot.and_then(|p| taken[p]).is_some_and(|(x, y, name)| {
                    let r = m.get_bounding_client_rect();
                    r.width() > 0.0 && touch(name, [r.left() - x, r.top() - y, r.right() - x, r.bottom() - y])
                });
                let crossed = m.class_list().contains("over")
                    && m.closest(".s1").ok().flatten().is_some()
                    && line.is_some_and(|x| {
                        let r = m.get_bounding_client_rect();
                        r.left() - 6.0 < x && x < r.right() + 6.0
                    });
                covered || crossed || m.get_attribute("data-mark").as_deref() == Some(&me)
            })
            .collect();
        for (m, away) in all.iter().zip(away) {
            if away {
                let _ = m.set_attribute("hidden", "");
            }
        }
    }

    pub fn open(i: usize) {
        let _ = window().location().set_href(&format!("/country/{}", slug(countries()[i].name)));
    }

    /// Puts the name into the field. The stylesheet makes the letters of a long one smaller, so it is never cut.
    pub fn write(field: NodeRef<leptos::html::Input>, i: usize) {
        if let Some(f) = field.get_untracked() {
            let name = countries()[i].name;
            f.set_value(name);
            let _ = HtmlElement::style(&f).set_property("--len", &name.chars().count().to_string());
        }
    }

    fn remember(i: usize) {
        let place = window().location();
        let query = if i == 0 { String::new() } else { format!("?c={}", slug(countries()[i].name)) };
        if place.search().unwrap_or_default() == query {
            return;
        }
        let url = place.pathname().unwrap_or_default() + &query + &place.hash().unwrap_or_default();
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
        }
    }

    /// Listens to the page. Returns the country named in the address.
    pub fn start(field: NodeRef<leptos::html::Input>, chosen: RwSignal<Option<usize>>) -> Option<usize> {
        // Another window gives the names other places.
        let size = window_event_listener(leptos::ev::resize, move |_| {
            if let Some(i) = chosen.get_untracked() {
                choose(i);
            }
        });
        let click = window_event_listener(leptos::ev::click, move |e| {
            let dot = e.target().and_then(|t| t.dyn_into::<Element>().ok()).filter(|t| t.class_list().contains("dot"));
            if let Some(i) = dot.and_then(|d| d.get_attribute("data-i")).and_then(|i| i.parse::<usize>().ok()) {
                write(field, i);
                choose(i);
                chosen.set(Some(i));
            }
        });
        std::mem::forget((size, click));
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
        let query = window().location().search().unwrap_or_default();
        let named = query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("c="))?;
        let i = search(&named.replace('-', " "))?;
        write(field, i);
        Some(i)
    }
}
use page::{choose, make_room, open, start, write};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stylesheet_turns_narrow_at_the_same_window() {
        let css = include_str!("../style/main.css");
        assert!(css.contains(&format!("@media {NARROW} {{")), "{NARROW}");
    }

    #[test]
    fn labels_touch_only_when_they_share_a_place() {
        assert!(touch([0.0, 0.0, 10.0, 10.0], [9.0, 9.0, 20.0, 20.0]));
        assert!(!touch([0.0, 0.0, 10.0, 10.0], [10.0, 0.0, 20.0, 10.0]));
        assert!(!touch([0.0, 0.0, 10.0, 10.0], [0.0, 11.0, 10.0, 20.0]));
    }

    #[test]
    fn a_name_stands_beside_its_dot() {
        let size = [500.0, 500.0];
        // On the right of a dot in the left half, on the left of the others.
        let a = name_area(Plot::Years([0.2, 0.3]), size, 10, 16.0, false);
        assert!(a[0] > 100.0 && a[1] < 150.0 && a[3] > 150.0, "{a:?}");
        let b = name_area(Plot::Years([0.8, 0.3]), size, 10, 16.0, false);
        assert!(b[2] < 400.0, "{b:?}");
        // Under the end of the bar, never beyond the plot.
        for x in [0.0, 0.5, 1.0] {
            let c = name_area(Plot::Weights([x, 0.5]), size, 20, 16.0, false);
            assert!(c[0] >= -4.0 && c[2] <= 504.0 && c[1] > 250.0, "{c:?}");
        }
        // A long name takes several lines on a phone.
        let tall = |n| {
            let a = name_area(Plot::Weights([0.5, 0.5]), size, n, 16.0, true);
            a[3] - a[1]
        };
        assert!(tall(40) > tall(10) + 16.0);
    }
}

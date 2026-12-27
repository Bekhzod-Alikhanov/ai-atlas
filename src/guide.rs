//! The only moving part of the first page: it finds a country, repaints the walls and turns the halls while the page scrolls.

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
            if let Some(f) = field.get_untracked() {
                f.set_value(countries()[i].name);
            }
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
        if museum && let Some(i) = start(field, chosen) {
            choose(i);
            chosen.set(Some(i));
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

#[cfg(not(feature = "hydrate"))]
mod page {
    use leptos::prelude::*;
    pub fn choose(_: usize) -> bool {
        false
    }
    pub fn open(_: usize) {}
    pub fn start(_: NodeRef<leptos::html::Input>, _: RwSignal<Option<usize>>) -> Option<usize> {
        None
    }
}

#[cfg(feature = "hydrate")]
mod page {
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
        // A name that stands there anyway would be written twice, and one close by would be written over.
        let number = |e: &Element, name: &str| -> Option<f64> {
            e.dyn_ref::<HtmlElement>()?.style().get_property_value(name).ok()?.parse().ok()
        };
        let (old, new) = (number(&dot, "--q"), number(&dot, "--k"));
        // On a phone a long name takes three lines.
        let phone = window().inner_width().ok().and_then(|w| w.as_f64()).is_some_and(|w| w < 768.0);
        let reach = if phone { 0.16 } else { 0.07 };
        for m in every("[data-mark]") {
            let near = m.closest(".square").ok().flatten().is_some()
                && match (old, new, number(&m, "--x"), number(&m, "--y")) {
                    (Some(q), Some(k), Some(x), Some(y)) => (y - k).abs() < reach && (x - q).abs() < 0.4,
                    _ => false,
                };
            if near || m.get_attribute("data-mark").as_deref() == Some(&i.to_string()) {
                let _ = m.set_attribute("hidden", "");
            } else {
                let _ = m.remove_attribute("hidden");
            }
        }
        remember(i);
        true
    }

    pub fn open(i: usize) {
        let _ = window().location().set_href(&format!("/country/{}", slug(countries()[i].name)));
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

    /// The hall whose text is on the screen.
    fn turn() {
        let line = window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(800.0) * 0.42;
        let halls = every(".hall");
        let now = halls.iter().position(|h| h.get_bounding_client_rect().bottom() > line).unwrap_or(halls.len() - 1);
        let Some(museum) = one(".museum") else { return };
        let name = (now + 1).to_string();
        if museum.get_attribute("data-hall").as_deref() == Some(&name) {
            return;
        }
        let _ = museum.set_attribute("data-hall", &name);
        for (k, link) in every(".halls a").into_iter().enumerate() {
            let _ = if k == now {
                link.set_attribute("aria-current", "true")
            } else {
                link.remove_attribute("aria-current")
            };
        }
    }

    /// Listens to the page. Returns the country named in the address.
    pub fn start(field: NodeRef<leptos::html::Input>, chosen: RwSignal<Option<usize>>) -> Option<usize> {
        let scroll = window_event_listener(leptos::ev::scroll, move |_| turn());
        let size = window_event_listener(leptos::ev::resize, move |_| turn());
        let click = window_event_listener(leptos::ev::click, move |e| {
            let dot = e.target().and_then(|t| t.dyn_into::<Element>().ok()).filter(|t| t.class_list().contains("dot"));
            if let Some(i) = dot.and_then(|d| d.get_attribute("data-i")).and_then(|i| i.parse::<usize>().ok()) {
                if let Some(f) = field.get_untracked() {
                    f.set_value(countries()[i].name);
                }
                choose(i);
                chosen.set(Some(i));
            }
        });
        std::mem::forget((scroll, size, click));
        if let Some(link) = one(".halls a") {
            let _ = link.set_attribute("aria-current", "true");
        }
        turn();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
        let query = window().location().search().unwrap_or_default();
        let named = query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("c="))?;
        let i = search(&named.replace('-', " "))?;
        if let Some(f) = field.get_untracked() {
            f.set_value(countries()[i].name);
        }
        Some(i)
    }
}
use page::{choose, open, start};

//! "What if the weights were different?" Three scales, ready mixes, the ladder of all countries and the map of every mix.

use crate::address::same;
use crate::pages::{ordinal, the};
use crate::plan;
use atlas_core::{OFFICIAL, OFFICIAL_2025, Weights, countries, normalise, rank_at, score, search, set_weight, slug};
use leptos::prelude::*;

/// Our three groups of the six pillars, in the order of the weights.
pub const GROUPS: [(&str, &str); 3] = [
    ("Policy and governance", "policy capacity, governance, public sector adoption"),
    ("Technology", "AI infrastructure, development & diffusion"),
    ("Resilience", "one pillar of its own"),
];

const THIRD: f64 = 1.0 / 3.0;
pub const MIXES: [(&str, Weights); 6] = [
    ("As published in 2026", OFFICIAL),
    ("As in 2025", OFFICIAL_2025),
    ("All three equal", [THIRD; 3]),
    ("Only policy and governance", [1.0, 0.0, 0.0]),
    ("Only technology", [0.0, 1.0, 0.0]),
    ("Only resilience", [0.0, 0.0, 1.0]),
];

/// Ranks that get a mark on the measuring rod of the relief.
const ROD: [u16; 10] = [1, 20, 40, 60, 80, 100, 120, 140, 160, 180];
/// Rows of the ladder that are visible at once, and how many of them stand above the country.
const ROWS: usize = 11;
const ABOVE: usize = 5;

/// Rank of one country: the printed one at the published weights, our count at any other mix.
pub fn rank(who: usize, w: Weights) -> u16 {
    if same(w, OFFICIAL) { countries()[who].published_rank } else { rank_at(countries(), who, w) }
}

/// All countries from the first to the last under a mix, each with its rank. Equal scores share a rank.
fn standing(w: Weights) -> Vec<(usize, u16)> {
    let all = countries();
    if same(w, OFFICIAL) {
        return all.iter().enumerate().map(|(i, c)| (i, c.published_rank)).collect();
    }
    let mut order: Vec<(f64, usize)> = all.iter().enumerate().map(|(i, c)| (score(&c.poles, w), i)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<(usize, u16)> = Vec::with_capacity(order.len());
    for (n, &(s, i)) in order.iter().enumerate() {
        let equal = n > 0 && order[n - 1].0 - s < 1e-9;
        out.push((i, if equal { out[n - 1].1 } else { n as u16 + 1 }));
    }
    out
}

/// What the whole map says about a country.
fn anywhere(who: usize, (lo, hi): (u16, u16)) -> String {
    let c = &countries()[who];
    let name = the(c.name);
    let name = name[..1].to_uppercase() + &name[1..];
    format!(
        "{name} is {} with the published weights. With other weights it could stand anywhere from {} to {}.",
        ordinal(c.published_rank),
        ordinal(lo),
        ordinal(hi)
    )
}

fn result(who: usize, w: Weights) -> String {
    let (name, was, now) = (countries()[who].name, countries()[who].published_rank, rank(who, w));
    match was.cmp(&now) {
        _ if same(w, OFFICIAL) => format!("{name}: {} with the published weights", ordinal(was)),
        std::cmp::Ordering::Equal => format!("{name}: still {}", ordinal(was)),
        _ => format!("{name}: {} instead of {}", ordinal(now), ordinal(was)),
    }
}

/// Places won or lost against the published rank.
fn moved(who: usize, now: u16) -> String {
    let was = countries()[who].published_rank;
    match was.cmp(&now) {
        std::cmp::Ordering::Equal => String::new(),
        std::cmp::Ordering::Greater => format!("\u{2191}{}", was - now),
        std::cmp::Ordering::Less => format!("\u{2193}{}", now - was),
    }
}

fn relief_words(floor: u16) -> String {
    // The model of a country that never comes last is cut lower down, so its shape can be seen.
    let cut = if floor < countries().len() as u16 {
        format!(", the ground is cut at the {} place", ordinal(floor))
    } else {
        String::new()
    };
    format!(
        "Height is the rank: one sheet for one place, every tenth sheet is dark{cut}. Drag to turn it, tap to move your mix."
    )
}

/// Percent that always add up to 100: the last group takes what rounding leaves.
fn shares(w: Weights) -> [i64; 3] {
    let v = w.map(|v| (v * 100.0).round() as i64);
    let most = (0..3).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap_or(1);
    let mut out = v;
    out[most] = 100 - (0..3).filter(|&k| k != most).map(|k| v[k]).sum::<i64>();
    out
}

/// What stands in the box of the map.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    Flat,
    Loading,
    Relief,
    Failed,
}

/// The state of the page.
#[derive(Clone, Copy)]
pub struct Mix {
    pub who: RwSignal<usize>,
    pub w: RwSignal<Weights>,
    pub model: RwSignal<Model>,
}

#[island(lazy)]
pub fn Mixer() -> impl IntoView {
    let m = Mix { who: RwSignal::new(0), w: RwSignal::new(OFFICIAL), model: RwSignal::new(Model::Flat) };
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let tags = NodeRef::<leptos::html::Div>::new();
    let drawing = Memo::new(move |_| plan::Drawing::new(countries(), m.who.get()));
    // Once: the start must not follow the signals that it reads.
    Effect::new(move |_| untrack(move || start(m, canvas, tags)));
    view! {
        <div class="versus">
            {entry(m, drawing)}
            <section id="mix">
                <h2 aria-live="polite">{move || result(m.who.get(), m.w.get())}</h2>
                <div class="desk">
                    {scales(m)}
                    {ladder(m)}
                </div>
                <div class="plaque">
                    <small>"Our calculation from the published pillar scores. The three groups are ours; inside a group the published proportions stay. With the published weights it repeats 192 of 196 printed ranks, the other four differ by one place. Weights: Framework and Methodology Report 2026, PDF page 19. The arrows count places against the printed rank."</small>
                </div>
            </section>
            {map(m, drawing, canvas, tags)}
        </div>
    }
}

fn entry(m: Mix, drawing: Memo<plan::Drawing>) -> impl IntoView {
    let note = RwSignal::new(String::new());
    let field = NodeRef::<leptos::html::Input>::new();
    let pick = move |text: String| match search(&text) {
        Some(i) => {
            note.set(String::new());
            m.who.set(i);
            if let Some(f) = field.get_untracked() {
                f.set_value(countries()[i].name);
            }
        }
        None if text.trim().is_empty() => note.set(String::new()),
        None => note.set(format!("No government called \u{201c}{}\u{201d} in the index.", text.trim())),
    };
    view! {
        <header class="entry">
            <div>
                <h1 class="long" style="--word:10">"What if the weights were different?"</h1>
                <p class="big">{move || anywhere(m.who.get(), drawing.read().range)}</p>
            </div>
            <form
                class="find"
                role="search"
                on:submit=move |e| {
                    e.prevent_default();
                    pick(field.get_untracked().map(|f| f.value()).unwrap_or_default());
                }
            >
                <label for="find">"Choose a country"</label>
                <input
                    id="find"
                    type="text"
                    list="names"
                    autocomplete="off"
                    spellcheck="false"
                    placeholder="for example, Kenya"
                    value=countries()[0].name
                    prop:value=move || countries()[m.who.get()].name
                    style=move || format!("--len:{}", countries()[m.who.get()].name.chars().count())
                    node_ref=field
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
                        note.read()
                            .is_empty()
                            .then(|| {
                                let name = countries()[m.who.get()].name;
                                view! { <a href=format!("/country/{}", slug(name))>{name} " in detail"</a> }
                            })
                    }}
                </p>
            </form>
        </header>
    }
}

fn scales(m: Mix) -> impl IntoView {
    let rows = GROUPS
        .iter()
        .enumerate()
        .map(|(k, (name, what))| {
            let share = move || shares(m.w.get())[k];
            view! {
                <label class="scale">
                    <b>{*name}</b>
                    <strong>{share} "%"</strong>
                    <span>{*what}</span>
                    <input
                        type="range"
                        min="0"
                        max="100"
                        step="1"
                        value=shares(OFFICIAL)[k]
                        prop:value=move || share().to_string()
                        aria-label=format!("Weight of {}", name.to_lowercase())
                        on:input=move |e| {
                            if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                m.w.update(|w| *w = set_weight(*w, k, v / 100.0));
                            }
                        }
                    />
                </label>
            }
        })
        .collect_view();
    let ready = MIXES
        .iter()
        .map(|(name, w)| {
            view! {
                <button type="button" aria-pressed=move || same(m.w.get(), *w).to_string() on:click=move |_| m.w.set(*w)>
                    <span>{*name}</span>
                    <b>{move || ordinal(rank(m.who.get(), *w))}</b>
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="scales">
            {rows}
            <p class="lead">"Move one scale and the other two give way: together they always make 100%."</p>
            <div class="ready" role="group" aria-label="Ready mixes and the rank under each">{ready}</div>
        </div>
    }
}

fn ladder(m: Mix) -> impl IntoView {
    let all = countries();
    // Place in the line and rank of every country.
    let line = Memo::new(move |_| {
        let mut out = vec![(0usize, 0u16); all.len()];
        for (n, (i, rank)) in standing(m.w.get()).into_iter().enumerate() {
            out[i] = (n, rank);
        }
        out
    });
    let top = Memo::new(move |_| line.read()[m.who.get()].0.saturating_sub(ABOVE).min(all.len() - ROWS));
    let rows = (0..all.len())
        .map(|i| {
            let row = Memo::new(move |_| line.read()[i].0 as i64 - top.get() as i64);
            let rank = Memo::new(move |_| line.read()[i].1);
            // A row that is far away rests just outside, so the page has little to move.
            let near = Memo::new(move |_| row.get().clamp(-2, ROWS as i64 + 1));
            view! {
                <li
                    class:self=move || m.who.get() == i
                    class:off=move || !(0..ROWS as i64).contains(&row.get())
                    style=move || format!("--row:{}", near.get())
                >
                    <b>{move || ordinal(rank.get())}</b>
                    <span>{all[i].name}</span>
                    <small>{move || moved(i, rank.get())}</small>
                </li>
            }
        })
        .collect_view();
    view! { <ol class="ladder standing" style=format!("--rows:{ROWS}")>{rows}</ol> }
}

fn map(
    m: Mix,
    drawing: Memo<plan::Drawing>,
    canvas: NodeRef<leptos::html::Canvas>,
    tags: NodeRef<leptos::html::Div>,
) -> impl IntoView {
    let all = countries();
    let (from, split) = (plan::xy(OFFICIAL), plan::xy(OFFICIAL_2025));
    let you = Memo::new(move |_| plan::xy(m.w.get()));
    let drag = move |e: leptos::ev::PointerEvent| {
        if e.buttons() & 1 == 1
            && let Some(w) = point(&e)
        {
            m.w.set(normalise(w));
        }
    };
    view! {
        <section id="map">
            <h2>"Every mix at once"</h2>
            <p class="lead">"Each point of the triangle is one mix of weights. The closer to a corner, the more that group counts. The lighter the ground, the better the rank."</p>
            <div class="model" class:live=move || m.model.get() == Model::Relief>
                <svg
                    class="plan"
                    viewBox=plan::VIEW_BOX
                    role="img"
                    aria-label=move || {
                        let (lo, hi) = drawing.read().range;
                        format!("Map of all mixes for {}: ranks from {} to {}.", all[m.who.get()].name, ordinal(lo), ordinal(hi))
                    }
                    on:pointerdown=drag
                    on:pointermove=drag
                >
                    <g inner_html=move || drawing.read().fills.clone()></g>
                    <g inner_html=move || drawing.read().lines.clone()></g>
                    <path class="rim" d="M500 812L60 50H940Z"/>
                    <g class="corners">
                        <text x="500" y="852">{GROUPS[0].0}</text>
                        <text x="60" y="32" class="start">{GROUPS[1].0}</text>
                        <text x="940" y="32" class="end">{GROUPS[2].0}</text>
                    </g>
                    <circle class="split" cx=split.0 cy=split.1 r="8"/>
                    <circle class="flag" cx=from.0 cy=from.1 r="10"/>
                    <circle class="you" cx=move || you.get().0 cy=move || you.get().1 r="16"/>
                </svg>
                <canvas node_ref=canvas aria-hidden="true"></canvas>
                <div class="tags" node_ref=tags aria-hidden="true">
                    {GROUPS.iter().enumerate().map(|(k, (name, _))| view! { <span data-tag=format!("corner-{k}")>{*name}</span> }).collect_view()}
                    <span data-tag="published" class="small">"published weights"</span>
                    <span data-tag="you" class="yours">{move || ordinal(rank(m.who.get(), m.w.get()))}</span>
                    {ROD.iter().map(|r| view! { <span data-tag=format!("rod-{r}") class="rod">{*r}</span> }).collect_view()}
                </div>
            </div>
            <div class="legend">
                <p class="key">
                    <span><i class="own"></i> "Your mix. Drag it, or click the map"</span>
                    <span><i class="flag"></i> "Published in 2026"</span>
                    <span><i class="was"></i> "As in 2025"</span>
                </p>
                <p class="tones" aria-hidden="true">
                    {plan::TONES.map(|r| view! { <span style=format!("--tone:{}", plan::ramp(f64::from(r)))><i></i>{ordinal(r)}</span> }).collect_view()}
                </p>
                <div class="take">
                    {move || match m.model.get() {
                        Model::Flat => view! { <button type="button" class="raise" on:click=move |_| raise(m, canvas, tags)>"Raise it into a relief"</button> }.into_any(),
                        Model::Loading => view! { <button type="button" class="raise" aria-busy="true">"Loading the relief"</button> }.into_any(),
                        Model::Relief => view! { <button type="button" class="raise" on:click=move |_| m.model.set(Model::Flat)>"Back to the flat map"</button> }.into_any(),
                        Model::Failed => view! { <p>"The relief did not start in this browser. The flat map shows the same."</p> }.into_any(),
                    }}
                </div>
            </div>
            <div class="plaque">
                <p>
                    {move || {
                        if m.model.get() == Model::Relief {
                            relief_words(drawing.read().floor)
                        } else {
                            "Every line is a place where another government passes. The lines are computed exactly, not sampled.".to_string()
                        }
                    }}
                </p>
                <small>"Our calculation. The relief is a file of 0.7 MB, loaded only when you ask for it."</small>
            </div>
        </section>
    }
}

#[cfg(not(feature = "hydrate"))]
mod page {
    use super::*;
    pub fn start(_: Mix, _: NodeRef<leptos::html::Canvas>, _: NodeRef<leptos::html::Div>) {}
    pub fn raise(_: Mix, _: NodeRef<leptos::html::Canvas>, _: NodeRef<leptos::html::Div>) {}
    pub fn point(_: &leptos::ev::PointerEvent) -> Option<Weights> {
        None
    }
}

#[cfg(feature = "hydrate")]
mod page {
    use super::*;
    use crate::address::{from_query, to_query};
    use crate::pages::PAINTS;
    use crate::shared::{Shared, Target};
    use atlas_core::{region_of, route_through};
    use std::rc::Rc;
    use std::time::Duration;
    use wasm_bindgen::JsCast;

    thread_local! {
        /// The way to the stage, once it has been loaded.
        static STAGE: std::cell::RefCell<Option<Rc<Shared>>> = const { std::cell::RefCell::new(None) };
    }

    fn query() -> String {
        window().location().search().unwrap_or_default()
    }

    fn has_flag(name: &str) -> bool {
        query().trim_start_matches('?').split('&').any(|p| p == name)
    }

    pub fn start(m: Mix, canvas: NodeRef<leptos::html::Canvas>, tags: NodeRef<leptos::html::Div>) {
        let (who, w) = from_query(&query());
        if let Some(i) = who {
            m.who.set(i);
        }
        if let Some(w) = w {
            m.w.set(w);
        }
        // The wall takes the paint of the country at once, the address follows when the hand rests.
        let turn = StoredValue::new(0u32);
        Effect::new(move |_| {
            let (who, w) = (m.who.get(), m.w.get());
            if let Some(room) = document().query_selector(".room").ok().flatten() {
                let _ = room.set_attribute("data-region", &region_of(who).to_string());
            }
            let mine = turn.get_value() + 1;
            turn.set_value(mine);
            let _ = set_timeout(
                move || {
                    if turn.get_value() == mine {
                        write_address(&to_query(who, w));
                    }
                },
                Duration::from_millis(250),
            );
        });
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
        if has_flag("relief") {
            raise(m, canvas, tags);
        }
    }

    fn write_address(own: &str) {
        let kept = ["relief", "webgl"].into_iter().filter(|f| has_flag(f));
        let parts: Vec<&str> = own.trim_start_matches('?').split('&').filter(|p| !p.is_empty()).chain(kept).collect();
        let next = if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) };
        if next != query()
            && let Ok(h) = window().history()
        {
            let url = window().location().pathname().unwrap_or_default() + &next;
            let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
        }
    }

    fn prefers_stillness() -> bool {
        window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
    }

    /// Shows the relief. The first call loads the renderer; the flat map stays until the first picture is ready.
    pub fn raise(m: Mix, canvas: NodeRef<leptos::html::Canvas>, tags: NodeRef<leptos::html::Div>) {
        if STAGE.with_borrow(Option::is_some) {
            return m.model.set(Model::Relief);
        }
        let (Some(canvas), Some(tags)) = (canvas.get_untracked(), tags.get_untracked()) else { return };
        let shared = Rc::new(Shared::default());
        *shared.picked.borrow_mut() = Some(Box::new(move |w| m.w.set(normalise(w))));
        m.model.set(Model::Loading);
        STAGE.set(Some(shared.clone()));
        let out = shared.clone();
        Effect::new(move |_| {
            let w = m.w.get();
            let (rim, t) = route_through(w).unwrap_or(([1.0, 0.0, 0.0], 0.0));
            out.set(Target {
                who: m.who.get(),
                rim,
                t,
                wall: PAINTS[region_of(m.who.get())],
                up: m.model.get() != Model::Flat,
                still: prefers_stillness(),
            });
        });
        leptos::task::spawn_local(async move {
            let lost = Box::new(move |_| m.model.set(Model::Failed));
            let r = crate::stage::boot(canvas.unchecked_into(), tags.unchecked_into(), shared, has_flag("webgl"), lost)
                .await;
            match r {
                Ok(_) => m.model.set(Model::Relief),
                Err(e) => {
                    leptos::logging::warn!("The relief is off: {}", e.0);
                    m.model.set(Model::Failed);
                }
            }
        });
    }

    /// Weights under the pointer on the flat map.
    pub fn point(e: &leptos::ev::PointerEvent) -> Option<Weights> {
        let svg = e.current_target()?.dyn_into::<web_sys::Element>().ok()?;
        let r = svg.get_bounding_client_rect();
        let k = (r.width() / 1000.0).min(r.height() / 870.0);
        let x = (f64::from(e.client_x()) - r.left() - (r.width() - 1000.0 * k) / 2.0) / k;
        let y = (f64::from(e.client_y()) - r.top() - (r.height() - 870.0 * k) / 2.0) / k;
        Some(plan::weights_at(x, y))
    }
}
use page::{point, raise, start};

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    #[test]
    fn sentences_of_uzbekistan() {
        let uz = find("Uzbekistan").unwrap();
        assert_eq!(
            anywhere(uz, atlas_core::rank_range(uz)),
            "Uzbekistan is 52nd with the published weights. With other weights it could stand anywhere from 15th to 80th."
        );
        assert_eq!(result(uz, OFFICIAL), "Uzbekistan: 52nd with the published weights");
        assert_eq!(result(uz, [1.0, 0.0, 0.0]), "Uzbekistan: 15th instead of 52nd");
        assert!(anywhere(0, (1, 60)).starts_with("The United States is 1st"));
        let got: Vec<u16> = MIXES.iter().map(|(_, w)| rank(uz, *w)).collect();
        assert_eq!((got[0], got[3], got[4], got[5]), (52, 15, 62, 80));
    }

    #[test]
    fn the_line_holds_everybody_once() {
        for (_, w) in MIXES {
            let line = standing(w);
            let mut who: Vec<usize> = line.iter().map(|l| l.0).collect();
            who.sort_unstable();
            assert!(who.into_iter().eq(0..196));
            assert!(line.windows(2).all(|l| l[0].1 <= l[1].1));
            assert!(line.iter().all(|&(i, r)| r == rank(i, w)));
        }
    }

    #[test]
    fn shares_always_make_a_hundred() {
        for a in 0..=30 {
            for b in 0..=30 - a {
                let w = [f64::from(a) / 30.0, f64::from(b) / 30.0, f64::from(30 - a - b) / 30.0];
                assert_eq!(shares(w).iter().sum::<i64>(), 100, "{w:?}");
            }
        }
        assert_eq!(shares(OFFICIAL), [30, 55, 15]);
    }

    #[test]
    fn the_ground_is_never_below_the_last_place() {
        assert!(relief_words(80).contains("cut at the 80th place"));
        assert!(!relief_words(200).contains("200th"));
    }

    #[test]
    fn arrows_point_to_the_better_place() {
        let uz = find("Uzbekistan").unwrap();
        assert_eq!(
            (moved(uz, 15), moved(uz, 80), moved(uz, 52)),
            ("\u{2191}37".into(), "\u{2193}28".into(), String::new())
        );
    }
}

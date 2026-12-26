//! Everything that needs a browser. On the server the same calls do nothing.

use crate::address::Place;
use crate::shared::{Tale, View};
use leptos::prelude::*;
use terraces_core::{Reform, Way, Weights, suggest_goals};

/// What the page is asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Which part of a rank belongs to the weights.
    Weights,
    /// What changes when a country raises its pillars.
    Reform,
    /// What it takes to pass a country that stands higher.
    Goal,
    /// Central Asia step by step.
    Story,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Weights, Mode::Reform, Mode::Goal, Mode::Story];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Weights => "weights",
            Mode::Reform => "reform",
            Mode::Goal => "goal",
            Mode::Story => "story",
        }
    }
}

/// What the relief shows, derived from the state of the page.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Clone, Copy)]
pub struct Shown {
    pub reform: Memo<Reform>,
    pub focus: Memo<Option<usize>>,
    pub goal: Memo<Option<usize>>,
    pub tale: Memo<Option<Tale>>,
}

/// The dossier on its way from the click to the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paperwork {
    Idle,
    Writing,
    Failed,
}

/// State of the page, shared by every part of the island.
#[derive(Clone, Copy)]
pub struct State {
    pub mode: RwSignal<Mode>,
    pub who: RwSignal<usize>,
    pub reform: RwSignal<Reform>,
    /// The pillar under the hand, 0 to 5.
    pub pillar: RwSignal<usize>,
    pub goal: RwSignal<Option<usize>>,
    pub way: RwSignal<Way>,
    /// How much of the plan is done, 0 to 1.
    pub done: RwSignal<f64>,
    /// Step of the story, from 0.
    pub page: RwSignal<usize>,
    /// End of the walk on the rim of the map.
    pub rim: RwSignal<Weights>,
    /// How far along the walk, 0 to 1.
    pub t: RwSignal<f64>,
    pub view: RwSignal<View>,
    pub flat: RwSignal<bool>,
    pub playing: RwSignal<bool>,
    pub dossier: RwSignal<Paperwork>,
    /// `Some(true)` for a moment after the address was copied, `Some(false)` when it could not be.
    pub copied: RwSignal<Option<bool>>,
    /// The flat map is shown to save data, not by choice.
    pub saver: RwSignal<bool>,
    /// The reader has turned or clicked the relief, so the hint is not needed any more.
    pub touched: RwSignal<bool>,
    /// The 3D file is on its way. False in the HTML, so a page without scripts promises nothing.
    pub loading: RwSignal<bool>,
    /// `None` while loading, then the backend or the reason it failed.
    pub engine: RwSignal<Option<Result<String, String>>>,
}

impl State {
    /// Another country always starts from its published scores.
    pub fn choose(self, who: usize) {
        self.playing.set(false);
        if self.who.get_untracked() != who {
            self.who.set(who);
            self.reform.set(Reform::none(who));
            self.aim_at(first_goal(who));
        }
    }

    pub fn aim_at(self, goal: Option<usize>) {
        self.playing.set(false);
        self.done.set(0.0);
        self.goal.set(goal);
    }

    /// `kept` is the reform to continue with: a plan can be changed by hand.
    pub fn switch(self, mode: Mode, kept: Reform) {
        let from_goal = self.mode.get_untracked() == Mode::Goal && mode == Mode::Reform;
        self.playing.set(false);
        self.reform.set(if from_goal { kept } else { Reform::none(self.who.get_untracked()) });
        self.done.set(0.0);
        self.mode.set(mode);
        if mode != Mode::Weights {
            self.t.set(0.0);
            if mode == Mode::Story || self.view.get_untracked() == View::Leaders {
                self.view.set(View::Relief);
            }
        }
    }

    /// Everything that belongs into the address.
    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn place(self) -> Place {
        let mode = self.mode.get();
        Place {
            mode,
            who: self.who.get(),
            weights: terraces_core::lerp(terraces_core::OFFICIAL, self.rim.get(), self.t.get()),
            reform: (mode == Mode::Reform).then(|| self.reform.get()).filter(|r| !r.is_none()),
            goal: (mode == Mode::Goal).then(|| self.goal.get()).flatten(),
            way: self.way.get(),
            page: if mode == Mode::Story { self.page.get() } else { 0 },
            view: self.view.get(),
            flat: self.flat.get() && !self.saver.get(),
        }
    }

    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn open(self, p: Place) {
        self.playing.set(false);
        self.done.set(0.0);
        self.mode.set(p.mode);
        self.who.set(p.who);
        self.reform.set(p.reform.unwrap_or(Reform::none(p.who)));
        if p.reform.is_some() {
            self.pillar.set(p.pillar());
        }
        self.goal.set(p.goal.or(first_goal(p.who)));
        self.way.set(p.way);
        self.page.set(p.page);
        self.view.set(p.view);
        self.flat.set(p.flat || self.saver.get_untracked());
        self.go(p.weights);
    }

    pub fn go(self, w: Weights) {
        self.playing.set(false);
        match terraces_core::route_through(terraces_core::normalise(w)) {
            Some((rim, t)) => {
                self.rim.set(rim);
                self.t.set(t);
            }
            None => self.t.set(0.0),
        }
    }
}

/// The middle goal if there is one: far enough to matter, near enough to be alike.
pub fn first_goal(who: usize) -> Option<usize> {
    let goals = suggest_goals(terraces_core::countries(), who);
    goals.get(1).or(goals.first()).map(|s| s.country)
}

/// Near, middle or far: 0, 1 or 2.
pub fn reach(gap: f64) -> usize {
    usize::from(gap > 3.0) + usize::from(gap > 8.0)
}

#[cfg(not(feature = "hydrate"))]
mod imp {
    use super::*;
    pub fn play(_: State, _: f64) {}
    pub fn raise(_: State, _: f64) {}
    pub fn follow(_: State) {}
    pub fn focus_mode() {}
    pub fn dossier(_: State) {}
    pub fn copy_link(_: State) {}
    pub fn settle(from: Memo<Reform>) -> Signal<Reform> {
        from.into()
    }
    pub fn start(_: State, _: Shown, _: NodeRef<leptos::html::Canvas>, _: NodeRef<leptos::html::Div>) {}
    pub fn plan_point(_: &leptos::ev::PointerEvent) -> Option<Weights> {
        None
    }
}

#[cfg(feature = "hydrate")]
mod imp {
    use super::*;
    use crate::dossier::Order;
    use crate::shared::{Shared, Target};
    use std::rc::Rc;
    use std::time::Duration;
    use wasm_bindgen::JsCast;

    fn prefers_stillness() -> bool {
        window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
    }

    fn has_flag(name: &str) -> bool {
        window().location().search().is_ok_and(|s| s.trim_start_matches('?').split('&').any(|p| p == name))
    }

    /// Walk to the end of the route. Without motion the marker simply arrives.
    pub fn play(s: State, seconds: f64) {
        let start = s.t.get_untracked();
        run(s, seconds, move |x| s.t.set(start + (1.0 - start) * x));
    }

    /// Raise the current pillar by some points, slowly enough to see who is passed.
    pub fn raise(s: State, by: f64) {
        let (from, k) = (s.reform.get_untracked(), s.pillar.get_untracked());
        run(s, 2.4, move |x| s.reform.set(from.raise(k, from.pillars[k] + by * x)));
    }

    /// Keyboard focus goes to the button of the current mode, when the one that was pressed is gone.
    pub fn focus_mode() {
        let button = document().query_selector(".modes [aria-pressed='true']").ok().flatten();
        if let Some(b) = button.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = b.focus();
        }
    }

    /// Writes the dossier of the country on screen and hands it over as a download.
    /// The writer is a separate file that is loaded with the first click.
    pub fn dossier(s: State) {
        if s.dossier.get_untracked() == Paperwork::Writing {
            return;
        }
        s.dossier.set(Paperwork::Writing);
        let (who, now) = (s.who.get_untracked(), js_sys::Date::new_0());
        let order = Order {
            who,
            goal: s.goal.get_untracked(),
            scenario: Some(s.reform.get_untracked()),
            date: (now.get_full_year() as u16, now.get_month() as u8 + 1, now.get_date() as u8),
        };
        leptos::task::spawn_local(async move {
            let saved = match write_dossier(order).await {
                Ok(file) => save(&file, &crate::dossier::file_name(who)).is_ok(),
                Err(_) => false,
            };
            s.dossier.set(if saved { Paperwork::Idle } else { Paperwork::Failed });
        });
    }

    #[lazy(fallible)]
    async fn write_dossier(order: Order) -> Result<Vec<u8>, crate::stage::BootError> {
        Ok(crate::dossier::make(crate::i18n::Lang::default(), &order))
    }

    fn save(file: &[u8], name: &str) -> Result<(), wasm_bindgen::JsValue> {
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(file));
        let kind = web_sys::BlobPropertyBag::new();
        kind.set_type("application/pdf");
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &kind)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let link: web_sys::HtmlAnchorElement = document().create_element("a")?.unchecked_into();
        link.set_href(&url);
        link.set_download(name);
        link.click();
        // The browser needs the address a little longer than the click lasts.
        let _ = set_timeout(
            move || {
                let _ = web_sys::Url::revoke_object_url(&url);
            },
            Duration::from_secs(20),
        );
        Ok(())
    }

    /// Do the plan from where it stands to the end.
    pub fn follow(s: State) {
        let from = s.done.get_untracked();
        run(s, 6.0 * (1.0 - from).max(0.2), move |x| s.done.set(from + (1.0 - from) * x));
    }

    fn run(s: State, seconds: f64, set: impl Fn(f64) + Clone + 'static) {
        if prefers_stillness() {
            return set(1.0);
        }
        s.playing.set(true);
        step(s, seconds, None, set);
    }

    fn step(s: State, seconds: f64, from: Option<f64>, set: impl Fn(f64) + Clone + 'static) {
        let _ = request_animation_frame(move || {
            if !s.playing.get_untracked() {
                return;
            }
            let now = window().performance().map_or(0.0, |p| p.now()) / 1000.0;
            let from = from.unwrap_or(now);
            let x = ((now - from) / seconds).min(1.0);
            // Even speed with soft ends, so the steps can be read.
            let soft = x + (x * x * (3.0 - 2.0 * x) - x) * 0.55;
            set(soft);
            if x < 1.0 {
                step(s, seconds, Some(from), set);
            } else {
                s.playing.set(false);
            }
        });
    }

    pub fn start(s: State, shown: Shown, canvas: NodeRef<leptos::html::Canvas>, tags: NodeRef<leptos::html::Div>) {
        let shared = Rc::new(Shared::default());
        *shared.picked.borrow_mut() = Some(Box::new(move |w| s.go(w)));
        *shared.touched.borrow_mut() = Some(Box::new(move || s.touched.set(true)));
        let out = shared.clone();
        Effect::new(move |_| {
            out.set(Target {
                who: s.who.get(),
                rim: s.rim.get(),
                t: s.t.get(),
                view: s.view.get(),
                reform: {
                    let r = shown.reform.get();
                    (!r.is_none()).then(|| r.subject().poles)
                },
                focus: shown.focus.get(),
                goal: shown.goal.get(),
                tale: shown.tale.get(),
                walk: s.mode.get() == Mode::Weights,
                still: prefers_stillness(),
            });
        });
        if saves_data() {
            s.saver.set(true);
        }
        s.open(Place::from_query(&query()));
        keep_address(s);
        // From here on the controls work and the page shows what the address asks for.
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-ready", "");
        }
        // The renderer is a separate file. It is loaded when the relief is first wanted, after the page has painted.
        let asked = StoredValue::new(false);
        Effect::new(move |_| {
            if s.flat.get() || asked.get_value() {
                return;
            }
            asked.set_value(true);
            s.saver.set(false);
            s.loading.set(true);
            let shared = shared.clone();
            let _ = set_timeout(
                move || {
                    let (Some(canvas), Some(tags)) = (canvas.get_untracked(), tags.get_untracked()) else {
                        return;
                    };
                    leptos::task::spawn_local(async move {
                        let r = crate::stage::boot(
                            canvas.unchecked_into(),
                            tags.unchecked_into(),
                            shared,
                            has_flag("webgl"),
                            has_flag("bench"),
                            Box::new(move |why| s.engine.set(Some(Err(why)))),
                        )
                        .await;
                        if let Err(e) = &r {
                            leptos::logging::warn!("3D view is off: {}", e.0);
                        }
                        s.engine.set(Some(r.map_err(|e| e.0)));
                    });
                },
                Duration::from_millis(60),
            );
        });
    }

    fn query() -> String {
        window().location().search().unwrap_or_default()
    }

    /// The reader has asked the browser to save data.
    fn saves_data() -> bool {
        let get = |o: &wasm_bindgen::JsValue, name: &str| js_sys::Reflect::get(o, &name.into()).ok();
        get(window().navigator().as_ref(), "connection")
            .filter(|c| c.is_object())
            .and_then(|c| get(&c, "saveData"))
            .is_some_and(|v| v.is_truthy())
    }

    /// Writes the view into the address, and follows the back button.
    fn keep_address(s: State) {
        let last = StoredValue::new((s.place(), 0u32));
        Effect::new(move |_| {
            let place = s.place();
            if s.playing.get() {
                return;
            }
            let turn = last.with_value(|l| l.1) + 1;
            last.update_value(|l| l.1 = turn);
            // A moving scale changes the address once, when it stops.
            let _ = set_timeout(
                move || {
                    if last.with_value(|l| l.1) == turn {
                        write_address(place, last.with_value(|l| l.0));
                        last.update_value(|l| l.0 = place);
                    }
                },
                Duration::from_millis(220),
            );
        });
        let back = window_event_listener(leptos::ev::popstate, move |_| {
            let place = Place::from_query(&query());
            last.update_value(|l| l.0 = place);
            s.open(place);
        });
        std::mem::forget(back);
    }

    fn write_address(place: Place, before: Place) {
        // Switches for testing stay in the address.
        let kept = ["webgl", "bench"].into_iter().filter(|f| has_flag(f)).map(String::from);
        let own = place.to_query();
        let own = own.trim_start_matches('?').split('&').filter(|p| !p.is_empty()).map(String::from);
        let parts: Vec<String> = own.chain(kept).collect();
        let next = if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) };
        if next == query() {
            return;
        }
        let path = window().location().pathname().unwrap_or_default();
        let Ok(history) = window().history() else { return };
        let (none, url) = (wasm_bindgen::JsValue::NULL, Some(format!("{path}{next}")));
        let _ = if before.is_step_to(&place) {
            history.push_state_with_url(&none, "", url.as_deref())
        } else {
            history.replace_state_with_url(&none, "", url.as_deref())
        };
    }

    /// Puts the address of the present view into the clipboard.
    pub fn copy_link(s: State) {
        let (place, location) = (s.place(), window().location());
        let base = location.origin().unwrap_or_default() + &location.pathname().unwrap_or_default();
        let promise = window().navigator().clipboard().write_text(&(base + &place.to_query()));
        leptos::task::spawn_local(async move {
            s.copied.set(Some(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()));
            let _ = set_timeout(move || s.copied.set(None), Duration::from_secs(3));
        });
    }

    /// Follows a value that changes in every frame, but only when it rests: for texts that are costly to count.
    pub fn settle(from: Memo<Reform>) -> Signal<Reform> {
        let out = RwSignal::new(from.get_untracked());
        let turn = StoredValue::new(0u32);
        Effect::new(move |_| {
            let value = from.get();
            let mine = turn.get_value() + 1;
            turn.set_value(mine);
            let _ = set_timeout(
                move || {
                    if turn.get_value() == mine {
                        out.set(value);
                    }
                },
                Duration::from_millis(120),
            );
        });
        out.into()
    }

    /// Weights under the pointer on the flat map.
    pub fn plan_point(e: &leptos::ev::PointerEvent) -> Option<Weights> {
        let svg = e.current_target()?.dyn_into::<web_sys::Element>().ok()?;
        let r = svg.get_bounding_client_rect();
        let k = (r.width() / 1000.0).min(r.height() / 870.0);
        let x = (f64::from(e.client_x()) - r.left() - (r.width() - 1000.0 * k) / 2.0) / k;
        let y = (f64::from(e.client_y()) - r.top() - (r.height() - 870.0 * k) / 2.0) / k;
        Some(crate::plan::weights_at(x, y))
    }
}

pub use imp::*;

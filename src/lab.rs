use crate::client::{self, Mode, Paperwork, Shown, State};
use crate::i18n::{Lang, Text, ordinal, percent, text};
use crate::plan;
use crate::shared::{Tale, View};
use crate::story::{self, Step};
use leptos::prelude::*;
use terraces_core::{
    Country, Crossing, Goal, OFFICIAL, OFFICIAL_2025, Reform, Subject, Terrain, Way, Weights, ahead_area, centre_of,
    countries, distance_left, find, leaders, lerp, overall, path_crossings, pillar_weight, rank_at, rank_of, score,
    set_weight, suggest_goals,
};

const ROD: [u16; 10] = [1, 20, 40, 60, 80, 100, 120, 140, 160, 180];
const STATE_CORNER: Weights = [1.0, 0.0, 0.0];
/// Points that the main button adds to a pillar.
const RAISE: f64 = 10.0;

/// What the main button does next.
#[derive(Clone, Copy, PartialEq)]
enum Next {
    Walk,
    Melt,
    Leaders,
    Summit,
    Raise,
    RaiseFull,
    Published,
    Follow,
    /// The goal is passed; a farther one is waiting.
    Further(usize),
    Restart,
    /// There is no goal, so there is nothing to do.
    Nothing,
}

/// The change of rank along one line: a walk over the weights or a rising pillar.
#[derive(Clone, PartialEq)]
struct Track {
    start: u16,
    events: Vec<Crossing>,
    /// Position of the marker, 0 to 1.
    at: f64,
}

impl Track {
    fn last(&self) -> Option<&Crossing> {
        self.events.iter().take_while(|c| c.t <= self.at).last()
    }

    fn next(&self) -> Option<&Crossing> {
        self.events.iter().find(|c| c.t > self.at)
    }

    fn path(&self, floor: f64, close: bool) -> String {
        let y = |r: u16| (f64::from(r) - 1.0) / (floor - 1.0) * 100.0;
        let mut d = format!("M0 {:.2}", y(self.start));
        for c in &self.events {
            d.push_str(&format!("H{:.2}V{:.2}", c.t * 1000.0, y(c.rank)));
        }
        d.push_str("H1000");
        if close {
            d.push_str("V110H0Z");
        }
        d
    }
}

/// State of the page together with everything derived from it.
#[derive(Clone, Copy)]
struct Lab {
    s: State,
    lang: Lang,
    tx: &'static Text,
    all: &'static [Country],
    w: Memo<Weights>,
    at_start: Memo<bool>,
    /// The plan that passes the goal. `None` when the goal is not ahead.
    plan: Memo<Option<Reform>>,
    /// The country as it is shown: published, reformed by hand or on its way to the goal.
    current: Memo<Reform>,
    focus: Memo<Option<usize>>,
    /// The same after the hand has stopped, for what is costly to count.
    calm: Signal<Reform>,
    subject: Memo<Subject>,
    rank: Memo<u16>,
    track: Memo<Track>,
    floor: Memo<f64>,
    next: Memo<Next>,
}

impl Lab {
    fn new(lang: Lang) -> Self {
        let all = countries();
        let us = find("United States").unwrap_or(0);
        let s = State {
            mode: RwSignal::new(Mode::Weights),
            who: RwSignal::new(us),
            reform: RwSignal::new(Reform::none(us)),
            pillar: RwSignal::new(1),
            goal: RwSignal::new(client::first_goal(us)),
            way: RwSignal::new(Way::Shortest),
            done: RwSignal::new(0.0),
            page: RwSignal::new(0),
            rim: RwSignal::new(STATE_CORNER),
            t: RwSignal::new(0.0),
            view: RwSignal::new(View::Relief),
            flat: RwSignal::new(false),
            playing: RwSignal::new(false),
            loading: RwSignal::new(false),
            dossier: RwSignal::new(Paperwork::Idle),
            copied: RwSignal::new(None),
            saver: RwSignal::new(false),
            touched: RwSignal::new(false),
            engine: RwSignal::new(None),
        };
        let w = Memo::new(move |_| lerp(OFFICIAL, s.rim.get(), s.t.get()));
        let at_start = Memo::new(move |_| s.t.get() == 0.0);
        let plan = Memo::new(move |_| {
            let goal = Goal { me: s.who.get(), target: s.goal.get()? };
            goal.plan(s.way.get(), w.get())
        });
        let current = Memo::new(move |_| match s.mode.get() {
            Mode::Goal => plan.get().map_or_else(|| Reform::none(s.who.get()), |p| p.along(s.done.get())),
            _ => s.reform.get(),
        });
        // The camera looks at the corner that grows most.
        let focus = Memo::new(move |_| match s.mode.get() {
            Mode::Weights | Mode::Story => None,
            Mode::Reform => Some(Reform::pole(s.pillar.get())),
            Mode::Goal => {
                let gain = |p: &Reform, k: usize| (p.pillars[k] - p.published(k)) * pillar_weight(k, w.get());
                plan.get().and_then(|p| (0..6).max_by(|&a, &b| gain(&p, a).total_cmp(&gain(&p, b)))).map(Reform::pole)
            }
        });
        let calm = client::settle(current);
        let subject = Memo::new(move |_| current.get().subject());
        // Untouched country at the published weights: the printed rank, never our own calculation.
        let rank = Memo::new(move |_| {
            if at_start.get() && current.get().is_none() {
                all[s.who.get()].published_rank
            } else {
                rank_of(all, &subject.get(), w.get())
            }
        });
        let track = Memo::new(move |_| match s.mode.get() {
            Mode::Weights | Mode::Story => Track {
                start: rank_at(all, s.who.get(), OFFICIAL),
                events: path_crossings(all, s.who.get(), OFFICIAL, s.rim.get()),
                at: s.t.get(),
            },
            Mode::Reform => {
                let (r, k) = (s.reform.get(), s.pillar.get());
                let events = r.track(all, k, w.get());
                let room = 100.0 - r.published(k);
                Track {
                    // Before the first event nobody has been passed yet.
                    start: events.first().map_or_else(|| rank_of(all, &r.subject(), w.get()), |c| c.rank + 1),
                    events,
                    at: if room > 0.0 { (r.pillars[k] - r.published(k)) / room } else { 1.0 },
                }
            }
            Mode::Goal => Track {
                start: rank_at(all, s.who.get(), w.get()),
                events: plan.get().map(|p| p.passed(all, w.get())).unwrap_or_default(),
                at: s.done.get(),
            },
        });
        // The profile and the relief share one scale of ranks.
        let floor = Memo::new(move |_| f64::from(Terrain::single(all, s.who.get()).floor(0)));
        // The button offers the step that follows from what is on screen.
        let next = Memo::new(move |_| {
            if s.mode.get() == Mode::Reform {
                return match 100.0 - s.reform.get().pillars[s.pillar.get()] {
                    room if room >= RAISE => Next::Raise,
                    room if room > 0.0 => Next::RaiseFull,
                    _ => Next::Published,
                };
            }
            if s.mode.get() == Mode::Goal {
                return match plan.get() {
                    None => Next::Nothing,
                    Some(_) if s.done.get() < 1.0 => Next::Follow,
                    Some(_) => {
                        let me = s.who.get();
                        let height = |i: usize| overall(&all[i]);
                        suggest_goals(all, me)
                            .into_iter()
                            .find(|g| s.goal.get().is_some_and(|now| height(g.country) > height(now)))
                            .map_or(Next::Restart, |g| Next::Further(g.country))
                    }
                };
            }
            let arrived = s.t.get() > 0.999 && s.rim.get() == STATE_CORNER;
            match (s.view.get(), arrived) {
                (View::Leaders, _) => Next::Summit,
                (_, false) => Next::Walk,
                (_, true) if s.who.get() == us => Next::Melt,
                (_, true) => Next::Leaders,
            }
        });
        Self {
            s,
            lang,
            tx: text(lang),
            all,
            w,
            at_start,
            plan,
            current,
            calm,
            focus,
            subject,
            rank,
            track,
            floor,
            next,
        }
    }

    fn name(&self) -> &'static str {
        self.all[self.s.who.get()].name
    }

    /// The step of the story on screen.
    fn step(&self) -> &'static Step {
        &story::central_asia().steps[self.s.page.get()]
    }

    /// The relief is on screen.
    fn live(&self) -> bool {
        matches!(self.s.engine.get(), Some(Ok(_))) && !self.s.flat.get()
    }

    fn goal_name(&self) -> &'static str {
        self.s.goal.get().map_or("", |g| self.all[g].name)
    }

    fn reforming(&self) -> bool {
        self.s.mode.get() == Mode::Reform
    }

    fn choose(&self, who: usize) {
        self.s.choose(who);
        if self.s.view.get_untracked() == View::Leaders {
            self.s.view.set(View::Relief);
        }
    }

    fn press(&self) {
        let s = self.s;
        if s.playing.get_untracked() {
            return s.playing.set(false);
        }
        match self.next.get_untracked() {
            Next::Walk => {
                if s.rim.get_untracked() != STATE_CORNER {
                    s.rim.set(STATE_CORNER);
                    s.t.set(0.0);
                }
                s.view.set(View::Relief);
                client::play(s, 11.0 * (1.0 - s.t.get_untracked()).max(0.2));
            }
            Next::Melt => {
                s.view.set(View::Relief);
                s.choose(find("France").unwrap_or(0));
            }
            Next::Leaders => s.view.set(View::Leaders),
            Next::Summit => {
                s.choose(find("United States").unwrap_or(0));
                s.view.set(View::Relief);
                s.rim.set(STATE_CORNER);
                s.t.set(0.0);
            }
            Next::Raise | Next::RaiseFull => client::raise(s, RAISE),
            Next::Published => s.reform.set(Reform::none(s.who.get_untracked())),
            Next::Follow => client::follow(s),
            Next::Further(goal) => s.aim_at(Some(goal)),
            Next::Restart => s.done.set(0.0),
            Next::Nothing => {}
        }
    }

    /// Move the marker of the track: along the walk or along the scale of a pillar.
    fn slide(&self, t: f64) {
        let s = self.s;
        s.playing.set(false);
        match s.mode.get_untracked() {
            Mode::Weights => s.t.set(t),
            Mode::Story => {}
            Mode::Goal => s.done.set(t),
            Mode::Reform => {
                let (r, k) = (s.reform.get_untracked(), s.pillar.get_untracked());
                let from = r.published(k);
                s.reform.set(r.raise(k, from + (100.0 - from) * t));
            }
        }
    }
}

#[island]
pub fn Laboratory() -> impl IntoView {
    let lab = Lab::new(Lang::default());
    let s = lab.s;
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let tags = NodeRef::<leptos::html::Div>::new();
    let shown = Shown {
        reform: lab.current,
        focus: lab.focus,
        goal: Memo::new(move |_| (s.mode.get() == Mode::Goal).then(|| s.goal.get()).flatten()),
        tale: Memo::new(move |_| {
            let step = &story::central_asia().steps[s.page.get()];
            let tale = Tale { weights: step.weights, corner: step.corner, raise: step.raise };
            (s.mode.get() == Mode::Story).then_some(tale)
        }),
    };
    // Once: the start must not follow the signals that it reads.
    Effect::new(move |_| untrack(move || client::start(s, shown, canvas, tags)));

    view! {
        <section
            class="lab"
            data-view=move || s.view.get().name()
            data-focus=move || lab.focus.get().unwrap_or(0)
            data-mode=move || s.mode.get().name()
            class:aimless=move || s.goal.get().is_none()
            class:live=move || lab.live()
            class:failed=move || matches!(s.engine.get(), Some(Err(_)))
        >
            // The spoken summary waits until the marker stops.
            <p class="sr" aria-live="polite">
                {move || if s.playing.get() || s.mode.get() == Mode::Story { String::new() } else { lab.lang.summary(lab.name(), lab.rank.get(), lab.w.get()) }}
            </p>
            <div class="modes" role="group" aria-label=lab.tx.mode>
                {Mode::ALL
                    .into_iter()
                    .zip(lab.tx.modes)
                    .map(|(m, label)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (s.mode.get() == m).to_string()
                                on:click=move |_| s.switch(m, lab.current.get_untracked())
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
                <p class="ask">{move || lab.tx.asks[s.mode.get() as usize]}</p>
            </div>
            {headline(lab)}
            <div class="stage">
                {flat_map(lab)}
                {small_maps(lab)}
                <canvas node_ref=canvas aria-hidden="true"></canvas>
                <div class="tags" node_ref=tags aria-hidden="true">
                    {names_on_stage(lab)}
                </div>
                <p class="hint" class:gone=move || s.touched.get() || !lab.at_start.get()>{lab.tx.hint}</p>
            </div>
            {story_card(lab)}
            {story_numbers(lab)}
            {track_box(lab)}
            {views_bar(lab)}
            <div class="side">
                {weights_panel(lab)}
                {reform_panel(lab)}
                {goal_panel(lab)}
            </div>
            {tools(lab)}
            <p class="origin">
                <a href="https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2026/" target="_blank" rel="noopener">
                    {lab.tx.origin_link}
                </a>
                ". "
                {lab.tx.origin}
            </p>
            {table(lab)}
            {gap_table(lab)}
        </section>
    }
}

fn flat_map(lab: Lab) -> impl IntoView {
    let Lab { s, tx, all, w, .. } = lab;
    // Behind the relief the flat map is not seen, so it is not redrawn there.
    let drawing = Memo::new(move |old: Option<&plan::Drawing>| match old {
        Some(old) if lab.live() => old.clone(),
        _ => plan::Drawing::new(
            all,
            s.who.get(),
            if lab.reforming() { lab.calm.get().subject() } else { lab.subject.get() },
        ),
    });
    // Where the goal still stands higher.
    let area = Memo::new(move |_| {
        let goal = (s.mode.get() == Mode::Goal).then(|| s.goal.get()).flatten()?;
        let a = ahead_area(&Subject::from(goal), &lab.subject.get());
        (a.points.len() > 2).then(|| (all[goal].name, a))
    });
    let from = plan::xy(OFFICIAL);
    let split = plan::xy(OFFICIAL_2025);
    let drag = move |e: leptos::ev::PointerEvent| {
        if e.buttons() & 1 == 1
            && let Some(p) = client::plan_point(&e)
        {
            s.go(p);
        }
    };
    view! {
        <svg class="plan" viewBox=plan::VIEW_BOX role="img" aria-label=tx.plan on:pointerdown=drag on:pointermove=drag>
            <defs>
                <pattern id="fresh" width="13" height="13" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                    <path d="M0 0H3V13H0Z" class="fresh-line"/>
                </pattern>
            </defs>
            <g inner_html=move || drawing.read().fills.clone()></g>
            <path class="lifted" d=move || drawing.read().hatch.clone()/>
            <g inner_html=move || drawing.read().lines.clone()></g>
            {move || {
                area.get()
                    .map(|(name, a)| {
                        let (x, y) = plan::xy(centre_of(&a.points));
                        view! {
                            <g class="goal-area">
                                <path d=plan::outline(&a.points)/>
                                <text x=x y=y>{name}</text>
                            </g>
                        }
                    })
            }}
            <g class="firsts" inner_html=plan::first_places(all)></g>
            <g class="firsts names">
                {leaders(all)
                    .iter()
                    .map(|l| {
                        let (x, y) = plan::xy(centre_of(&l.points));
                        view! {
                            <text x=x y=y>{all[l.country].name}</text>
                            <text x=x y=y + 34.0 class="share">{percent(l.share)}</text>
                        }
                    })
                    .collect_view()}
            </g>
            <g class="names">
                <text x="500" y="856">{tx.poles[0]}</text>
                <text x="60" y="30" class="start">{tx.poles[1]}</text>
                <text x="940" y="30" class="end">{tx.poles[2]}</text>
            </g>
            <line
                class="route"
                x1=from.0
                y1=from.1
                x2=move || plan::xy(s.rim.get()).0
                y2=move || plan::xy(s.rim.get()).1
            />
            <line
                class="route done"
                x1=from.0
                y1=from.1
                x2=move || plan::xy(w.get()).0
                y2=move || plan::xy(w.get()).1
            />
            <circle class="split" cx=split.0 cy=split.1 r="7"/>
            <circle class="flag" cx=from.0 cy=from.1 r="7"/>
            <circle class="you" cx=move || plan::xy(w.get()).0 cy=move || plan::xy(w.get()).1 r="12"/>
        </svg>
    }
}

fn names_on_stage(lab: Lab) -> impl IntoView {
    let Lab { tx, all, rank, .. } = lab;
    view! {
        <span data-tag="state" class="pole">{tx.poles[0]} <small>{tx.pole_short[0]}</small></span>
        <span data-tag="engine" class="pole">{tx.poles[1]} <small>{tx.pole_short[1]}</small></span>
        <span data-tag="resilience" class="pole">{tx.poles[2]} <small>{tx.pole_short[2]}</small></span>
        <span data-tag="published" class="flag">{tx.published}</span>
        <span data-tag="split-2025" class="split">{tx.split_2025}</span>
        <span data-tag="goal" class="goal">{move || lab.goal_name()}</span>
        <span data-tag="you" class="you">{move || rank.get()}</span>
        {story::central_asia()
            .countries
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                view! {
                    <span data-tag=format!("seat-{i}") class="seat">
                        {all[c].name} <b>{move || lab.step().rank(all, c)}</b>
                    </span>
                }
            })
            .collect_view()}
        {ROD.iter().map(|r| view! { <span data-tag=format!("rod-{r}") class="rod">{*r}</span> }).collect_view()}
        {leaders(all)
            .iter()
            .enumerate()
            .map(|(i, l)| {
                view! {
                    <span data-tag=format!("first-{i}") class="first">
                        {all[l.country].name} <small>{percent(l.share)}</small>
                    </span>
                }
            })
            .collect_view()}
    }
}

fn headline(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, w, at_start, rank, .. } = lab;
    let firsts = leaders(all);
    let count = firsts.len();
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&i| all[i].name);
    let quick = ["United States", "France", "Uzbekistan"].map(|n| find(n).unwrap_or(0));
    // Everyone ahead, the nearest first.
    let ahead = Memo::new(move |_| {
        let me = s.who.get();
        let mut v: Vec<usize> = (0..all.len()).filter(|&i| overall(&all[i]) > overall(&all[me])).collect();
        v.sort_by(|&a, &b| overall(&all[a]).total_cmp(&overall(&all[b])));
        v
    });
    let note = move || {
        let w = w.get();
        if s.view.get() == View::Leaders {
            let best = (0..all.len()).max_by(|&a, &b| score(&all[a].poles, w).total_cmp(&score(&all[b].poles, w)));
            return format!("{} {} {}", all[best.unwrap_or(0)].name, tx.first_here, tx.leaders_note);
        }
        let r = lab.current.get();
        if s.mode.get() == Mode::Goal {
            let Some(goal) = s.goal.get() else { return lang.nobody_ahead(lab.name()) };
            if lab.plan.get().is_none() {
                return lang.goal_behind(all[goal].name);
            }
            let left = distance_left(&r, goal, w);
            let share = ahead_area(&Subject::from(goal), &r.subject()).share;
            return if r.is_none() {
                lang.goal_ahead(all[goal].name, rank_at(all, goal, w), left, share)
            } else {
                let before = if at_start.get() { all[r.id].published_rank } else { rank_at(all, r.id, w) };
                lang.goal_progress(all[goal].name, before, left, share)
            };
        }
        match (lab.reforming(), at_start.get()) {
            (true, _) if r.is_none() => tx.reform_idle.to_string(),
            (true, start) => {
                let before = if start { all[r.id].published_rank } else { rank_at(all, r.id, w) };
                let calm = lab.calm.get();
                let reach = Terrain::pair(all, calm.id, calm.subject()).reach();
                lang.reform_result(before, !start, reach.share, reach.places)
            }
            (false, true) => tx.at_published.to_string(),
            (false, false) => tx.moved.to_string(),
        }
    };
    view! {
        <div class="say">
            <p class="rank" aria-hidden="true">
                {move || if s.view.get() == View::Leaders { count.to_string() } else { ordinal(lang, rank.get()).0 }}
                <sup>{move || if s.view.get() == View::Leaders { "" } else { ordinal(lang, rank.get()).1 }}</sup>
            </p>
            <p class="word">{tx.leaders_word}</p>
            <ul class="key">
                {firsts
                    .iter()
                    .zip(plan::LEADER_TINTS)
                    .map(|(l, tint)| {
                        view! {
                            <li style=format!("--tint:#{tint:06x}")>
                                {all[l.country].name} <b>{percent(l.share)}</b>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <label class="who">
                <span class="sr">{tx.country}</span>
                <select
                    prop:value=move || s.who.get().to_string()
                    on:change=move |e| {
                        if let Ok(i) = event_target_value(&e).parse::<usize>() {
                            lab.choose(i);
                        }
                    }
                >
                    {order
                        .into_iter()
                        .map(|i| view! { <option value=i.to_string() selected=i == quick[0]>{all[i].name}</option> })
                        .collect_view()}
                </select>
            </label>
            <p class="how">{note}</p>
            <div class="aim">
                <label class="who">
                    <span class="aim-word">{tx.goal}</span>
                    <select
                        disabled=move || ahead.read().is_empty()
                        on:change=move |e| s.aim_at(event_target_value(&e).parse().ok())
                    >
                        {move || {
                            let goal = s.goal.get();
                            ahead
                                .get()
                                .into_iter()
                                .map(|i| {
                                    view! {
                                        <option value=i.to_string() prop:selected=goal == Some(i)>
                                            {lang.with_rank(all[i].name, all[i].published_rank)}
                                        </option>
                                    }
                                })
                                .collect_view()
                        }}
                    </select>
                </label>
                <p class="chips">
                    {move || {
                        suggest_goals(all, s.who.get())
                            .into_iter()
                            .map(|g| {
                                let word = tx.reach[client::reach(g.gap)];
                                view! {
                                    <button
                                        type="button"
                                        aria-pressed=move || (s.goal.get() == Some(g.country)).to_string()
                                        on:click=move |_| s.aim_at(Some(g.country))
                                    >
                                        {all[g.country].name} <small>{word}</small>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </p>
                <p class="row-note">{tx.goal_rule}</p>
            </div>
            <p class="chips countries">
                {quick
                    .into_iter()
                    .map(|i| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (s.who.get() == i).to_string()
                                on:click=move |_| lab.choose(i)
                            >
                                {all[i].name}
                            </button>
                        }
                    })
                    .collect_view()}
            </p>
        </div>
    }
}

fn weights_panel(lab: Lab) -> impl IntoView {
    let Lab { s, tx, all, w, at_start, .. } = lab;
    view! {
        <fieldset class="weigh">
            <legend class="sr">{tx.weights}</legend>
            {(0..3)
                .map(|k| {
                    view! {
                        <label class="row">
                            <span class="row-name">{tx.poles[k]}</span>
                            <span class="row-num">
                                <b>{move || percent(w.get()[k])}</b>
                                <i>{move || format!("{} {:.1}", tx.score, all[s.who.get()].poles[k])}</i>
                            </span>
                            <input
                                type="range"
                                min="0"
                                max="100"
                                step="1"
                                value=(OFFICIAL[k] * 100.0).round().to_string()
                                prop:value=move || (w.get()[k] * 100.0).round().to_string()
                                aria-valuetext=move || percent(w.get()[k])
                                style=move || format!("--from:0;--to:{:.4}", w.get()[k])
                                on:input=move |e| {
                                    if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                        s.go(set_weight(w.get_untracked(), k, v / 100.0));
                                    }
                                }
                            />
                            <span class="row-note">{tx.pole_parts[k]}</span>
                        </label>
                    }
                })
                .collect_view()}
            <p class="sum">
                <span>{tx.overall}</span>
                <b>{move || format!("{:.2}", score(&all[s.who.get()].poles, w.get()))}</b>
            </p>
            <button type="button" class="quiet" disabled=move || at_start.get() on:click=move |_| s.go(OFFICIAL)>
                {tx.reset}
            </button>
        </fieldset>
    }
}

/// Ticks on the scale of a pillar: every tick is one more country passed.
fn ticks(events: &[Crossing], from: f64, reached: f64, won: bool) -> String {
    let at = |t: f64| from + (100.0 - from) * t;
    events
        .iter()
        .map(|c| at(c.t))
        .filter(|v| (*v <= reached) == won)
        .map(|v| format!("M{:.1} 0V10", v * 10.0))
        .collect()
}

fn reform_panel(lab: Lab) -> impl IntoView {
    let Lab { s, tx, all, w, .. } = lab;
    let rows = (0..6)
        .map(|k| {
            let from = move || s.reform.get().published(k);
            let now = move || s.reform.get().pillars[k];
            let events = Memo::new(move |_| s.reform.get().track(all, k, w.get()));
            let numbers = move || {
                if now() > from() { format!("{:.1} \u{2192} {:.1}", from(), now()) } else { format!("{:.1}", from()) }
            };
            view! {
                <label class="row pillar" class:on=move || s.pillar.get() == k>
                    <span class="row-name">
                        {tx.pillars[k]} <span class="sr">{tx.weight}</span>
                        <i>{move || format!("\u{d7}{}", percent(pillar_weight(k, w.get())))}</i>
                    </span>
                    <b class="row-num">{numbers}</b>
                    <span class="rail">
                        <svg viewBox="0 0 1000 10" preserveAspectRatio="none" aria-hidden="true">
                            <path d=move || ticks(&events.read(), from(), now(), false)/>
                            <path class="won" d=move || ticks(&events.read(), from(), now(), true)/>
                        </svg>
                        <input
                            type="range"
                            min="0"
                            max="100"
                            step="0.5"
                            prop:value=move || format!("{:.2}", now())
                            aria-valuetext=numbers
                            style=move || format!("--from:{:.4};--to:{:.4}", from() / 100.0, now() / 100.0)
                            on:focus=move |_| s.pillar.set(k)
                            on:pointerdown=move |_| s.pillar.set(k)
                            on:input=move |e| {
                                if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                    s.playing.set(false);
                                    s.pillar.set(k);
                                    s.reform.update(|r| *r = r.raise(k, v));
                                    // The thumb stops at the published score.
                                    if v < now() {
                                        let input: leptos::web_sys::HtmlInputElement = event_target(&e);
                                        input.set_value(&format!("{:.2}", now()));
                                    }
                                }
                            }
                        />
                    </span>
                </label>
            }
        })
        .collect_view();
    view! {
        <fieldset class="reform">
            <legend class="sr">{tx.modes[1]}</legend>
            {rows}
            <p class="sum">
                <span>{tx.overall}</span>
                <b>
                    {move || {
                        let (r, w) = (s.reform.get(), w.get());
                        let before = score(&all[r.id].poles, w);
                        if r.is_none() {
                            format!("{before:.2}")
                        } else {
                            format!("{before:.2} \u{2192} {:.2}", r.score(w))
                        }
                    }}
                </b>
            </p>
            <p class="row-note">{tx.reform_note}</p>
            <button
                type="button"
                class="quiet"
                disabled=move || s.reform.get().is_none()
                on:click=move |_| {
                    s.playing.set(false);
                    s.reform.set(Reform::none(s.who.get_untracked()));
                }
            >
                {tx.reform_reset}
            </button>
        </fieldset>
    }
}

fn goal_panel(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, w, plan, current, .. } = lab;
    // Published score, goal, plan and present score of one pillar.
    let scores = move |k: usize| {
        let me = &all[s.who.get()];
        let goal = s.goal.get().map(|g| all[g].pillars[k]);
        (me.pillars[k], goal, plan.get().map_or(me.pillars[k], |p| p.pillars[k]), current.get().pillars[k])
    };
    let rows = (0..6)
        .map(|k| {
            let numbers = move || {
                let (from, _, to, _) = scores(k);
                if to > from { format!("{from:.1} \u{2192} {to:.1}") } else { format!("{from:.1}") }
            };
            let gap = move || {
                let goal = Goal { me: s.who.get(), target: s.goal.get()? };
                Some(lang.gap(goal.gaps(w.get())[k]))
            };
            let places = move || {
                let (from, goal, to, now) = scores(k);
                format!("--from:{from:.2}%;--goal:{:.2}%;--to:{to:.2}%;--now:{now:.2}%", goal.unwrap_or(from))
            };
            view! {
                <div class="row pillar">
                    <span class="row-name">{tx.pillars[k]}</span>
                    <b class="row-num">{numbers}</b>
                    <span class="gauge" style=places aria-hidden="true">
                        <i class="base"></i>
                        <i class="plan-part" class:none=move || scores(k).2 <= scores(k).0></i>
                        <i class="done" class:none=move || scores(k).3 <= scores(k).0></i>
                        <i class="mark" class:none=move || s.goal.get().is_none()></i>
                    </span>
                    <span class="gap">
                        <span>
                            <span class="sr">{tx.weight}</span>
                            {move || format!("\u{d7}{}", percent(pillar_weight(k, w.get())))}
                        </span>
                        <span>{move || scores(k).1.map(|g| lang.goal_score(g))}</span>
                        <span>{gap}</span>
                    </span>
                </div>
            }
        })
        .collect_view();
    let summary = move || {
        let p = plan.get()?;
        let raised = (0..6).filter(|&k| p.pillars[k] - p.published(k) > 5e-4).count();
        let target = s.goal.get()?;
        let left = ahead_area(&Subject::from(target), &p.subject()).share;
        let way = match s.way.get() {
            Way::Shortest => lang.way_shortest(p.points(), raised),
            Way::Even => {
                let gaps = Goal { me: s.who.get(), target }.gaps(w.get());
                let k = (0..6).max_by(|&a, &b| gaps[a].total_cmp(&gaps[b]))?;
                let share = (p.pillars[k] - p.published(k)) * pillar_weight(k, w.get()) / gaps[k];
                lang.way_even(p.points(), raised, share.min(1.0))
            }
        };
        Some(format!("{way} {}", lang.afterwards(left)))
    };
    view! {
        <fieldset class="goal">
            <legend class="sr">{tx.modes[2]}</legend>
            <div class="ways" role="group" aria-label=tx.way>
                {[Way::Shortest, Way::Even]
                    .into_iter()
                    .zip(tx.ways)
                    .map(|(way, label)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (s.way.get() == way).to_string()
                                on:click=move |_| {
                                    s.playing.set(false);
                                    s.way.set(way);
                                }
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <p class="row-note plan-note">{summary}</p>
            {rows}
            <p class="sum">
                <span>{tx.overall}</span>
                <b>
                    {move || {
                        let (me, w) = (Reform::none(s.who.get()), w.get());
                        match plan.get() {
                            Some(p) => format!("{:.2} \u{2192} {:.2}", me.score(w), p.score(w)),
                            None => format!("{:.2}", me.score(w)),
                        }
                    }}
                </b>
            </p>
            <p class="row-note">{tx.goal_note}</p>
        </fieldset>
    }
}

/// All numbers of the goal panel, with both ways side by side.
fn gap_table(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, w, .. } = lab;
    let goal = move || s.goal.get().map(|target| Goal { me: s.who.get(), target });
    let heads = move || {
        let [pillar, weight, gap] = tx.gap_heads.map(String::from);
        [pillar, weight, lab.name().to_string(), lab.goal_name().to_string(), gap]
            .into_iter()
            .chain(tx.ways.map(String::from))
            .map(|h| view! { <th scope="col">{h}</th> })
            .collect_view()
    };
    let rows = move || {
        let (g, w) = (goal()?, w.get());
        let gaps = g.gaps(w);
        let plans = [Way::Shortest, Way::Even].map(|way| g.plan(way, w).unwrap_or(Reform::none(g.me)));
        Some(
            (0..6)
                .map(|k| {
                    view! {
                        <tr>
                            <th scope="row">{tx.pillars[k]}</th>
                            <td>{percent(pillar_weight(k, w))}</td>
                            <td>{format!("{:.2}", all[g.me].pillars[k])}</td>
                            <td>{format!("{:.2}", all[g.target].pillars[k])}</td>
                            <td>{format!("{:+.2}", gaps[k])}</td>
                            {plans.map(|p| view! { <td>{format!("{:.2}", p.pillars[k])}</td> })}
                        </tr>
                    }
                })
                .collect_view(),
        )
    };
    let total = move || {
        let (g, w) = (goal()?, w.get());
        let score_of = |r: Reform| format!("{:.2}", r.score(w));
        let plans = [Way::Shortest, Way::Even].map(|way| g.plan(way, w).unwrap_or(Reform::none(g.me)));
        Some(view! {
            <tr class="total">
                <th scope="row">{tx.overall}</th>
                <td></td>
                <td>{score_of(Reform::none(g.me))}</td>
                <td>{score_of(Reform::none(g.target))}</td>
                <td>{format!("{:+.2}", g.gaps(w).iter().sum::<f64>())}</td>
                {plans.map(|p| view! { <td>{score_of(p)}</td> })}
            </tr>
        })
    };
    view! {
        <details class="table gaps">
            <summary>{move || lang.table_gaps(lab.name(), lab.goal_name())}</summary>
            <div class="scroll">
                <table>
                    <thead>
                        <tr>{heads}</tr>
                    </thead>
                    <tbody>{rows} {total}</tbody>
                </table>
            </div>
        </details>
    }
}

/// The text of a step: what is seen, what the reports say and where.
fn story_card(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, .. } = lab;
    let tale = story::central_asia();
    let last = tale.steps.len() - 1;
    let facts = move || {
        lab.step()
            .facts
            .iter()
            .map(|f| {
                view! {
                    <li>
                        {f.text} " "
                        <a href=f.source.url() target="_blank" rel="noopener">
                            {lang.pages(f.source.title(), &f.source.pages)}
                        </a>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <article class="tale">
            <div aria-live="polite">
                <p class="tale-count">{tx.tale} <span>{move || lang.step_of(s.page.get(), last + 1)}</span></p>
                <h2>{move || lab.step().title}</h2>
                <p class="tale-lead">{move || lab.step().lead}</p>
                <ul class="facts">{facts}</ul>
                {move || lab.step().note.map(|n| view! { <p class="row-note">{n}</p> })}
            </div>
            <div class="tale-nav">
                <div class="dots" role="group" aria-label=tx.tale_steps>
                    {tale
                        .steps
                        .iter()
                        .enumerate()
                        .map(|(i, step)| {
                            view! {
                                <button
                                    type="button"
                                    title=step.title
                                    aria-label=step.title
                                    aria-pressed=move || (s.page.get() == i).to_string()
                                    on:click=move |_| s.page.set(i)
                                ></button>
                            }
                        })
                        .collect_view()}
                </div>
                <button
                    type="button"
                    class="quiet"
                    // Not `disabled`: that would drop the keyboard focus on the first step.
                    aria-disabled=move || (s.page.get() == 0).to_string()
                    on:click=move |_| s.page.update(|p| *p = p.saturating_sub(1))
                >
                    {tx.back}
                </button>
                <button
                    type="button"
                    class="next"
                    on:click=move |_| s.page.update(|p| *p = if *p == last { 0 } else { *p + 1 })
                >
                    {move || if s.page.get() == last { tx.again } else { tx.forward }}
                </button>
            </div>
        </article>
    }
}

/// The numbers of a step for all countries, each row with its source.
fn story_numbers(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, .. } = lab;
    let who = &story::central_asia().countries;
    let caption = move || {
        let step = lab.step();
        match (step.raise, step.corner) {
            (true, _) => tx.shown_raised,
            (false, Some(c)) => tx.shown_alone[c],
            (false, None) => tx.shown_published,
        }
    };
    let open = move |i: usize| {
        s.choose(i);
        s.switch(Mode::Goal, Reform::none(i));
        // Runs after the page has changed.
        Effect::new(|_| client::focus_mode());
    };
    let rows = move || {
        lab.step()
            .rows
            .iter()
            .map(|row| {
                let sources = row
                    .sources
                    .iter()
                    .map(|q| {
                        view! {
                            <a href=q.url() target="_blank" rel="noopener">
                                {lang.pages(q.title(), &q.pages)}
                            </a>
                        }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row">{row.label}</th>
                        {row.cells(all, who).into_iter().map(|c| view! { <td>{c}</td> }).collect_view()}
                        <td class="from">{sources} {row.sources.is_empty().then_some(tx.own_count)}</td>
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <div class="numbers">
            <p class="shown"><b>{caption}</b> " " <span>{tx.arrangement}</span></p>
            <div class="scroll">
                <table>
                    <thead>
                        <tr>
                            <td></td>
                            {who
                                .iter()
                                .map(|&i| {
                                    let name = all[i].name;
                                    view! {
                                        <th scope="col">
                                            <button
                                                type="button"
                                                title=lang.open_country(name)
                                                on:click=move |_| open(i)
                                            >
                                                {name}
                                            </button>
                                        </th>
                                    }
                                })
                                .collect_view()}
                            <th scope="col">{tx.source}</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </div>
    }
}

/// The five countries as flat maps. They stand in when the relief is not on screen.
fn small_maps(lab: Lab) -> impl IntoView {
    let Lab { s, all, .. } = lab;
    let maps = move || {
        if s.mode.get() != Mode::Story || lab.live() {
            return None;
        }
        let step = lab.step();
        let (x, y) = plan::xy(step.weights);
        let map = |&i: &usize| {
            let after = if step.raise { story::raised(i).subject() } else { Subject::from(i) };
            let d = plan::Drawing::new(all, i, after);
            view! {
                <figure>
                    <svg viewBox=plan::VIEW_BOX aria-hidden="true">
                        <g inner_html=d.fills></g>
                        <path class="lifted" d=d.hatch/>
                        <g inner_html=d.lines></g>
                        <circle class="you" cx=x cy=y r="26"/>
                    </svg>
                    <figcaption>{all[i].name} <b>{step.rank(all, i)}</b></figcaption>
                </figure>
            }
        };
        Some(story::central_asia().countries.iter().map(map).collect_view())
    };
    view! { <div class="minis">{maps}</div> }
}

fn views_bar(lab: Lab) -> impl IntoView {
    let Lab { s, tx, .. } = lab;
    view! {
        <div class="views" role="group" aria-label=tx.view>
            {View::ALL
                .into_iter()
                .zip(tx.views)
                .map(|(v, label)| {
                    view! {
                        <button
                            type="button"
                            class=v.name()
                            aria-pressed=move || (s.view.get() == v).to_string()
                            on:click=move |_| s.view.set(v)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
            <button type="button" aria-pressed=move || s.flat.get().to_string() on:click=move |_| s.flat.update(|f| *f = !*f)>
                {tx.flat}
            </button>
            <span class="engine">
                {move || match s.engine.get() {
                    None if s.saver.get() => tx.saver,
                    None if s.loading.get() => tx.loading,
                    None | Some(Ok(_)) => "",
                    Some(Err(_)) => tx.no_gpu,
                }}
            </span>
        </div>
    }
}

/// What can be taken away: a file and an address.
fn tools(lab: Lab) -> impl IntoView {
    let Lab { s, tx, .. } = lab;
    view! {
        <div class="tools">
            <button type="button" class="copy" on:click=move |_| client::copy_link(s)>
                {move || match s.copied.get() {
                    None => tx.copy_link,
                    Some(true) => tx.link_copied,
                    Some(false) => tx.link_failed,
                }}
            </button>
            <button
                type="button"
                class="dossier"
                aria-busy=move || (s.dossier.get() == Paperwork::Writing).to_string()
                on:click=move |_| client::dossier(s)
            >
                {move || if s.dossier.get() == Paperwork::Writing { tx.dossier_wait } else { tx.dossier }}
            </button>
            <span class="trouble" role="status">
                {move || (s.dossier.get() == Paperwork::Failed).then_some(tx.dossier_failed)}
            </span>
        </div>
    }
}

fn track_box(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, w, rank, track, floor, next, .. } = lab;
    let pillar = move || tx.pillars[s.pillar.get()];
    // Score of the raised pillar at a point of the track.
    let score_at = move |t: f64| {
        let from = s.reform.get().published(s.pillar.get());
        from + (100.0 - from) * t
    };
    let title = move || match s.mode.get() {
        Mode::Weights | Mode::Story => tx.route.to_string(),
        Mode::Reform => lang.rank_as_rises(pillar()),
        Mode::Goal if s.goal.get().is_none() => tx.goal.to_string(),
        Mode::Goal => lang.on_the_way(lab.goal_name()),
    };
    let news = move || {
        let t = track.read();
        let last = t.last().map(|c| lang.crossing(all[c.rival].name, c.overtakes, lab.name(), c.rank));
        let ahead = match (s.mode.get(), t.next()) {
            (Mode::Reform, Some(c)) => Some(lang.next_to_pass(all[c.rival].name, score_at(c.t))),
            (Mode::Reform, None) => Some(lang.nobody_left().to_string()),
            (Mode::Goal, Some(c)) => Some(lang.next_on_the_way(all[c.rival].name)),
            _ => None,
        };
        [last, ahead].into_iter().flatten().collect::<Vec<_>>().join(" ")
    };
    let ends = move || {
        if lab.reforming() {
            return (lang.from_published(score_at(0.0)), "100".to_string());
        }
        if s.mode.get() == Mode::Goal {
            let end = if s.goal.get().is_some() { lang.passes(lab.goal_name()) } else { String::new() };
            return (tx.published_scores.to_string(), end);
        }
        let r = s.rim.get();
        let rim = match r.iter().position(|v| *v > 0.995) {
            Some(k) => lang.whole(tx.poles[k]),
            None => r.map(percent).join(" / "),
        };
        (tx.published.to_string(), rim)
    };
    let label = move || match (s.playing.get(), next.get()) {
        (true, _) => tx.stop.to_string(),
        (_, Next::Walk) => tx.steps[0].to_string(),
        (_, Next::Melt) => tx.steps[1].to_string(),
        (_, Next::Leaders) => tx.steps[2].to_string(),
        (_, Next::Summit) => tx.steps[3].to_string(),
        (_, Next::Raise) => tx.raise.to_string(),
        (_, Next::RaiseFull) => tx.raise_full.to_string(),
        (_, Next::Published | Next::Restart) => tx.reform_reset.to_string(),
        (_, Next::Further(goal)) => lang.further(all[goal].name),
        (_, Next::Follow | Next::Nothing) => tx.take_way.to_string(),
    };
    let height = move |r: u16| (f64::from(r) - 1.0) / (floor.get() - 1.0) * 100.0;
    view! {
        <div class="walk">
            <div class="walk-head">
                <h2>{title}</h2>
                <p class="passed">{news}</p>
            </div>
            <div class="profile">
                <div class="ticks" aria-hidden="true">
                    {move || {
                        let f = floor.get();
                        [1.0, f / 4.0, f / 2.0, f * 0.75, f]
                            .map(|r| {
                                let top = (r - 1.0) / (f - 1.0) * 100.0;
                                view! { <span style=format!("top:{top:.2}%")>{format!("{r:.0}")}</span> }
                            })
                            .collect_view()
                    }}
                </div>
                <svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true">
                    <path class="mass" d=move || track.read().path(floor.get(), true)/>
                    <path class="line" d=move || track.read().path(floor.get(), false)/>
                </svg>
                <i class="at" style=move || format!("left:{:.2}%;--y:{:.2}%", track.read().at * 100.0, height(rank.get()))></i>
                <input
                    type="range"
                    min="0"
                    max="1000"
                    step="1"
                    aria-label=move || match s.mode.get() {
                        Mode::Weights | Mode::Story => tx.walk_position,
                        Mode::Reform => pillar(),
                        Mode::Goal => tx.way,
                    }
                    value="0"
                    prop:value=move || (track.read().at * 1000.0).round().to_string()
                    aria-valuetext=move || match s.mode.get() {
                        Mode::Goal => lang.way_done(s.done.get(), lab.name(), rank.get()),
                        _ => lang.summary(lab.name(), rank.get(), w.get()),
                    }
                    on:input=move |e| {
                        if let Ok(v) = event_target_value(&e).parse::<f64>() {
                            lab.slide(v / 1000.0);
                        }
                    }
                />
            </div>
            <div class="ends" aria-hidden="true">
                <span>{move || ends().0}</span>
                <span>{move || ends().1}</span>
            </div>
            <button
                type="button"
                class="next"
                disabled=move || next.get() == Next::Nothing
                on:click=move |_| lab.press()
            >
                {label}
            </button>
        </div>
    }
}

fn table(lab: Lab) -> impl IntoView {
    let Lab { s, lang, tx, all, track, .. } = lab;
    let heads = move || {
        let common = |i: usize| tx.heads[i].to_string();
        if lab.reforming() {
            vec![common(0), common(1), common(3), common(4)]
        } else {
            [common(0), common(1), common(2)].into_iter().chain(tx.poles.map(String::from)).collect()
        }
    };
    let rows = move || {
        let (rim, reform, k) = (s.rim.get(), s.reform.get(), s.pillar.get());
        let reforming = lab.reforming();
        let from = reform.published(k);
        track
            .read()
            .events
            .iter()
            .map(|c| {
                let cells: Vec<String> = if reforming {
                    let added = (100.0 - from) * c.t;
                    vec![format!("{:.2}", from + added), format!("+{added:.2}")]
                } else {
                    let event = if c.overtakes { tx.moves_ahead } else { tx.falls_behind };
                    let shares = lerp(OFFICIAL, rim, c.t).map(|v| format!("{:.1}%", v * 100.0));
                    [event.to_string()].into_iter().chain(shares).collect()
                };
                view! {
                    <tr>
                        <td>{c.rank}</td>
                        <th scope="row">{all[c.rival].name}</th>
                        {cells.into_iter().map(|v| view! { <td>{v}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view()
    };
    view! {
        <details class="table passes">
            <summary>
                {move || {
                    if lab.reforming() {
                        lang.table_reform(lab.name(), tx.pillars[s.pillar.get()])
                    } else {
                        lang.table_walk(lab.name())
                    }
                }}
            </summary>
            <div class="scroll">
                <table>
                    <thead>
                        <tr>{move || heads().into_iter().map(|h| view! { <th scope="col">{h}</th> }).collect_view()}</tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track() -> Track {
        let c = |t, rank| Crossing { t, rival: 0, overtakes: false, rank };
        Track { start: 52, events: vec![c(0.25, 51), c(0.5, 50)], at: 0.3 }
    }

    #[test]
    fn track_knows_what_happened_and_what_comes() {
        let t = track();
        assert_eq!(t.last().map(|c| c.rank), Some(51));
        assert_eq!(t.next().map(|c| c.rank), Some(50));
        assert!(Track { at: 0.1, ..t.clone() }.last().is_none());
        assert!(Track { at: 1.0, ..t }.next().is_none());
    }

    #[test]
    fn ticks_split_into_won_and_open() {
        let t = track();
        // A pillar from 40 to 100: events at 55 and 70.
        assert_eq!(ticks(&t.events, 40.0, 60.0, true), "M550.0 0V10");
        assert_eq!(ticks(&t.events, 40.0, 60.0, false), "M700.0 0V10");
        assert_eq!(ticks(&t.events, 40.0, 40.0, true), "");
    }

    #[test]
    fn profile_goes_down_the_page_for_worse_ranks() {
        let t = Track { start: 1, events: vec![], at: 0.0 };
        assert_eq!(t.path(80.0, false), "M0 0.00H1000");
        assert_eq!(Track { start: 80, ..t }.path(80.0, true), "M0 100.00H1000V110H0Z");
    }
}

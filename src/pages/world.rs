//! The first page: five halls and 196 dots that walk between them.
//!
//! Every dot carries its place in every hall as plain numbers in its style. The stylesheet turns them into
//! positions for any window, so nothing is computed while the dots move.

use super::{Foot, Head, Names, PILLARS, REPORT, SHORT, Sign, Top, ordinal};
use crate::guide::Guide;
use atlas_core::layout::swarm;
use atlas_core::{
    Country, REGIONS, countries, find, median_score, overall, past, rank_range, region_mean, region_members, region_of,
};
use leptos::prelude::*;
use std::fmt::Write;

/// Pillars of the third hall, the highest world average first.
pub const ROWS: [usize; 6] = [2, 3, 5, 0, 4, 1];
/// Room for a pile of dots inside a wall of the second hall and a row of the third, in points of the scale.
const WALL: [f64; 2] = [1.3, 2.6];
const ROW: [f64; 2] = [2.1, 3.3];
/// Radii of the dots in points of the scale: a wide window, a narrow one.
const SCORE_DOT: [f64; 2] = [0.68, 1.2];
const WALL_DOT: [f64; 2] = [0.5, 0.95];
const ROW_DOT: [f64; 2] = [0.42, 0.74];

/// Turns the halls while the page scrolls. It stands in the page itself, so it works before the program has arrived and
/// also when the program does not arrive at all. A hall opens when its text has rested on the stage for 15% of its height.
/// The keyboard opens the hall of the link it has reached, after the browser has done its own scrolling.
const TURN: &str = "(()=>{const m=document.querySelector('.museum'),s=m.querySelector('.stage'),h=[...m.querySelectorAll('.hall')],l=[...m.querySelectorAll('.halls a')];let now;const turn=()=>{const y=s.getBoundingClientRect().top-s.offsetHeight*.148,n=Math.max(0,h.filter(e=>e.getBoundingClientRect().top<=y).length-1);if(n===now)return;now=n;m.dataset.hall=n+1;l.forEach((a,i)=>i===n?a.setAttribute('aria-current','true'):a.removeAttribute('aria-current'))};addEventListener('scroll',turn,{passive:true});addEventListener('resize',turn);m.addEventListener('focusin',e=>{const t=e.target.closest('.hall');if(t&&t!==h[now])requestAnimationFrame(()=>requestAnimationFrame(()=>t.scrollIntoView()))});turn()})()";

fn mean(of: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = of.collect();
    v.iter().sum::<f64>() / v.len() as f64
}

/// Offsets inside each region, back in the order of the table.
fn walls(all: &[Country], size: usize) -> Vec<f64> {
    let mut out = vec![0.0; all.len()];
    for r in 0..REGIONS.len() {
        let of = region_members(r);
        let scores: Vec<f64> = of.iter().map(|&i| overall(&all[i])).collect();
        for (i, y) in of.into_iter().zip(swarm(&scores, WALL_DOT[size], WALL[size])) {
            out[i] = y;
        }
    }
    out
}

/// A place among 196 as a share of the way from the first to the last.
fn share(rank: u16) -> f64 {
    f64::from(rank - 1) / 195.0
}

/// Without a leading zero and zeros at the end: this number stands on the page two thousand times.
fn short(v: f64, digits: usize) -> String {
    let t = format!("{v:.digits$}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    let t = if t == "-0" || t.is_empty() { "0" } else { t };
    t.replacen("0.", ".", if t.starts_with("0.") || t.starts_with("-0.") { 1 } else { 0 })
}

struct Places {
    score: [Vec<f64>; 2],
    wall: [Vec<f64>; 2],
    row: [Vec<f64>; 2],
}

impl Places {
    fn new(all: &[Country]) -> Self {
        let scores: Vec<f64> = all.iter().map(overall).collect();
        let first: Vec<f64> = all.iter().map(|c| c.pillars[ROWS[0]]).collect();
        Self {
            score: SCORE_DOT.map(|r| swarm(&scores, r, f64::INFINITY)),
            wall: [0, 1].map(|s| walls(all, s)),
            row: [0, 1].map(|s| swarm(&first, ROW_DOT[s], ROW[s])),
        }
    }

    /// Half the height of the swarm of the first hall.
    fn half(&self, size: usize) -> f64 {
        self.score[size].iter().fold(0.0, |a: f64, b| a.max(b.abs()))
    }

    /// Everything a dot knows about its places, as shares of the plot.
    fn style(&self, i: usize, c: &Country) -> String {
        let at = |v: f64| short(v / 100.0, 4);
        let (lo, hi) = rank_range(i);
        let mut s = format!(
            "--a:{};--ao:{};--an:{};--r:{};--bo:{};--bn:{};--co:{};--cn:{};--k:{};--lo:{};--hi:{}",
            at(overall(c)),
            at(self.score[0][i]),
            at(self.score[1][i]),
            region_of(i),
            at(self.wall[0][i]),
            at(self.wall[1][i]),
            at(self.row[0][i]),
            at(self.row[1][i]),
            short(share(c.published_rank), 4),
            short(share(lo), 4),
            short(share(hi), 4),
        );
        if let Some(p) = past(i) {
            let _ = write!(s, ";--q:{}", short(share(p.rank), 4));
        }
        for (j, k) in ROWS.into_iter().enumerate() {
            let _ = write!(s, ";--p{j}:{}", at(c.pillars[k]));
        }
        s
    }
}

/// What the label of a chosen country says beside its name in the halls of the score, the year and the weights.
fn labels(i: usize, c: &Country) -> [String; 3] {
    let (lo, hi) = rank_range(i);
    let year = past(i).map_or("new in 2026".to_string(), |p| format!("{} → {}", p.rank, c.published_rank));
    [format!(", {}", ordinal(c.published_rank)), year, format!("{lo}–{hi}")]
}

/// Known names under the swarm, each on the first line where it does not touch another one.
fn landmarks(all: &[Country]) -> Vec<(usize, usize)> {
    // A letter takes about 0.8 points of the scale in a window of 1024 pixels.
    let mut taken: Vec<(f64, f64, usize)> = Vec::new();
    ["France", "China", "India", "Brazil", "Kenya", "Pakistan", "Nigeria", "Egypt", "Haiti"]
        .into_iter()
        .filter_map(|name| {
            let i = find(name)?;
            let (x, half) = (overall(&all[i]), (name.len() + 6) as f64 * 0.4);
            let line = (0..2).find(|l| !taken.iter().any(|(t, h, at)| at == l && (t - x).abs() < h + half + 1.0))?;
            taken.push((x, half, line));
            Some((i, line))
        })
        .collect()
}

/// The largest moves of the year that can carry a name without touching each other.
fn movers(all: &[Country]) -> Vec<(usize, bool)> {
    let mut by_size: Vec<(i32, usize)> =
        (0..all.len()).filter_map(|i| Some((i32::from(past(i)?.rank) - i32::from(all[i].published_rank), i))).collect();
    by_size.sort_by_key(|(d, i)| (-d.abs(), *i));
    let (letter, line) = (0.0135, 0.036);
    let mut out: Vec<(usize, bool)> = Vec::new();
    let mut boxes: Vec<[f64; 4]> = Vec::new();
    for (d, i) in by_size {
        let up = d > 0;
        let Some(p) = past(i) else { continue };
        let (x, y) = (share(p.rank), share(all[i].published_rank));
        let long = (all[i].name.len() + 10) as f64 * letter;
        let area = if up {
            [x, x + long, y - line / 2.0, y + line / 2.0]
        } else {
            [x - long, x, y - line / 2.0, y + line / 2.0]
        };
        let free = boxes.iter().all(|b| area[1] < b[0] || b[1] < area[0] || area[3] < b[2] || b[3] < area[2]);
        if free && area[1] < 1.02 && area[0] > -0.2 && out.iter().filter(|o| o.1 == up).count() < 4 {
            boxes.push(area);
            out.push((i, up));
        }
    }
    out
}

/// All dots of a row as one line made of round points.
fn row_path(all: &[Country], k: usize, size: usize) -> String {
    let v: Vec<f64> = all.iter().map(|c| c.pillars[k]).collect();
    let mut d = String::new();
    for (x, y) in v.iter().zip(swarm(&v, ROW_DOT[size], ROW[size])) {
        let _ = write!(d, "M{} {}h0", short(*x, 1), short(y, 2));
    }
    d
}

#[component]
pub fn World() -> impl IntoView {
    let all = countries();
    let at = Places::new(all);
    // The page opens with the leader. A visitor chooses another country, and the walls change with it.
    let me = 0;
    let moved =
        (0..all.len()).filter(|&i| past(i).is_some_and(|p| p.rank.abs_diff(all[i].published_rank) >= 10)).count();
    let by_weights = (0..all.len()).filter(|&i| past(i).is_some_and(|p| p.rank.abs_diff(p.reweighted) >= 10)).count();
    let widths = {
        let mut w: Vec<u16> = (0..all.len()).map(rank_range).map(|(lo, hi)| hi - lo).collect();
        w.sort_unstable();
        w[w.len() / 2]
    };
    let world = |k: usize| mean(all.iter().map(|c| c.pillars[k]));
    let last = REGIONS.len() - 1;
    let range_of = |name: &str| rank_range(find(name).unwrap_or(0));
    let ((fl, fh), (ul, uh)) = (range_of("France"), range_of("United Arab Emirates"));

    view! {
        <Head
            title="How ready is each government to use AI? AI Readiness Atlas"
            about="196 governments, one dot each. Who is ahead, how regions differ, what governments are good at, what changed in a year and how firm the ranks are."
        />
        <div class="museum" data-hall="1" data-region=region_of(me)>
            <div class="walk">
                <div class="frame"><Top here="/"/></div>
                <main id="main">
                    <div class="stage" aria-hidden="true" style=format!("--halfw:{};--halfn:{}", short(at.half(0) / 100.0, 4), short(at.half(1) / 100.0, 4))>
                        {scale(all, &at)} {region_walls()} {pillar_rows(all)} {two_years(all)} {ranges(all)}
                        <div class="dots">
                            {all
                                .iter()
                                .enumerate()
                                .map(|(i, c)| {
                                    let far = past(i).is_some_and(|p| p.rank.abs_diff(c.published_rank) >= 10);
                                    let class = format!(
                                        "dot g{}{}{}{}",
                                        region_of(i),
                                        if far { " far" } else { "" },
                                        if past(i).is_none() { " new" } else { "" },
                                        if i == me { " me" } else { "" },
                                    );
                                    let l = labels(i, c);
                                    view! {
                                        <b
                                            class=class
                                            data-i=i
                                            title=c.name
                                            style=at.style(i, c)
                                            data-rank=l[0].clone()
                                            data-year=l[1].clone()
                                            data-range=l[2].clone()
                                        ></b>
                                    }
                                })
                                .collect_view()}
                            <div class="tag" style=at.style(me, &all[me])>
                                <p>
                                    <strong>{all[me].name}</strong>
                                    {["in1", "in4", "in5"].into_iter().zip(labels(me, &all[me])).map(|(hall, t)| view! { <span class=hall>{t}</span> }).collect_view()}
                                </p>
                            </div>
                        </div>
                    </div>

                    <section class="hall" id="score">
                        <div class="told">
                            <div class="intro">
                                <div>
                                    <h1>"How ready is each government to use AI for the public?"</h1>
                                    <p class="lead">
                                        {format!(
                                            "{} governments, scored from 0 to 100. The {} leads with {:.1}. Half of them score {:.0} or less.",
                                            all.len(),
                                            all[0].name,
                                            overall(&all[0]),
                                            median_score(),
                                        )}
                                    </p>
                                </div>
                                <Guide museum=true/>
                            </div>
                            <div class="plaque">
                                <p><b>"Each dot is one government."</b> " Further right means a higher score. Governments of the same region stand out. " <a href="/data">"See it as a table"</a></p>
                                <small>
                                    <a href=REPORT>"Oxford Insights, 2026"</a>
                                    ", PDF pages 118–130. Ranks are published. Overall scores are our sum of the six published pillars."
                                </small>
                            </div>
                        </div>
                    </section>

                    <section class="hall" id="regions">
                        <div class="told">
                            <h2>{format!("{} averages {:.0}, the {} {:.0}", REGIONS[0], region_mean(0), REGIONS[last], region_mean(last))}</h2>
                            <p class="lead">"The same dots, sorted into nine regions. The tall mark is the average of a region."</p>
                            <div class="plaque">
                                <p>{spread(all)} " " <a href="/regions">"Enter a region"</a></p>
                                <small>"Regions: Framework and Methodology Report 2026, PDF page 70. North America is only two countries. The averages repeat the ones printed in the report."</small>
                            </div>
                        </div>
                    </section>

                    <section class="hall" id="pillars">
                        <div class="told">
                            <h2>"The world does best on governance and worst on AI infrastructure"</h2>
                            <p class="lead">"Six pillars make the score. Every row shows all governments again."</p>
                            <div class="plaque">
                                <p>
                                    <b>"The tall mark is the world average: "</b>
                                    {format!("{:.1} for governance, {:.1} for AI infrastructure. ", world(2), world(1))}
                                    {format!("{} governments score zero on policy capacity.", all.iter().filter(|c| c.pillars[0] == 0.0).count())}
                                </p>
                                <small>"Oxford Insights, 2026, PDF pages 118–130. Averages are simple means of 196 governments."</small>
                            </div>
                        </div>
                    </section>

                    <section class="hall" id="year">
                        <div class="told">
                            <h2>{format!("{moved} governments moved ten places or more in one year")}</h2>
                            <p class="lead">"From left to right: the rank in 2025. From top to bottom: the rank in 2026. On the line nothing changed."</p>
                            <div class="plaque">
                                <p><b>"Not all of it is progress."</b> {format!(" The authors changed the weights and added indicators. The new weights alone move {by_weights} governments that far.")}</p>
                                <small>"Oxford Insights, 2025 and 2026. 195 governments, Kosovo is new. The report asks to compare years with caution (PDF page 98)."</small>
                            </div>
                        </div>
                    </section>

                    <section class="hall" id="weights">
                        <div class="told">
                            <h2>{format!("With other weights, a typical rank could sit anywhere in a range of {widths} places")}</h2>
                            <p class="lead">"The weights are a choice of the authors. Each bar runs from the best to the worst rank a government gets under any other choice."</p>
                            <div class="plaque">
                                <p>
                                    <b>{format!("France barely moves: {} to {}.", ordinal(fl), ordinal(fh))}</b>
                                    {format!(" The United Arab Emirates runs from {} to {}. ", ordinal(ul), ordinal(uh))}
                                    <a href="/weights">"Try your own weights"</a>
                                </p>
                                <small>"Our calculation. We vary the weights between three groups of pillars and keep the published proportions inside each group."</small>
                            </div>
                        </div>
                    </section>
                </main>
            </div>
            <nav class="halls" aria-label="Halls">
                {[("score", "Score"), ("regions", "Regions"), ("pillars", "Pillars"), ("year", "Year"), ("weights", "Weights")]
                    .map(|(id, name)| view! { <a href=format!("#{id}")>{name}</a> })
                    .collect_view()}
            </nav>
            <Foot/>
            <Names/>
            <script inner_html=TURN></script>
        </div>
    }
}

/// The widest spread inside a region besides the smallest ones, in words.
fn spread(all: &[Country]) -> String {
    let widest = (0..REGIONS.len())
        .map(region_members)
        .max_by(|a, b| {
            let w = |m: &[usize]| overall(&all[m[0]]) - overall(&all[m[m.len() - 1]]);
            w(a).total_cmp(&w(b))
        })
        .unwrap_or_default();
    let (first, last) = (&all[widest[0]], &all[widest[widest.len() - 1]]);
    format!(
        "Averages hide a lot. {} runs from {} at {:.0} to {} at {:.0}.",
        REGIONS[region_of(widest[0])],
        first.name,
        overall(first),
        last.name,
        overall(last)
    )
}

/// First hall: the ruler and the names of known countries.
fn scale(all: &'static [Country], at: &Places) -> impl IntoView + use<> {
    let ends = [0, all.len() - 1].map(|i| (i, "over".to_string()));
    let known = landmarks(all).into_iter().map(|(i, line)| (i, format!("under l{line}")));
    view! {
        <div class="scene s1">
            <ol class="ruler">{[0, 20, 40, 60, 80, 100].map(|v| view! { <li style=format!("--at:{}", f64::from(v) / 100.0)>{v}</li> }).collect_view()}</ol>
            {ends
                .into_iter()
                .chain(known)
                .map(|(i, class)| {
                    let place = [overall(&all[i]), at.score[0][i], at.score[1][i]].map(|v| short(v / 100.0, 4));
                    view! { <p class=format!("mark {class}") data-mark=i hidden=i == 0 style=format!("--at:{};--mo:{};--mn:{}", place[0], place[1], place[2])>{format!("{}, {}", all[i].name, ordinal(all[i].published_rank))}</p> }
                })
                .collect_view()}
        </div>
    }
}

/// Second hall: nine painted walls.
fn region_walls() -> impl IntoView {
    view! {
        <div class="scene s2">
            {REGIONS
                .iter()
                .enumerate()
                .map(|(r, name)| {
                    view! {
                        <div class=format!("wall g{r}") style=format!("--r:{r};--at:{}", short(region_mean(r) / 100.0, 4))>
                            <p class="is-wide">{*name}</p>
                            <p class="is-narrow">{SHORT[r]}</p>
                            <i></i>
                            <strong>{format!("{:.0}", region_mean(r))}</strong>
                        </div>
                    }
                })
                .collect_view()}
            <ol class="ruler">{[0, 20, 40, 60, 80].map(|v| view! { <li style=format!("--at:{}", f64::from(v) / 100.0)>{v}</li> }).collect_view()}</ol>
        </div>
    }
}

/// Third hall: six rows. The dots themselves stand in the first one, the others are drawn.
fn pillar_rows(all: &[Country]) -> impl IntoView {
    view! {
        <div class="scene s3">
            {ROWS
                .into_iter()
                .enumerate()
                .map(|(j, k)| {
                    let m = mean(all.iter().map(|c| c.pillars[k]));
                    let drawn = (j > 0)
                        .then(|| {
                            [0, 1]
                                .map(|size| {
                                    let class = if size == 0 { "is-wide" } else { "is-narrow" };
                                    view! { <svg class=class viewBox="0 -4 100 8"><path d=row_path(all, k, size) stroke-width=ROW_DOT[size] * 2.0></path></svg> }
                                })
                                .collect_view()
                        });
                    view! {
                        <div class="row" style=format!("--j:{j};--at:{}", short(m / 100.0, 4))>
                            <p><Sign k/> <b>{PILLARS[k].0}</b> <span>{PILLARS[k].1}</span></p>
                            {drawn}
                            <i></i>
                            <strong>{format!("{m:.1}")}</strong>
                            <em class="pin" style=format!("--x:{}", short(all[0].pillars[k] / 100.0, 4))></em>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Fourth hall: rank against rank.
fn two_years(all: &[Country]) -> impl IntoView {
    let ticks = [1u16, 50, 100, 150, 196];
    view! {
        <div class="scene s4">
            <div class="square">
                <svg viewBox="0 0 100 100" preserveAspectRatio="none"><path d="M0 0H100V100Z"></path><line x1="0" y1="0" x2="100" y2="100"></line></svg>
                <strong class="up">"Moved up"</strong>
                <strong class="down">"Moved down"</strong>
                {ticks.map(|t| view! { <span class="tx" style=format!("--at:{}", short(share(t), 4))>{t}</span> <span class="ty" style=format!("--at:{}", short(share(t), 4))>{t}</span> }).collect_view()}
                <span class="nx">"Rank in 2025"</span>
                <span class="ny">"Rank in 2026"</span>
                {movers(all)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(n, (i, up))| {
                        let (p, c) = (past(i)?, &all[i]);
                        let class = format!("mark {}{}", if up { "right" } else { "left" }, if n > 2 { " is-wide" } else { "" });
                        Some(view! {
                            <p class=class data-mark=i style=format!("--x:{};--y:{}", short(share(p.rank), 4), short(share(c.published_rank), 4))>
                                {format!("{} {} → {}", c.name, p.rank, c.published_rank)}
                            </p>
                        })
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Fifth hall: a bar for every government, one drawing for each region.
fn ranges(all: &[Country]) -> impl IntoView {
    let path = |r: usize| {
        region_members(r).into_iter().fold(String::new(), |mut d, i| {
            let (lo, hi) = rank_range(i);
            let _ = write!(d, "M{} {}V{}", all[i].published_rank, lo - 1, hi);
            d
        })
    };
    let notes = [("France", true), ("Serbia", true), ("Namibia", true), ("United Arab Emirates", false)];
    view! {
        <div class="scene s5">
            <div class="bars">
                {[1u16, 50, 100, 150, 196].map(|t| view! { <span class="ty" style=format!("--at:{}", short(share(t), 4))>{ordinal(t)}</span> }).collect_view()}
                <svg viewBox="1 0 195 196" preserveAspectRatio="none">{(0..REGIONS.len()).map(|r| view! { <path class=format!("r{r}") d=path(r)></path> }).collect_view()}</svg>
                {notes
                    .into_iter()
                    .filter_map(|(name, over)| {
                        let i = find(name)?;
                        let (lo, hi) = rank_range(i);
                        let class = format!("mark {}{}", if over { "over" } else { "under" }, if name == "Serbia" || name == "Namibia" { " is-wide" } else { "" });
                        Some(view! {
                            <p class=class data-mark=i style=format!("--x:{};--y:{}", short(share(all[i].published_rank), 4), short(share(if over { lo } else { hi }), 4))>
                                {format!("{name} {lo}–{hi}")}
                            </p>
                        })
                    })
                    .collect_view()}
                <em class="mine"></em>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short_and_true() {
        for (v, want) in [
            (0.8275, ".8275"),
            (0.5, ".5"),
            (0.0, "0"),
            (1.0, "1"),
            (-0.04, "-.04"),
            (-0.00001, "0"),
            (12.0, "12"),
            (10.05, "10.05"),
        ] {
            assert_eq!(short(v, 4), want, "{v}");
        }
    }

    #[test]
    fn rows_go_from_the_best_pillar_to_the_worst() {
        let all = countries();
        let m = ROWS.map(|k| mean(all.iter().map(|c| c.pillars[k])));
        assert!(m.windows(2).all(|w| w[0] >= w[1]), "{m:?}");
        assert_eq!(
            (PILLARS[ROWS[0]].0, PILLARS[ROWS[5]].0),
            ("Governance", "AI infrastructure"),
            "the headline says so"
        );
    }

    #[test]
    fn names_under_the_swarm_do_not_touch() {
        let all = countries();
        let l = landmarks(all);
        assert!(l.len() >= 6, "enough names to find one's way: {}", l.len());
        for (n, (i, a)) in l.iter().enumerate() {
            for (j, b) in &l[..n] {
                let far = (overall(&all[*i]) - overall(&all[*j])).abs();
                assert!(a != b || far > 0.4 * (all[*i].name.len() + all[*j].name.len()) as f64);
            }
        }
    }

    #[test]
    fn largest_moves_carry_names() {
        let all = countries();
        let m: Vec<&str> = movers(all).into_iter().map(|(i, _)| all[i].name).collect();
        assert!(m.contains(&"Liechtenstein") && m.contains(&"Fiji") && m.len() == 8, "{m:?}");
    }
}

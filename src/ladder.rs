//! "What if one pillar were higher?" A scale and a ladder of countries. The chosen country climbs, the others stand still.

use crate::pages::{PILLARS, low, ordinal, the};
use atlas_core::{OFFICIAL, PILLAR_WEIGHTS, Reform, countries, overall, rank_of};
use leptos::prelude::*;

/// Rows of the ladder that are visible at once, and how many of them stand above the country.
const ROWS: usize = 10;
const ABOVE: usize = 4;

/// Everybody else from the highest score to the lowest.
fn others(who: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..countries().len()).filter(|&i| i != who).collect();
    v.sort_by(|&a, &b| overall(&countries()[b]).total_cmp(&overall(&countries()[a])));
    v
}

/// The rank after the raise. Without one it is the published rank.
fn rank(r: &Reform) -> u16 {
    let all = countries();
    if r.is_none() { all[r.id].published_rank } else { rank_of(all, &r.subject(), OFFICIAL) }
}

fn result(r: &Reform, k: usize) -> String {
    let (was, now) = (countries()[r.id].published_rank, rank(r));
    let from_to = format!("{} from {:.1} to {:.1}", PILLARS[k].0, r.published(k), r.pillars[k]);
    if now == was {
        format!("{from_to}: it stays {}.", ordinal(was))
    } else {
        format!("{from_to}: {} instead of {}.", ordinal(now), ordinal(was))
    }
}

/// Who is passed, in the order of the climb.
fn passed(r: &Reform) -> String {
    const MOST: usize = 9;
    let names: Vec<String> = r.passed(countries(), OFFICIAL).iter().map(|c| the(countries()[c.rival].name)).collect();
    match names.as_slice() {
        [] => "Nobody is passed.".to_string(),
        [one] => format!("It passes {one}."),
        n if n.len() <= MOST => format!("It passes {} and {}.", n[..n.len() - 1].join(", "), n[n.len() - 1]),
        n => format!("It passes {} and {} more, the last one is {}.", n[..5].join(", "), n.len() - 5, n[n.len() - 1]),
    }
}

/// `?r=2:60`: a link of the first version, pillar and score. Of several pillars the one that brings most points counts.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn from_link(who: usize, query: &str) -> Option<(usize, f64)> {
    let list = query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("r="))?;
    let own = countries()[who].pillars;
    list.split(',')
        .filter_map(|t| t.split_once(':'))
        .filter_map(|(k, v)| {
            Some((k.parse::<usize>().ok()?.checked_sub(1).filter(|k| *k < 6)?, v.parse::<f64>().ok()?))
        })
        .map(|(k, v)| (k, v.clamp(own[k], 100.0)))
        .max_by(|a, b| {
            let gain = |(k, v): &(usize, f64)| PILLAR_WEIGHTS[*k] * (v - own[*k]);
            gain(a).total_cmp(&gain(b))
        })
}

#[island(lazy)]
pub fn Ladder(who: usize, start: usize) -> impl IntoView {
    let all = countries();
    let pillar = RwSignal::new(start);
    let first = move |k: usize| (all[who].pillars[k] + 10.0).min(100.0);
    let to = RwSignal::new(first(start));
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if let Some((k, v)) = from_link(who, &window().location().search().unwrap_or_default()) {
            pillar.set(k);
            to.set(v);
        }
    });
    let reform = Memo::new(move |_| Reform::none(who).raise(pillar.get(), to.get()));
    let ahead = Memo::new(move |_| {
        let s = reform.get().score(OFFICIAL);
        all.iter().enumerate().filter(|(i, c)| *i != who && overall(c) > s + 1e-9).count()
    });
    // The country stands on the fifth row, higher only when nobody is left above it.
    let own_row = Memo::new(move |_| ahead.get().min(ABOVE));
    let list = others(who);
    let best = (0..6).map(|k| usize::from(rank(&Reform::none(who).raise(k, 100.0)))).min().unwrap_or(1);
    let start_ahead = usize::from(all[who].published_rank) - 1;
    let shown = best.saturating_sub(ABOVE + 2)..(start_ahead + ROWS).min(list.len());
    let rungs = shown
        .map(|n| {
            let c = &all[list[n]];
            let row = move || {
                let (a, own) = (ahead.get(), own_row.get());
                (n + own + usize::from(n >= a)) as i64 - a as i64
            };
            let passed_now = move || (ahead.get()..start_ahead).contains(&n);
            let out_of_sight = move || !(0..ROWS as i64).contains(&row());
            view! {
                <li
                    class:passed=passed_now
                    class:off=out_of_sight
                    style=move || format!("--row:{}", row())
                >
                    <span>{c.name}</span>
                    <b>{format!("{:.1}", overall(c))}</b>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="try">
            <label for="which">"Pillar"</label>
            <select
                id="which"
                on:change=move |e| {
                    if let Ok(k) = event_target_value(&e).parse::<usize>() {
                        pillar.set(k.min(5));
                        to.set(first(k.min(5)));
                    }
                }
            >
                {PILLARS.iter().enumerate().map(|(k, p)| view! { <option value=k selected=k == start prop:selected=move || pillar.get() == k>{p.0}</option> }).collect_view()}
            </select>
            <input
                type="range"
                aria-label=move || format!("Score of {}", low(PILLARS[pillar.get()].0))
                min=move || format!("{:.2}", all[who].pillars[pillar.get()])
                max="100"
                step="any"
                prop:value=move || format!("{:.2}", to.get())
                value=format!("{:.2}", first(start))
                on:input=move |e| {
                    if let Ok(v) = event_target_value(&e).parse::<f64>() {
                        to.set(v);
                    }
                }
            />
        </div>
        <p class="result" aria-live="polite">{move || result(&reform.get(), pillar.get())}</p>
        <p class="lead">{move || passed(&reform.get())}</p>
        <ol class="ladder" style=format!("--rows:{ROWS}") aria-hidden="true">
            {rungs}
            <li class="self" style=move || format!("--row:{}", own_row.get())>
                <span>{move || format!("{} {}", ordinal(rank(&reform.get())), all[who].name)}</span>
                <b>{move || format!("{:.1}", reform.get().score(OFFICIAL))}</b>
            </li>
        </ol>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    fn raised(name: &str, k: usize, to: f64) -> Reform {
        Reform::none(find(name).unwrap()).raise(k, to)
    }

    #[test]
    fn the_scenario_in_words() {
        let r = raised("Uzbekistan", 1, 49.77);
        assert_eq!(result(&r, 1), "AI infrastructure from 39.8 to 49.8: 45th instead of 52nd.");
        assert_eq!(passed(&r), "It passes Türkiye, Ukraine, Russia, Kazakhstan, Romania, Colombia and Uruguay.");
        let us = raised("United States", 5, 100.0);
        assert_eq!(result(&us, 5), "Resilience from 69.8 to 100.0: it stays 1st.");
        assert_eq!(passed(&us), "Nobody is passed.");
        assert!(passed(&raised("Eritrea", 4, 100.0)).contains(" more, the last one is "));
        assert_eq!(passed(&raised("France", 1, 81.0)), "It passes the United States.");
    }

    #[test]
    fn old_links_set_the_scale() {
        let uz = find("Uzbekistan").unwrap();
        assert_eq!(from_link(uz, "?r=2:60"), Some((1, 60.0)));
        assert_eq!(from_link(uz, "?r=1:93,2:60,6:50"), Some((1, 60.0)));
        assert_eq!(from_link(uz, "?r=2:1"), Some((1, 39.77)), "a score is never lowered");
        assert_eq!(from_link(uz, "?r=9:60,x:y,0:4"), None);
        assert_eq!(from_link(uz, "?c=1"), None);
    }

    #[test]
    fn the_ladder_leaves_out_only_the_country_itself() {
        let uz = find("Uzbekistan").unwrap();
        let v = others(uz);
        assert_eq!(v.len(), 195);
        assert!(!v.contains(&uz) && v.windows(2).all(|w| overall(&countries()[w[0]]) >= overall(&countries()[w[1]])));
    }
}

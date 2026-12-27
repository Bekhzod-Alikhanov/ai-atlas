//! One country against all others. Derived: the report prints only the scores and the overall rank.

use crate::{PILLAR_WEIGHTS, countries, region_members, region_of};

/// Rank by one pillar alone. Equal scores share a rank.
pub fn pillar_rank(who: usize, k: usize) -> u16 {
    let all = countries();
    1 + all.iter().filter(|c| c.pillars[k] > all[who].pillars[k]).count() as u16
}

/// Place inside its region, by the published ranks.
pub fn region_rank(who: usize) -> u16 {
    let place = region_members(region_of(who)).iter().position(|&i| i == who);
    place.unwrap_or(0) as u16 + 1
}

/// Points of the overall score that each pillar leaves out: its weight times what is missing to 100.
pub fn lost_points(who: usize) -> [f64; 6] {
    std::array::from_fn(|k| PILLAR_WEIGHTS[k] * (100.0 - countries()[who].pillars[k]))
}

/// Countries with the closest six pillars, ahead or behind: weighted root mean square, the closest first.
/// The measure is our choice, the same as in `suggest_goals`.
pub fn similar(who: usize, count: usize) -> Vec<usize> {
    let all = countries();
    let far = |i: usize| -> f64 {
        (0..6).map(|k| PILLAR_WEIGHTS[k] * (all[i].pillars[k] - all[who].pillars[k]).powi(2)).sum()
    };
    let mut near: Vec<(f64, usize)> = (0..all.len()).filter(|&i| i != who).map(|i| (far(i), i)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().take(count).map(|(_, i)| i).collect()
}

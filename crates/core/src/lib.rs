//! Data and exact geometry of the weight map. No rendering, no browser.

mod data;
mod goal;
pub mod layout;
mod profile;
mod reform;
mod region;
mod terrain;
mod year;

pub use data::{
    Country, EDITION, GROUPS, OFFICIAL, OFFICIAL_2025, PILLAR_WEIGHTS, countries, find, median_score, overall,
    pillar_weight, search, slug,
};
pub use goal::{Goal, MARGIN, Suggestion, Way, distance_left, suggest_goals};
pub use profile::{lost_points, pillar_rank, region_rank, similar};
pub use reform::Reform;
pub use region::{
    Chapter, REGIONS, chapter, find_region, region_mean, region_members, region_of, region_pillar, world_mean,
    world_pillar,
};
pub use terrain::{
    Area, Crossing, Face, Leader, Reach, Step, Subject, Terrain, ahead_area, leaders, path_crossings, rank_at, rank_of,
    rank_range, score,
};
pub use year::{Past, past};

/// Weights of the three pole groups: state, engine, resilience. They sum to 1.
pub type Weights = [f64; 3];

/// Bring any non-negative triple back onto the map.
pub fn normalise(w: Weights) -> Weights {
    let c = w.map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
    let s: f64 = c.iter().sum();
    if s <= 0.0 { OFFICIAL } else { c.map(|v| v / s) }
}

/// Change one group and keep the proportion of the other two.
pub fn set_weight(w: Weights, k: usize, value: f64) -> Weights {
    let v = value.clamp(0.0, 1.0);
    let (a, b) = ((k + 1) % 3, (k + 2) % 3);
    let rest = w[a] + w[b];
    let share = if rest > 1e-12 { w[a] / rest } else { 0.5 };
    let mut out = [0.0; 3];
    out[k] = v;
    out[a] = (1.0 - v) * share;
    out[b] = (1.0 - v) * (1.0 - share);
    out
}

pub fn lerp(a: Weights, b: Weights, t: f64) -> Weights {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Straight route from the published weights through `w` to the rim of the map.
/// Returns the point on the rim and how far along the route `w` lies.
/// `None` when `w` is the starting point and there is no direction.
pub fn route_through(w: Weights) -> Option<(Weights, f64)> {
    let d: [f64; 3] = std::array::from_fn(|i| w[i] - OFFICIAL[i]);
    if d.iter().all(|v| v.abs() < 1e-4) {
        return None;
    }
    let reach = (0..3).filter(|&i| d[i] < 0.0).map(|i| OFFICIAL[i] / -d[i]).fold(f64::INFINITY, f64::min);
    let rim = normalise(std::array::from_fn(|i| OFFICIAL[i] + d[i] * reach));
    Some((rim, (1.0 / reach).clamp(0.0, 1.0)))
}

/// Centre of gravity of a convex area, a safe place for its name.
pub fn centre_of(points: &[Weights]) -> Weights {
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    let p0 = points[0];
    for w in points[1..].windows(2) {
        let (a, b) = (w[0], w[1]);
        let s = ((a[1] - p0[1]) * (b[2] - p0[2]) - (a[2] - p0[2]) * (b[1] - p0[1])).abs();
        area += s;
        for k in 0..3 {
            sum[k] += s * (p0[k] + a[k] + b[k]) / 3.0;
        }
    }
    sum.map(|v| v / area)
}

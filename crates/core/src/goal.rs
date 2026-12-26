//! The way to a country that stands higher: where the gap comes from and what closes it.
//! Only the published formula is used, and the goal stands still.

use crate::data::{OFFICIAL, overall, pillar_weight};
use crate::terrain::score;
use crate::{Country, Reform, Weights, countries};

/// A plan ends this much above the goal, so the goal is passed and not only met.
pub const MARGIN: f64 = 0.01;

/// Goals are looked for up to these distances in points of the overall score.
const BANDS: [(f64, f64); 3] = [(0.0, 3.0), (3.0, 8.0), (8.0, 15.0)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The fewest pillar points: the heaviest weights first.
    Shortest,
    /// The same share of every gap.
    Even,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    pub me: usize,
    pub target: usize,
}

impl Goal {
    /// What each pillar adds to the distance, in points of the weighted score.
    /// Negative where the country is ahead of its goal. The sum is the whole distance.
    pub fn gaps(&self, w: Weights) -> [f64; 6] {
        let (a, b) = (&countries()[self.me].pillars, &countries()[self.target].pillars);
        std::array::from_fn(|k| (b[k] - a[k]) * pillar_weight(k, w))
    }

    /// Scores that pass the goal at these weights. Only pillars where the goal is ahead are raised,
    /// and only as far as the goal itself has come. `None` when the goal is not ahead.
    pub fn plan(&self, way: Way, w: Weights) -> Option<Reform> {
        let gaps = self.gaps(w);
        let distance: f64 = gaps.iter().sum();
        if distance <= 0.0 {
            return None;
        }
        let mut need = distance + MARGIN;
        let mut plan = Reform::none(self.me);
        let mut lagging: Vec<usize> = (0..6).filter(|&k| gaps[k] > 0.0).collect();
        lagging.sort_by(|&a, &b| {
            let by_weight = pillar_weight(b, w).total_cmp(&pillar_weight(a, w));
            by_weight.then(gaps[b].total_cmp(&gaps[a]))
        });
        let open: f64 = lagging.iter().map(|&k| gaps[k]).sum();
        let share = match way {
            Way::Shortest => 1.0,
            Way::Even => (need / open).min(1.0),
        };
        for &k in &lagging {
            let gain = (gaps[k] * share).min(need);
            plan.pillars[k] += gain / pillar_weight(k, w);
            need -= gain;
        }
        // A country that is ahead nowhere has to go a hair beyond the goal.
        for &k in &lagging {
            let gain = need.max(0.0).min((100.0 - plan.pillars[k]) * pillar_weight(k, w));
            plan.pillars[k] += gain / pillar_weight(k, w);
            need -= gain;
        }
        Some(plan)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Suggestion {
    pub country: usize,
    /// Points of the overall score between the two at the published weights.
    pub gap: f64,
    /// How different the six pillars are: weighted root mean square, 0 for twins.
    pub distance: f64,
}

/// The most similar country ahead at three distances: near, middle and far.
/// The measure of similarity and the distances are our choice, not a method of Oxford Insights.
pub fn suggest_goals(all: &[Country], me: usize) -> Vec<Suggestion> {
    let mine = overall(&all[me]);
    let ahead: Vec<Suggestion> = all
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let square: f64 =
                (0..6).map(|k| pillar_weight(k, OFFICIAL) * (c.pillars[k] - all[me].pillars[k]).powi(2)).sum();
            Suggestion { country: i, gap: overall(c) - mine, distance: square.sqrt() }
        })
        .filter(|s| s.country != me && s.gap > 0.0)
        .collect();
    BANDS
        .iter()
        .filter_map(|(from, to)| {
            ahead
                .iter()
                .filter(|s| s.gap > *from && s.gap <= *to)
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
                .copied()
        })
        .collect()
}

/// Points of the weighted score that still separate a country from its goal.
pub fn distance_left(now: &Reform, target: usize, w: Weights) -> f64 {
    score(&countries()[target].poles, w) - now.score(w)
}

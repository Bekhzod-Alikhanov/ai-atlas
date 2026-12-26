//! What changes when a country raises its pillars. Only the published formula is used:
//! new pillar score times its weight. All other countries stay where they are.

use crate::data::{GROUPS, poles_of};
use crate::terrain::{Crossing, rank_of, score};
use crate::{Country, Subject, Weights, countries};

/// A country with some pillars raised. A scenario, not a forecast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reform {
    pub id: usize,
    pub pillars: [f64; 6],
}

impl Reform {
    /// The published country.
    pub fn none(id: usize) -> Self {
        Self { id, pillars: countries()[id].pillars }
    }

    /// Score printed in the report.
    pub fn published(&self, k: usize) -> f64 {
        countries()[self.id].pillars[k]
    }

    /// Set one pillar, never below the published score and never above 100.
    pub fn raise(mut self, k: usize, to: f64) -> Self {
        // `max` ignores NaN, so a broken input leaves the published score.
        self.pillars[k] = to.max(self.published(k)).min(100.0);
        self
    }

    pub fn is_none(&self) -> bool {
        *self == Self::none(self.id)
    }

    pub fn subject(&self) -> Subject {
        Subject { id: self.id, poles: poles_of(&self.pillars) }
    }

    /// Weighted score at a mix of weights.
    pub fn score(&self, w: Weights) -> f64 {
        score(&poles_of(&self.pillars), w)
    }

    /// Points added to all pillars together, not weighted.
    pub fn points(&self) -> f64 {
        (0..6).map(|k| self.pillars[k] - self.published(k)).sum()
    }

    /// Part of the way from the published scores to this reform, 0 to 1.
    pub fn along(&self, t: f64) -> Self {
        if t >= 1.0 {
            return *self;
        }
        let from = Self::none(self.id).pillars;
        Self { id: self.id, pillars: std::array::from_fn(|k| from[k] + (self.pillars[k] - from[k]) * t.max(0.0)) }
    }

    /// Everyone who is passed on the straight way from the published scores to this reform.
    pub fn passed(&self, all: &[Country], w: Weights) -> Vec<Crossing> {
        Self::none(self.id).rising_to(self, all, w)
    }

    /// Everyone who is passed while pillar `k` rises from the published score to 100.
    /// `t` is the position between these two; the other pillars stay as they are now.
    pub fn track(&self, all: &[Country], k: usize, w: Weights) -> Vec<Crossing> {
        let mut start = *self;
        start.pillars[k] = self.published(k);
        start.rising_to(&start.raise(k, 100.0), all, w)
    }

    /// The score rises evenly between the two, so everyone passed lies at a share of the way.
    fn rising_to(&self, end: &Self, all: &[Country], w: Weights) -> Vec<Crossing> {
        let (from, to) = (self.score(w), end.score(w));
        if to <= from {
            return Vec::new();
        }
        let mut passed: Vec<(f64, usize)> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != self.id)
            .map(|(i, c)| (score(&c.poles, w), i))
            .filter(|(s, _)| *s > from && *s <= to)
            .collect();
        passed.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut rank = rank_of(all, &self.subject(), w);
        passed
            .into_iter()
            .map(|(s, rival)| {
                rank -= 1;
                Crossing { t: (s - from) / (to - from), rival, overtakes: false, rank }
            })
            .collect()
    }

    /// Which pole a pillar belongs to.
    pub fn pole(k: usize) -> usize {
        GROUPS.iter().position(|g| g.contains(&k)).unwrap_or(0)
    }
}

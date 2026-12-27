//! The edition of 2025, only as far as it can be compared: ranks, and what the new weights alone do to them.

use crate::countries;
use std::sync::OnceLock;

/// Pillar weights of 2026 on the scores of 2025 show the effect of the new weights alone.
use crate::PILLAR_WEIGHTS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Past {
    /// Rank printed in the report of 2025.
    pub rank: u16,
    /// Rank the scores of 2025 would get with the weights of 2026. Our count.
    pub reweighted: u16,
}

const CSV: &str = include_str!("../../../data/processed/gairi-2025.csv");

fn table() -> &'static [Option<Past>] {
    static DATA: OnceLock<Vec<Option<Past>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let rows: Vec<(&str, u16, f64)> = CSV
            .lines()
            .skip(1)
            .filter(|l| !l.is_empty())
            .map(|l| {
                let f: Vec<&str> = l.split(';').collect();
                let score = (0..6).map(|k| f[3 + k].parse::<f64>().expect("score") * PILLAR_WEIGHTS[k]).sum();
                // The country changed its name between the editions.
                (if f[1] == "Nauru" { "Naoero" } else { f[1] }, f[0].parse().expect("rank"), score)
            })
            .collect();
        countries()
            .iter()
            .map(|c| {
                let (_, rank, score) = rows.iter().find(|r| r.0 == c.name)?;
                let ahead = rows.iter().filter(|r| r.2 > score + 1e-9).count();
                Some(Past { rank: *rank, reweighted: ahead as u16 + 1 })
            })
            .collect()
    })
}

/// `None` for a country that was not in the edition of 2025.
pub fn past(country: usize) -> Option<Past> {
    table()[country]
}

use crate::Weights;
use std::sync::OnceLock;

pub const EDITION: u16 = 2026;

/// Published 2026 pillar weights: policy capacity, AI infrastructure, governance,
/// public sector adoption, development & diffusion, resilience.
/// Framework and Methodology Report 2026, Table 3, PDF p. 19.
pub const PILLAR_WEIGHTS: [f64; 6] = [0.10, 0.30, 0.10, 0.10, 0.25, 0.15];

/// Our grouping of the six pillars into three poles. It is not a grouping by Oxford Insights.
/// Inside a pole the published proportions are kept.
pub const GROUPS: [&[usize]; 3] = [&[0, 2, 3], &[1, 4], &[5]];

/// Published weights folded into the three poles.
pub const OFFICIAL: Weights = [0.30, 0.55, 0.15];
/// The 2025 split between the same poles. The proportions inside a pole were different in 2025.
pub const OFFICIAL_2025: Weights = [0.40, 0.50, 0.10];

#[derive(Debug, Clone, PartialEq)]
pub struct Country {
    /// Rank printed in the report.
    pub published_rank: u16,
    pub name: &'static str,
    pub source_name: &'static str,
    pub pillars: [f64; 6],
    /// Weighted mean of the pillars inside each pole, 0 to 100.
    pub poles: [f64; 3],
    pub pdf_page: u16,
}

const CSV: &str = include_str!("../../../data/processed/gairi-2026.csv");

pub fn countries() -> &'static [Country] {
    static DATA: OnceLock<Vec<Country>> = OnceLock::new();
    DATA.get_or_init(|| CSV.lines().skip(1).filter(|l| !l.is_empty()).map(parse).collect())
}

/// Weight of one pillar when the poles are weighed as `w`.
pub fn pillar_weight(k: usize, w: Weights) -> f64 {
    let g = GROUPS.iter().position(|g| g.contains(&k)).unwrap_or(0);
    w[g] * PILLAR_WEIGHTS[k] / GROUPS[g].iter().map(|&i| PILLAR_WEIGHTS[i]).sum::<f64>()
}

/// Weighted mean of the pillars inside each pole.
pub(crate) fn poles_of(pillars: &[f64; 6]) -> [f64; 3] {
    std::array::from_fn(|g| {
        let w: f64 = GROUPS[g].iter().map(|&k| PILLAR_WEIGHTS[k]).sum();
        GROUPS[g].iter().map(|&k| PILLAR_WEIGHTS[k] * pillars[k]).sum::<f64>() / w
    })
}

fn parse(line: &'static str) -> Country {
    let f: Vec<&'static str> = line.split(';').collect();
    assert_eq!(f.len(), 10, "bad row: {line}");
    let pillars: [f64; 6] = std::array::from_fn(|i| f[3 + i].parse().expect("pillar score"));
    let poles = poles_of(&pillars);
    Country {
        published_rank: f[0].parse().expect("rank"),
        name: f[1],
        source_name: f[2],
        pillars,
        poles,
        pdf_page: f[9].parse().expect("page"),
    }
}

pub fn find(name: &str) -> Option<usize> {
    countries().iter().position(|c| c.name == name)
}

/// Overall score at the published weights. Derived: the report prints no overall column.
pub fn overall(c: &Country) -> f64 {
    c.pillars.iter().zip(PILLAR_WEIGHTS).map(|(p, w)| p * w).sum()
}

//! The nine regions of the index. Framework and Methodology Report 2026, annex, PDF p. 70.

use crate::{countries, find, overall, slug};
use std::sync::OnceLock;

/// From the highest average score to the lowest.
pub const REGIONS: [&str; 9] = [
    "North America",
    "Western Europe",
    "Eastern Europe",
    "East Asia",
    "Middle East and North Africa",
    "South and Central Asia",
    "Latin America and the Caribbean",
    "Sub-Saharan Africa",
    "Pacific",
];

const CSV: &str = include_str!("../../../data/processed/regions.csv");

fn table() -> &'static [usize] {
    static DATA: OnceLock<Vec<usize>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut out = vec![usize::MAX; countries().len()];
        for line in CSV.lines().skip(1).filter(|l| !l.is_empty()) {
            let (name, region) = line.split_once(';').expect("name;region");
            let i = find(name).expect("a country of the table");
            out[i] = REGIONS.iter().position(|r| *r == region).expect("a known region");
        }
        assert!(out.iter().all(|r| *r < REGIONS.len()), "every country has a region");
        out
    })
}

/// Number of the region in `REGIONS`.
pub fn region_of(country: usize) -> usize {
    table()[country]
}

/// Countries of a region, the best rank first.
pub fn region_members(region: usize) -> Vec<usize> {
    (0..countries().len()).filter(|&i| region_of(i) == region).collect()
}

/// Simple mean of the overall scores.
pub fn region_mean(region: usize) -> f64 {
    let of = region_members(region);
    of.iter().map(|&i| overall(&countries()[i])).sum::<f64>() / of.len() as f64
}

/// Number of the region with this address.
pub fn find_region(address: &str) -> Option<usize> {
    REGIONS.iter().position(|r| slug(r) == address)
}

fn mean(of: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = of.fold((0u32, 0.0), |(n, sum), v| (n + 1, sum + v));
    sum / f64::from(n.max(1))
}

/// Simple mean of one pillar in a region.
pub fn region_pillar(region: usize, k: usize) -> f64 {
    mean(region_members(region).into_iter().map(|i| countries()[i].pillars[k]))
}

/// Simple mean of one pillar in the world.
pub fn world_pillar(k: usize) -> f64 {
    mean(countries().iter().map(|c| c.pillars[k]))
}

/// Simple mean of the overall scores in the world.
pub fn world_mean() -> f64 {
    mean(countries().iter().map(overall))
}

/// The chapter of a region in the report: the average printed on its first page, and its pages in the PDF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chapter {
    pub average: f64,
    pub first_page: u16,
    pub last_page: u16,
}

const CHAPTERS: &str = include_str!("../../../data/processed/region-chapters.csv");

pub fn chapter(region: usize) -> Chapter {
    let line = CHAPTERS.lines().skip(1).find(|l| l.split(';').next() == Some(REGIONS[region])).expect("a chapter");
    let f: Vec<&str> = line.split(';').collect();
    let page = |k: usize| f[k].parse().expect("page");
    Chapter { average: f[2].parse().expect("average"), first_page: page(3), last_page: page(4) }
}

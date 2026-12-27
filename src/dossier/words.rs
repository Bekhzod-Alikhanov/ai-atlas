//! Words of the dossier. Headlines that the page of the country has as well are taken from there.

use crate::i18n::{ordinal, percent};
use crate::pages::{list, the};

pub const TICKS: &str = "Every tick is a government, from 0 to 100 points. The large dot is this country, the diamond the average of its region, the tall line the average of the world.";
pub const VESSELS: &str =
    "Each vessel is a pillar. The wider the vessel, the more it weighs in the score. The pale part is what is missing.";
pub const YEAR: &str = "The line joins only what can be compared: the same scores under the old and the new weights. That middle step is our calculation. The scores of 2026 also contain new indicators, so the rest is not pure progress. The report asks to compare years with caution (PDF page 98).";
pub const RELIEF: &str = "Every point of the model is one mix of weights: the closer to a corner, the more that group counts. Height is the rank, one sheet for one place. The pin marks the published weights.";
pub const GROUPS: &str = "The three groups are ours. Policy and governance: policy capacity, governance and public sector adoption. Technology: AI infrastructure, development and diffusion. Inside a group the published proportions stay. All ranks except the first are our count.";
pub const NUMBERS: &str = "Rank with +10 is a scenario: this pillar alone gains ten points, but not more than 100, and all other governments stand still.";
pub const HEADS: [&str; 8] = ["Pillar", "Weight", "Score", "Region", "World", "Rank", "Points lost", "Rank with +10"];
pub const GAP_HEADS: [&str; 7] = ["Pillar", "Weight", "Now", "Goal", "Gap in the score", "Shortest", "Even"];
pub const SCENARIO: &str = "A scenario, not a forecast. The goal stands still, and points of the index say nothing about cost, time or difficulty.";
pub const COUNTED: &str = "Our count from the published pillar scores: overall score, averages, ranks of single pillars and under other weights, points lost, gaps and plans. With the published weights it repeats 192 of 196 printed ranks; the other four differ by one place.";
pub const LICENCE: &str = "The index reports are published under CC BY-SA 4.0. This dossier adapts them and is shared under the same licence. Oxford Insights has not endorsed it.";
pub const LIMITS: [&str; 3] = [
    "It is not a position of Oxford Insights and not a forecast. In every scenario other governments stand still; in reality they move too.",
    "A better rank is not the same as progress: weights and some indicators changed between 2025 and 2026.",
    "93.4% of the data points of 2026 are observed, the rest is estimated by the authors (Report 2026, PDF page 8).",
];

pub fn goal_title(goal: &str) -> String {
    format!("What it takes to pass {}", the(goal))
}

pub fn goal_ahead(goal: &str, rank: u16, points: f64, share: f64) -> String {
    let name = the(goal);
    let name = name[..1].to_uppercase() + &name[1..];
    format!(
        "{name} is {}, {points:.2} points ahead. It stands higher under {} of all possible weights.",
        ordinal(rank),
        percent(share)
    )
}

fn sum(points: f64, pillars: usize) -> String {
    format!("Add {points:.1} points in {pillars} pillar{}", if pillars == 1 { "" } else { "s" })
}

pub fn shortest(points: f64, pillars: usize, rank: u16) -> String {
    let order = if pillars > 1 { ", the heaviest weights first" } else { "" };
    format!("Shortest way. {}{order}. Arrives at {} place.", sum(points, pillars), ordinal(rank))
}

pub fn even(points: f64, pillars: usize, share: f64, rank: u16) -> String {
    format!("Even way. {}, {} of every gap. Arrives at {} place.", sum(points, pillars), percent(share), ordinal(rank))
}

/// Everybody, or the first and the last ones when there are many.
pub fn passed(names: &[&str]) -> String {
    const MOST: usize = 14;
    let names: Vec<String> = names.iter().map(|n| the(n)).collect();
    if names.len() <= MOST {
        return format!("Passed on the way: {}.", list(&names));
    }
    let (first, last) = (names[..8].join(", "), names[names.len() - 4..].join(", "));
    format!("Passed on the way: {first}, {} more, {last}.", names.len() - 12)
}

pub fn first_of_all(name: &str, worst: u16) -> String {
    let name = the(name);
    let name = name[..1].to_uppercase() + &name[1..];
    format!(
        "{name} is first with the published weights, so there is no goal to show. Under the worst mix of weights it would be {}.",
        ordinal(worst)
    )
}

pub fn scores_on(places: &[(&str, u16)]) -> String {
    let all: Vec<String> = places.iter().map(|(name, page)| format!("{name}, PDF page {page}")).collect();
    format!(
        "Oxford Insights, Government AI Readiness Index 2026. Ranks and scores: {}. Weights of the pillars: Framework and Methodology Report 2026, PDF page 19. Regions: the same, PDF page 70.",
        all.join("; ")
    )
}

pub fn date((year, month, day): (u16, u8, u8)) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    format!("{day} {} {year}", MONTHS[usize::from(month.clamp(1, 12)) - 1])
}

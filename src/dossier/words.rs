//! Words of the dossier. A new language is one more `Words` and one more arm in the sentences.

use crate::i18n::{Lang, ordinal, percent};

pub struct Words {
    pub kind: &'static str,
    pub edition: &'static str,
    pub overall: &'static str,
    pub reading: &'static str,
    pub weights_title: &'static str,
    /// Published weights, one pole alone three times, best and worst point of the map.
    pub weights: [&'static str; 6],
    pub groups: &'static str,
    pub pillars_title: &'static str,
    pub pillar_heads: [&'static str; 7],
    pub together: &'static str,
    pub ten: &'static str,
    pub gap_heads: [&'static str; 7],
    pub overall_row: &'static str,
    pub ways: [&'static str; 2],
    pub passed: &'static str,
    pub scenario_note: &'static str,
    pub own_scenario: &'static str,
    pub reports_title: &'static str,
    pub sources_title: &'static str,
    pub source_index: &'static str,
    pub source_method: &'static str,
    pub counted: &'static str,
    pub licence: &'static str,
    pub limits_title: &'static str,
    pub limits: [&'static str; 4],
}

pub fn words(lang: Lang) -> &'static Words {
    match lang {
        Lang::En => &EN,
    }
}

static EN: Words = Words {
    kind: "Country dossier",
    edition: "Government AI Readiness Index 2026",
    overall: "overall score, our count",
    reading: "Every point of this map is a way to weigh the index. Height is the rank the country gets there, one sheet for one place. The pin marks the published weights.",
    weights_title: "How much of the rank is the weights",
    weights: [
        "Published weights",
        "Only state",
        "Only engine",
        "Only resilience",
        "Best on the map",
        "Worst on the map",
    ],
    groups: "State: policy capacity, governance and public sector adoption. Engine: AI infrastructure, development and diffusion. The pillars are published, the three groups are ours. All ranks except the first are our count.",
    pillars_title: "Six pillars",
    pillar_heads: ["Pillar", "Weight", "Score", "World", "Rank", "Points lost", "Rank with +10"],
    together: "Together",
    ten: "Rank with +10 is a scenario: this pillar alone gains ten points, but not more than 100, and all other countries stand still. The tick on a bar is the world average.",
    gap_heads: ["Pillar", "Weight", "Country", "Goal", "Gap", "Shortest", "Even"],
    overall_row: "Overall score",
    ways: ["Shortest way", "Even way"],
    passed: "Passed on the way",
    scenario_note: "A scenario, not a forecast. The goal stands still.",
    own_scenario: "Your scenario",
    reports_title: "What the reports say",
    sources_title: "Sources",
    source_index: "Oxford Insights, Government AI Readiness Index 2026.",
    source_method: "Framework and Methodology Report 2026, weights of the pillars: p. 19.",
    counted: "Our count from the published pillar scores: overall score, world averages, ranks of single pillars and under other weights, points lost, gaps and plans. At the published weights it repeats 192 of 196 published ranks; the other four differ by one place.",
    licence: "The index reports are published under CC BY-SA 4.0. This dossier adapts them and is shared under the same licence. It is not endorsed by Oxford Insights.",
    limits_title: "What this is not",
    limits: [
        "It is an experiment with weights and a set of scenarios. It is not a forecast and not a position of Oxford Insights.",
        "In every scenario other countries stand still. In reality they move too.",
        "Points of the index say nothing about cost, time or difficulty.",
        "93.4% of the data is observed, the rest is estimated by the authors (Report 2026, p. 8), with no share for single countries.",
    ],
};

/// Sentences of the dossier.
impl Lang {
    pub fn of_all(self, n: usize) -> String {
        format!("of {n} countries")
    }

    pub fn dossier_title(self, name: &str) -> String {
        format!("{name}. Government AI readiness, country dossier 2026")
    }

    pub fn largest_loss(self, pillar: &str, lost: f64, all: f64) -> String {
        format!("Largest loss: {pillar}, {lost:.2} of the {all:.2} points between this score and 100.")
    }

    pub fn way_to(self, goal: &str) -> String {
        format!("Way to a goal: {goal}")
    }

    pub fn nobody_is_ahead(self, name: &str) -> String {
        format!("Nobody is ahead of {name}")
    }

    pub fn first_of_all(self, worst: u16) -> String {
        format!(
            "With the published weights it is first, so there is no goal to show. At its lowest point on the map of weights it is number {worst}."
        )
    }

    pub fn arrives(self, rank: u16) -> String {
        let (n, suffix) = ordinal(self, rank);
        format!("Arrives at {n}{suffix} place.")
    }

    pub fn picture_note(self, goal: &str) -> String {
        format!("The shortest way on the relief. New sheets are coral, the pale line is the level of {goal}.")
    }

    /// Everybody, or the first and the last ones when there are many.
    pub fn list(self, names: &[&str]) -> String {
        const MOST: usize = 14;
        if names.len() <= MOST {
            return format!("{}.", names.join(", "));
        }
        let (first, last) = (&names[..8], &names[names.len() - 4..]);
        format!("{}, {} more, {}.", first.join(", "), names.len() - 12, last.join(", "))
    }

    pub fn raised_from(self, pillar: &str, from: f64, to: f64) -> String {
        format!("{pillar} {from:.2} to {to:.2}")
    }

    pub fn scenario_result(self, from: f64, to: f64, before: u16, after: u16) -> String {
        let [a, b] = [before, after].map(|r| {
            let (n, suffix) = ordinal(self, r);
            n + suffix
        });
        format!("The overall score goes from {from:.2} to {to:.2}, the rank from {a} to {b}.")
    }

    pub fn reach_note(self, share: f64, places: u16) -> String {
        match places {
            0 => "No place is gained at any mix of weights.".to_string(),
            1 => format!("One place is gained on {} of the map of weights.", percent(share)),
            n => format!("Places are gained on {} of the map of weights, up to {n} at one point.", percent(share)),
        }
    }

    pub fn named(self, name: &str, pages: &str, many: bool) -> String {
        let page = if many { "pages" } else { "page" };
        format!("The text of the 2026 report names {name} on {page} {pages} of the PDF.")
    }

    pub fn not_named(self, name: &str) -> String {
        format!("The text of the 2026 report does not name {name}. Its numbers stand in the annex.")
    }

    pub fn scores_on(self, places: &[(&str, u16)]) -> String {
        let list: Vec<String> = places.iter().map(|(name, page)| format!("{name} p. {page}")).collect();
        format!("Scores and ranks: {}.", list.join(", "))
    }

    pub fn footer(self, name: &str, (year, month, day): (u16, u8, u8)) -> String {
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
        let month = MONTHS[usize::from(month.clamp(1, 12)) - 1];
        format!("Terraces. {name}, made on {day} {month} {year}")
    }
}

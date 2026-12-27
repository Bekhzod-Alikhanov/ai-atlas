//! A story is a text file: steps, facts with their pages, and rows of numbers for a few countries.
//! `tools/check_story.py` looks up every fact on the page it cites.

use atlas_core::{Country, OFFICIAL, Reform, Weights, find, overall, rank_at, rank_of};
use std::sync::OnceLock;

/// Points of AI infrastructure that the last step gives to everyone.
pub const TEN: f64 = 10.0;
/// The pillar that is raised there.
pub const RAISED: usize = 1;

/// A report and a page of its PDF file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub edition: &'static str,
    pub pages: Vec<u16>,
}

impl Source {
    pub fn title(&self) -> &'static str {
        match self.edition {
            "2026m" => "Methodology 2026",
            "2025" => "Report 2025",
            "2024" => "Report 2024",
            "2023" => "Report 2023",
            _ => "Report 2026",
        }
    }

    /// The official page of the edition. The files there open through a form, so the page of the PDF is named, not linked.
    pub fn url(&self) -> &'static str {
        match self.edition {
            "2026" | "2026m" => "https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2026/",
            "2025" => "https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2025/",
            _ => "https://oxfordinsights.com/ai-readiness/",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    pub text: &'static str,
    pub source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Rank printed in the report.
    Rank,
    /// Weighted score at the published weights.
    Overall,
    Pillar(usize),
    /// Rank when one pole has all the weight.
    At(Weights),
    /// Rank after the raise of the last step.
    Raised,
    /// Written in the story file.
    Text,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: Kind,
    pub label: &'static str,
    given: Vec<&'static str>,
    pub sources: Vec<Source>,
}

impl Row {
    pub fn cells(&self, all: &[Country], who: &[usize]) -> Vec<String> {
        let cell = |i: usize| match self.kind {
            Kind::Rank => all[i].published_rank.to_string(),
            Kind::Overall => format!("{:.2}", overall(&all[i])),
            Kind::Pillar(k) => format!("{:.2}", all[i].pillars[k]),
            Kind::At(w) => rank_at(all, i, w).to_string(),
            Kind::Raised => rank_of(all, &raised(i).subject(), OFFICIAL).to_string(),
            Kind::Text => String::new(),
        };
        match self.kind {
            Kind::Text => self.given.iter().map(ToString::to_string).collect(),
            _ => who.iter().map(|&i| cell(i)).collect(),
        }
    }
}

/// A country with the raise of the last step.
pub fn raised(who: usize) -> Reform {
    let r = Reform::none(who);
    r.raise(RAISED, r.pillars[RAISED] + TEN)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub title: &'static str,
    pub lead: &'static str,
    /// A caveat that belongs to the picture itself.
    pub note: Option<&'static str>,
    pub facts: Vec<Fact>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Story {
    pub countries: Vec<usize>,
    pub steps: Vec<Step>,
}

/// Three facts of the chapter about a region: its strong side, its weak side, something new.
pub fn region_facts(region: usize) -> &'static [Fact] {
    static FACTS: OnceLock<Vec<Fact>> = OnceLock::new();
    let all = FACTS.get_or_init(|| {
        include_str!("../data/story/regions.tsv")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| {
                let f: Vec<&'static str> = l.split('\t').collect();
                Fact { text: f[4], source: Source { edition: f[2], pages: vec![f[3].parse().expect("page")] } }
            })
            .collect()
    });
    &all[3 * region..3 * region + 3]
}

/// The name as a word of its own: Oman is not in Romania.
fn names(text: &str, name: &str) -> bool {
    let whole = |c: Option<char>| c.is_none_or(|c| !c.is_alphabetic());
    text.match_indices(name)
        .any(|(at, _)| whole(text[..at].chars().next_back()) && whole(text[at + name.len()..].chars().next()))
}

/// Facts that name a country, each once.
pub fn facts_about(name: &str) -> Vec<&'static Fact> {
    let mut out: Vec<&Fact> = Vec::new();
    let regions = (0..atlas_core::REGIONS.len()).flat_map(region_facts);
    for f in central_asia().steps.iter().flat_map(|s| &s.facts).chain(regions).filter(|f| names(f.text, name)) {
        if !out.iter().any(|o| o.text == f.text) {
            out.push(f);
        }
    }
    out
}

pub fn central_asia() -> &'static Story {
    static STORY: OnceLock<Story> = OnceLock::new();
    STORY.get_or_init(|| parse(include_str!("../data/story/central-asia.tsv")))
}

fn corner(name: &str) -> Option<usize> {
    ["state", "engine", "resilience"].iter().position(|n| *n == name)
}

fn weights(corner: Option<usize>) -> Weights {
    corner.map_or(OFFICIAL, |c| std::array::from_fn(|k| if k == c { 1.0 } else { 0.0 }))
}

/// `2026:78,79;2025:45`
fn sources(s: &'static str) -> Vec<Source> {
    s.split(';')
        .filter_map(|part| part.split_once(':'))
        .map(|(edition, pages)| Source { edition, pages: pages.split(',').map(|p| p.parse().expect("page")).collect() })
        .collect()
}

fn kind(s: &str) -> Kind {
    match s.split_once(':') {
        Some(("pillar", k)) => Kind::Pillar(k.parse().expect("pillar")),
        Some(("at", name)) => Kind::At(weights(corner(name))),
        _ => match s {
            "rank" => Kind::Rank,
            "overall" => Kind::Overall,
            "raised" => Kind::Raised,
            _ => Kind::Text,
        },
    }
}

fn parse(file: &'static str) -> Story {
    let mut story = Story { countries: Vec::new(), steps: Vec::new() };
    for line in file.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&'static str> = line.split('\t').collect();
        if f[0] == "countries" {
            story.countries = f[1].split('|').map(|n| find(n).expect("country of the story")).collect();
            continue;
        }
        if f[0] == "step" {
            story.steps.push(Step { title: "", lead: "", note: None, facts: Vec::new(), rows: Vec::new() });
            continue;
        }
        let step = story.steps.last_mut().expect("a step comes first");
        match f[0] {
            "title" => step.title = f[1],
            "lead" => step.lead = f[1],
            "note" => step.note = Some(f[1]),
            "fact" => {
                let source = Source { edition: f[1], pages: vec![f[2].parse().expect("page")] };
                step.facts.push(Fact { text: f[3], source });
            }
            "row" => step.rows.push(Row {
                kind: kind(f[1]),
                label: f[2],
                given: f[3].split('|').filter(|c| !c.is_empty()).collect(),
                sources: sources(f[4]),
            }),
            other => panic!("unknown record {other}"),
        }
    }
    story
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::{countries, find};

    const NAMES: [&str; 5] = ["Kazakhstan", "Uzbekistan", "Kyrgyzstan", "Tajikistan", "Turkmenistan"];

    fn cells(step: usize, row: usize) -> Vec<String> {
        let s = central_asia();
        s.steps[step].rows[row].cells(countries(), &s.countries)
    }

    #[test]
    fn facts_name_whole_countries() {
        assert!(names("Romania and Oman.", "Oman") && !names("Romania", "Oman") && !names("Nigeria", "Niger"));
        assert_eq!(facts_about("Ghana").len(), 1);
        assert!(facts_about("Kenya").is_empty());
        let uz = facts_about("Uzbekistan");
        assert!(uz.iter().filter(|f| f.text.contains("top 20")).count() == 1);
        assert_eq!(region_facts(8)[1].text, "Ten of the 13 countries have no recorded data centre of their own.");
    }

    #[test]
    fn story_is_complete() {
        let s = central_asia();
        assert_eq!(s.countries.iter().map(|&i| countries()[i].name).collect::<Vec<_>>(), NAMES);
        assert_eq!(s.steps.len(), 8);
        for step in &s.steps {
            assert!(!step.title.is_empty() && !step.lead.is_empty());
            assert!(!step.facts.is_empty() || step.note.is_some(), "{} has no source", step.title);
            assert!(!step.rows.is_empty());
            for row in &step.rows {
                assert_eq!(row.cells(countries(), &s.countries).len(), 5);
                // A number is either cited or marked as our own.
                assert!(!row.sources.is_empty() || row.label.contains("calculated"), "{}", row.label);
            }
        }
        assert_eq!(s.steps.iter().filter(|s| s.note.is_some()).count(), 1);
    }

    /// Expected numbers come from a separate calculation in Python.
    #[test]
    fn counted_rows_match_the_reference() {
        assert_eq!(cells(0, 0), ["48", "52", "107", "122", "171"]);
        assert_eq!(cells(0, 1), ["58.96", "57.03", "37.55", "33.07", "20.26"]);
        assert_eq!(cells(2, 0), ["92.00", "92.00", "30.00", "74.67", "8.67"]);
        assert_eq!(cells(2, 1), ["23", "15", "105", "101", "181"]);
        assert_eq!(cells(3, 1), ["52", "62", "112", "138", "145"]);
        assert_eq!(cells(6, 1), ["58", "80", "72", "131", "168"]);
        assert_eq!(cells(7, 1), ["42", "45", "98", "111", "155"]);
    }

    /// The numbers written into the sentences are the numbers of the table.
    #[test]
    fn sentences_say_what_the_rows_say() {
        let s = central_asia();
        let has = |i: usize, words: &[&str]| words.iter().all(|w| s.steps[i].lead.contains(w));
        assert!(has(1, &["rose ten places", "Kazakhstan one place", "Uzbekistan two"]));
        assert_eq!(cells(1, 0)[..2], ["58", "62"]);
        assert_eq!(cells(1, 1)[..2], ["59", "64"]);
        assert_eq!(cells(1, 2)[..2], ["48", "52"]);
        assert!(has(2, &["Uzbekistan would be 15th", "Kazakhstan 23rd", "Turkmenistan would fall to 181st"]));
        assert!(has(3, &["four of the five would stand lower", "Only Turkmenistan would rise, to 145th"]));
        let lower = cells(3, 1).iter().zip(cells(0, 0)).filter(|(a, b)| num(a) > num(b)).count();
        assert_eq!(lower, 4);
        assert!(has(7, &["Kazakhstan gains 6 places", "Turkmenistan 16"]));
        let gain: Vec<f64> = cells(7, 0).iter().zip(cells(7, 1)).map(|(a, b)| num(a) - num(&b)).collect();
        assert_eq!(gain, [6.0, 7.0, 9.0, 11.0, 16.0], "the lower, the more places");
    }

    fn num(s: &str) -> f64 {
        s.parse().unwrap()
    }

    /// World averages in the labels are the means of the table.
    #[test]
    fn world_averages_are_right() {
        for row in central_asia().steps.iter().flat_map(|s| &s.rows) {
            let Kind::Pillar(k) = row.kind else { continue };
            let said: f64 = row.label.split("world ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
            let all = countries();
            let mean = all.iter().map(|c| c.pillars[k]).sum::<f64>() / all.len() as f64;
            assert!((said - mean).abs() < 0.0501, "{}: {mean}", row.label);
        }
    }

    /// The 2025 table is not shipped to the browser, so the constants are checked here.
    #[test]
    fn last_year_is_right() {
        let csv = include_str!("../data/processed/gairi-2025.csv");
        let rows: Vec<Vec<&str>> = csv.lines().skip(1).map(|l| l.split(';').collect()).collect();
        let new = [0.10, 0.30, 0.10, 0.10, 0.25, 0.15];
        let score = |r: &Vec<&str>| (0..6).map(|k| r[3 + k].parse::<f64>().unwrap() * new[k]).sum::<f64>();
        for (i, name) in NAMES.iter().enumerate() {
            let me = rows.iter().find(|r| r[1] == *name).unwrap();
            assert_eq!(cells(1, 0)[i], me[0], "rank of {name} in 2025");
            let mine = score(me);
            let rank = 1 + rows.iter().filter(|r| r[1] != *name && score(r) > mine).count();
            assert_eq!(cells(1, 1)[i], rank.to_string(), "{name} under the weights of 2026");
        }
        assert!(find("Kosovo").is_some());
    }
}

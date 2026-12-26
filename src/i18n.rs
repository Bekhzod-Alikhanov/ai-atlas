//! All words of the interface. English is the default; a new language is one more `Text`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
}

impl Lang {
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
        }
    }
}

pub struct Text {
    pub title: &'static str,
    pub description: &'static str,
    /// The question of the whole page.
    pub tagline: &'static str,
    pub booting: &'static str,
    pub boot_failed: &'static str,
    /// What each mode asks.
    pub asks: [&'static str; 4],
    /// What each pole is made of, in two or three words.
    pub pole_short: [&'static str; 3],
    pub hint: &'static str,
    pub origin: &'static str,
    pub origin_link: &'static str,
    pub copy_link: &'static str,
    pub link_copied: &'static str,
    pub link_failed: &'static str,
    pub saver: &'static str,
    pub poles: [&'static str; 3],
    pub pole_parts: [&'static str; 3],
    pub at_published: &'static str,
    pub moved: &'static str,
    /// The next step of the story, in order.
    pub steps: [&'static str; 4],
    pub stop: &'static str,
    pub reset: &'static str,
    pub country: &'static str,
    pub weights: &'static str,
    pub score: &'static str,
    pub overall: &'static str,
    pub view: &'static str,
    pub views: [&'static str; 3],
    pub flat: &'static str,
    pub dossier: &'static str,
    pub dossier_wait: &'static str,
    pub dossier_failed: &'static str,
    pub route: &'static str,
    pub published: &'static str,
    pub leaders_note: &'static str,
    pub leaders_word: &'static str,
    /// Follows the name of the country that is first at the marker.
    pub first_here: &'static str,
    pub loading: &'static str,
    pub no_gpu: &'static str,
    pub mode: &'static str,
    pub modes: [&'static str; 4],
    pub pillars: [&'static str; 6],
    pub reform_idle: &'static str,
    pub reform_note: &'static str,
    pub reform_reset: &'static str,
    pub raise: &'static str,
    pub raise_full: &'static str,
    pub weight: &'static str,
    pub plan: &'static str,
    pub split_2025: &'static str,
    pub walk_position: &'static str,
    pub moves_ahead: &'static str,
    pub falls_behind: &'static str,
    pub tale: &'static str,
    pub tale_steps: &'static str,
    pub back: &'static str,
    pub forward: &'static str,
    pub again: &'static str,
    /// What the ranks on the stage mean: published weights, one pole alone, after the raise.
    pub shown_published: &'static str,
    pub shown_alone: [&'static str; 3],
    pub shown_raised: &'static str,
    pub arrangement: &'static str,
    pub source: &'static str,
    pub own_count: &'static str,
    pub goal: &'static str,
    /// Near, middle and far goal.
    pub reach: [&'static str; 3],
    pub goal_rule: &'static str,
    /// Start of the way to a goal.
    pub published_scores: &'static str,
    pub way: &'static str,
    pub ways: [&'static str; 2],
    pub take_way: &'static str,
    pub goal_note: &'static str,
    /// Heads of the table of gaps: pillar, weight, gap.
    pub gap_heads: [&'static str; 3],
    /// Heads of the table: rank after, country, event, needed score, points added.
    pub heads: [&'static str; 5],
}

pub fn text(lang: Lang) -> &'static Text {
    match lang {
        Lang::En => &EN,
    }
}

pub fn ordinal(lang: Lang, n: u16) -> (String, &'static str) {
    match lang {
        Lang::En => {
            let s = match (n % 10, n % 100) {
                (_, 11..=13) => "th",
                (1, _) => "st",
                (2, _) => "nd",
                (3, _) => "rd",
                _ => "th",
            };
            (n.to_string(), s)
        }
    }
}

static EN: Text = Text {
    title: "Terraces: how much of a rank is the country, and how much is the weights",
    description: "A relief of government AI readiness ranks. Every point on the map is a way to weigh the 2026 index. Height is the rank a country gets there.",
    tagline: "How much of a country's AI readiness rank is the country, and how much is the weights?",
    booting: "Loading the controls",
    boot_failed: "Part of the page did not load, so the controls do not work. Reload the page.",
    asks: [
        "What if the weights were different?",
        "What if a pillar rose?",
        "What does it take to pass a country?",
        "Central Asia in eight steps",
    ],
    pole_short: ["policy, rules, services", "computing, skills", "society, safety"],
    hint: "Drag to turn. Click the relief to try other weights.",
    origin: "Pillar scores and the rank at the flag are published. Every other rank is our count.",
    origin_link: "Oxford Insights, Government AI Readiness Index 2026, PDF pages 118\u{2013}130",
    copy_link: "Copy link",
    link_copied: "Link copied",
    link_failed: "Copy it from the address bar",
    saver: "Data saver is on, so the relief waits. Turn Flat map off to load it.",
    poles: ["State", "Engine", "Resilience"],
    pole_parts: [
        "Policy capacity, governance, public sector adoption",
        "AI infrastructure, development and diffusion",
        "A pillar of its own",
    ],
    at_published: "with the published weights",
    moved: "with these weights. The scores have not changed.",
    steps: ["Walk to the state corner", "Melt into France", "See who leads where", "Back to the summit"],
    stop: "Stop",
    reset: "Back to published weights",
    country: "Country",
    weights: "Weights",
    score: "score",
    overall: "Weighted score",
    view: "View",
    views: ["Relief", "From above", "Who leads"],
    flat: "Flat map",
    dossier: "Dossier, PDF",
    dossier_wait: "Writing the PDF",
    dossier_failed: "The PDF could not be made. Check the connection and try again.",
    route: "Rank along the walk",
    published: "Published weights",
    leaders_note: "Everyone else is behind somebody at every point. Percentages are shares of the map.",
    first_here: "is first at your marker.",
    leaders_word: "countries share first place",
    loading: "Raising the relief",
    no_gpu: "This browser cannot draw the relief, so you see the same map flat.",
    mode: "Question",
    modes: ["Weights", "Reforms", "Goal", "Story"],
    pillars: [
        "Policy capacity",
        "AI infrastructure",
        "Governance",
        "Public sector adoption",
        "Development & diffusion",
        "Resilience",
    ],
    reform_idle: "Raise a pillar, and new sheets grow on the relief.",
    reform_note: "A scenario, not a forecast. Only the published formula: score times weight. Other countries stand still. Each tick is one more country passed.",
    reform_reset: "Back to published scores",
    raise: "Raise it by 10 points",
    raise_full: "Raise it to 100",
    weight: "weight",
    plan: "Flat map of ranks for every mix of weights",
    split_2025: "2025 split",
    walk_position: "Position on the walk from the published weights to the rim of the map",
    moves_ahead: "moves ahead",
    falls_behind: "falls behind",
    tale: "Central Asia",
    tale_steps: "Steps of the story",
    back: "Back",
    forward: "Next",
    again: "From the beginning",
    shown_published: "Rank with the published weights",
    shown_alone: ["Rank if only state counted", "Rank if only engine counted", "Rank if only resilience counted"],
    shown_raised: "Rank with ten points more of AI infrastructure",
    arrangement: "Places on the stage are an arrangement, not a map. One sheet is one rank.",
    source: "Source, page of the PDF",
    own_count: "our count",
    goal: "Goal",
    reach: ["near", "middle", "far"],
    goal_rule: "The most similar profiles up to 3, 8 and 15 points ahead. The measure is ours.",
    published_scores: "Published scores",
    way: "Way to the goal",
    ways: ["Shortest", "Even"],
    take_way: "Take this way",
    goal_note: "A scenario, not a forecast: the goal stands still, and points say nothing about cost or time. Open Reforms to change the plan by hand.",
    gap_heads: ["Pillar", "Weight", "Gap in points"],
    heads: ["Rank after", "Country", "Event", "Score needed", "Points added"],
};

/// Sentences with names and numbers in them.
impl Lang {
    fn rank(self, n: u16) -> String {
        let (n, suffix) = ordinal(self, n);
        n + suffix
    }

    pub fn crossing(self, rival: &str, ahead: bool, name: &str, rank: u16) -> String {
        let tx = text(self);
        let event = if ahead { tx.moves_ahead } else { tx.falls_behind };
        format!("{rival} {event}. {name} is now {}.", self.rank(rank))
    }

    pub fn next_to_pass(self, rival: &str, at: f64) -> String {
        format!("Next to pass: {rival}, at {at:.1}.")
    }

    pub fn nobody_left(self) -> &'static str {
        "Nobody else can be passed with this pillar alone."
    }

    /// What a reform did: the place before, and where on the map it pays.
    pub fn reform_result(self, before: u16, moved: bool, share: f64, places: u16) -> String {
        let here = if moved { " with these weights" } else { "" };
        let part = part_of_map(share);
        let map = match places {
            0 => "No place gained anywhere on the map yet.".to_string(),
            1 => format!("One place higher on {part}."),
            n => format!("Higher on {part}, by up to {n} places."),
        };
        format!("Scenario. Was {}{here}. {map}", self.rank(before))
    }

    pub fn step_of(self, i: usize, n: usize) -> String {
        format!("{} of {n}", i + 1)
    }

    pub fn pages(self, report: &str, pages: &[u16]) -> String {
        let list = pages.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
        format!("{report}, {} {list}", if pages.len() == 1 { "p." } else { "pp." })
    }

    pub fn open_country(self, name: &str) -> String {
        format!("{name}: open the way to a goal")
    }

    pub fn with_rank(self, name: &str, rank: u16) -> String {
        format!("{name}, {}", self.rank(rank))
    }

    pub fn nobody_ahead(self, name: &str) -> String {
        format!(
            "Nobody is ahead of {name} with the published weights, so there is no goal here. Open Weights to see where it falls behind."
        )
    }

    pub fn goal_behind(self, goal: &str) -> String {
        format!("With these weights {goal} is not ahead.")
    }

    pub fn goal_ahead(self, goal: &str, rank: u16, points: f64, share: f64) -> String {
        format!("{goal} is {}, {points:.2} points ahead. It stands higher on {}.", self.rank(rank), part_of_map(share))
    }

    pub fn goal_progress(self, goal: &str, before: u16, left: f64, share: f64) -> String {
        let part = part_of_map(share);
        let state = if left > 0.0 {
            format!("{goal} is still {left:.2} points ahead and stands higher on {part}.")
        } else if share > 0.0 {
            format!("{goal} is passed. It still stands higher on {part}.")
        } else {
            format!("{goal} is passed on the whole map.")
        };
        format!("Scenario. Was {}. {state}", self.rank(before))
    }

    pub fn way_shortest(self, points: f64, pillars: usize) -> String {
        let order = if pillars > 1 { ", the heaviest weights first" } else { "" };
        format!("{}{order}.", self.plan_sum(points, pillars))
    }

    pub fn way_even(self, points: f64, pillars: usize, share: f64) -> String {
        format!("{}, {} of every gap.", self.plan_sum(points, pillars), percent(share))
    }

    /// Where the goal is still ahead once the plan is done.
    pub fn afterwards(self, share: f64) -> String {
        if share > 0.0 {
            format!("With other weights the goal still leads on {}.", part_of_map(share))
        } else {
            "The goal leads nowhere any more.".to_string()
        }
    }

    /// Spoken position on the way to the goal.
    pub fn way_done(self, part: f64, name: &str, rank: u16) -> String {
        format!("{} of the way. {name}: {}.", percent(part), self.rank(rank))
    }

    pub fn further(self, goal: &str) -> String {
        format!("Next goal: {goal}")
    }

    pub fn next_on_the_way(self, rival: &str) -> String {
        format!("Next to pass: {rival}.")
    }

    fn plan_sum(self, points: f64, pillars: usize) -> String {
        format!("Add {points:.1} points in {pillars} pillar{}", if pillars == 1 { "" } else { "s" })
    }

    /// Distance in one pillar, in points of the weighted score.
    pub fn gap(self, points: f64) -> String {
        match points {
            p if p >= 0.005 => format!("{p:.2} points behind"),
            p if p <= -0.005 => format!("{:.2} points ahead", -p),
            _ => "level".to_string(),
        }
    }

    pub fn goal_score(self, score: f64) -> String {
        format!("goal {score:.1}")
    }

    pub fn on_the_way(self, goal: &str) -> String {
        format!("Rank on the way to {goal}")
    }

    pub fn passes(self, goal: &str) -> String {
        format!("Passes {goal}")
    }

    pub fn table_gaps(self, name: &str, goal: &str) -> String {
        format!("Table: {name} and {goal} in numbers")
    }

    pub fn rank_as_rises(self, pillar: &str) -> String {
        format!("Rank as {} rises", lower_first(pillar))
    }

    pub fn summary(self, name: &str, rank: u16, w: [f64; 3]) -> String {
        let [s, e, r] = w.map(percent);
        format!("{name}: {}. State {s}, engine {e}, resilience {r}.", self.rank(rank))
    }

    pub fn table_walk(self, name: &str) -> String {
        format!("Table: everyone who passes {name} on this walk")
    }

    pub fn table_reform(self, name: &str, pillar: &str) -> String {
        format!("Table: everyone {name} passes as {} rises", lower_first(pillar))
    }

    pub fn whole(self, pole: &str) -> String {
        format!("100% {}", pole.to_lowercase())
    }

    pub fn from_published(self, score: f64) -> String {
        format!("{score:.1} published")
    }
}

/// Shares below one percent stay visible, and only the whole is called 100%.
pub fn percent(v: f64) -> String {
    match v * 100.0 {
        p if p > 0.0 && p < 0.5 => "<1%".to_string(),
        p if (99.5..100.0 - 1e-9).contains(&p) => ">99%".to_string(),
        p => format!("{p:.0}%"),
    }
}

fn part_of_map(share: f64) -> String {
    match share {
        s if s >= 1.0 - 1e-9 => "the whole map".to_string(),
        s if s >= 0.995 => "almost the whole map".to_string(),
        s => format!("{} of the map", percent(s)),
    }
}

/// Keeps abbreviations such as AI.
fn lower_first(s: &str) -> String {
    if s.starts_with("AI") {
        return s.to_string();
    }
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_lowercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_ordinals() {
        let got: Vec<_> = [1, 2, 3, 4, 11, 12, 13, 21, 52, 101, 111, 113].map(|n| Lang::En.rank(n)).to_vec();
        assert_eq!(
            got,
            ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "52nd", "101st", "111th", "113th"]
        );
    }

    #[test]
    fn percent_never_overstates() {
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(0.001), "<1%");
        assert_eq!(percent(0.997), ">99%");
        assert_eq!(percent(1.0), "100%");
        assert_eq!(percent(0.549), "55%");
    }

    #[test]
    fn story_labels() {
        let en = Lang::En;
        assert_eq!(en.step_of(2, 8), "3 of 8");
        assert_eq!(en.pages("Report 2026", &[80]), "Report 2026, p. 80");
        assert_eq!(en.pages("Report 2026", &[123, 124]), "Report 2026, pp. 123, 124");
        assert_eq!(en.open_country("Kazakhstan"), "Kazakhstan: open the way to a goal");
    }

    #[test]
    fn goal_sentences() {
        let en = Lang::En;
        assert_eq!(
            en.goal_ahead("Viet Nam", 44, 3.16, 0.78),
            "Viet Nam is 44th, 3.16 points ahead. It stands higher on 78% of the map."
        );
        assert_eq!(
            en.goal_progress("Viet Nam", 52, 1.204, 0.5),
            "Scenario. Was 52nd. Viet Nam is still 1.20 points ahead and stands higher on 50% of the map."
        );
        assert_eq!(
            en.goal_progress("Viet Nam", 52, -0.01, 0.31),
            "Scenario. Was 52nd. Viet Nam is passed. It still stands higher on 31% of the map."
        );
        assert_eq!(
            en.goal_progress("Haiti", 194, -0.01, 0.0),
            "Scenario. Was 194th. Haiti is passed on the whole map."
        );
        assert_eq!(en.way_shortest(10.898, 2), "Add 10.9 points in 2 pillars, the heaviest weights first.");
        assert_eq!(en.way_shortest(6.6, 1), "Add 6.6 points in 1 pillar.");
        assert_eq!(en.way_even(13.72, 4, 0.694), "Add 13.7 points in 4 pillars, 69% of every gap.");
        assert_eq!(en.afterwards(0.64), "With other weights the goal still leads on 64% of the map.");
        assert_eq!(en.afterwards(0.0), "The goal leads nowhere any more.");
        assert_eq!(en.further("Czechia"), "Next goal: Czechia");
        assert_eq!(en.way_done(0.3, "Uzbekistan", 50), "30% of the way. Uzbekistan: 50th.");
        assert_eq!(en.gap(2.673), "2.67 points behind");
        assert_eq!(en.gap(-1.205), "1.21 points ahead");
        assert_eq!(en.gap(0.0), "level");
    }

    #[test]
    fn reform_sentences() {
        assert_eq!(
            Lang::En.reform_result(52, false, 0.98, 9),
            "Scenario. Was 52nd. Higher on 98% of the map, by up to 9 places."
        );
        assert!(Lang::En.reform_result(52, false, 0.997, 64).contains("Higher on almost the whole map, by"));
        assert!(
            Lang::En.reform_result(52, true, 1.0, 64).contains("Was 52nd with these weights. Higher on the whole map")
        );
        assert_eq!(Lang::En.rank_as_rises("AI infrastructure"), "Rank as AI infrastructure rises");
        assert_eq!(Lang::En.rank_as_rises("Governance"), "Rank as governance rises");
    }
}

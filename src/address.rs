//! The address of a view: everything that is needed to open the same page again.
//! Unknown words are ignored, so an old or damaged link still opens the page.

use crate::client::{Mode, first_goal};
use crate::shared::View;
use terraces_core::{OFFICIAL, Reform, Way, Weights, countries, find, normalise, pillar_weight};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub mode: Mode,
    pub who: usize,
    pub weights: Weights,
    /// Pillars raised by hand.
    pub reform: Option<Reform>,
    pub goal: Option<usize>,
    pub way: Way,
    /// Step of the story, from 0.
    pub page: usize,
    pub view: View,
    pub flat: bool,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            mode: Mode::Weights,
            who: find("United States").unwrap_or(0),
            weights: OFFICIAL,
            reform: None,
            goal: None,
            way: Way::Shortest,
            page: 0,
            view: View::Relief,
            flat: false,
        }
    }
}

/// Lower case letters and dashes only.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        out.push(match c {
            'a'..='z' | '0'..='9' => c,
            'à'..='å' => 'a',
            'ç' => 'c',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ñ' => 'n',
            'ò'..='ö' => 'o',
            'ù'..='ü' => 'u',
            _ => '-',
        });
    }
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    out.trim_matches('-').to_string()
}

fn country(word: &str) -> Option<usize> {
    countries().iter().position(|c| slug(c.name) == word)
}

fn mode_word(m: Mode) -> &'static str {
    if m == Mode::Reform { "reforms" } else { m.name() }
}

/// Without zeros at the end.
fn number(v: f64, digits: usize) -> String {
    let t = format!("{v:.digits$}");
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
}

fn same(a: Weights, b: Weights) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 5e-4)
}

impl Place {
    pub fn to_query(self) -> String {
        let mut out: Vec<String> = Vec::new();
        let start = Self::default();
        if self.who != start.who && self.mode != Mode::Story {
            out.push(format!("c={}", slug(countries()[self.who].name)));
        }
        if self.mode != start.mode {
            out.push(format!("m={}", mode_word(self.mode)));
        }
        match self.mode {
            Mode::Story => {
                if self.page > 0 {
                    out.push(format!("s={}", self.page + 1));
                }
            }
            Mode::Reform => {
                let r = self.reform.unwrap_or(Reform::none(self.who));
                let raised: Vec<String> = (0..6)
                    .filter(|&k| r.pillars[k] > r.published(k))
                    .map(|k| format!("{}:{}", k + 1, number(r.pillars[k], 2)))
                    .collect();
                if !raised.is_empty() {
                    out.push(format!("r={}", raised.join(",")));
                }
            }
            Mode::Goal => {
                if let Some(g) = self.goal.filter(|_| self.goal != first_goal(self.who)) {
                    out.push(format!("g={}", slug(countries()[g].name)));
                }
                if self.way == Way::Even {
                    out.push("way=even".to_string());
                }
            }
            Mode::Weights => {}
        }
        if self.mode != Mode::Story && !same(self.weights, OFFICIAL) {
            let w = self.weights.map(|v| number(v * 100.0, 1));
            out.push(format!("w={}", w.join("-")));
        }
        if self.view != start.view {
            out.push(format!("v={}", self.view.name()));
        }
        if self.flat {
            out.push("flat".to_string());
        }
        if out.is_empty() { String::new() } else { format!("?{}", out.join("&")) }
    }

    pub fn from_query(query: &str) -> Self {
        let mut p = Self::default();
        let parts: Vec<(&str, &str)> = query
            .trim_start_matches('?')
            .split('&')
            .filter(|t| !t.is_empty())
            .map(|t| t.split_once('=').unwrap_or((t, "")))
            .collect();
        let get = |name: &str| parts.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
        p.who = get("c").and_then(country).unwrap_or(p.who);
        p.mode = get("m").and_then(|w| Mode::ALL.into_iter().find(|m| mode_word(*m) == w)).unwrap_or(p.mode);
        if get("story").is_some() {
            p.mode = Mode::Story;
        }
        p.flat = get("flat").is_some();
        let views = View::ALL.into_iter().filter(|v| *v != View::Leaders || p.mode == Mode::Weights);
        p.view = get("v").and_then(|w| views.into_iter().find(|v| v.name() == w)).unwrap_or(p.view);
        if let Some(w) = get("w").and_then(weights) {
            p.weights = w;
        }
        match p.mode {
            Mode::Story => {
                let steps = crate::story::central_asia().steps.len();
                let page = get("s").and_then(|s| s.parse::<usize>().ok()).filter(|s| (1..=steps).contains(s));
                p = Self { mode: p.mode, page: page.map_or(0, |s| s - 1), flat: p.flat, ..Self::default() };
            }
            Mode::Reform => {
                let mut r = Reform::none(p.who);
                for (k, v) in get("r").unwrap_or("").split(',').filter_map(|t| t.split_once(':')) {
                    if let (Ok(k @ 1..=6), Ok(v)) = (k.parse::<usize>(), v.parse::<f64>()) {
                        r = r.raise(k - 1, v);
                    }
                }
                p.reform = (!r.is_none()).then_some(r);
            }
            Mode::Goal => {
                p.goal = get("g").and_then(country).filter(|g| *g != p.who).or(first_goal(p.who));
                if get("way") == Some("even") {
                    p.way = Way::Even;
                }
            }
            Mode::Weights => {}
        }
        p
    }

    /// The pillar whose profile is drawn first: the one that brings the most points, or AI infrastructure.
    pub fn pillar(&self) -> usize {
        let Some(r) = self.reform else { return 1 };
        let gain = |k: &usize| pillar_weight(*k, OFFICIAL) * (r.pillars[*k] - r.published(*k));
        (0..6).max_by(|a, b| gain(a).total_cmp(&gain(b))).unwrap_or(1)
    }

    /// A step that the back button should return from. Moving a scale is not one.
    pub fn is_step_to(&self, next: &Self) -> bool {
        (self.mode, self.who, self.goal, self.page) != (next.mode, next.who, next.goal, next.page)
    }
}

/// `65-27.5-7.5`, in percent.
fn weights(text: &str) -> Option<Weights> {
    let v: Vec<f64> = text.split('-').filter_map(|t| t.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
    let w: Weights = v.try_into().ok()?;
    ((w.iter().sum::<f64>() - 100.0).abs() < 1.0).then(|| normalise(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraces_core::route_through;

    fn id(name: &str) -> usize {
        find(name).unwrap()
    }

    #[test]
    fn plain_page_has_a_plain_address() {
        assert_eq!(Place::default().to_query(), "");
        assert_eq!(Place::from_query(""), Place::default());
        assert_eq!(Place::from_query("?fbclid=1&c=atlantis&m=dance&w=a-b-c&s=99&r=9:1,x:y"), Place::default());
    }

    #[test]
    fn addresses_can_be_read_by_people() {
        let who = id("Uzbekistan");
        let mut p = Place { who, ..Place::default() };
        assert_eq!(p.to_query(), "?c=uzbekistan");
        p.weights = [0.65, 0.275, 0.075];
        assert_eq!(p.to_query(), "?c=uzbekistan&w=65-27.5-7.5");
        let reform = Reform::none(who).raise(1, 60.0).raise(5, 75.5);
        let p = Place { who, mode: Mode::Reform, reform: Some(reform), ..Place::default() };
        assert_eq!(p.to_query(), "?c=uzbekistan&m=reforms&r=2:60,6:75.5");
        let p = Place { who, mode: Mode::Goal, goal: Some(id("Czechia")), way: Way::Even, ..Place::default() };
        assert_eq!(p.to_query(), "?c=uzbekistan&m=goal&g=czechia&way=even");
        let p = Place { mode: Mode::Story, page: 3, ..Place::default() };
        assert_eq!(p.to_query(), "?m=story&s=4");
        assert_eq!(Place { view: View::Above, flat: true, ..Place::default() }.to_query(), "?v=above&flat");
    }

    #[test]
    fn old_link_to_the_story_works() {
        assert_eq!(Place::from_query("?story").mode, Mode::Story);
    }

    /// Any view survives the way into the address and back.
    #[test]
    fn round_trip() {
        let all = countries();
        let mut seed = 3u64;
        let mut random = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        };
        for _ in 0..4000 {
            let who = random(all.len());
            let mode = Mode::ALL[random(4)];
            let mut p = Place { who, mode, ..Place::default() };
            match mode {
                Mode::Weights => {
                    p.view = View::ALL[random(3)];
                    let s = random(1001) as f64 / 1000.0;
                    let e = (random(1001) as f64 / 1000.0).min(1.0 - s);
                    p.weights = [s, e, 1.0 - s - e];
                }
                Mode::Reform => {
                    let r = (0..random(4)).fold(Reform::none(who), |r, _| r.raise(random(6), random(201) as f64 / 2.0));
                    p.reform = (!r.is_none()).then_some(r);
                }
                Mode::Goal => {
                    p.goal = first_goal(who);
                    p.way = [Way::Shortest, Way::Even][random(2)];
                }
                Mode::Story => {
                    p = Place { mode, page: random(8), ..Place::default() };
                }
            }
            p.flat = random(3) == 0;
            let q = p.to_query();
            let back = Place::from_query(&q);
            assert_eq!(
                (back.mode, back.who, back.goal, back.way, back.page),
                (p.mode, p.who, p.goal, p.way, p.page),
                "{q}"
            );
            assert_eq!((back.view, back.flat), (p.view, p.flat), "{q}");
            assert!(back.weights.iter().zip(p.weights).all(|(a, b)| (a - b).abs() < 6e-4), "{q}: {:?}", back.weights);
            let pillars = |p: &Place| p.reform.unwrap_or(Reform::none(p.who)).pillars;
            assert!(pillars(&back).iter().zip(pillars(&p)).all(|(a, b)| (a - b).abs() < 6e-3), "{q}");
            assert_eq!(back.to_query(), q, "the address is stable");
        }
        assert!(route_through([0.65, 0.275, 0.075]).is_some());
    }

    #[test]
    fn every_country_has_its_own_word() {
        let mut words: Vec<String> = countries().iter().map(|c| slug(c.name)).collect();
        assert!(words.iter().all(|w| w.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')), "{words:?}");
        words.sort();
        words.dedup();
        assert_eq!(words.len(), 196);
        assert_eq!(slug("Côte d'Ivoire"), "cote-d-ivoire");
    }

    /// Moving a scale rewrites the address; another country or question is a step for the back button.
    #[test]
    fn back_button_steps() {
        let a = Place { who: id("Uzbekistan"), ..Place::default() };
        let b = Place { weights: [1.0, 0.0, 0.0], ..a };
        assert!(!a.is_step_to(&b));
        assert!(a.is_step_to(&Place { mode: Mode::Goal, goal: first_goal(a.who), ..a }));
        assert!(a.is_step_to(&Place::default()));
    }

    #[test]
    fn a_link_opens_the_profile_of_the_raised_pillar() {
        assert_eq!(Place::from_query("?c=uzbekistan&m=reforms&r=6:75.5").pillar(), 5);
        assert_eq!(Place::from_query("?c=uzbekistan&m=reforms&r=1:100,5:80").pillar(), 4, "the larger gain in points");
        assert_eq!(Place::from_query("?c=uzbekistan&m=reforms").pillar(), 1);
        assert_eq!(Place::default().pillar(), 1);
    }
}

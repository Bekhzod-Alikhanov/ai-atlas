//! One country on paper: relief, pillars, the way to a goal and the sources, as a PDF file made in the browser.

mod metrics;
mod pdf;
mod words;

use crate::i18n::{Lang, Text, ordinal, percent, text};
use crate::{plan, story};
use pdf::{Font, Meta, Paper, Style};
use relief::camera::{Camera, project};
use relief::glam::{Vec2, Vec3};
use relief::picture::{self, Kind};
use relief::{CORNERS, height, on_ground, props, to_ground};
use terraces_core::{
    Country, Goal, OFFICIAL, PILLAR_WEIGHTS, Reform, Subject, Terrain, Way, ahead_area, countries, distance_left,
    overall, rank_at, rank_of,
};
use words::{Words, words};

/// Pages of the 2026 report that name each country, made by `tools/mentions.py`.
const INDEX: &str = include_str!("../../data/processed/mentions-2026.tsv");

/// What the dossier is about.
#[derive(Debug, Clone, Copy)]
pub struct Order {
    pub who: usize,
    pub goal: Option<usize>,
    /// Scores that the reader has raised by hand.
    pub scenario: Option<Reform>,
    /// Year, month, day.
    pub date: (u16, u8, u8),
}

pub fn make(lang: Lang, o: &Order) -> Vec<u8> {
    let name = countries()[o.who].name;
    let meta = Meta { title: &lang.dossier_title(name), subject: words(lang).edition, lang: lang.tag(), date: o.date };
    compose(lang, o).finish(&meta)
}

pub fn file_name(who: usize) -> String {
    format!("terraces-{}-2026.pdf", crate::address::slug(countries()[who].name))
}

fn named_on(name: &str) -> Vec<u16> {
    INDEX
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .find(|(n, _)| *n == name)
        .map(|(_, pages)| pages.split(',').filter_map(|p| p.parse().ok()).collect())
        .unwrap_or_default()
}

/// With a sign; the minus is as wide as the plus.
fn signed(v: f64) -> String {
    if v.abs() < 0.005 {
        return "0.00".to_string();
    }
    format!("{v:+.2}").replace('-', "\u{2013}")
}

/// `4, 14–16, 18`
fn ranges(pages: &[u16]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < pages.len() {
        let mut j = i;
        while j + 1 < pages.len() && pages[j + 1] == pages[j] + 1 {
            j += 1;
        }
        // Two pages in a row read better as two numbers.
        if j - i >= 2 {
            out.push(format!("{}\u{2013}{}", pages[i], pages[j]));
        } else {
            out.extend(pages[i..=j].iter().map(u16::to_string));
        }
        i = j + 1;
    }
    out.join(", ")
}

const LEFT: f32 = 44.0;
const RIGHT: f32 = pdf::WIDTH - LEFT;
const BOTTOM: f32 = 794.0;
const INK: u32 = 0x12292e;
const SOFT: u32 = 0x566a67;
const RULE: u32 = 0xcad4d0;
const DARK: u32 = 0x12292e;
const CHALK: u32 = 0xf4f1de;
const PALE: u32 = 0xb4c7bf;
const CORAL: u32 = 0xff5a36;
const FRESH: u32 = 0xe9784f;
const BAR: u32 = 0x2c6d66;

fn regular(size: f32, ink: u32) -> Style {
    Style::new(Font::Regular, size, ink)
}

fn bold(size: f32, ink: u32) -> Style {
    Style::new(Font::Bold, size, ink)
}

/// The sheet and how far it is filled.
struct Flow {
    p: Paper,
    y: f32,
    lang: Lang,
    w: &'static Words,
    tx: &'static Text,
    all: &'static [Country],
}

fn compose(lang: Lang, o: &Order) -> Paper {
    let mut f = Flow { p: Paper::new(), y: 0.0, lang, w: words(lang), tx: text(lang), all: countries() };
    f.cover(o.who);
    f.weights(o.who);
    f.pillars(o.who);
    f.limits();
    f.p.add_page();
    f.y = 62.0;
    let goal = o.goal.map(|target| Goal { me: o.who, target }).filter(|g| g.plan(Way::Shortest, OFFICIAL).is_some());
    match goal {
        Some(g) => f.goal(g),
        None => {
            let worst = Terrain::single(f.all, o.who).range(0).1;
            f.title(&lang.nobody_is_ahead(f.all[o.who].name));
            f.para(regular(9.5, INK), &lang.first_of_all(worst));
            f.y += 16.0;
        }
    }
    if let Some(r) = o.scenario.filter(|r| !r.is_none() && r.id == o.who) {
        f.scenario(&r);
    }
    f.reports(o.who);
    f.sources(o.who, goal.map(|g| g.target));
    let (name, pages) = (f.all[o.who].name, f.p.pages());
    for i in 0..pages {
        f.p.open(i);
        f.p.text(LEFT, 814.0, regular(7.5, SOFT), &lang.footer(name, o.date));
        f.p.right(RIGHT, 814.0, regular(7.5, SOFT), &lang.step_of(i, pages));
    }
    f.p
}

impl Flow {
    /// Starts a new page when the next block does not fit.
    fn room(&mut self, need: f32) {
        if self.y + need > BOTTOM {
            self.p.add_page();
            self.y = 62.0;
        }
    }

    fn title(&mut self, text: &str) {
        let s = bold(14.0, INK);
        let n = pdf::lines(text, RIGHT - LEFT, s).len() as f32;
        self.room(n * 19.0 + 40.0);
        self.y = self.p.para(LEFT, self.y, RIGHT - LEFT, s, text) + 1.0;
    }

    fn para(&mut self, s: Style, text: &str) {
        let n = pdf::lines(text, RIGHT - LEFT, s).len() as f32;
        self.room(n * s.size * 1.36);
        self.y = self.p.para(LEFT, self.y, RIGHT - LEFT, s, text);
    }

    fn rule(&mut self, y: f32) {
        self.p.line(&[(LEFT, y), (RIGHT, y)], 0.5, RULE);
    }

    fn cover(&mut self, who: usize) {
        let c = &self.all[who];
        let (w, p) = (self.w, &mut self.p);
        p.rect(0.0, 0.0, pdf::WIDTH, 338.0, DARK);
        let x = p.text(LEFT, 38.0, bold(11.0, CHALK), "Terraces");
        p.text(x + 10.0, 38.0, regular(9.5, PALE), w.kind);
        p.right(RIGHT, 38.0, regular(9.5, PALE), w.edition);
        let size = (30.0 * (RIGHT - LEFT) / pdf::width(c.name, Font::Bold, 30.0)).min(30.0);
        p.text(LEFT, 84.0, bold(size, CHALK), c.name);
        let (rank, suffix) = ordinal(self.lang, c.published_rank);
        let x = p.text(LEFT - 3.0, 164.0, bold(76.0, CHALK), &rank);
        p.text(x + 3.0, 126.0, bold(19.0, CHALK), suffix);
        p.text(LEFT, 184.0, regular(10.5, PALE), &self.lang.of_all(self.all.len()));
        p.text(LEFT, 218.0, bold(20.0, CHALK), &format!("{:.2}", overall(c)));
        p.text(LEFT, 232.0, regular(9.0, PALE), w.overall);
        p.para(LEFT, 256.0, 158.0, regular(8.4, PALE), w.reading);
        self.relief([206.0, 86.0, 370.0, 244.0], Subject::from(who), Subject::from(who), None, None);
        self.y = 368.0;
    }

    fn weights(&mut self, who: usize) {
        let all = self.all;
        let alone = |k: usize| rank_at(all, who, std::array::from_fn(|i| if i == k { 1.0 } else { 0.0 }));
        let (best, worst) = Terrain::single(all, who).range(0);
        let corners = [0, 1, 2].map(alone);
        // Countries with equal scores share a rank, so a corner can be better than every terrace around it.
        let best = corners.into_iter().fold(best, u16::min);
        let cells = [all[who].published_rank, corners[0], corners[1], corners[2], best, worst];
        self.title(self.w.weights_title);
        let step = (RIGHT - LEFT) / 6.0;
        for (i, (label, rank)) in self.w.weights.iter().zip(cells).enumerate() {
            let x = LEFT + step * i as f32;
            self.p.text(x, self.y + 2.0, regular(8.0, SOFT), label);
            self.p.text(x, self.y + 24.0, bold(21.0, INK), &rank.to_string());
        }
        self.y += 42.0;
        self.para(regular(8.0, SOFT), self.w.groups);
        self.y += 18.0;
    }

    fn pillars(&mut self, who: usize) {
        let (all, w) = (self.all, self.w);
        let c = &all[who];
        self.title(w.pillars_title);
        // Right ends of the numbers; the bar stands between score and world average.
        const AT: [f32; 6] = [196.0, 236.0, 398.0, 432.0, 488.0, RIGHT];
        const BARS: (f32, f32) = (248.0, 360.0);
        let head = regular(8.0, SOFT);
        self.p.text(LEFT, self.y + 2.0, head, w.pillar_heads[0]);
        for (x, h) in AT.iter().zip(&w.pillar_heads[1..]) {
            self.p.right(*x, self.y + 2.0, head, h);
        }
        self.y += 8.0;
        let mut losses = [0.0; 6];
        for k in 0..6 {
            let v = c.pillars[k];
            losses[k] = PILLAR_WEIGHTS[k] * (100.0 - v);
            let world = all.iter().map(|c| c.pillars[k]).sum::<f64>() / all.len() as f64;
            let place = 1 + all.iter().filter(|c| c.pillars[k] > v).count();
            let plus = rank_of(all, &Reform::none(who).raise(k, v + 10.0).subject(), OFFICIAL);
            self.rule(self.y);
            let y = self.y + 14.0;
            self.p.text(LEFT, y, regular(9.5, INK), self.tx.pillars[k]);
            let cells = [
                percent(PILLAR_WEIGHTS[k]),
                format!("{v:.2}"),
                format!("{world:.1}"),
                place.to_string(),
                format!("{:.2}", losses[k]),
                plus.to_string(),
            ];
            for (i, (x, t)) in AT.iter().zip(cells).enumerate() {
                let s = if i == 1 { bold(9.5, INK) } else { regular(9.5, INK) };
                self.p.right(*x, y, s, &t);
            }
            let long = BARS.1 - BARS.0;
            self.p.rect(BARS.0, y - 5.5, long, 4.0, RULE);
            self.p.rect(BARS.0, y - 5.5, long * v as f32 / 100.0, 4.0, BAR);
            self.p.rect(BARS.0 + long * world as f32 / 100.0 - 0.5, y - 8.0, 1.0, 9.0, INK);
            self.y += 20.5;
        }
        self.rule(self.y);
        let y = self.y + 14.0;
        let lost: f64 = losses.iter().sum();
        self.p.text(LEFT, y, bold(9.5, INK), w.together);
        self.p.right(AT[1], y, bold(9.5, INK), &format!("{:.2}", overall(c)));
        self.p.right(AT[4], y, bold(9.5, INK), &format!("{lost:.2}"));
        self.y += 34.0;
        let worst = (0..6).max_by(|&a, &b| losses[a].total_cmp(&losses[b])).unwrap_or(0);
        self.para(regular(9.5, INK), &self.lang.largest_loss(self.tx.pillars[worst], losses[worst], lost));
        self.y += 3.0;
        self.para(regular(8.0, SOFT), w.ten);
    }

    fn goal(&mut self, g: Goal) {
        let (all, w, lang) = (self.all, self.w, self.lang);
        let (me, to) = (&all[g.me], &all[g.target]);
        let none = Reform::none(g.me);
        let [short, even] = [Way::Shortest, Way::Even].map(|way| g.plan(way, OFFICIAL).unwrap_or(none));
        self.title(&lang.way_to(to.name));
        let share = ahead_area(&Subject::from(g.target), &none.subject()).share;
        let left = distance_left(&none, g.target, OFFICIAL);
        self.para(regular(9.5, INK), &lang.goal_ahead(to.name, to.published_rank, left, share));
        self.y += 8.0;

        const AT: [f32; 6] = [196.0, 246.0, 292.0, 444.0, 498.0, RIGHT];
        const ZERO: f32 = 352.0;
        let head = regular(8.0, SOFT);
        self.p.text(LEFT, self.y + 2.0, head, w.gap_heads[0]);
        for (x, h) in AT.iter().zip(&w.gap_heads[1..]) {
            self.p.right(*x, self.y + 2.0, head, h);
        }
        self.y += 8.0;
        let gaps = g.gaps(OFFICIAL);
        let widest = gaps.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
        let top = self.y;
        for (k, gap) in gaps.into_iter().enumerate() {
            self.rule(self.y);
            let y = self.y + 13.5;
            self.p.text(LEFT, y, regular(9.5, INK), self.tx.pillars[k]);
            let raised = |r: &Reform| (format!("{:.2}", r.pillars[k]), r.pillars[k] > me.pillars[k] + 5e-3);
            let (s, s_up) = raised(&short);
            let (e, e_up) = raised(&even);
            let cells = [
                (percent(PILLAR_WEIGHTS[k]), false),
                (format!("{:.2}", me.pillars[k]), false),
                (format!("{:.2}", to.pillars[k]), false),
                (signed(gap), false),
                (s, s_up),
                (e, e_up),
            ];
            for (x, (t, up)) in AT.iter().zip(cells) {
                self.p.right(*x, y, if up { bold(9.5, INK) } else { regular(9.5, INK) }, &t);
            }
            let long = 46.0 * (gap.abs() / widest) as f32;
            let x = if gap > 0.0 { ZERO } else { ZERO - long };
            self.p.rect(x, y - 6.5, long, 6.0, if gap > 0.0 { FRESH } else { BAR });
            self.y += 20.0;
        }
        self.p.line(&[(ZERO, top + 3.0), (ZERO, self.y - 3.0)], 0.6, SOFT);
        self.rule(self.y);
        let y = self.y + 13.5;
        self.p.text(LEFT, y, bold(9.5, INK), w.overall_row);
        let total: f64 = gaps.iter().sum();
        let sums = [overall(me), overall(to), total, short.score(OFFICIAL), even.score(OFFICIAL)];
        for (i, (x, v)) in AT[1..].iter().zip(sums).enumerate() {
            let t = if i == 2 { signed(v) } else { format!("{v:.2}") };
            self.p.right(*x, y, bold(9.5, INK), &t);
        }
        self.y += 30.0;

        // The plan on the relief, and beside it in words.
        let (x, wide) = (324.0, RIGHT - 324.0);
        let from = self.y;
        self.p.rect(LEFT, from, 262.0, 166.0, DARK);
        let gain = |k: usize| (short.pillars[k] - me.pillars[k]) * PILLAR_WEIGHTS[k];
        let corner = (0..6).max_by(|&a, &b| gain(a).total_cmp(&gain(b))).map(Reform::pole);
        let place = [LEFT + 4.0, from + 2.0, 254.0, 162.0];
        self.relief(place, none.subject(), short.subject(), Some(Subject::from(g.target)), corner);
        let mut y = from + 9.0;
        let raised = |r: &Reform| (0..6).filter(|&k| r.pillars[k] > me.pillars[k] + 5e-4).count();
        let after = |r: &Reform| lang.afterwards(ahead_area(&Subject::from(g.target), &r.subject()).share);
        let arrives = |r: &Reform| lang.arrives(rank_of(all, &r.subject(), OFFICIAL));
        let most = (0..6).max_by(|&a, &b| gaps[a].total_cmp(&gaps[b])).unwrap_or(0);
        let part = ((even.pillars[most] - me.pillars[most]) * PILLAR_WEIGHTS[most] / gaps[most]).min(1.0);
        let texts = [
            format!("{} {} {}", lang.way_shortest(short.points(), raised(&short)), arrives(&short), after(&short)),
            format!("{} {} {}", lang.way_even(even.points(), raised(&even), part), arrives(&even), after(&even)),
        ];
        for (title, t) in w.ways.iter().zip(texts) {
            self.p.text(x, y, bold(9.5, INK), title);
            y = self.p.para(x, y + 13.0, wide, regular(9.0, INK), &t) + 5.0;
        }
        let names: Vec<&str> = short.passed(all, OFFICIAL).iter().map(|c| all[c.rival].name).collect();
        self.p.text(x, y, bold(9.5, INK), w.passed);
        y = self.p.para(x, y + 13.0, wide, regular(9.0, INK), &lang.list(&names));
        let note = self.p.para(
            LEFT,
            from + 178.0,
            262.0,
            regular(8.0, SOFT),
            &format!("{} {}", lang.picture_note(to.name), w.scenario_note),
        );
        self.y = note.max(y) + 14.0;
    }

    fn scenario(&mut self, r: &Reform) {
        let (all, lang) = (self.all, self.lang);
        let me = &all[r.id];
        self.room(80.0);
        self.title(self.w.own_scenario);
        let list: Vec<String> = (0..6)
            .filter(|&k| r.pillars[k] > me.pillars[k])
            .map(|k| lang.raised_from(self.tx.pillars[k], me.pillars[k], r.pillars[k]))
            .collect();
        self.para(regular(9.5, INK), &format!("{}.", list.join(", ")));
        let rank = rank_of(all, &r.subject(), OFFICIAL);
        let result = lang.scenario_result(overall(me), r.score(OFFICIAL), me.published_rank, rank);
        let reach = Terrain::pair(all, r.id, r.subject()).reach();
        self.para(regular(9.5, INK), &format!("{result} {}", lang.reach_note(reach.share, reach.places)));
        self.y += 16.0;
    }

    fn reports(&mut self, who: usize) {
        let (lang, name) = (self.lang, self.all[who].name);
        self.room(64.0);
        self.title(self.w.reports_title);
        let body = regular(9.5, INK);
        let tale = story::central_asia();
        let facts = tale.steps.iter().flat_map(|s| &s.facts).filter(|f| f.text.contains(name));
        let mut seen: Vec<&str> = Vec::new();
        for f in facts {
            if seen.contains(&f.text) {
                continue;
            }
            seen.push(f.text);
            let source = lang.pages(f.source.title(), &f.source.pages);
            self.para(body, &format!("{} {source}.", f.text));
            self.y += 3.0;
        }
        let pages = named_on(name);
        let sentence = match pages.len() {
            0 => lang.not_named(name),
            n => lang.named(name, &ranges(&pages), n > 1),
        };
        self.para(body, &sentence);
        self.y += 13.0;
    }

    fn sources(&mut self, who: usize, goal: Option<usize>) {
        let (w, lang, all) = (self.w, self.lang, self.all);
        self.room(110.0);
        self.title(w.sources_title);
        let body = regular(9.0, INK);
        let mut places = vec![(all[who].name, all[who].pdf_page)];
        places.extend(goal.map(|g| (all[g].name, all[g].pdf_page)));
        let url = "https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2026/";
        let items = [
            (format!("{} {} {}", w.source_index, lang.scores_on(&places), w.source_method), Some(url)),
            (w.counted.to_string(), None),
            (w.licence.to_string(), Some("https://creativecommons.org/licenses/by-sa/4.0/")),
        ];
        for (t, link) in items {
            self.para(body, &t);
            if let Some(url) = link {
                self.room(12.0);
                let s = regular(8.0, BAR);
                let end = self.p.text(LEFT, self.y - 0.5, s, url);
                self.p.link([LEFT, self.y - 8.0, end, self.y + 2.0], url);
                self.y += 12.0;
            }
            self.y += 3.0;
        }
        self.y += 13.0;
    }

    fn limits(&mut self) {
        self.y += 12.0;
        self.title(self.w.limits_title);
        for t in self.w.limits {
            self.para(regular(8.4, INK), t);
            self.y += 1.5;
        }
    }

    /// The relief in a box: left, top, width, height.
    fn relief(&mut self, at: [f32; 4], before: Subject, after: Subject, goal: Option<Subject>, corner: Option<usize>) {
        const ASPECT: f32 = 1.5;
        let all = self.all;
        let floor = Terrain::single(all, before.id).floor(0);
        let deep = f32::from(floor) - 80.0;
        let cam = Camera {
            yaw: [-0.72, -1.22, 0.98][corner.unwrap_or(1)] + if corner.is_none() { 0.20 } else { 0.0 },
            pitch: 0.52,
            dist: 5.7 + deep * 0.012,
            target: Vec3::new(0.0, 0.36 + deep * 0.004, 0.16),
            shift: Vec2::ZERO,
            lens: 1.0,
        };
        let vp = cam.view_proj(ASPECT);
        let see = |p: Vec3| project(&vp, p).unwrap_or_default();
        let up = |rank: u16| height(f32::from(rank), f32::from(floor));
        let pieces = picture::draw(all, before, after, floor, &cam, ASPECT);
        let rims = goal.map(|g| picture::outline(all, g, floor, &cam, ASPECT)).unwrap_or_default();
        let foot = on_ground(to_ground(OFFICIAL), up(rank_of(all, &after, OFFICIAL)));
        let head = foot + Vec3::Y * props::PIN;
        let rod = props::rod();
        let (rod_foot, rod_head) = (on_ground(rod, 0.0), on_ground(rod, up(1)));

        // The picture is scaled so that everything, with room for the labels, fills the box.
        let ends = [head, rod_foot, rod_head].map(see);
        let points = pieces.iter().flat_map(|p| &p.points).chain(rims.iter().flatten()).chain(&ends);
        let (lo, hi) = points.fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let (inner, size) = (Vec2::new(at[2] - 56.0, at[3] - 38.0), (hi - lo) * Vec2::new(ASPECT, 1.0));
        let scale = (inner.x / size.x).min(inner.y / size.y);
        let start = Vec2::new(at[0], at[1])
            + Vec2::new((at[2] - size.x * scale) / 2.0, 22.0 + (inner.y - size.y * scale) / 2.0);
        let put = |p: Vec2| {
            let q = start + (p - lo) * Vec2::new(ASPECT, 1.0) * scale;
            (q.x, q.y)
        };

        for piece in &pieces {
            let shape: Vec<(f32, f32)> = piece.points.iter().map(|p| put(*p)).collect();
            if piece.kind == Kind::Line {
                self.p.line(&shape, 0.45, 0x0c2227);
                continue;
            }
            // Every tenth sheet is dark, so a drop can be counted.
            let tenth = piece.kind == Kind::Wall && piece.rank.is_multiple_of(10);
            let light = f64::from(piece.light) * if tenth { 0.34 } else { 1.0 };
            self.p.area(&shape, plan::tone(f64::from(piece.rank), piece.fresh, light));
        }
        for rim in &rims {
            let shape: Vec<(f32, f32)> = rim.iter().map(|p| put(*p)).collect();
            self.p.line(&shape, 1.0, CHALK);
        }
        let (foot, tip) = (put(see(foot)), put(see(head)));
        self.p.line(&[foot, tip], 1.1, CORAL);
        self.p.disc(tip.0, tip.1, 3.7, CHALK);
        self.p.disc(tip.0, tip.1, 2.8, CORAL);

        // Labels look for a free place, so they never cover each other.
        let mut taken: Vec<[f32; 4]> = Vec::new();
        let (low, high) = (put(see(rod_foot)), put(see(rod_head)));
        self.p.line(&[low, high], 0.7, CHALK);
        let outside = if low.0 > start.x + size.x * scale / 2.0 { 1.0 } else { -1.0 };
        let mut last = f32::MAX;
        for rank in (0..=floor / 20).map(|i| (i * 20).max(1)) {
            let (x, y) = put(see(on_ground(rod, up(rank))));
            self.p.line(&[(x - 2.0, y), (x + 2.0, y)], 0.7, CHALK);
            // On a deep model the numbers of the rod would touch.
            if last - y < 7.5 && last != f32::MAX && (y - last).abs() < 7.5 {
                continue;
            }
            last = y;
            let s = regular(6.8, PALE);
            let t = rank.to_string();
            let long = pdf::width(&t, s.font, s.size);
            let left = if outside > 0.0 { x + 5.0 } else { x - 5.0 - long };
            self.p.text(left, y + 2.4, s, &t);
            taken.push([left, y - 3.0, left + long, y + 4.0]);
        }
        let mut label = |p: &mut Paper, (x, y): (f32, f32), s: Style, t: &str, back: bool| {
            let half = pdf::width(t, s.font, s.size) / 2.0;
            const TRY: [(f32, f32); 9] = [
                (0.0, 0.0),
                (0.0, -9.0),
                (0.0, 9.0),
                (-14.0, 0.0),
                (14.0, 0.0),
                (-26.0, -6.0),
                (26.0, -6.0),
                (0.0, -18.0),
                (0.0, 18.0),
            ];
            let boxed = |(dx, dy): (f32, f32)| {
                let c = (x + dx).clamp(at[0] + half + 1.0, at[0] + at[2] - half - 1.0);
                [c - half - 2.0, y + dy - s.size * 0.80, c + half + 2.0, y + dy + s.size * 0.28]
            };
            let free = |b: &[f32; 4]| {
                taken.iter().all(|t| b[0].max(t[0]) >= b[2].min(t[2]) || b[1].max(t[1]) >= b[3].min(t[3]))
            };
            let b = TRY.iter().map(|d| boxed(*d)).find(free).unwrap_or_else(|| boxed((0.0, 0.0)));
            taken.push(b);
            if back {
                p.rect(b[0], b[1], b[2] - b[0], b[3] - b[1], CORAL);
            }
            p.text(b[0] + 2.0, b[3] - s.size * 0.28, s, t);
        };
        let rank = rank_of(all, &after, OFFICIAL).to_string();
        label(&mut self.p, (tip.0, tip.1 - 7.5), bold(8.5, DARK), &rank, true);
        let pole = bold(8.2, CHALK);
        label(&mut self.p, (low.0, low.1 + 12.0), pole, self.tx.poles[0], false);
        for k in [1, 2] {
            let mut w = [0.0; 3];
            w[k] = 1.0;
            let top = up(rank_of(all, &after, w));
            let (x, y) = put(see(on_ground(CORNERS[k] * 1.09, top + 0.05)));
            label(&mut self.p, (x, y - 4.0), pole, self.tx.poles[k], false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::first_goal;
    use terraces_core::{countries, find};

    fn order(name: &str) -> Order {
        let who = find(name).unwrap();
        Order { who, goal: first_goal(who), scenario: None, date: (2026, 12, 25) }
    }

    fn texts(o: &Order) -> Vec<String> {
        compose(Lang::En, o).placed.iter().map(|b| b.text.clone()).collect()
    }

    /// No text of any country leaves the page or touches another text.
    #[test]
    fn every_country_fits_the_page() {
        let all = countries();
        let mut problems = Vec::new();
        for (who, country) in all.iter().enumerate() {
            let mut orders = vec![Order { who, goal: first_goal(who), scenario: None, date: (2026, 9, 30) }];
            // The farthest goal of all and a scenario in every pillar are the longest dossier.
            if who % 9 == 0 || country.name == "Uzbekistan" {
                let up = (0..6).fold(Reform::none(who), |r, k| r.raise(k, r.pillars[k] + 12.5));
                orders.push(Order { goal: (who != 0).then_some(0), scenario: Some(up), ..orders[0] });
            }
            for o in orders {
                let p = compose(Lang::En, &o);
                let pages = p.placed.iter().map(|b| b.page).max().unwrap() + 1;
                if pages > if o.scenario.is_some() { 3 } else { 2 } {
                    problems.push(format!("{}: {pages} pages", country.name));
                }
                for (i, a) in p.placed.iter().enumerate() {
                    if a.x0 < 30.0 || a.x1 > pdf::WIDTH - 30.0 || a.y0 < 20.0 || a.y1 > pdf::HEIGHT - 20.0 {
                        problems.push(format!("{}: outside {a:?}", country.name));
                    }
                    for b in &p.placed[i + 1..] {
                        let over = a.page == b.page
                            && a.x0.max(b.x0) + 0.2 < a.x1.min(b.x1)
                            && a.y0.max(b.y0) + 0.2 < a.y1.min(b.y1);
                        if over {
                            problems.push(format!("{}: {:?} over {:?}", country.name, a.text, b.text));
                        }
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{} problems: {:#?}", problems.len(), &problems[..problems.len().min(12)]);
    }

    /// Expected numbers come from the separate calculations in Python made for the page.
    #[test]
    fn numbers_of_uzbekistan() {
        let t = texts(&order("Uzbekistan"));
        let has = |s: &str| assert!(t.iter().any(|x| x == s), "{s} is missing in {t:#?}");
        // Rank, then only state, engine and resilience.
        for s in ["52", "15", "62", "80", "57.03"] {
            has(s);
        }
        // Points lost by AI infrastructure and the rank after ten points more.
        for s in ["39.77", "18.07", "45"] {
            has(s);
        }
        // Way to Viet Nam: gap, shortest and even plan.
        for s in ["+2.67", "\u{2013}1.20", "48.68", "45.96", "+3.16", "60.20"] {
            has(s);
        }
        let all = t.join(" ");
        assert!(all.contains("Way to a goal: Viet Nam"));
        assert!(all.contains("Five Million AI Leaders"), "facts of the report are quoted");
        assert!(all.contains("names Uzbekistan on pages 78\u{2013}80"));
    }

    #[test]
    fn first_country_has_no_goal() {
        let t = texts(&order("United States")).join(" ");
        assert!(t.contains("Nobody is ahead of United States"));
        assert!(!t.contains("Way to a goal"));
    }

    #[test]
    fn scenario_is_written_down() {
        let mut o = order("Uzbekistan");
        o.scenario = Some(Reform::none(o.who).raise(1, 49.77));
        let t = texts(&o).join(" ");
        assert!(t.contains("Your scenario"));
        assert!(t.contains("AI infrastructure 39.77 to 49.77"), "{t}");
        assert!(t.contains("60.03") && t.contains("45th"));
        o.scenario = Some(Reform::none(o.who));
        assert!(!texts(&o).join(" ").contains("Your scenario"), "nothing was raised");
    }

    #[test]
    fn pages_are_written_as_ranges() {
        assert_eq!(ranges(&[78, 79, 80]), "78\u{2013}80");
        assert_eq!(ranges(&[4, 14, 15, 16, 18]), "4, 14\u{2013}16, 18");
        assert_eq!(ranges(&[79, 80]), "79, 80");
        assert_eq!(named_on("Uzbekistan"), [78, 79, 80]);
        assert!(named_on("Italy").is_empty());
        assert!(countries().iter().all(|c| INDEX.contains(&format!("\n{}\t", c.name))), "every country has a line");
    }

    #[test]
    fn file_name_is_plain() {
        assert_eq!(file_name(find("Côte d'Ivoire").unwrap()), "terraces-cote-d-ivoire-2026.pdf");
        assert_eq!(file_name(find("Türkiye").unwrap()), "terraces-turkiye-2026.pdf");
        for i in 0..countries().len() {
            assert!(
                file_name(i).bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
            );
        }
    }

    /// Writes all dossiers for the outside check. Run with `DOSSIER_OUT=folder ... --ignored`.
    #[test]
    #[ignore]
    fn export_all() {
        let dir = std::env::var("DOSSIER_OUT").expect("folder");
        for who in 0..countries().len() {
            let o = Order { who, goal: first_goal(who), scenario: None, date: (2026, 12, 25) };
            std::fs::write(format!("{dir}/{}", file_name(who)), make(Lang::En, &o)).unwrap();
        }
    }
}

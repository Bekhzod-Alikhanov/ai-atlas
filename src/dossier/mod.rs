//! One country on paper, in the paint of its region: the same exhibits as on its page, then numbers, a goal and the sources.
//! The PDF file is made in the browser.

mod metrics;
mod pdf;
mod words;

use crate::i18n::{LANG, ordinal, percent};
use crate::mixer::{GROUPS, MIXES, rank};
use crate::pages::{PAINTS, PILLARS, REPORT, SITE, SITE_URL, country, the};
use crate::{mentions, plan, story};
use atlas_core::{
    Country, Goal, OFFICIAL, PILLAR_WEIGHTS, REGIONS, Reform, Subject, Terrain, Way, ahead_area, countries,
    distance_left, lost_points, overall, past, pillar_rank, rank_of, rank_range, region_of, region_pillar, similar,
    slug, suggest_goals, world_pillar,
};
use pdf::{Font, Meta, Paper, Style};
use relief::camera::{Camera, project};
use relief::glam::{Vec2, Vec3};
use relief::picture::{self, Kind};
use relief::{CORNERS, height, on_ground, props, to_ground};

/// What the dossier is about.
#[derive(Debug, Clone, Copy)]
pub struct Order {
    pub who: usize,
    /// Year, month, day.
    pub date: (u16, u8, u8),
}

pub fn make(o: &Order) -> Vec<u8> {
    let name = countries()[o.who].name;
    let title = format!("{name}. Government AI readiness, country dossier 2026");
    let meta = Meta { title: &title, subject: "Government AI Readiness Index 2026", lang: LANG, date: o.date };
    compose(o).finish(&meta)
}

pub fn file_name(who: usize) -> String {
    format!("ai-readiness-2026-{}.pdf", slug(countries()[who].name))
}

/// The middle goal if there is one: far enough to matter, near enough to be alike.
fn goal_of(who: usize) -> Option<Goal> {
    let goals = suggest_goals(countries(), who);
    let target = goals.get(1).or(goals.first())?.country;
    Some(Goal { me: who, target }).filter(|g| g.plan(Way::Shortest, OFFICIAL).is_some())
}

/// With a sign; the minus is as wide as the plus.
fn signed(v: f64) -> String {
    if v.abs() < 0.005 {
        return "0.00".to_string();
    }
    format!("{v:+.2}").replace('-', "\u{2013}")
}

const LEFT: f32 = 44.0;
const RIGHT: f32 = pdf::WIDTH - LEFT;
const WIDE: f32 = RIGHT - LEFT;
const BOTTOM: f32 = 790.0;
const INK: u32 = 0x141414;
const SOFT: u32 = 0x5c5a56;
const RULE: u32 = 0xd2cec6;
const WHITE: u32 = 0xffffff;

fn regular(size: f32, ink: u32) -> Style {
    Style::new(Font::Regular, size, ink)
}

fn bold(size: f32, ink: u32) -> Style {
    Style::new(Font::Bold, size, ink)
}

/// A paint with white in it.
fn pale(paint: u32, part: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |out, s| {
        let v = ((paint >> s) & 255) as f32;
        out | (((v + (255.0 - v) * part).round() as u32) << s)
    })
}

/// The sheet and how far it is filled.
struct Flow {
    p: Paper,
    y: f32,
    who: usize,
    all: &'static [Country],
    paint: u32,
    /// The colour that reads on the paint.
    on: u32,
}

fn compose(o: &Order) -> Paper {
    let [paint, on] = PAINTS[region_of(o.who)];
    let mut f = Flow { p: Paper::new(), y: 0.0, who: o.who, all: countries(), paint, on };
    f.cover();
    f.pillars();
    f.vessels();
    f.year();
    f.turn_page();
    f.weights();
    f.numbers();
    f.likeness();
    let goal = goal_of(o.who);
    f.goal(goal);
    f.reports();
    f.sources(goal.map(|g| g.target));
    let (name, pages) = (f.all[o.who].name, f.p.pages());
    for i in 0..pages {
        f.p.open(i);
        f.p.text(LEFT, 816.0, regular(7.5, SOFT), &format!("{SITE}. {name}, made on {}", words::date(o.date)));
        f.p.right(RIGHT, 816.0, regular(7.5, SOFT), &format!("{} of {pages}", i + 1));
    }
    f.p
}

impl Flow {
    /// Every page after the first begins with a stripe of the wall.
    fn turn_page(&mut self) {
        self.p.add_page();
        self.p.rect(0.0, 0.0, pdf::WIDTH, 22.0, self.paint);
        self.y = 60.0;
    }

    /// Starts a new page when the next block does not fit.
    fn room(&mut self, need: f32) {
        if self.y + need > BOTTOM {
            self.turn_page();
        }
    }

    /// A headline. `with` is the height of what must stay on the same page.
    fn title(&mut self, text: &str, with: f32) {
        let s = bold(15.0, INK);
        let n = pdf::lines(text, WIDE, s).len() as f32;
        self.room(n * 20.0 + with);
        self.y = self.p.para(LEFT, self.y, WIDE, s, text) - 3.0;
    }

    fn para(&mut self, s: Style, text: &str) {
        let n = pdf::lines(text, WIDE, s).len() as f32;
        self.room(n * s.size * 1.36);
        self.y = self.p.para(LEFT, self.y, WIDE, s, text);
    }

    fn rule(&mut self, y: f32) {
        self.p.line(&[(LEFT, y), (RIGHT, y)], 0.5, RULE);
    }

    /// The mark of the country: white with a ring of ink, as on the site.
    fn dot(&mut self, x: f32, y: f32, r: f32) {
        self.p.disc(x, y, r, INK);
        self.p.disc(x, y, r * 0.66, WHITE);
    }

    fn cover(&mut self) {
        let (on, c) = (self.on, &self.all[self.who]);
        let [first, second] = country::summary(self.who);
        self.p.rect(0.0, 0.0, pdf::WIDTH, 204.0, self.paint);
        self.p.text(LEFT, 36.0, bold(10.0, on), SITE);
        self.p.right(RIGHT, 36.0, regular(9.0, on), "Government AI Readiness Index 2026");
        self.p.text(LEFT, 72.0, bold(10.0, on), REGIONS[region_of(self.who)]);
        let size = (46.0 * WIDE / pdf::width(c.name, Font::Bold, 46.0)).min(46.0);
        self.p.text(LEFT - 1.5, 118.0, bold(size, on), c.name);
        self.p.text(LEFT, 150.0, regular(11.9, on), &first);
        self.p.text(LEFT, 169.0, regular(11.9, on), &second);
        self.y = 238.0;
    }

    fn pillars(&mut self) {
        let (all, who) = (self.all, self.who);
        self.title(&country::against_region(who), 0.0);
        self.para(regular(8.4, SOFT), words::TICKS);
        self.y += 2.0;
        // The scale from 0 to 100.
        const FROM: f32 = 190.0;
        const LONG: f32 = 262.0;
        let at = |v: f64| FROM + LONG * v as f32 / 100.0;
        for k in country::by_rank(who) {
            let y = self.y + 11.0;
            self.rule(self.y - 1.0);
            self.p.text(LEFT, y + 3.6, bold(9.5, INK), PILLARS[k].0);
            for c in all {
                let x = at(c.pillars[k]);
                self.p.line(&[(x, y - 4.5), (x, y + 4.5)], 0.45, 0x9b978f);
            }
            let (x, near) = (at(world_pillar(k)), at(region_pillar(region_of(who), k)));
            self.p.line(&[(x, y - 8.0), (x, y + 8.0)], 1.7, INK);
            let r = 4.6;
            let diamond = [(near, y - r), (near + r, y), (near, y + r), (near - r, y)];
            self.p.shape(&diamond, self.paint, Some(INK));
            self.dot(at(all[who].pillars[k]), y, 5.6);
            self.p.right(RIGHT - 52.0, y + 3.6, bold(12.0, INK), &ordinal(pillar_rank(who, k)));
            self.p.right(RIGHT, y + 3.6, regular(8.4, INK), &format!("{:.1} points", all[who].pillars[k]));
            self.y += 24.5;
        }
        self.y += 26.0;
    }

    fn vessels(&mut self) {
        let who = self.who;
        let (c, lost) = (&self.all[who], lost_points(who));
        self.title(&country::lost_words(who), 0.0);
        self.para(regular(8.4, SOFT), words::VESSELS);
        const TALL: f32 = 78.0;
        const GAP: f32 = 6.0;
        let (top, mut x) = (self.y - 2.0, LEFT);
        for k in 0..6 {
            let wide = (WIDE - 5.0 * GAP) * PILLAR_WEIGHTS[k] as f32;
            let full = TALL * c.pillars[k] as f32 / 100.0;
            self.p.rect(x, top, wide, TALL, pale(self.paint, 0.68));
            self.p.rect(x, top + TALL - full, wide, full, self.paint);
            self.p.line(&[(x, top + TALL - full), (x + wide, top + TALL - full)], 1.4, INK);
            // The number stands in the pale part, or on the paint when the vessel is nearly full.
            let (s, t) = (11.0, format!("\u{2013}{:.1}", lost[k]));
            let (y, ink) = if TALL - full > 17.0 {
                (top + (TALL - full) / 2.0 + 4.0, INK)
            } else {
                (top + TALL - full + 14.0, self.on)
            };
            self.p.text(x + (wide - pdf::width(&t, Font::Bold, s)) / 2.0, y, bold(s, ink), &t);
            let end = self.p.para(x, top + TALL + 11.0, wide + 3.0, bold(7.4, INK), PILLARS[k].0);
            self.p.text(x, end, regular(7.4, INK), &format!("weighs {}", percent(PILLAR_WEIGHTS[k])));
            x += wide + GAP;
        }
        self.y = top + TALL + 62.0;
    }

    fn year(&mut self) {
        let now = self.all[self.who].published_rank;
        let Some(p) = past(self.who) else {
            self.title("New in the edition of 2026", 0.0);
            return self.para(regular(9.5, INK), "There is no rank of 2025 to compare with.");
        };
        self.title(&country::year_title(p.rank, now), 0.0);
        self.para(regular(9.5, INK), &country::year_words(p, now));
        let (y, step) = (self.y + 17.0, 176.0);
        let marks =
            [(p.rank, "rank in 2025"), (p.reweighted, "scores of 2025, weights of 2026"), (now, "rank in 2026")];
        self.p.line(&[(LEFT + 6.0, y - 5.0), (LEFT + 6.0 + step, y - 5.0)], 1.6, INK);
        for (i, (rank, label)) in marks.into_iter().enumerate() {
            let x = LEFT + 6.0 + step * i as f32;
            self.dot(x, y - 5.0, if i == 1 { 4.0 } else { 5.6 });
            self.p.rect(x + 7.5, y - 14.0, pdf::width(&ordinal(rank), Font::Bold, 15.0) + 5.0, 18.0, WHITE);
            self.p.text(x + 10.0, y, bold(15.0, INK), &ordinal(rank));
            self.p.text(x - 5.0, y + 14.0, regular(8.0, INK), label);
        }
        self.y = y + 30.0;
        self.para(regular(7.6, SOFT), words::YEAR);
    }

    fn weights(&mut self) {
        let who = self.who;
        let (lo, hi) = rank_range(who);
        self.title(&country::range_title(who), 0.0);
        // The bar of all possible ranks.
        let at = |r: u16| LEFT + 8.0 + (WIDE - 16.0) * f32::from(r - 1) / 195.0;
        let y = self.y + 12.0;
        self.p.line(&[(at(1), y), (at(196), y)], 0.8, SOFT);
        self.p.shape(
            &[(at(lo) - 1.0, y - 5.5), (at(hi) + 1.0, y - 5.5), (at(hi) + 1.0, y + 5.5), (at(lo) - 1.0, y + 5.5)],
            self.paint,
            Some(INK),
        );
        self.dot(at(self.all[who].published_rank), y, 6.4);
        for r in [1, 50, 100, 150, 196] {
            let (t, s) = (ordinal(r), regular(8.0, INK));
            self.p.line(&[(at(r), y + 9.0), (at(r), y + 12.0)], 0.8, INK);
            self.p.text(at(r) - pdf::width(&t, s.font, s.size) / 2.0, y + 21.0, s, &t);
        }
        // The model on the left, ready mixes on the right.
        let top = y + 38.0;
        const BOX: (f32, f32) = (268.0, 172.0);
        self.p.rect(LEFT, top, BOX.0, BOX.1, self.paint);
        self.relief([LEFT + 2.0, top + 2.0, BOX.0 - 4.0, BOX.1 - 4.0]);
        let x = LEFT + BOX.0 + 22.0;
        let mut y = top + 9.0;
        for (name, w) in MIXES {
            self.p.text(x, y, regular(9.5, INK), name);
            self.p.right(RIGHT, y, bold(12.0, INK), &ordinal(rank(who, w)));
            self.p.line(&[(x, y + 6.0), (RIGHT, y + 6.0)], 0.5, RULE);
            y += 18.5;
        }
        self.p.para(x, y + 3.0, RIGHT - x, regular(7.6, SOFT), words::RELIEF);
        self.y = top + BOX.1 + 13.0;
        self.para(regular(7.6, SOFT), words::GROUPS);
        self.y += 19.0;
    }

    fn numbers(&mut self) {
        let (all, who) = (self.all, self.who);
        let (c, lost) = (&all[who], lost_points(who));
        self.title("The six pillars in numbers", 170.0);
        // Right ends of the numbers.
        const AT: [f32; 7] = [212.0, 264.0, 314.0, 362.0, 410.0, 474.0, RIGHT];
        let head = regular(8.0, SOFT);
        self.y += 3.0;
        self.p.text(LEFT, self.y, head, words::HEADS[0]);
        for (x, h) in AT.iter().zip(&words::HEADS[1..]) {
            self.p.right(*x, self.y, head, h);
        }
        self.y += 6.0;
        for k in 0..6 {
            let plus = rank_of(all, &Reform::none(who).raise(k, c.pillars[k] + 10.0).subject(), OFFICIAL);
            self.rule(self.y);
            let y = self.y + 12.0;
            self.p.text(LEFT, y, regular(9.2, INK), PILLARS[k].0);
            let cells = [
                percent(PILLAR_WEIGHTS[k]),
                format!("{:.2}", c.pillars[k]),
                format!("{:.1}", region_pillar(region_of(who), k)),
                format!("{:.1}", world_pillar(k)),
                pillar_rank(who, k).to_string(),
                format!("{:.2}", lost[k]),
                plus.to_string(),
            ];
            for (i, (x, t)) in AT.iter().zip(cells).enumerate() {
                self.p.right(*x, y, if i == 1 { bold(9.2, INK) } else { regular(9.2, INK) }, &t);
            }
            self.y += 17.0;
        }
        self.rule(self.y);
        let y = self.y + 12.0;
        self.p.text(LEFT, y, bold(9.2, INK), "Overall score");
        self.p.right(AT[1], y, bold(9.2, INK), &format!("{:.2}", overall(c)));
        self.p.right(AT[5], y, bold(9.2, INK), &format!("{:.2}", lost.iter().sum::<f64>()));
        self.y += 27.0;
        self.para(regular(7.6, SOFT), words::NUMBERS);
        self.y += 19.0;
    }

    fn goal(&mut self, goal: Option<Goal>) {
        let (all, who) = (self.all, self.who);
        let me = &all[who];
        let Some(g) = goal else {
            self.title("Nobody is ahead", 30.0);
            self.para(regular(9.5, INK), &words::first_of_all(me.name, rank_range(who).1));
            self.y += 19.0;
            return;
        };
        let to = &all[g.target];
        let none = Reform::none(who);
        let [short, even] = [Way::Shortest, Way::Even].map(|way| g.plan(way, OFFICIAL).unwrap_or(none));
        self.title(&words::goal_title(to.name), 250.0);
        let share = ahead_area(&Subject::from(g.target), &none.subject()).share;
        let left = distance_left(&none, g.target, OFFICIAL);
        self.para(regular(9.5, INK), &words::goal_ahead(to.name, to.published_rank, left, share));
        self.y += 5.0;

        const AT: [f32; 6] = [212.0, 264.0, 314.0, 420.0, 486.0, RIGHT];
        const ZERO: f32 = 346.0;
        let head = regular(8.0, SOFT);
        self.p.text(LEFT, self.y, head, words::GAP_HEADS[0]);
        for (x, h) in AT.iter().zip(&words::GAP_HEADS[1..]) {
            self.p.right(*x, self.y, head, h);
        }
        self.y += 6.0;
        let gaps = g.gaps(OFFICIAL);
        let widest = gaps.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-9);
        let top = self.y;
        for (k, gap) in gaps.into_iter().enumerate() {
            self.rule(self.y);
            let y = self.y + 12.0;
            self.p.text(LEFT, y, regular(9.2, INK), PILLARS[k].0);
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
                self.p.right(*x, y, if up { bold(9.2, INK) } else { regular(9.2, INK) }, &t);
            }
            let long = 26.0 * (gap.abs() / widest) as f32;
            let x = if gap > 0.0 { ZERO } else { ZERO - long };
            self.p.rect(x, y - 6.5, long, 6.5, if gap > 0.0 { self.paint } else { SOFT });
            self.y += 17.0;
        }
        self.p.line(&[(ZERO, top + 3.0), (ZERO, self.y - 3.0)], 0.7, INK);
        self.rule(self.y);
        let y = self.y + 12.0;
        self.p.text(LEFT, y, bold(9.2, INK), "Overall score");
        let total: f64 = gaps.iter().sum();
        let sums = [overall(me), overall(to), total, short.score(OFFICIAL), even.score(OFFICIAL)];
        for (i, (x, v)) in AT[1..].iter().zip(sums).enumerate() {
            let t = if i == 2 { signed(v) } else { format!("{v:.2}") };
            self.p.right(*x, y, bold(9.2, INK), &t);
        }
        self.y += 32.0;

        let raised = |r: &Reform| (0..6).filter(|&k| r.pillars[k] > me.pillars[k] + 5e-4).count();
        let arrives = |r: &Reform| rank_of(all, &r.subject(), OFFICIAL);
        let most = (0..6).max_by(|&a, &b| gaps[a].total_cmp(&gaps[b])).unwrap_or(0);
        let part = ((even.pillars[most] - me.pillars[most]) * PILLAR_WEIGHTS[most] / gaps[most]).min(1.0);
        let names: Vec<&str> = short.passed(all, OFFICIAL).iter().map(|c| all[c.rival].name).collect();
        for t in [
            words::shortest(short.points(), raised(&short), arrives(&short)),
            words::even(even.points(), raised(&even), part, arrives(&even)),
            words::passed(&names),
        ] {
            self.para(regular(9.2, INK), &t);
            self.y += 2.0;
        }
        self.para(regular(7.6, SOFT), words::SCENARIO);
        self.y += 19.0;
    }

    fn likeness(&mut self) {
        let (all, who) = (self.all, self.who);
        self.title("Governments with the most similar profile", 118.0);
        self.y += 2.0;
        for i in similar(who, 4) {
            let c = &all[i];
            let x = self.p.text(LEFT, self.y, bold(9.5, INK), c.name);
            let place = format!("{}, score {:.1}", ordinal(c.published_rank), overall(c));
            self.p.text(x + 6.0, self.y, regular(9.5, INK), &place);
            self.p.text(LEFT, self.y + 12.0, regular(8.8, INK), &country::differs(who, i));
            self.y += 28.0;
        }
        self.y += 17.0;
    }

    fn reports(&mut self) {
        let name = self.all[self.who].name;
        self.title("What the reports say", 50.0);
        let body = regular(9.5, INK);
        for f in story::facts_about(name) {
            let word = if f.source.pages.len() == 1 { "PDF page" } else { "PDF pages" };
            self.para(body, &format!("{} {}, {word} {}.", f.text, f.source.title(), mentions::ranges(&f.source.pages)));
            self.y += 3.0;
        }
        self.para(body, &country::named(self.who));
        self.y += 19.0;
    }

    fn sources(&mut self, goal: Option<usize>) {
        let (all, who) = (self.all, self.who);
        self.title("Sources, licence and limits", 150.0);
        let body = regular(8.6, INK);
        let mut places = vec![(all[who].name, all[who].pdf_page)];
        places.extend(goal.map(|g| (all[g].name, all[g].pdf_page)));
        let page = format!("{SITE_URL}/country/{}", slug(all[who].name));
        let items = [
            (words::scores_on(&places), Some(REPORT.to_string())),
            (words::COUNTED.to_string(), None),
            (words::LICENCE.to_string(), Some(crate::pages::LICENCE.to_string())),
            (format!("The page of {} with live charts:", the(all[who].name)), Some(page)),
        ];
        for (t, link) in items {
            self.para(body, &t);
            if let Some(url) = link {
                self.room(12.0);
                let end = self.p.text(LEFT, self.y, regular(8.2, INK), &url);
                self.p.line(&[(LEFT, self.y + 1.8), (end, self.y + 1.8)], 0.5, INK);
                self.p.link([LEFT, self.y - 8.0, end, self.y + 2.5], &url);
                self.y += 12.5;
            }
            self.y += 3.0;
        }
        for t in words::LIMITS {
            self.para(regular(8.2, SOFT), t);
            self.y += 1.5;
        }
    }

    /// The plaster model on the painted wall, in a box: left, top, width, height.
    fn relief(&mut self, at: [f32; 4]) {
        const ASPECT: f32 = 1.5;
        let (all, on) = (self.all, self.on);
        let me = Subject::from(self.who);
        let floor = Terrain::single(all, me).floor(0);
        let deep = f32::from(floor) - 80.0;
        let cam = Camera {
            yaw: -0.98,
            pitch: 0.52,
            dist: 5.7 + deep * 0.012,
            target: Vec3::new(0.0, 0.36 + deep * 0.004, 0.16),
            shift: Vec2::ZERO,
            lens: 1.0,
        };
        let vp = cam.view_proj(ASPECT);
        let see = |p: Vec3| project(&vp, p).unwrap_or_default();
        let up = |rank: u16| height(f32::from(rank), f32::from(floor));
        let pieces = picture::draw(all, me, floor, &cam, ASPECT);
        let foot = on_ground(to_ground(OFFICIAL), up(rank_of(all, &me, OFFICIAL)));
        let head = foot + Vec3::Y * props::PIN;
        let rod = props::rod();
        let (rod_foot, rod_head) = (on_ground(rod, 0.0), on_ground(rod, up(1)));

        // The picture is scaled so that everything, with room for the labels, fills the box.
        let ends = [head, rod_foot, rod_head].map(see);
        let points = pieces.iter().flat_map(|p| &p.points).chain(&ends);
        let (lo, hi) = points.fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let (inner, size) = (Vec2::new(at[2] - 92.0, at[3] - 38.0), (hi - lo) * Vec2::new(ASPECT, 1.0));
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
                self.p.line(&shape, 0.45, INK);
                continue;
            }
            // Every tenth sheet is dark, so a drop can be counted.
            let tenth = piece.kind == Kind::Wall && piece.rank.is_multiple_of(10);
            let light = f64::from(piece.light) * if tenth { 0.34 } else { 1.0 };
            self.p.area(&shape, plan::tone(f64::from(piece.rank), light));
        }
        let (foot, tip) = (put(see(foot)), put(see(head)));
        self.p.line(&[foot, tip], 1.1, INK);
        self.dot(tip.0, tip.1, 4.2);

        // Labels look for a free place, so they never cover each other.
        let mut taken: Vec<[f32; 4]> = Vec::new();
        let (low, high) = (put(see(rod_foot)), put(see(rod_head)));
        self.p.line(&[low, high], 0.7, on);
        let outside = if low.0 > start.x + size.x * scale / 2.0 { 1.0 } else { -1.0 };
        let mut last = f32::MAX;
        for rank in (0..=floor / 20).map(|i| (i * 20).max(1)) {
            let (x, y) = put(see(on_ground(rod, up(rank))));
            self.p.line(&[(x - 2.0, y), (x + 2.0, y)], 0.7, on);
            // On a deep model the numbers of the rod would touch.
            if last != f32::MAX && (y - last).abs() < 7.5 {
                continue;
            }
            last = y;
            let s = regular(6.8, on);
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
                p.rect(b[0], b[1], b[2] - b[0], b[3] - b[1], WHITE);
            }
            p.text(b[0] + 2.0, b[3] - s.size * 0.28, s, t);
        };
        let own = ordinal(all[self.who].published_rank);
        label(&mut self.p, (tip.0, tip.1 - 8.0), bold(8.5, INK), &own, true);
        let corner = bold(8.0, on);
        label(&mut self.p, (low.0, low.1 + 12.0), corner, GROUPS[0].0, false);
        for k in [1, 2] {
            let mut w = [0.0; 3];
            w[k] = 1.0;
            let top = up(rank_of(all, &me, w));
            let (x, y) = put(see(on_ground(CORNERS[k] * 1.09, top + 0.05)));
            label(&mut self.p, (x, y - 4.0), corner, GROUPS[k].0, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    fn order(name: &str) -> Order {
        Order { who: find(name).unwrap(), date: (2026, 12, 26) }
    }

    fn texts(name: &str) -> Vec<String> {
        compose(&order(name)).placed.iter().map(|b| b.text.clone()).collect()
    }

    /// No text of any country leaves the page or touches another text.
    #[test]
    fn every_country_fits_the_page() {
        let mut problems = Vec::new();
        for (who, country) in countries().iter().enumerate() {
            let p = compose(&Order { who, date: (2026, 9, 30) });
            if p.pages() != 3 {
                problems.push(format!("{}: {} pages", country.name, p.pages()));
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
        assert!(problems.is_empty(), "{} problems: {:#?}", problems.len(), &problems[..problems.len().min(12)]);
    }

    /// Expected numbers come from the separate calculations in Python made for the page.
    #[test]
    fn numbers_of_uzbekistan() {
        let t = texts("Uzbekistan");
        let has = |s: &str| assert!(t.iter().any(|x| x == s), "{s} is missing in {t:#?}");
        // Rank, then only policy, technology and resilience.
        for s in ["52nd", "15th", "62nd", "80th", "57.03"] {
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
        assert!(all.contains("52nd of 196 governments, 4th of 17 in the region. Score 57.0 out of 100."));
        assert!(all.contains("18 of the 43 missing points are in AI infrastructure"));
        assert!(all.contains("Up 10 places in a year") && all.contains("What it takes to pass Viet Nam"));
        assert!(all.contains("Five Million AI Leaders"), "facts of the report are quoted");
        assert!(all.contains("names Uzbekistan on PDF pages 78\u{2013}80"));
    }

    #[test]
    fn the_first_and_the_new_country_have_their_own_words() {
        let t = texts("United States").join(" ");
        assert!(t.contains("Nobody is ahead") && !t.contains("What it takes"));
        assert!(texts("Kosovo").join(" ").contains("There is no rank of 2025 to compare with."));
    }

    #[test]
    fn file_name_is_plain() {
        assert_eq!(file_name(find("Côte d'Ivoire").unwrap()), "ai-readiness-2026-cote-d-ivoire.pdf");
        assert_eq!(file_name(find("Türkiye").unwrap()), "ai-readiness-2026-turkiye.pdf");
    }

    /// Writes all dossiers for the outside check. Run with `DOSSIER_OUT=folder ... --ignored`.
    #[test]
    #[ignore]
    fn export_all() {
        let dir = std::env::var("DOSSIER_OUT").expect("folder");
        for who in 0..countries().len() {
            std::fs::write(format!("{dir}/{}", file_name(who)), make(&Order { who, date: (2026, 12, 26) })).unwrap();
        }
    }
}

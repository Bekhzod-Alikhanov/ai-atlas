//! The rank of a country is constant inside convex cells of the weight map.
//! Every rival contributes one straight line: on one side it is ahead, on the other behind.
//! The arrangement of these lines gives the terraces exactly, with no sampling grid.

use crate::{Country, Weights};

/// Cells thinner than this share of the map are float noise.
const AREA_EPS: f64 = 1e-10;
const EDGE_EPS: f64 = 1e-11;
/// Scores closer than this are equal; the published scores have two decimals.
const EQUAL: f64 = 1e-9;
const CORNERS: [Weights; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn score(poles: &[f64; 3], w: Weights) -> f64 {
    poles[0] * w[0] + poles[1] * w[1] + poles[2] * w[2]
}

/// A country as it stands on the map: who it is and which scores it has now.
/// The scores may be raised by a reform; everyone else keeps the published ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Subject {
    pub id: usize,
    pub poles: [f64; 3],
}

impl From<usize> for Subject {
    fn from(id: usize) -> Self {
        Self { id, poles: crate::countries()[id].poles }
    }
}

/// 1 + number of countries strictly ahead.
pub fn rank_of(all: &[Country], who: &Subject, w: Weights) -> u16 {
    let s = score(&who.poles, w);
    1 + all.iter().enumerate().filter(|(i, c)| *i != who.id && score(&c.poles, w) > s + EQUAL).count() as u16
}

/// The same for a country with its published scores.
pub fn rank_at(all: &[Country], who: usize, w: Weights) -> u16 {
    let s = score(&all[who].poles, w);
    1 + all.iter().enumerate().filter(|(i, c)| *i != who && score(&c.poles, w) > s + EQUAL).count() as u16
}

/// What a cell edge separates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The rim of the map.
    Rim,
    /// `rival` overtakes the subject here. `layer` tells which of the two subjects.
    Rival { layer: u8, rival: u16 },
}

/// A flat terrace. `rank[1]` equals `rank[0]` when the terrain has one subject.
#[derive(Debug, Clone)]
pub struct Face {
    pub points: Vec<Weights>,
    /// `edges[i]` runs from `points[i]` to `points[i + 1]`.
    pub edges: Vec<Step>,
    pub rank: [u16; 2],
}

impl Face {
    pub fn centroid(&self) -> Weights {
        let n = self.points.len() as f64;
        std::array::from_fn(|k| self.points.iter().map(|p| p[k]).sum::<f64>() / n)
    }

    /// Share of the whole map, 0 to 1.
    pub fn area(&self) -> f64 {
        let p0 = self.points[0];
        self.points[1..]
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                ((a[1] - p0[1]) * (b[2] - p0[2]) - (a[2] - p0[2]) * (b[1] - p0[1])).abs()
            })
            .sum()
    }
}

pub struct Terrain {
    /// First and second subject. The same country twice when nothing morphs.
    pub subjects: [Subject; 2],
    /// Both subjects are published countries and pass each other along one line.
    pub shared_line: bool,
    pub faces: Vec<Face>,
}

/// Where on the map the second subject stands higher than the first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// Share of the map with at least one place gained, 0 to 1.
    pub share: f64,
    /// The most places gained at one point.
    pub places: u16,
}

struct Line {
    d: [f64; 3],
    step: Step,
    /// Change of rank for each subject on the positive side.
    delta: [i32; 2],
}

/// Every line that cuts the map, and the ranks where no rival of a line is ahead.
struct Cuts {
    base: [i32; 2],
    lines: Vec<Line>,
    layers: usize,
    shared_line: bool,
}

impl Cuts {
    fn new(all: &[Country], subjects: [Subject; 2]) -> Self {
        let [a, b] = subjects;
        // Two published countries are rivals of each other along the same line.
        let as_published = |s: &Subject| s.poles == all[s.id].poles;
        let shared_line = a.id != b.id && as_published(&a) && as_published(&b);
        let mut base = [1i32; 2];
        let mut lines = Vec::new();
        let layers = if a == b { 1 } else { 2 };
        for (layer, me) in subjects.iter().enumerate().take(layers) {
            for (i, c) in all.iter().enumerate() {
                // Layer 0 already carried the shared line for both.
                if i == me.id || (layer == 1 && shared_line && i == a.id) {
                    continue;
                }
                let d: [f64; 3] = std::array::from_fn(|k| c.poles[k] - me.poles[k]);
                let shared = layer == 0 && shared_line && i == b.id;
                let mut delta = [0; 2];
                delta[layer] = 1;
                if d.iter().all(|v| *v <= 0.0) {
                    // Never ahead of the subject. Seen from b, a is always ahead.
                    if shared {
                        base[1] += 1;
                    }
                } else if d.iter().all(|v| *v >= 0.0) {
                    base[layer] += 1;
                } else {
                    if shared {
                        base[1] += 1;
                        delta[1] = -1;
                    }
                    let step = Step::Rival { layer: layer as u8, rival: i as u16 };
                    lines.push(Line { d, step, delta });
                }
            }
        }
        Self { base, lines, layers, shared_line }
    }
}

impl Terrain {
    pub fn single(all: &[Country], who: impl Into<Subject>) -> Self {
        let who = who.into();
        Self::pair(all, who, who)
    }

    /// Common refinement of two terrains, so that one can melt into the other without tearing.
    /// The two may also be one country before and after a reform.
    pub fn pair(all: &[Country], a: impl Into<Subject>, b: impl Into<Subject>) -> Self {
        let subjects = [a.into(), b.into()];
        let Cuts { base, lines, layers, shared_line } = Cuts::new(all, subjects);
        let mut faces = vec![(CORNERS.to_vec(), vec![Step::Rim; 3], base)];
        let (mut next, mut side) = (Vec::new(), Vec::new());
        for line in &lines {
            for face in faces.drain(..) {
                split(face, line, &mut next, &mut side);
            }
            std::mem::swap(&mut faces, &mut next);
        }
        let faces = faces
            .into_iter()
            .map(|(points, edges, r)| {
                let second = if layers == 1 { r[0] } else { r[1] };
                Face { points, edges, rank: [r[0] as u16, second as u16] }
            })
            .collect();
        Self { subjects, shared_line, faces }
    }

    /// Cells in the order in which a painter covers them, seen from the ground point `eye`.
    /// The first line between two cells tells which one is in front, so the order is exact.
    pub fn back_to_front(&self, all: &[Country], eye: Weights) -> Vec<usize> {
        let lines = Cuts::new(all, self.subjects).lines;
        let viewer: Vec<bool> = lines.iter().map(|l| dot(&eye, l) > 0.0).collect();
        // One bit per line, the first line on top: set when the cell is on the side of the viewer.
        let near = |f: &Face| {
            let c = f.centroid();
            let mut bits = vec![0u64; lines.len().div_ceil(64)];
            for (i, l) in lines.iter().enumerate() {
                if (dot(&c, l) > 0.0) == viewer[i] {
                    bits[i / 64] |= 1 << (63 - i % 64);
                }
            }
            bits
        };
        let mut order: Vec<(Vec<u64>, usize)> = self.faces.iter().map(near).zip(0..).collect();
        order.sort_unstable();
        order.into_iter().map(|(_, i)| i).collect()
    }

    pub fn reach(&self) -> Reach {
        let mut out = Reach { share: 0.0, places: 0 };
        for f in self.faces.iter().filter(|f| f.rank[1] < f.rank[0]) {
            out.share += f.area();
            out.places = out.places.max(f.rank[0] - f.rank[1]);
        }
        out
    }

    /// Best and worst rank anywhere on the map for one subject.
    pub fn range(&self, layer: usize) -> (u16, u16) {
        self.faces.iter().fold((u16::MAX, 0), |(lo, hi), f| (lo.min(f.rank[layer]), hi.max(f.rank[layer])))
    }

    /// The same with the corners. Countries with equal scores share a rank, so a corner can be better than every
    /// terrace around it.
    pub fn limits(&self, all: &[Country]) -> (u16, u16) {
        let (best, worst) = self.range(0);
        (CORNERS.into_iter().map(|w| rank_of(all, &self.subjects[0], w)).fold(best, u16::min), worst)
    }

    /// Rank level of the ground: 80 for everyone who stays above it, lower for the rest.
    pub fn floor(&self, layer: usize) -> u16 {
        self.range(layer).1.div_ceil(20).max(4) * 20
    }

    /// Cell whose rank is the worst; ties go to the larger cell.
    pub fn lowest(&self, layer: usize) -> &Face {
        self.faces
            .iter()
            .max_by(|x, y| x.rank[layer].cmp(&y.rank[layer]).then(x.area().total_cmp(&y.area())))
            .expect("the map always has a face")
    }
}

type Raw = (Vec<Weights>, Vec<Step>, [i32; 2]);

fn dot(p: &Weights, line: &Line) -> f64 {
    p[0] * line.d[0] + p[1] * line.d[1] + p[2] * line.d[2]
}

/// Which side of the line a point lies on. Points on the line count as neither.
fn side_of(p: &Weights, line: &Line) -> f64 {
    let v = dot(p, line);
    if v.abs() < EDGE_EPS { 0.0 } else { v }
}

fn split((points, edges, rank): Raw, line: &Line, out: &mut Vec<Raw>, side: &mut Vec<f64>) {
    // Most faces lie on one side, so nothing is stored before both signs are seen.
    let (mut below, mut above) = (false, false);
    for p in &points {
        let v = side_of(p, line);
        below |= v < 0.0;
        above |= v > 0.0;
    }
    let ahead = [rank[0] + line.delta[0], rank[1] + line.delta[1]];
    if !above {
        return out.push((points, edges, rank));
    }
    if !below {
        return out.push((points, edges, ahead));
    }
    let n = points.len();
    side.clear();
    side.extend(points.iter().map(|p| side_of(p, line)));
    let mut neg = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
    let mut pos = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
    for i in 0..n {
        let j = (i + 1) % n;
        let (p, sp, sq) = (points[i], side[i], side[j]);
        // An edge that leaves a half is closed by the cut itself.
        if sp <= 0.0 {
            neg.0.push(p);
            neg.1.push(if sp == 0.0 && sq > 0.0 { line.step } else { edges[i] });
        }
        if sp >= 0.0 {
            pos.0.push(p);
            pos.1.push(if sp == 0.0 && sq < 0.0 { line.step } else { edges[i] });
        }
        if sp * sq < 0.0 {
            // Always cut from the negative end, so both neighbours get the same point.
            let q = points[j];
            let (a, b, sa, sb) = if sp < 0.0 { (p, q, sp, sq) } else { (q, p, sq, sp) };
            let t = sa / (sa - sb);
            let x = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
            let leaving_neg = sp < 0.0;
            neg.0.push(x);
            neg.1.push(if leaving_neg { line.step } else { edges[i] });
            pos.0.push(x);
            pos.1.push(if leaving_neg { edges[i] } else { line.step });
        }
    }
    for ((pts, eds), r) in [(neg, rank), (pos, ahead)] {
        if pts.len() >= 3 {
            let face = Face { points: pts, edges: eds, rank: [0; 2] };
            if face.area() > AREA_EPS {
                out.push((face.points, face.edges, r));
            }
        }
    }
}

/// A rank change on a straight walk over the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// Position on the walk, 0 to 1.
    pub t: f64,
    pub rival: usize,
    /// True when the rival moves ahead of the subject.
    pub overtakes: bool,
    /// Rank right after this crossing.
    pub rank: u16,
}

pub fn path_crossings(all: &[Country], who: usize, from: Weights, to: Weights) -> Vec<Crossing> {
    let me = &all[who].poles;
    let mut out: Vec<Crossing> = all
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != who)
        .filter_map(|(i, c)| {
            let a = score(&c.poles, from) - score(me, from);
            let b = score(&c.poles, to) - score(me, to);
            ((a > 0.0) != (b > 0.0)).then_some(Crossing { t: a / (a - b), rival: i, overtakes: b > 0.0, rank: 0 })
        })
        .collect();
    out.sort_by(|x, y| x.t.total_cmp(&y.t));
    let mut r = rank_at(all, who, from);
    for c in &mut out {
        r = if c.overtakes { r + 1 } else { r - 1 };
        c.rank = r;
    }
    out
}

/// Part of the map where one country is first.
#[derive(Debug, Clone)]
pub struct Leader {
    pub country: usize,
    pub points: Vec<Weights>,
    pub share: f64,
}

pub fn leaders(all: &[Country]) -> Vec<Leader> {
    let mut out: Vec<Leader> = (0..all.len())
        .filter_map(|i| {
            let mut cell = CORNERS.to_vec();
            for (j, c) in all.iter().enumerate() {
                if i == j {
                    continue;
                }
                let d: [f64; 3] = std::array::from_fn(|k| all[i].poles[k] - c.poles[k]);
                cell = clip(&cell, d);
                if cell.len() < 3 {
                    return None;
                }
            }
            let f = Face { edges: vec![], rank: [1; 2], points: cell };
            let share = f.area();
            (share > 1e-9).then_some(Leader { country: i, points: f.points, share })
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    out
}

/// Part of the map where one subject scores higher than another.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Area {
    pub points: Vec<Weights>,
    pub share: f64,
}

pub fn ahead_area(a: &Subject, b: &Subject) -> Area {
    let d: [f64; 3] = std::array::from_fn(|k| a.poles[k] - b.poles[k]);
    if d.iter().all(|v| *v <= 0.0) {
        return Area::default();
    }
    let f = Face { points: clip(&CORNERS, d), edges: vec![], rank: [1; 2] };
    let share = f.area();
    Area { points: f.points, share }
}

fn clip(cell: &[Weights], d: [f64; 3]) -> Vec<Weights> {
    let f = |p: &Weights| p[0] * d[0] + p[1] * d[1] + p[2] * d[2];
    let mut out = Vec::with_capacity(cell.len() + 1);
    for i in 0..cell.len() {
        let (p, q) = (cell[i], cell[(i + 1) % cell.len()]);
        let (a, b) = (f(&p), f(&q));
        if a >= 0.0 {
            out.push(p);
        }
        if a * b < 0.0 {
            let t = a / (a - b);
            out.push(std::array::from_fn(|k| p[k] + (q[k] - p[k]) * t));
        }
    }
    out
}

/// Best and worst rank a country can get under any weights of the three groups.
pub fn rank_range(who: usize) -> (u16, u16) {
    let all = crate::countries();
    Terrain::single(all, who).limits(all)
}

use crate::{CORNERS, SEATS, height, melt, on_ground, to_ground};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use terraces_core::{Country, Subject, Weights, lerp, path_crossings, rank_of};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct PropVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    /// Linear colour; alpha says how much light matters.
    pub color: [f32; 4],
}

/// sRGB hex to linear light.
pub fn hex(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| {
        let v = ((c >> s) & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}

/// Linear light to an sRGB value, 0 to 1.
pub fn encode(v: f32) -> f32 {
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

pub const YOU: u32 = 0xff5a36;
pub const CHALK: u32 = 0xf4f1de;
pub const INK: u32 = 0x0c2227;

fn paint(c: u32, light: f32) -> [f32; 4] {
    let [r, g, b] = hex(c);
    [r, g, b, light]
}

/// How the two subjects are blended right now.
#[derive(Debug, Clone, Copy)]
pub struct Blend {
    pub melt: f32,
    pub origin: Vec2,
    pub leader: f32,
    /// Rank of the sheet that lies on the ground.
    pub floor: f32,
    /// 0 is a flat sheet, 1 the full relief.
    pub rise: f32,
}

impl Blend {
    pub fn height(&self, p: Vec2, rank: [u16; 2]) -> f32 {
        let m = melt(self.melt, p, self.origin);
        let r = rank[0] as f32 + (rank[1] as f32 - rank[0] as f32) * m;
        height(r + (1.0 - r) * self.leader, self.floor) * self.rise
    }
}

struct Piece {
    from: Vec2,
    to: Vec2,
    t0: f32,
    t1: f32,
    rank: [u16; 2],
}

/// The walk, cut where either subject changes rank, so it lies flat on every terrace.
pub struct Route {
    pieces: Vec<Piece>,
}

impl Route {
    pub fn new(all: &[Country], subjects: [Subject; 2], from: Weights, to: Weights) -> Self {
        let mut cuts: Vec<f64> = (0..=24).map(|i| i as f64 / 24.0).collect();
        for s in subjects {
            cuts.extend(path_crossings(all, s.id, from, to).iter().map(|c| c.t));
        }
        cuts.sort_by(f64::total_cmp);
        let pieces = cuts
            .windows(2)
            .filter(|w| w[1] - w[0] > 1e-7)
            .map(|w| {
                let mid = lerp(from, to, (w[0] + w[1]) / 2.0);
                Piece {
                    from: to_ground(lerp(from, to, w[0])),
                    to: to_ground(lerp(from, to, w[1])),
                    t0: w[0] as f32,
                    t1: w[1] as f32,
                    rank: subjects.map(|s| rank_of(all, &s, mid)),
                }
            })
            .collect();
        Self { pieces }
    }

    fn emit(&self, out: &mut Vec<PropVertex>, blend: &Blend, walked: f32) {
        let Some(first) = self.pieces.first() else {
            return;
        };
        let dir = (self.pieces.last().unwrap_or(first).to - first.from).normalize_or_zero();
        let side = dir.perp();
        let mut before = None;
        for p in &self.pieces {
            let y = blend.height((p.from + p.to) / 2.0, p.rank) + 0.0025;
            let done = p.t0 < walked;
            let color = if done { paint(YOU, 0.0) } else { paint(INK, 0.0) };
            let w = side * if done { 0.011 } else { 0.0035 };
            if let Some(h) = before {
                let q = p.from + dir * 0.001;
                quad(out, [on_ground(q - w, h), on_ground(q + w, h), on_ground(q + w, y), on_ground(q - w, y)], color);
            }
            let end =
                if done && p.t1 > walked { p.from + (p.to - p.from) * ((walked - p.t0) / (p.t1 - p.t0)) } else { p.to };
            quad(
                out,
                [on_ground(p.from - w, y), on_ground(p.from + w, y), on_ground(end + w, y), on_ground(end - w, y)],
                color,
            );
            before = Some(y);
        }
    }
}

fn quad(out: &mut Vec<PropVertex>, p: [Vec3; 4], color: [f32; 4]) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
    let v = |i: usize| PropVertex { pos: p[i].into(), normal: n.into(), color };
    out.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
}

fn post(out: &mut Vec<PropVertex>, at: Vec2, y0: f32, y1: f32, r: f32, color: [f32; 4]) {
    let ring = [Vec2::new(-r, -r), Vec2::new(r, -r), Vec2::new(r, r), Vec2::new(-r, r)];
    for i in 0..4 {
        let (a, b) = (at + ring[i], at + ring[(i + 1) % 4]);
        quad(out, [on_ground(b, y0), on_ground(a, y0), on_ground(a, y1), on_ground(b, y1)], color);
    }
    quad(out, [3, 2, 1, 0].map(|i| on_ground(at + ring[i], y1)), color);
}

fn disc(out: &mut Vec<PropVertex>, c: Vec3, r: f32, up: Vec3, color: [f32; 4]) {
    let (u, v) = up.any_orthonormal_pair();
    const N: usize = 28;
    let p = |i: usize| {
        let (s, k) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
        c + (u * k + v * s) * r
    };
    for i in 0..N {
        out.extend([c, p(i + 1), p(i)].map(|v| PropVertex { pos: v.into(), normal: up.into(), color }));
    }
}

fn ball(out: &mut Vec<PropVertex>, c: Vec3, r: f32, color: [f32; 4]) {
    const N: usize = 20;
    const M: usize = 12;
    let p = |i: usize, j: usize| {
        let (st, ct) = (std::f32::consts::PI * j as f32 / M as f32).sin_cos();
        let (sp, cp) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
        Vec3::new(cp * st, ct, sp * st)
    };
    for i in 0..N {
        for j in 0..M {
            for (a, b) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j), (i + 1, j + 1), (i, j + 1)] {
                let n = p(a, b);
                out.push(PropVertex { pos: (c + n * r).into(), normal: n.into(), color });
            }
        }
    }
}

/// Where the rod stands: just outside the state corner.
pub fn rod() -> Vec2 {
    CORNERS[0] + Vec2::new(0.0, 0.13)
}

pub struct Markers<'a> {
    pub route: Option<&'a Route>,
    pub walked: f32,
    /// Marker of the user: ground point and rank of both subjects there.
    pub you: Vec2,
    pub you_rank: [u16; 2],
    pub published: Vec2,
    pub published_rank: [u16; 2],
    pub rod: bool,
    /// Direction from the model to the camera.
    pub view: Vec3,
}

pub const PIN: f32 = 0.17;
pub const POLE: f32 = 0.30;
/// The same marker seen from farther away.
pub const RANGE_PIN: f32 = 0.24;

/// Where the rod stands when several reliefs share the stage: always left of them, as the camera sees it.
pub fn range_rod(yaw: f32) -> Vec2 {
    let (sin, cos) = yaw.sin_cos();
    SEATS[2] + Vec2::new(-cos, sin) * 1.95
}

/// Head of a marker. A light ring keeps it visible on every ground, the same as on the sliders.
fn head(out: &mut Vec<PropVertex>, at: Vec3, size: f32, view: Vec3) {
    ball(out, at, 0.036 * size, paint(YOU, 0.75));
    disc(out, at - view * 0.03 * size, 0.047 * size, view, paint(CHALK, 0.0));
}

/// The rod: a tick for every tenth rank, a longer one for every twentieth.
fn measure(out: &mut Vec<PropVertex>, at: Vec2, blend: &Blend) {
    post(out, at, 0.0, height(1.0, blend.floor) * blend.rise, 0.0045, paint(CHALK, 0.4));
    for rank in (0..=19).map(|i| i * 10).filter(|r| (*r as f32) <= blend.floor).map(|r| r.max(1)) {
        let w = if rank % 20 == 0 || rank == 1 { 0.04 } else { 0.02 };
        let y = height(rank as f32, blend.floor) * blend.rise;
        post(out, at, y - 0.0015, y + 0.0015, w * 0.42, paint(CHALK, 0.0));
    }
}

/// One marker on each of several reliefs and a common rod. `feet` are points on the surfaces.
pub fn build_range(feet: &[Vec3], rod: Option<Vec2>, view: Vec3, blend: &Blend) -> Vec<PropVertex> {
    let mut out = Vec::with_capacity(6000);
    for &p in feet {
        let at = Vec2::new(p.x, p.z);
        post(&mut out, at, p.y, p.y + RANGE_PIN * blend.rise, 0.011, paint(YOU, 0.6));
        head(&mut out, p + Vec3::Y * (RANGE_PIN * blend.rise + 0.004), 1.8, view);
    }
    if let Some(at) = rod.filter(|_| blend.rise > 0.3) {
        measure(&mut out, at, blend);
    }
    out
}

/// Vertices, and how many of them at the start belong to the route.
pub fn build(m: &Markers, blend: &Blend) -> (Vec<PropVertex>, u32) {
    let mut out = Vec::with_capacity(6000);
    if let Some(r) = m.route {
        r.emit(&mut out, blend, m.walked);
    }
    let route = out.len() as u32;
    let y = blend.height(m.you, m.you_rank);
    post(&mut out, m.you, y, y + PIN * blend.rise, 0.006, paint(YOU, 0.6));
    head(&mut out, on_ground(m.you, y + PIN * blend.rise + 0.004), 1.0, m.view);

    let y = blend.height(m.published, m.published_rank);
    let pole = POLE * blend.rise;
    post(&mut out, m.published, y, y + pole, 0.0045, paint(CHALK, 0.5));
    // A plate under the pole, so the place is visible from above too.
    disc(&mut out, on_ground(m.published, y + 0.0032), 0.026, Vec3::Y, paint(INK, 0.0));
    disc(&mut out, on_ground(m.published, y + 0.0040), 0.018, Vec3::Y, paint(CHALK, 0.0));
    let (p, h) = (m.published, y + pole);
    let tip = Vec2::new(0.13, 0.05);
    for s in [1.0, -1.0] {
        let color = paint(CHALK, 0.35);
        let tri = [on_ground(p, h), on_ground(p, h - 0.09), on_ground(p + tip, h - 0.045)];
        let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or(Vec3::Y) * s;
        let order = if s > 0.0 { [0, 1, 2] } else { [0, 2, 1] };
        out.extend(order.map(|i| PropVertex { pos: tri[i].into(), normal: n.into(), color }));
    }

    if m.rod {
        measure(&mut out, rod(), blend);
    }
    (out, route)
}

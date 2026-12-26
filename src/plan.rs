//! The same terrain as a flat drawing. It is in the HTML before any script runs,
//! and it stays as the full alternative to the 3D view.

use std::collections::BTreeMap;
use std::fmt::Write;
use terraces_core::{Country, Step, Subject, Terrain, Weights, leaders, score};

/// Must match the ground plane of the relief: state at the bottom.
const X: [f64; 3] = [500.0, 60.0, 940.0];
const Y: [f64; 3] = [812.0, 50.0, 50.0];
pub const VIEW_BOX: &str = "0 0 1000 870";

pub fn xy(w: Weights) -> (f64, f64) {
    ((0..3).map(|i| X[i] * w[i]).sum(), (0..3).map(|i| Y[i] * w[i]).sum())
}

/// Weights under a point of the drawing.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn weights_at(x: f64, y: f64) -> Weights {
    let s = (y - Y[1]) / (Y[0] - Y[1]);
    let r = (x - X[1] - s * (X[0] - X[1])) / (X[2] - X[1]);
    [s, 1.0 - s - r, r]
}

type Ramp = [[f64; 3]; 5];
/// Ranks where the colours below stand. Linear light, the same numbers as in the shader.
const AT: [f64; 5] = [1.0, 20.0, 60.0, 120.0, 196.0];
/// Published sheets.
const OLD: Ramp =
    [[0.940, 0.925, 0.760], [0.640, 0.760, 0.480], [0.235, 0.480, 0.340], [0.060, 0.210, 0.215], [0.018, 0.070, 0.090]];
/// Sheets added by a reform. Told from the published ones at every height, also with colour vision deficiency.
const NEW: Ramp =
    [[1.003, 0.392, 0.254], [0.940, 0.279, 0.146], [0.762, 0.143, 0.055], [0.533, 0.073, 0.025], [0.302, 0.039, 0.016]];

/// Colour of a sheet. `light` is the brightness of the surface, 1 for a lit terrace.
pub fn tone(rank: f64, fresh: bool, light: f64) -> [u8; 3] {
    let ramp = if fresh { &NEW } else { &OLD };
    let i = (1..4).find(|&i| rank < AT[i]).unwrap_or(4);
    let t = ((rank - AT[i - 1]) / (AT[i] - AT[i - 1])).clamp(0.0, 1.0);
    std::array::from_fn(|k| {
        let v = ((ramp[i - 1][k] + (ramp[i][k] - ramp[i - 1][k]) * t) * 0.91 * light).clamp(0.0, 1.0);
        let e = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (e * 255.0).round() as u8
    })
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn ramp(rank: f64) -> String {
    hex(tone(rank, false, 1.0))
}

pub fn fresh(rank: f64) -> String {
    hex(tone(rank, true, 1.0))
}

fn ring(out: &mut String, points: &[Weights]) {
    for (i, p) in points.iter().enumerate() {
        let (x, y) = xy(*p);
        let _ = write!(out, "{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" });
    }
    out.push('Z');
}

/// Border of an area as path data.
pub fn outline(points: &[Weights]) -> String {
    let mut d = String::new();
    ring(&mut d, points);
    d
}

/// Terraces of one country as SVG markup, before and after a reform.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawing {
    pub fills: String,
    /// Ground lifted by at least one place, as path data.
    pub hatch: String,
    pub lines: String,
}

impl Drawing {
    pub fn new(all: &[Country], before: usize, after: Subject) -> Self {
        let t = Terrain::pair(all, before, after);
        let mut out = Self::default();
        // Lifted ground is a separate colour of the same rank.
        let mut fills: BTreeMap<(u16, bool), String> = BTreeMap::new();
        let (mut thin, mut tenth) = (String::new(), String::new());
        for f in &t.faces {
            let lifted = f.rank[1] < f.rank[0];
            ring(fills.entry((f.rank[1], lifted)).or_default(), &f.points);
            if lifted {
                ring(&mut out.hatch, &f.points);
            }
            let mid = f.centroid();
            for (i, e) in f.edges.iter().enumerate() {
                let Step::Rival { layer, rival } = *e else { continue };
                // Terraces of the published country are gone once the scores have moved.
                if t.subjects[0] != t.subjects[1] && layer == 0 {
                    continue;
                }
                // Each edge has two faces. Draw it from the upper one only.
                if score(&all[rival as usize].poles, mid) > score(&after.poles, mid) {
                    continue;
                }
                let ((x0, y0), (x1, y1)) = (xy(f.points[i]), xy(f.points[(i + 1) % f.points.len()]));
                let line = if f.rank[1].is_multiple_of(10) { &mut tenth } else { &mut thin };
                let _ = write!(line, "M{x0:.1} {y0:.1}L{x1:.1} {y1:.1}");
            }
        }
        for ((rank, lifted), d) in &fills {
            let c = if *lifted { fresh(f64::from(*rank)) } else { ramp(f64::from(*rank)) };
            let _ = write!(out.fills, r#"<path d="{d}" fill="{c}" stroke="{c}" stroke-width=".6"/>"#);
        }
        let _ = write!(out.lines, r#"<path class="thin" d="{thin}"/><path class="tenth" d="{tenth}"/>"#);
        out
    }
}

/// Colours of the first places. Checked for colour vision deficiency on this ground.
pub const LEADER_TINTS: [u32; 3] = [0x4f8fe6, 0xb98a12, 0xc75a9c];

/// Who is first where, as SVG markup with names on the areas.
pub fn first_places(all: &[Country]) -> String {
    let mut out = String::new();
    for (l, tint) in leaders(all).iter().zip(LEADER_TINTS) {
        let mut d = String::new();
        ring(&mut d, &l.points);
        let _ = write!(out, r##"<path d="{d}" fill="#{tint:06x}"/>"##);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawing_round_trip() {
        for w in [[0.3, 0.55, 0.15], [1.0, 0.0, 0.0], [0.1, 0.2, 0.7]] {
            let (x, y) = xy(w);
            assert!(weights_at(x, y).iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-9));
        }
    }

    #[test]
    fn ramps_only_get_darker() {
        for color in [ramp, fresh] {
            let light = |r: f64| {
                let h = color(r);
                (0..3).map(|i| u32::from_str_radix(&h[1 + 2 * i..3 + 2 * i], 16).unwrap()).sum::<u32>()
            };
            assert!((1..196).all(|r| light(f64::from(r)) >= light(f64::from(r + 1))));
        }
    }

    /// The flat map and the relief must not drift apart in colour.
    #[test]
    fn shader_uses_the_same_colours() {
        let shader = include_str!("../crates/relief/src/relief.wgsl");
        for stop in OLD.iter().chain(&NEW) {
            let v = format!("vec3<f32>({:.3}, {:.3}, {:.3})", stop[0], stop[1], stop[2]);
            assert!(shader.contains(&v), "{v}");
        }
    }

    /// New ground gets its own colours and a hatch; the rest looks as before.
    #[test]
    fn drawing_marks_new_ground() {
        let all = terraces_core::countries();
        let r = terraces_core::Reform::none(terraces_core::find("Uzbekistan").unwrap());
        let plain = Drawing::new(all, r.id, r.subject());
        assert!(plain.hatch.is_empty());
        assert!(!plain.fills.contains(&fresh(45.0)));
        let r = r.raise(1, 50.0);
        let after = Drawing::new(all, r.id, r.subject());
        let t = Terrain::pair(all, r.id, r.subject());
        let lifted = t.faces.iter().filter(|f| f.rank[1] < f.rank[0]).count();
        assert_eq!(after.hatch.matches('Z').count(), lifted);
        assert!(after.fills.contains(&fresh(45.0)));
        assert!(!after.lines.is_empty() && after.lines != plain.lines);
    }

    #[test]
    fn markup_size() {
        let all = terraces_core::countries();
        for n in ["United States", "France", "Uzbekistan", "Israel"] {
            println!("{n}: {} KB", {
                let d =
                    Drawing::new(all, terraces_core::find(n).unwrap(), Subject::from(terraces_core::find(n).unwrap()));
                (d.fills.len() + d.lines.len()) / 1024
            });
        }
    }
}

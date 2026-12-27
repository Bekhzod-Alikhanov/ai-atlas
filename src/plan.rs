//! The same terrain as a flat drawing. It is in the HTML before any script runs,
//! and it stays as the full alternative to the 3D view.

use atlas_core::{Country, Step, Subject, Terrain, Weights, centre_of, leaders, score};
use std::collections::BTreeMap;
use std::fmt::Write;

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
/// The same ranks for the key beside the map.
pub const TONES: [u16; 5] = [1, 20, 60, 120, 196];
/// Plaster: white at rank 1, greyer with every sheet down.
const PLASTER: Ramp =
    [[1.050, 1.040, 1.010], [0.700, 0.685, 0.650], [0.355, 0.345, 0.325], [0.145, 0.140, 0.132], [0.048, 0.046, 0.043]];
/// Colour of a sheet. `light` is the brightness of the surface, 1 for a lit terrace.
pub fn tone(rank: f64, light: f64) -> [u8; 3] {
    let i = (1..4).find(|&i| rank < AT[i]).unwrap_or(4);
    let t = ((rank - AT[i - 1]) / (AT[i] - AT[i - 1])).clamp(0.0, 1.0);
    std::array::from_fn(|k| {
        let v = ((PLASTER[i - 1][k] + (PLASTER[i][k] - PLASTER[i - 1][k]) * t) * 0.91 * light).clamp(0.0, 1.0);
        let e = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (e * 255.0).round() as u8
    })
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn ramp(rank: f64) -> String {
    hex(tone(rank, 1.0))
}

fn ring(out: &mut String, points: &[Weights]) {
    for (i, p) in points.iter().enumerate() {
        let (x, y) = xy(*p);
        let _ = write!(out, "{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" });
    }
    out.push('Z');
}

/// Terraces of one country as SVG markup, and what they say about its ranks. Working them out is the heaviest step of
/// the page, so everything that needs them takes them from here.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawing {
    pub fills: String,
    pub lines: String,
    /// Best and worst rank under any mix.
    pub range: (u16, u16),
    /// Rank level of the ground of the relief.
    pub floor: u16,
}

impl Drawing {
    pub fn new(all: &[Country], who: usize) -> Self {
        let t = Terrain::single(all, who);
        let own = Subject::from(who);
        let mut out = Self { range: t.limits(all), floor: t.floor(0), ..Self::default() };
        let mut fills: BTreeMap<u16, String> = BTreeMap::new();
        let (mut thin, mut tenth) = (String::new(), String::new());
        for f in &t.faces {
            ring(fills.entry(f.rank[1]).or_default(), &f.points);
            let mid = f.centroid();
            for (i, e) in f.edges.iter().enumerate() {
                let Step::Rival { rival, .. } = *e else { continue };
                // Each edge has two faces. Draw it from the upper one only.
                if score(&all[rival as usize].poles, mid) > score(&own.poles, mid) {
                    continue;
                }
                let ((x0, y0), (x1, y1)) = (xy(f.points[i]), xy(f.points[(i + 1) % f.points.len()]));
                let line = if f.rank[1].is_multiple_of(10) { &mut tenth } else { &mut thin };
                let _ = write!(line, "M{x0:.1} {y0:.1}L{x1:.1} {y1:.1}");
            }
        }
        for (rank, d) in &fills {
            let c = ramp(f64::from(*rank));
            let _ = write!(out.fills, r#"<path d="{d}" fill="{c}" stroke="{c}" stroke-width=".6"/>"#);
        }
        let _ = write!(out.lines, r#"<path class="thin" d="{thin}"/><path class="tenth" d="{tenth}"/>"#);
        out
    }
}

/// Where each of the leaders is first: its number in the table, the border as path data, a place for the name.
pub fn first_places(all: &[Country]) -> Vec<(usize, String, (f64, f64), f64)> {
    leaders(all)
        .iter()
        .map(|l| {
            let mut d = String::new();
            ring(&mut d, &l.points);
            (l.country, d, xy(centre_of(&l.points)), l.share)
        })
        .collect()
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
        let light = |r: u16| tone(f64::from(r), 1.0).iter().map(|v| u32::from(*v)).sum::<u32>();
        assert!((1..196).all(|r| light(r) >= light(r + 1)));
    }

    /// The flat map and the relief must not drift apart in colour.
    #[test]
    fn shader_uses_the_same_colours() {
        let shader = include_str!("../crates/relief/src/relief.wgsl");
        for stop in &PLASTER {
            let v = format!("vec3<f32>({:.3}, {:.3}, {:.3})", stop[0], stop[1], stop[2]);
            assert!(shader.contains(&v), "{v}");
        }
    }

    #[test]
    fn a_drawing_shows_every_rank_of_the_country() {
        let all = atlas_core::countries();
        let uz = atlas_core::find("Uzbekistan").unwrap();
        let d = Drawing::new(all, uz);
        let (lo, hi) = Terrain::single(all, uz).range(0);
        assert_eq!((lo, hi), (15, 80));
        assert!(d.fills.contains(&ramp(15.0)) && d.fills.contains(&ramp(80.0)) && !d.fills.contains(&ramp(1.0)));
        assert!(!d.lines.is_empty());
        assert_eq!((d.range, d.floor), ((15, 80), 80));
    }

    /// The page takes the ranks from the drawing and does not work them out again.
    #[test]
    fn a_drawing_knows_the_limits_of_every_country() {
        let all = atlas_core::countries();
        for i in 0..all.len() {
            let d = Drawing::new(all, i);
            assert_eq!(d.range, atlas_core::rank_range(i), "{}", all[i].name);
            assert_eq!(d.floor, Terrain::single(all, i).floor(0), "{}", all[i].name);
        }
    }
}

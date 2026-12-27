//! The relief as flat coloured polygons, for paper. No graphics card is needed.

use crate::camera::{Camera, project};
use crate::{CORNERS, height, on_ground, to_ground, to_weights};
use atlas_core::{Country, Step, Subject, Terrain, score};
use glam::{Vec2, Vec3};

/// Light from the upper left, the same as on the stage.
const SUN: Vec3 = Vec3::new(-0.62, 0.72, 0.30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A flat terrace.
    Top,
    /// Side of one sheet.
    Wall,
    /// Upper edge of every tenth sheet, an open line.
    Line,
}

/// One polygon of the picture. Points run from 0 to 1, from the top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub kind: Kind,
    pub points: Vec<Vec2>,
    pub rank: u16,
    /// Brightness of the surface; 1 is a lit terrace.
    pub light: f32,
}

/// Brightness of a wall that looks along `normal`.
fn wall_light(normal: Vec2) -> f32 {
    let sun = SUN.normalize();
    let direct = (normal.x * sun.x + normal.y * sun.z).max(0.0);
    (0.40 + 0.10 * normal.y + 0.85 * direct) * 0.94
}

/// Pieces of the relief from the farthest to the nearest.
pub fn draw(all: &[Country], who: Subject, floor: u16, cam: &Camera, aspect: f32) -> Vec<Piece> {
    let t = Terrain::single(all, who);
    let vp = cam.view_proj(aspect);
    let eye = cam.eye();
    let eye = Vec2::new(eye.x, eye.z);
    let up = |rank: u16| height(f32::from(rank), f32::from(floor));
    let at = |p: Vec2, y: f32| project(&vp, on_ground(p, y)).unwrap_or_default();
    // Outward direction of an edge, when the edge is seen from its front.
    let front = |p: Vec2, q: Vec2, c: Vec2| {
        let n = (q - p).perp().normalize_or_zero();
        let n = if n.dot(c - p) > 0.0 { -n } else { n };
        (n.dot(eye - p) > 0.0).then_some(n)
    };
    let mut out = Vec::new();
    // Parts of the visible sides: which side, from where to where, the rank.
    let mut rim: [Vec<(f32, f32, u16)>; 3] = Default::default();
    for i in t.back_to_front(all, to_weights(eye)) {
        let face = &t.faces[i];
        let pts: Vec<Vec2> = face.points.iter().map(|w| to_ground(*w)).collect();
        let c = pts.iter().sum::<Vec2>() / pts.len() as f32;
        let mid = face.centroid();
        let now = face.rank[0];
        let mut lines = Vec::new();
        for (k, edge) in face.edges.iter().enumerate() {
            let (p, q) = (pts[k], pts[(k + 1) % pts.len()]);
            match *edge {
                Step::Rim => {
                    // The side of the map where this weight is zero.
                    let (a, b) = (face.points[k], face.points[(k + 1) % pts.len()]);
                    let side = (0..3).min_by(|&x, &y| (a[x] + b[x]).total_cmp(&(a[y] + b[y]))).unwrap_or(0);
                    let along = |w: [f64; 3]| w[(side + 1) % 3] as f32;
                    let (s, e) = (along(a).min(along(b)), along(a).max(along(b)));
                    rim[side].push((s, e, now));
                }
                Step::Rival { rival, .. } => {
                    if score(&all[rival as usize].poles, mid) > score(&who.poles, mid) {
                        continue;
                    }
                    if let Some(n) = front(p, q, c) {
                        out.push(Piece {
                            kind: Kind::Wall,
                            points: vec![at(p, up(now)), at(q, up(now)), at(q, up(now + 1)), at(p, up(now + 1))],
                            rank: now,
                            light: wall_light(n),
                        });
                    }
                    if now.is_multiple_of(10) {
                        lines.push((p, q));
                    }
                }
            }
        }
        let points = pts.iter().map(|p| at(*p, up(now))).collect();
        out.push(Piece { kind: Kind::Top, points, rank: now, light: 1.0 });
        for (p, q) in lines {
            let points = vec![at(p, up(now)), at(q, up(now))];
            out.push(Piece { kind: Kind::Line, points, rank: now, light: 1.0 });
        }
    }
    // Nothing stands in front of the sides, so they come last, sheet by sheet.
    for (side, mut parts) in rim.into_iter().enumerate() {
        let (from, to) = (CORNERS[(side + 2) % 3], CORNERS[(side + 1) % 3]);
        let Some(n) = front(from, to, Vec2::ZERO) else { continue };
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for rank in 1..=floor {
            let mut run: Option<(f32, f32)> = None;
            let mut strip = |(s, e): (f32, f32)| {
                let (p, q) = (from.lerp(to, s), from.lerp(to, e));
                let (hi, lo) = (up(rank), up(rank + 1));
                let points = vec![at(p, hi), at(q, hi), at(q, lo), at(p, lo)];
                out.push(Piece { kind: Kind::Wall, points, rank, light: wall_light(n) });
            };
            for &(s, e, now) in &parts {
                let here = (now <= rank).then_some((s, e));
                run = match (run, here) {
                    (Some(r), Some(h)) if (h.0 - r.1).abs() < 1e-4 => Some((r.0, h.1)),
                    (r, h) => {
                        if let Some(r) = r {
                            strip(r);
                        }
                        h
                    }
                };
            }
            if let Some(r) = run {
                strip(r);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::{countries, find, rank_of};

    const ASPECT: f32 = 1.5;

    fn view(yaw: f32) -> Camera {
        Camera { yaw, pitch: 0.52, dist: 5.7, target: Vec3::new(0.0, 0.36, 0.16), shift: Vec2::ZERO, lens: 1.0 }
    }

    fn inside(poly: &[Vec2], p: Vec2) -> bool {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                odd = !odd;
            }
        }
        odd
    }

    /// Sheet seen at a screen point, found by walking along the ray in small steps.
    fn seen(all: &[Country], who: &Subject, floor: u16, cam: &Camera, at: Vec2) -> Option<f32> {
        let inv = cam.view_proj(ASPECT).inverse();
        let ndc = Vec2::new(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0);
        let (a, b) = (inv.project_point3(ndc.extend(0.0)), inv.project_point3(ndc.extend(1.0)));
        let d = (b - a).normalize();
        let top = height(1.0, f32::from(floor));
        let (from, to) = ((top + 1e-4 - a.y) / d.y, -a.y / d.y);
        (0..=6000).find_map(|i| {
            let p = a + d * (from + (to - from) * i as f32 / 6000.0);
            let w = to_weights(Vec2::new(p.x, p.z));
            let solid = w.iter().all(|v| *v >= 0.0) && p.y <= height(f32::from(rank_of(all, who, w)), f32::from(floor));
            solid.then(|| f32::from(floor) + 1.0 - p.y / crate::STEP)
        })
    }

    /// The last polygon painted at a point is the surface that a ray meets first.
    #[test]
    fn painting_order_hides_what_is_hidden() {
        let all = countries();
        for (name, yaw) in [("United States", -1.02), ("Uzbekistan", -1.22), ("Israel", 0.98)] {
            let who = Subject::from(find(name).unwrap());
            let cam = view(yaw);
            let floor = Terrain::single(all, who.id).floor(0);
            let pieces = draw(all, who, floor, &cam, ASPECT);
            let (mut same, mut off, mut blank) = (0, 0, 0);
            for i in 0..28 {
                for j in 0..28 {
                    let at = Vec2::new((i as f32 + 0.37) / 28.0, (j as f32 + 0.61) / 28.0);
                    let painted = pieces.iter().rev().find(|p| p.kind != Kind::Line && inside(&p.points, at));
                    match (painted, seen(all, &who, floor, &cam, at)) {
                        (None, None) => blank += 1,
                        // A wall shows the sheet itself, a terrace its upper side.
                        (Some(p), Some(level)) if (f32::from(p.rank) - level).abs() <= 1.6 => same += 1,
                        _ => off += 1,
                    }
                }
            }
            println!("{}: {} pieces, same {same}, off {off}, blank {blank}", name, pieces.len());
            assert!(same > 100 && blank > 100, "the model is in the picture: {same} {blank}");
            // Points on an edge may fall on either side.
            assert!(off * 100 <= same, "{off} of {same} points show a wrong sheet");
        }
    }
}

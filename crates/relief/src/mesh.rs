use crate::to_ground;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use terraces_core::{Country, Step, Terrain, score};

/// Both subjects live in one vertex, so melting needs no second mesh.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub rank: [f32; 2],
    /// Distance to the edge this triangle belongs to. Zero on the edge.
    pub dist: f32,
    pub flags: u32,
}

pub const WALL: u32 = 1;
pub const RIM: u32 = 1 << 1;
/// Shifted left by the layer: 0 or 1.
pub const EDGE: u32 = 1 << 2;
pub const INDEX: u32 = 1 << 4;
pub const FOOT: u32 = 1 << 6;
/// The upper bits hold the rank of the first subject on this face: the height before a reform.
pub const WAS: u32 = 16;

/// Three bits for the place of this relief on a common stage; 0 is the middle.
pub const SEAT: u32 = 9;

pub fn seat(mesh: &mut [Vertex], place: u32) {
    for v in mesh {
        v.flags = v.flags & !(7 << SEAT) | (place & 7) << SEAT;
    }
}

/// Under the last sheet. Rim walls always reach the ground.
pub const BASE: f32 = 197.0;

pub fn build(all: &[Country], t: &Terrain) -> Vec<Vertex> {
    let single = t.subjects[0] == t.subjects[1];
    let mut out = Vec::with_capacity(t.faces.len() * 24);
    let mut pts: Vec<Vec2> = Vec::new();
    for face in &t.faces {
        pts.clear();
        pts.extend(face.points.iter().map(|w| to_ground(*w)));
        let c = pts.iter().sum::<Vec2>() / pts.len() as f32;
        let mid = face.centroid();
        let here = face.rank.map(f32::from);
        for (i, edge) in face.edges.iter().enumerate() {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            let dir = (q - p).normalize_or_zero();
            let dist = (c - p).perp_dot(dir).abs();
            let mut flags = u32::from(face.rank[0]) << WAS;
            // Rank on the other side. `None` when this face is not the upper side.
            let mut below = None;
            match *edge {
                Step::Rim => {
                    flags |= RIM;
                    below = Some([BASE; 2]);
                }
                Step::Rival { layer, rival } => {
                    let (layer, rival) = (layer as usize, rival as usize);
                    let ahead = score(&all[rival].poles, mid) > score(&t.subjects[layer].poles, mid);
                    let mut there = here;
                    let mut mark = |l: usize, ahead: bool| {
                        there[l] = here[l] + if ahead { -1.0 } else { 1.0 };
                        flags |= EDGE << l;
                        if here[l].min(there[l]) % 10.0 == 0.0 {
                            flags |= INDEX << l;
                        }
                        if ahead {
                            flags |= FOOT << l;
                        }
                    };
                    mark(layer, ahead);
                    if single {
                        mark(1, ahead);
                    } else if t.shared_line && rival == t.subjects[1 - layer].id {
                        mark(1 - layer, !ahead);
                    }
                    if !ahead {
                        below = Some(there);
                    }
                }
            }
            let v = |pos: Vec2, rank: [f32; 2], dist: f32, flags: u32| Vertex { pos: pos.into(), rank, dist, flags };
            out.extend([v(c, here, dist, flags), v(p, here, 0.0, flags), v(q, here, 0.0, flags)]);
            if let Some(low) = below {
                let f = flags | WALL;
                out.extend([
                    v(p, here, 0.0, f),
                    v(p, low, 1.0, f),
                    v(q, here, 0.0, f),
                    v(q, here, 0.0, f),
                    v(p, low, 1.0, f),
                    v(q, low, 1.0, f),
                ]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CORNERS, height, to_weights};
    use terraces_core::{OFFICIAL, Reform, countries, find, rank_at};

    #[test]
    fn ground_round_trip() {
        for w in [OFFICIAL, [1.0, 0.0, 0.0], [0.2, 0.3, 0.5]] {
            let back = to_weights(to_ground(w));
            assert!(w.iter().zip(back).all(|(a, b)| (a - b).abs() < 1e-6), "{w:?} {back:?}");
        }
        assert!((CORNERS[0].distance(CORNERS[1]) - 2.0).abs() < 1e-5);
        assert!((CORNERS[1].distance(CORNERS[2]) - 2.0).abs() < 1e-5);
    }

    /// Every flat triangle sits exactly at the rank computed from scratch, for both subjects.
    #[test]
    fn mesh_height_is_the_rank() {
        let all = countries();
        let (a, b) = (find("United States").unwrap(), find("France").unwrap());
        let mesh = build(all, &Terrain::pair(all, a, b));
        assert_eq!(mesh.len() % 3, 0);
        let mut tops = 0;
        for tri in mesh.chunks(3).filter(|t| t[0].flags & WALL == 0) {
            let c = tri.iter().map(|v| Vec2::from(v.pos)).sum::<Vec2>() / 3.0;
            let (p, q, r) = (Vec2::from(tri[0].pos), Vec2::from(tri[1].pos), Vec2::from(tri[2].pos));
            // Slivers are below the precision of f32 positions.
            if (q - p).perp_dot(r - p).abs() < 1e-6 {
                continue;
            }
            tops += 1;
            assert_eq!(tri[0].rank, [rank_at(all, a, to_weights(c)) as f32, rank_at(all, b, to_weights(c)) as f32]);
        }
        assert!(tops > 1500, "{tops}");
    }

    /// Inner walls are one sheet high. Rim walls reach the ground.
    #[test]
    fn walls_are_single_steps() {
        let all = countries();
        let t = Terrain::single(all, find("United States").unwrap());
        for v in build(all, &t).chunks(3).filter(|t| t[0].flags & WALL != 0) {
            let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v.rank[0]), h.max(v.rank[0])));
            if v[0].flags & RIM != 0 {
                assert_eq!(hi, BASE);
            } else {
                assert_eq!(hi - lo, 1.0);
            }
        }
        assert!((height(1.0, 80.0) - 80.0 * crate::STEP).abs() < 1e-6);
        assert_eq!(height(BASE, 80.0), 0.0, "the rim ends on the ground");
    }

    /// Several reliefs share one buffer; a seat moves a whole relief and changes nothing else.
    #[test]
    fn seat_is_the_only_change() {
        let all = countries();
        let plain = build(all, &Terrain::single(all, find("Kazakhstan").unwrap()));
        let mut seated = plain.clone();
        seat(&mut seated, 5);
        for (a, b) in plain.iter().zip(&seated) {
            assert_eq!((a.pos, a.rank, a.dist), (b.pos, b.rank, b.dist));
            assert_eq!(b.flags >> SEAT & 7, 5);
            assert_eq!(b.flags & !(7 << SEAT), a.flags);
        }
    }

    /// A line moves only the country it belongs to, also when one of the two is reformed.
    #[test]
    fn inner_walls_change_one_rank_unless_shared() {
        let all = countries();
        let (a, b) = (find("Uzbekistan").unwrap(), find("Kazakhstan").unwrap());
        let raised = Reform::none(a).raise(1, 70.0).subject();
        for (t, shared) in [(Terrain::pair(all, raised, b), 0), (Terrain::pair(all, a, b), 1)] {
            let mut double = 0;
            for tri in build(all, &t).chunks(3).filter(|t| t[0].flags & (WALL | RIM) == WALL) {
                let span = |l: usize| {
                    let r = tri.iter().map(|v| v.rank[l]);
                    r.clone().fold(f32::MIN, f32::max) - r.fold(f32::MAX, f32::min)
                };
                let (x, y) = (span(0), span(1));
                assert!(x + y == 1.0 || (x == 1.0 && y == 1.0), "{x} {y}");
                double += u32::from(x + y == 2.0);
            }
            assert_eq!(double.min(1), shared);
        }
    }

    /// Each vertex carries the rank before the change, so new sheets can be told from old ones.
    #[test]
    fn vertices_remember_the_rank_before() {
        let all = countries();
        let r = Reform::none(find("Uzbekistan").unwrap());
        let r = r.raise(1, r.pillars[1] + 20.0);
        let mesh = build(all, &Terrain::pair(all, r.id, r.subject()));
        let mut raised = 0;
        for tri in mesh.chunks(3) {
            let was = tri[0].flags >> WAS;
            assert!(tri.iter().all(|v| v.flags == tri[0].flags), "flat attribute");
            if tri[0].flags & WALL == 0 {
                assert_eq!(was as f32, tri[0].rank[0]);
                raised += u32::from(tri[0].rank[1] < tri[0].rank[0]);
            } else {
                assert!(tri.iter().any(|v| v.rank[0] == was as f32), "a wall belongs to its upper side");
            }
        }
        assert!(raised > 100, "{raised}");
    }

    /// Prints how long one rebuild takes. Run with `--nocapture`.
    #[test]
    fn rebuild_time() {
        let all = countries();
        for (name, k) in [("Uzbekistan", 1), ("Israel", 5), ("Namibia", 1)] {
            let r = Reform::none(find(name).unwrap());
            let r = r.raise(k, r.pillars[k] + 25.0);
            let t0 = std::time::Instant::now();
            for _ in 0..40 {
                std::hint::black_box(Terrain::pair(all, r.id, r.subject()));
            }
            let cut = t0.elapsed() / 40;
            let t = Terrain::pair(all, r.id, r.subject());
            let t0 = std::time::Instant::now();
            for _ in 0..40 {
                std::hint::black_box(build(all, &t));
            }
            println!("{name}: {} faces, cut {cut:?}, mesh {:?}", t.faces.len(), t0.elapsed() / 40);
        }
    }

    #[test]
    fn sizes() {
        let all = countries();
        for (a, b) in [("United States", "United States"), ("United States", "France"), ("United States", "Namibia")] {
            let t0 = std::time::Instant::now();
            let m = build(all, &Terrain::pair(all, find(a).unwrap(), find(b).unwrap()));
            println!("{a} / {b}: {} vertices, {} KB, {:?}", m.len(), m.len() * 24 / 1024, t0.elapsed());
        }
    }
}

use terraces_core::*;

fn id(name: &str) -> usize {
    find(name).unwrap_or_else(|| panic!("{name} missing"))
}

#[test]
fn data_is_complete() {
    let all = countries();
    assert_eq!(all.len(), 196);
    assert!(all.iter().flat_map(|c| c.pillars).all(|p| (0.0..=100.0).contains(&p)));
    assert!((PILLAR_WEIGHTS.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    for g in 0..3 {
        let w: f64 = GROUPS[g].iter().map(|&k| PILLAR_WEIGHTS[k]).sum();
        assert!((w - OFFICIAL[g]).abs() < 1e-12);
    }
}

/// Overall scores named in the text of the 2026 report.
#[test]
fn overall_matches_published_scores() {
    for (name, published) in [
        ("France", 80.77),
        ("United Kingdom", 79.56),
        ("Singapore", 75.28),
        ("China", 75.26),
        ("South Korea", 75.24),
        ("Spain", 74.45),
        ("Denmark", 73.19),
        ("Switzerland", 72.87),
        ("India", 68.70),
        ("Malaysia", 67.71),
        ("Brazil", 67.54),
        ("United Arab Emirates", 67.04),
        ("Norway", 66.93),
        ("Estonia", 65.01),
        ("Latvia", 64.91),
        ("Uruguay", 60.00),
        ("Peru", 54.91),
        ("Kenya", 52.26),
        ("El Salvador", 44.89),
        ("Armenia", 42.72),
        ("Zimbabwe", 37.90),
        ("Bosnia and Herzegovina", 33.66),
        ("Timor-Leste", 16.03),
        ("Afghanistan", 15.38),
        ("Haiti", 10.92),
        ("North Korea", 10.61),
        ("Eritrea", 8.56),
    ] {
        let c = &countries()[id(name)];
        assert!((overall(c) - published).abs() < 0.0101, "{name}: {} vs {published}", overall(c));
        assert!((overall(c) - score(&c.poles, OFFICIAL)).abs() < 1e-9, "poles lose nothing");
    }
}

/// 192 of 196 published ranks are reproduced. The other four are two neighbouring pairs
/// that differ by less than the rounding of the published pillar scores.
#[test]
fn ranks_match_the_report() {
    let all = countries();
    let mut off: Vec<_> =
        (0..all.len()).filter(|&i| rank_at(all, i, OFFICIAL) != all[i].published_rank).map(|i| all[i].name).collect();
    off.sort();
    assert_eq!(off, ["Antigua and Barbuda", "Belgium", "Nicaragua", "Poland"]);
}

#[test]
fn terraces_agree_with_brute_force() {
    let all = countries();
    for (a, b) in
        [("United States", "France"), ("Uzbekistan", "Kazakhstan"), ("China", "Israel"), ("Eritrea", "Tajikistan")]
    {
        let (a, b) = (id(a), id(b));
        for t in [Terrain::single(all, a), Terrain::pair(all, a, b)] {
            let area: f64 = t.faces.iter().map(Face::area).sum();
            assert!((area - 1.0).abs() < 1e-6, "faces cover the map: {area}");
            for f in &t.faces {
                assert_eq!(f.points.len(), f.edges.len());
                let c = f.centroid();
                assert_eq!(f.rank[0], rank_of(all, &t.subjects[0], c), "{:?}", f.points);
                assert_eq!(f.rank[1], rank_of(all, &t.subjects[1], c), "{:?}", f.points);
            }
        }
    }
}

/// Every edge says who overtakes whom. Check by stepping across it.
#[test]
fn edges_name_the_right_rival() {
    let all = countries();
    let us = id("United States");
    let t = Terrain::single(all, us);
    for f in &t.faces {
        let c = f.centroid();
        for (i, e) in f.edges.iter().enumerate() {
            let Step::Rival { rival, .. } = *e else {
                continue;
            };
            let (p, q) = (f.points[i], f.points[(i + 1) % f.points.len()]);
            let mid = lerp(p, q, 0.5);
            let gap = |w| score(&all[rival as usize].poles, w) - score(&all[us].poles, w);
            assert!(gap(mid).abs() < 1e-7, "edge lies on the line of {}", all[rival as usize].name);
            assert!(gap(c).abs() > gap(mid).abs());
        }
    }
}

#[test]
fn walk_adds_up() {
    let all = countries();
    let us = id("United States");
    let to = [1.0, 0.0, 0.0];
    let walk = path_crossings(all, us, OFFICIAL, to);
    assert_eq!(walk.last().unwrap().rank, rank_at(all, us, to));
    assert!(walk.windows(2).all(|w| w[0].t <= w[1].t));
}

#[test]
fn leaders_cover_the_map() {
    let all = countries();
    let l = leaders(all);
    assert!((l.iter().map(|x| x.share).sum::<f64>() - 1.0).abs() < 1e-9);
    assert_eq!(l.iter().map(|x| all[x.country].name).collect::<Vec<_>>(), ["France", "United States", "Germany"]);
}

#[test]
fn weights_stay_on_the_map() {
    let w = set_weight(OFFICIAL, 0, 0.9);
    assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!((w[1] / w[2] - OFFICIAL[1] / OFFICIAL[2]).abs() < 1e-9);
    assert!((set_weight([1.0, 0.0, 0.0], 0, 0.4).iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(normalise([0.0, 0.0, 0.0]), OFFICIAL);
}

/// Prints the numbers quoted in the interface. Run with `--nocapture`.
#[test]
fn report() {
    let all = countries();
    for n in ["United States", "France", "Uzbekistan", "Kazakhstan", "China", "Israel"] {
        let t0 = std::time::Instant::now();
        let t = Terrain::single(all, id(n));
        let dt = t0.elapsed();
        let low = t.lowest(0);
        println!("{n}: {:?} faces {} in {dt:?}, worst at {:.2?}", t.range(0), t.faces.len(), low.centroid());
    }
    let mut worst = (0, 0, 0);
    let t0 = std::time::Instant::now();
    let us = id("United States");
    for i in 0..all.len() {
        let f = Terrain::pair(all, us, i).faces.len();
        if f > worst.0 {
            worst = (f, us, i)
        }
    }
    println!("pairs with US: worst {} faces ({}), mean time {:?}", worst.0, all[worst.2].name, t0.elapsed() / 196);
    for l in leaders(all) {
        println!("leader {} {:.4}", all[l.country].name, l.share)
    }
    for to in [[1.0, 0.0, 0.0], [0.96, 0.0, 0.04]] {
        let w = path_crossings(all, us, OFFICIAL, to);
        println!("walk to {to:?}: {} crossings, end rank {}", w.len(), w.last().unwrap().rank);
        for c in w.iter().take(12) {
            println!("   t={:.3} {} {} -> {}", c.t, if c.overtakes { "+" } else { "-" }, all[c.rival].name, c.rank)
        }
    }
}

#[test]
fn route_reaches_the_rim() {
    let (rim, t) = route_through([0.65, 0.275, 0.075]).unwrap();
    assert!((rim[0] - 1.0).abs() < 1e-9 && (t - 0.5).abs() < 1e-9, "{rim:?} {t}");
    for w in [[0.1, 0.1, 0.8], [0.0, 1.0, 0.0], [0.33, 0.33, 0.34]] {
        let (rim, t) = route_through(w).unwrap();
        assert!(rim.iter().any(|v| *v < 1e-9), "on the rim: {rim:?}");
        let back = lerp(OFFICIAL, rim, t);
        assert!(w.iter().zip(back).all(|(a, b)| (a - b).abs() < 1e-9));
    }
    assert!(route_through(OFFICIAL).is_none());
}

/// Cells in front never come before the cells they may hide.
#[test]
fn cells_come_back_to_front() {
    let all = countries();
    let uz = id("Uzbekistan");
    let t = Terrain::pair(all, uz, Reform::none(uz).raise(1, 70.0).subject());
    // Outside the map, on the side of the state corner.
    let eye = [2.4, -0.9, -0.5];
    let order = t.back_to_front(all, eye);
    let mut seen = order.clone();
    seen.sort_unstable();
    assert!(seen.iter().copied().eq(0..t.faces.len()), "every cell once");
    let place: std::collections::HashMap<usize, usize> = order.iter().enumerate().map(|(p, &f)| (f, p)).collect();
    // Two neighbours share an edge; the one on the far side of it is painted first.
    let key = |p: &Weights| [(p[0] * 1e7).round() as i64, (p[1] * 1e7).round() as i64];
    let mut edges = std::collections::HashMap::new();
    let mut pairs = 0;
    for (i, f) in t.faces.iter().enumerate() {
        for k in 0..f.points.len() {
            let (p, q) = (f.points[k], f.points[(k + 1) % f.points.len()]);
            edges.insert((key(&q), key(&p)), i);
            let Some(&j) = edges.get(&(key(&p), key(&q))) else { continue };
            let side = |w: Weights| (q[1] - p[1]) * (w[2] - p[2]) - (q[2] - p[2]) * (w[1] - p[1]);
            let (mine, other, viewer) = (side(f.centroid()), side(t.faces[j].centroid()), side(eye));
            if viewer.abs() < 1e-6 || mine * other >= 0.0 {
                continue;
            }
            pairs += 1;
            assert_eq!(place[&i] > place[&j], mine * viewer > 0.0, "cells {i} and {j}");
        }
    }
    assert!(pairs > 1000, "{pairs}");
}

/// Papua New Guinea and Tonga have exactly the same engine score, so both share the rank.
#[test]
fn equal_scores_share_a_rank() {
    let all = countries();
    let engine = [0.0, 1.0, 0.0];
    let ranks = ["Papua New Guinea", "Tonga"].map(|n| rank_at(all, id(n), engine));
    assert_eq!(ranks, [162, 162]);
    // A corner is never worse than the worst terrace. With a tie it may be better than all of them.
    for i in 0..all.len() {
        let worst = Terrain::single(all, i).range(0).1;
        for w in [[1.0, 0.0, 0.0], engine, [0.0, 0.0, 1.0]] {
            assert!(rank_at(all, i, w) <= worst, "{} at {w:?}", all[i].name);
        }
    }
}

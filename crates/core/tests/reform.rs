//! Expected numbers come from a separate calculation in Python over the same table.
use atlas_core::*;

const INFRA: usize = 1;
const RESILIENCE: usize = 5;

fn id(name: &str) -> usize {
    find(name).unwrap_or_else(|| panic!("{name} missing"))
}

fn raised(name: &str, k: usize, by: f64) -> Reform {
    let r = Reform::none(id(name));
    r.raise(k, r.pillars[k] + by)
}

#[test]
fn ten_points_move_score_and_rank_by_the_published_formula() {
    let expected = [
        ("Uzbekistan", [(57.8335, 52), (60.0335, 45), (58.0335, 51), (58.0335, 51), (59.5335, 48), (58.5335, 50)]),
        ("Kazakhstan", [(59.7625, 47), (61.9625, 42), (59.9625, 46), (59.9625, 46), (61.4625, 42), (60.4625, 44)]),
    ];
    for (name, cases) in expected {
        for (k, (score, rank)) in cases.into_iter().enumerate() {
            let r = raised(name, k, 10.0);
            let got = (r.score(OFFICIAL), rank_of(countries(), &r.subject(), OFFICIAL));
            assert!((got.0 - score).abs() < 1e-9, "{name} pillar {k}: {got:?}");
            assert_eq!(got.1, rank, "{name} pillar {k}");
        }
    }
}

#[test]
fn a_pillar_never_leaves_its_range() {
    let r = Reform::none(id("Uzbekistan"));
    assert_eq!(r.raise(0, 250.0).pillars[0], 100.0);
    assert_eq!(r.raise(0, 10.0).pillars[0], 92.0, "a reform cannot go below the published score");
    assert_eq!(r.raise(0, f64::NAN).pillars[0], 92.0);
}

#[test]
fn no_reform_is_the_published_country() {
    let all = countries();
    for i in 0..all.len() {
        let r = Reform::none(i);
        assert!(r.is_none());
        assert_eq!(r.subject(), Subject::from(i));
        assert_eq!(rank_of(all, &r.subject(), OFFICIAL), rank_at(all, i, OFFICIAL));
    }
    assert!(!raised("Uzbekistan", INFRA, 0.5).is_none());
}

/// Every terrace of the pair agrees with a rank counted from scratch, before and after.
#[test]
fn reform_terrain_agrees_with_brute_force() {
    let all = countries();
    for (name, k) in [("Uzbekistan", INFRA), ("Kazakhstan", RESILIENCE), ("Eritrea", 0)] {
        let after = raised(name, k, 25.0).subject();
        let before = Subject::from(after.id);
        let t = Terrain::pair(all, before, after);
        let area: f64 = t.faces.iter().map(Face::area).sum();
        assert!((area - 1.0).abs() < 1e-6, "{area}");
        for f in &t.faces {
            let c = f.centroid();
            assert_eq!(f.rank, [rank_of(all, &before, c), rank_of(all, &after, c)], "{name}");
            assert!(f.rank[1] <= f.rank[0], "a higher score never costs a place");
        }
    }
}

/// The relief can melt from a reformed country into another one.
#[test]
fn reformed_country_pairs_with_another() {
    let all = countries();
    let a = raised("Uzbekistan", INFRA, 30.0).subject();
    let b = raised("Kazakhstan", RESILIENCE, 12.0).subject();
    for f in &Terrain::pair(all, a, b).faces {
        let c = f.centroid();
        assert_eq!(f.rank, [rank_of(all, &a, c), rank_of(all, &b, c)]);
    }
}

#[test]
fn pillar_weights_follow_the_marker() {
    for (k, published) in PILLAR_WEIGHTS.into_iter().enumerate() {
        assert!((pillar_weight(k, OFFICIAL) - published).abs() < 1e-12);
    }
    let w = [0.6, 0.1, 0.3];
    let all: [f64; 6] = std::array::from_fn(|k| pillar_weight(k, w));
    assert!((all.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    // One more point in a pillar moves the score by exactly its weight.
    let r = Reform::none(id("Kazakhstan"));
    for (k, weight) in all.into_iter().enumerate() {
        let one_up = r.raise(k, r.pillars[k] + 1.0);
        assert!((one_up.score(w) - r.score(w) - weight).abs() < 1e-9);
    }
}

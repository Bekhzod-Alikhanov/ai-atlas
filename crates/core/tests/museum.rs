//! The numbers behind the halls of the first page. Expected values come from the reports or from
//! the separate calculation in Python (tools/verify, docs/mockups/build_data.py).

use atlas_core::layout::swarm;
use atlas_core::{
    REGIONS, countries, find, median_score, past, rank_range, region_mean, region_members, region_of, search,
};

fn id(name: &str) -> usize {
    find(name).unwrap()
}

#[test]
fn regions_have_the_sizes_and_averages_of_the_report() {
    let told = [
        ("North America", 2, 79.2, 0.051),
        ("Western Europe", 24, 66.01, 0.011),
        ("Eastern Europe", 21, 53.71, 0.011),
        ("East Asia", 18, 50.02, 0.011),
        ("Middle East and North Africa", 20, 42.63, 0.011),
        ("South and Central Asia", 17, 42.62, 0.011),
        ("Latin America and the Caribbean", 33, 36.67, 0.011),
        // The report gives no average for this region.
        ("Sub-Saharan Africa", 48, 28.38, 0.011),
        ("Pacific", 13, 26.60, 0.011),
    ];
    for (r, (name, size, mean, near)) in told.into_iter().enumerate() {
        assert_eq!(REGIONS[r], name, "regions go from the highest average to the lowest");
        assert_eq!(region_members(r).len(), size, "{name}");
        assert!((region_mean(r) - mean).abs() < near, "{name}: {}", region_mean(r));
    }
    assert_eq!(REGIONS[region_of(id("Uzbekistan"))], "South and Central Asia");
    assert_eq!(REGIONS[region_of(id("Kosovo"))], "Eastern Europe");
}

#[test]
fn the_year_splits_into_new_weights_and_the_rest() {
    let p = |n| past(id(n)).map(|p| (p.rank, p.reweighted));
    assert_eq!(p("Uzbekistan"), Some((62, 64)));
    assert_eq!(p("Kazakhstan"), Some((58, 59)));
    assert_eq!(p("Kosovo"), None, "new in 2026");
    assert!(p("Naoero").is_some(), "Nauru in the table of 2025");
    let all = countries();
    let both: Vec<_> = (0..all.len()).filter_map(|i| past(i).map(|p| (all[i].published_rank, p))).collect();
    assert_eq!(both.len(), 195);
    assert_eq!(both.iter().filter(|(now, p)| now.abs_diff(p.rank) >= 10).count(), 86);
    assert_eq!(both.iter().filter(|(_, p)| p.reweighted.abs_diff(p.rank) >= 10).count(), 5);
}

#[test]
fn range_over_all_weights() {
    for (name, lo, hi) in [
        ("Uzbekistan", 15, 80),
        ("France", 1, 8),
        ("United Arab Emirates", 15, 109),
        ("Serbia", 4, 90),
        ("Namibia", 60, 155),
        ("Eritrea", 191, 196),
    ] {
        assert_eq!(rank_range(id(name)), (lo, hi), "{name}");
    }
    let mut widths: Vec<u16> = (0..countries().len()).map(rank_range).map(|(lo, hi)| hi - lo).collect();
    widths.sort_unstable();
    assert_eq!((widths[97], widths[98]), (34, 34), "the typical width");
}

#[test]
fn half_of_the_governments_score_forty_or_less() {
    assert!((median_score() - 40.18).abs() < 0.01, "{}", median_score());
}

#[test]
fn circles_of_a_swarm_never_overlap_and_keep_their_place() {
    let values: Vec<f64> = countries().iter().map(atlas_core::overall).collect();
    for r in [0.42, 0.68, 1.2] {
        let off = swarm(&values, r, f64::INFINITY);
        for i in 0..values.len() {
            for j in 0..i {
                let far = (values[i] - values[j]).hypot(off[i] - off[j]);
                assert!(far >= 2.0 * r - 1e-9, "{i} and {j} at radius {r}: {far}");
            }
        }
        let widest = off.iter().fold(0.0, |a: f64, b| a.max(b.abs()));
        assert!(widest < 18.0 * r, "the swarm stays compact: {widest} at radius {r}");
    }
}

#[test]
fn a_low_row_presses_the_swarm_together() {
    let zeros = [0.0; 16];
    let off = swarm(&zeros, 0.5, 2.0);
    assert!(off.iter().all(|y| y.abs() <= 2.0 + 1e-9));
    assert!(off.iter().any(|y| *y > 1.9) && off.iter().any(|y| *y < -1.5), "it uses the height it has: {off:?}");
}

#[test]
fn search_forgives_spelling() {
    let s = |q| search(q).map(|i| countries()[i].name);
    for (q, want) in [
        ("Uzbekistan", "Uzbekistan"),
        ("  kenya ", "Kenya"),
        ("uzb", "Uzbekistan"),
        ("USA", "United States"),
        ("United States of America", "United States"),
        ("uk", "United Kingdom"),
        ("uae", "United Arab Emirates"),
        ("cote d'ivoire", "Côte d'Ivoire"),
        ("Ivory Coast", "Côte d'Ivoire"),
        ("turkey", "Türkiye"),
        ("Vietnam", "Viet Nam"),
        ("guinea", "Guinea"),
        ("congo", "Congo"),
        ("Czech Republic", "Czechia"),
        ("nauru", "Naoero"),
        ("palestine", "State of Palestine"),
        ("south kor", "South Korea"),
    ] {
        assert_eq!(s(q), Some(want), "{q}");
    }
    assert_eq!(s(""), None);
    assert_eq!(s("Atlantis"), None);
}

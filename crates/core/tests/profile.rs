//! What the page of a country says. Expected values come from the dossier check and from Python.

use atlas_core::{countries, find, lost_points, overall, pillar_rank, region_rank, similar};

fn id(name: &str) -> usize {
    find(name).unwrap()
}

#[test]
fn ranks_of_single_pillars_and_of_the_region() {
    let uz = id("Uzbekistan");
    assert_eq!([0, 1, 2, 3, 4, 5].map(|k| pillar_rank(uz, k)), [11, 68, 34, 34, 61, 80]);
    assert_eq!(region_rank(uz), 4);
    assert_eq!(region_rank(id("India")), 1);
    assert_eq!(region_rank(id("Afghanistan")), 17);
    assert_eq!(region_rank(id("Canada")), 2);
}

#[test]
fn missing_points_add_up_to_a_hundred() {
    let want = [0.80, 18.07, 1.52, 1.59, 13.15, 7.84];
    for (got, want) in lost_points(id("Uzbekistan")).into_iter().zip(want) {
        assert!((got - want).abs() < 0.006, "{got} {want}");
    }
    for (i, c) in countries().iter().enumerate() {
        assert!((lost_points(i).iter().sum::<f64>() + overall(c) - 100.0).abs() < 1e-9, "{}", c.name);
    }
}

#[test]
fn similar_countries_stand_on_both_sides() {
    let all = countries();
    let names: Vec<&str> = similar(id("Uzbekistan"), 4).into_iter().map(|i| all[i].name).collect();
    assert_eq!(names, ["Ukraine", "Kazakhstan", "Türkiye", "Serbia"]);
    for (i, c) in all.iter().enumerate() {
        let near = similar(i, 4);
        assert!(near.len() == 4 && !near.contains(&i), "{}", c.name);
    }
}

//! Regions and the printed chapters of the report.

use atlas_core::*;

#[test]
fn our_averages_are_the_printed_ones() {
    // The authors add up scores with more digits than they print, so the last digit can differ.
    for (r, name) in REGIONS.iter().enumerate() {
        let c = chapter(r);
        assert!((region_mean(r) - c.average).abs() < 0.0101, "{}: {} against {}", name, region_mean(r), c.average);
        assert!(c.first_page < c.last_page);
    }
    assert_eq!((chapter(5).first_page, chapter(5).last_page), (77, 81));
    assert_eq!(chapter(7).average, 28.38);
}

/// The reference is a separate calculation in Python; the report prints 52.00 and 58.57 too (PDF pages 78 and 79).
#[test]
fn pillar_averages_of_regions_and_the_world() {
    let close = |a: f64, b: f64| assert!((a - b).abs() < 0.0051, "{a} is not {b}");
    close(region_pillar(5, 0), 52.00);
    close(region_pillar(5, 3), 58.57);
    close(region_pillar(1, 2), 83.23);
    close(region_pillar(8, 0), 12.67);
    close(world_pillar(5), 49.27);
    close(world_mean(), 42.17);
}

#[test]
fn every_region_has_an_address() {
    assert_eq!(find_region("south-and-central-asia"), Some(5));
    assert_eq!(find_region("pacific"), Some(8));
    assert_eq!(find_region("atlantis"), None);
    assert!((0..REGIONS.len()).all(|r| find_region(&slug(REGIONS[r])) == Some(r)));
}

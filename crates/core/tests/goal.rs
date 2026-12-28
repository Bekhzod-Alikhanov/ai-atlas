//! Expected numbers come from a separate calculation in Python over the same table.
use atlas_core::*;

fn id(name: &str) -> usize {
    find(name).unwrap_or_else(|| panic!("{name} missing"))
}

fn goal(me: &str, target: &str) -> Goal {
    Goal { me: id(me), target: id(target) }
}

#[test]
fn gaps_add_up_to_the_difference_of_scores() {
    let g = goal("Uzbekistan", "Viet Nam").gaps(OFFICIAL);
    for (got, want) in g.into_iter().zip([-0.2, 2.673, -1.205, 0.155, 0.855, 0.882]) {
        assert!((got - want).abs() < 1e-9, "{got} vs {want}");
    }
    let all = countries();
    for w in [OFFICIAL, [0.6, 0.1, 0.3], [0.0, 0.0, 1.0]] {
        for (me, target) in [("Uzbekistan", "Viet Nam"), ("France", "United States"), ("Eritrea", "Haiti")] {
            let g = goal(me, target);
            let gap = score(&all[g.target].poles, w) - score(&all[g.me].poles, w);
            assert!((g.gaps(w).iter().sum::<f64>() - gap).abs() < 1e-9);
        }
    }
}

#[test]
fn plans_match_the_reference() {
    let cases = [
        (
            goal("Uzbekistan", "Viet Nam"),
            [92.0, 48.68, 84.81, 84.13, 49.378, 47.74],
            [92.0, 45.9572, 84.81, 85.2063, 49.7649, 51.8232],
        ),
        (
            goal("Kazakhstan", "Estonia"),
            [92.0, 44.36, 78.96, 89.66, 61.42, 68.61],
            [97.3261, 44.2555, 78.96, 90.5551, 60.0205, 67.0039],
        ),
        (
            goal("France", "United States"),
            [98.0, 77.5983, 94.04, 95.52, 72.18, 84.5],
            [98.0, 75.5044, 94.04, 95.52, 74.6928, 84.5],
        ),
    ];
    for (g, shortest, even) in cases {
        for (way, want) in [(Way::Shortest, shortest), (Way::Even, even)] {
            let plan = g.plan(way, OFFICIAL).unwrap();
            for (got, want) in plan.pillars.into_iter().zip(want) {
                assert!((got - want).abs() < 6e-5, "{way:?} {:?} vs {want}", plan.pillars);
            }
        }
    }
    let points = goal("Uzbekistan", "Viet Nam").plan(Way::Shortest, OFFICIAL).unwrap().points();
    assert!((points - 10.898).abs() < 1e-3, "{points}");
}

/// For every country and every suggested goal both ways arrive just above the goal.
#[test]
fn every_plan_passes_its_goal() {
    let all = countries();
    let mut checked = 0;
    for me in 0..all.len() {
        for s in suggest_goals(all, me) {
            let g = Goal { me, target: s.country };
            for way in [Way::Shortest, Way::Even] {
                let plan = g.plan(way, OFFICIAL).expect("a suggested goal is ahead");
                let (mine, theirs) = (plan.score(OFFICIAL), score(&all[s.country].poles, OFFICIAL));
                assert!((mine - theirs - MARGIN).abs() < 1e-9, "{} {mine} {theirs}", all[me].name);
                assert!(rank_of(all, &plan.subject(), OFFICIAL) <= rank_at(all, s.country, OFFICIAL));
                checked += 1;
            }
        }
    }
    assert!(checked > 1000, "{checked}");
}

/// The goal itself shows that a level can be reached, so no pillar goes above it.
#[test]
fn plan_stays_within_what_the_goal_has_reached() {
    let all = countries();
    for me in 0..all.len() {
        for s in suggest_goals(all, me) {
            for way in [Way::Shortest, Way::Even] {
                let plan = Goal { me, target: s.country }.plan(way, OFFICIAL).unwrap();
                for k in 0..6 {
                    let (from, theirs) = (all[me].pillars[k], all[s.country].pillars[k]);
                    // The last hundredth of a point may need a hair more than the goal has.
                    let top = from.max(theirs) + MARGIN / PILLAR_WEIGHTS[k];
                    assert!((from..=top + 1e-9).contains(&plan.pillars[k]), "{} pillar {k}", all[me].name);
                }
            }
        }
    }
}

/// No other mix of raises with the same limits reaches the goal with fewer points.
#[test]
fn shortest_way_is_the_shortest() {
    let all = countries();
    let mut seed = 42u64;
    let mut random = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    for (me, target) in [("Uzbekistan", "Viet Nam"), ("Kazakhstan", "Estonia"), ("Peru", "Chile")] {
        let g = goal(me, target);
        let best = g.plan(Way::Shortest, OFFICIAL).unwrap().points();
        let need = g.gaps(OFFICIAL).iter().sum::<f64>() + MARGIN;
        let room: Vec<f64> = (0..6).map(|k| (all[g.target].pillars[k] - all[g.me].pillars[k]).max(0.0)).collect();
        // Raises are drawn around the size that is needed, so about half of them reach the goal.
        let most: f64 = room.iter().zip(PILLAR_WEIGHTS).map(|(r, w)| r * w).sum();
        let cut = (2.0 * (1.0 - need / most)).min(1.0);
        let mut tried = 0;
        for _ in 0..4000 {
            let part: Vec<f64> = room.iter().map(|r| r * (1.0 - cut * random())).collect();
            let gain: f64 = part.iter().zip(PILLAR_WEIGHTS).map(|(p, w)| p * w).sum();
            if gain >= need {
                tried += 1;
                // Scaled down to arrive exactly at the goal.
                assert!(part.iter().sum::<f64>() * need / gain >= best - 1e-9);
            }
        }
        assert!(tried > 1000, "{me}: {tried}");
    }
}

#[test]
fn plan_uses_the_weights_at_the_marker() {
    let g = goal("Uzbekistan", "Viet Nam");
    let w = [0.0, 0.2, 0.8];
    let plan = g.plan(Way::Shortest, w).unwrap();
    assert_eq!(plan.pillars[3], Reform::none(g.me).pillars[3], "a pillar without weight is not raised");
    assert!(plan.score(w) > score(&countries()[g.target].poles, w));
    // With state alone Uzbekistan is ahead already, so there is nothing to plan.
    assert!(g.plan(Way::Even, [1.0, 0.0, 0.0]).is_none());
}

#[test]
fn goals_are_the_most_alike_at_three_distances() {
    let all = countries();
    let names = |me: &str| suggest_goals(all, id(me)).iter().map(|s| all[s.country].name).collect::<Vec<_>>();
    assert_eq!(names("Uzbekistan"), ["Ukraine", "Viet Nam", "Czechia"]);
    assert_eq!(names("Kazakhstan"), ["Viet Nam", "Thailand", "Brazil"]);
    assert_eq!(names("Kyrgyzstan"), ["Sri Lanka", "Georgia", "Moldova"]);
    assert_eq!(names("France"), ["United States"]);
    assert!(names("United States").is_empty(), "nobody is ahead of the first country");
    let s = suggest_goals(all, id("Uzbekistan"))[1];
    assert!((s.gap - 3.16).abs() < 1e-9 && (s.distance - 6.862).abs() < 6e-4, "{s:?}");
}

/// Part of the way from the published scores to a plan, 0 to 1.
fn along(plan: &Reform, t: f64) -> Reform {
    let from = Reform::none(plan.id).pillars;
    Reform { id: plan.id, pillars: std::array::from_fn(|k| from[k] + (plan.pillars[k] - from[k]) * t) }
}

#[test]
fn the_way_names_everyone_who_is_passed() {
    let all = countries();
    let plan = goal("Uzbekistan", "Viet Nam").plan(Way::Even, OFFICIAL).unwrap();
    let events = plan.passed(all, OFFICIAL);
    assert_eq!(events.len(), 8, "from 52nd to 44th");
    assert_eq!(all[events.last().unwrap().rival].name, "Viet Nam");
    for e in &events {
        assert_eq!(rank_of(all, &along(&plan, e.t + 1e-6).subject(), OFFICIAL), e.rank);
        assert_eq!(rank_of(all, &along(&plan, e.t - 1e-6).subject(), OFFICIAL), e.rank + 1);
    }
}

#[test]
fn area_where_the_goal_is_ahead() {
    let all = countries();
    let g = goal("Uzbekistan", "Viet Nam");
    let (me, target) = (Subject::from(g.me), Subject::from(g.target));
    let area = ahead_area(&target, &me);
    let n = 300;
    let (mut hit, mut total) = (0.0, 0.0);
    for i in 0..n {
        for j in 0..n - i {
            let (a, b) = ((i as f64 + 1.0 / 3.0) / n as f64, (j as f64 + 1.0 / 3.0) / n as f64);
            let w = [a, b, 1.0 - a - b];
            total += 1.0;
            hit += f64::from(u8::from(score(&all[g.target].poles, w) > score(&all[g.me].poles, w)));
        }
    }
    assert!((area.share - hit / total).abs() < 0.01, "{} vs {}", area.share, hit / total);
    assert!((area.share + ahead_area(&me, &target).share - 1.0).abs() < 1e-9);
    assert!(ahead_area(&me, &me).points.is_empty());
}

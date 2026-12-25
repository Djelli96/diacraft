//! A page crowded with connectors: what a route costs there, which route it is, and that a window still finds every wire.

use std::collections::BTreeMap;

use diacraft_route::{Dir, Obstacle, Obstacles, Outcome, Point, Rect, Settings, Wire, Wires, Work, route};
use proptest::prelude::*;

use crate::support::{end, obstacle, p, request, settings};

/// The steps an edit has for all its routes.
const EDIT_STEPS: u64 = 50_000_000;

/// 10,000 boxes of one by one, four apart, a hundred to a row.
fn ten_thousand_boxes() -> Obstacles {
    let boxes: Vec<Obstacle> = (0..10_000u32)
        .map(|i| {
            let (x, y) = (f64::from(i % 100) * 4.0, f64::from(i / 100) * 4.0);
            obstacle(i, x, y, x + 1.0, y + 1.0)
        })
        .collect();
    Obstacles::new(boxes)
}

/// `n` connectors of three long legs that run across the page (along, up and back), all of them 20 or more above its foot.
fn long_connectors(n: u32) -> Wires {
    let wires = (0..n).map(|i| {
        let (x, y) = (390.0 - f64::from(i % 100) * 0.5, 20.0 + f64::from(i) * 0.05);
        let legs = vec![(p(0.0, y), p(x, y)), (p(x, y), p(x, y + 100.0)), (p(x, y + 100.0), p(10.0, y + 100.0))];
        Wire { id: i, legs, glued: [None, None] }
    });
    Wires::new(wires.collect())
}

#[test]
fn a_route_costs_no_more_steps_for_the_connectors_that_lie_away_from_it() {
    // One route past the two lowest boxes, with the settings of a drawing. Catches: a question at each edge that walks the legs of the page, and a gather for the
    // area that does.
    let obstacles = ten_thousand_boxes();
    let req = request(end(-2.0, 0.5, Dir::Right, None), end(6.5, 0.5, Dir::Left, None));
    let counts = [0, 500, 1_000, 2_000, 5_000];
    let runs: Vec<(Outcome, u64)> = counts
        .iter()
        .map(|&n| {
            let mut work = Work::new(EDIT_STEPS);
            let outcome = route(&obstacles, &long_connectors(n), &req, &Settings::default(), &mut work);
            (outcome, work.spent())
        })
        .collect();
    let steps: Vec<u64> = runs.iter().map(|run| run.1).collect();
    println!("steps of one route with {counts:?} connectors away from it: {steps:?}");
    assert!(steps.iter().all(|&s| s <= steps[0] + 100), "steps of one route with {counts:?} connectors away from it: {steps:?}");
    for (n, (outcome, _)) in counts.iter().zip(&runs) {
        assert!(matches!(outcome, Outcome::Routed { cut: false, .. }), "{n} connectors: {outcome:?}");
        assert_eq!(outcome, &runs[0].0, "{n} connectors away from the route move it");
    }
}

#[test]
fn a_route_whose_area_is_a_whole_page_of_long_connectors_is_found_and_not_cut() {
    // The margin takes the page into the area, so every leg is gathered, however many buckets it lies in. Catches: a gather that counts a long leg once for each
    // bucket and runs past its cap, so that the route is given up.
    let req = request(end(-5.0, 0.0, Dir::Right, None), end(405.0, 0.0, Dir::Left, None));
    let mut work = Work::new(EDIT_STEPS);
    let outcome = route(&Obstacles::new(Vec::new()), &long_connectors(1_000), &req, &settings(0.25), &mut work);
    assert!(matches!(outcome, Outcome::Routed { cut: false, .. }), "{outcome:?}");
    assert!(work.spent() < 100_000, "each of 3,000 legs is looked at a few times: {}", work.spent());
}

#[test]
fn a_question_about_more_legs_than_one_query_visits_is_cut_and_says_so() {
    // Upright legs a thousandth apart, each across the straight route, a thousand to a wire. A crossing costs nothing, so the route stays straight.
    let cut = |wires: u32| {
        let wires = (0..wires).map(|w| {
            let legs = (0..1_000).map(|i| f64::from(w * 1_000 + i) * 0.001).map(|x| (p(x, -1.0), p(x, 1.0))).collect();
            Wire { id: w, legs, glued: [None, None] }
        });
        let req = request(end(-5.0, 0.0, Dir::Right, None), end(10.0, 0.0, Dir::Left, None));
        let s = Settings { cross: 0.0, ..settings(0.25) };
        match route(&Obstacles::new(Vec::new()), &Wires::new(wires.collect()), &req, &s, &mut Work::new(EDIT_STEPS)) {
            Outcome::Routed { cut, .. } => cut,
            other => panic!("expected a route, got {other:?}"),
        }
    };
    assert!(!cut(4), "4,000 legs are under the limit");
    assert!(cut(5), "5,000 legs are past it");
}

/// The legs of one wire: level or upright, most of them short and some as long as the page.
fn legs() -> impl Strategy<Value = Vec<(Point, Point)>> {
    let leg = (0i32..200, 0i32..200, any::<bool>(), prop_oneof![3 => 1i32..4, 1 => 100i32..200]).prop_map(|(x, y, level, len)| {
        let a = p(f64::from(x), f64::from(y));
        (a, if level { p(a.x + f64::from(len), a.y) } else { p(a.x, a.y + f64::from(len)) })
    });
    prop::collection::vec(leg, 0..=4)
}

fn wire(id: u32, legs: &[(Point, Point)]) -> Wire {
    Wire { id, legs: legs.to_vec(), glued: [None, None] }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, ..ProptestConfig::default() })]

    #[test]
    fn the_wires_that_meet_a_window_are_those_with_a_leg_that_meets_it(
        first in prop::collection::vec(legs(), 0..40),
        later in prop::collection::vec((0u32..50, prop::option::of(legs())), 0..20),
        windows in prop::collection::vec((0i32..400, 0i32..400, 0i32..300, 0i32..300), 1..6),
    ) {
        let mut page: BTreeMap<u32, Vec<(Point, Point)>> = (0u32..).zip(first).collect();
        let mut wires = Wires::new(page.iter().map(|(id, legs)| wire(*id, legs)).collect());
        for (id, legs) in later {
            wires.replace(id, legs.as_ref().map(|legs| wire(id, legs)));
            match legs {
                Some(legs) => page.insert(id, legs),
                None => page.remove(&id),
            };
        }
        for (x, y, w, h) in windows {
            let window = Rect { x0: f64::from(x), y0: f64::from(y), x1: f64::from(x + w), y1: f64::from(y + h) };
            let meets = |legs: &[(Point, Point)]| legs.iter().any(|(a, b)| Rect::of(*a, *b).meets(&window));
            let there: Vec<u32> = page.iter().filter(|(_, legs)| meets(legs)).map(|(id, _)| *id).collect();
            prop_assert_eq!(wires.meeting(&window, &mut Work::new(1_000_000)), there);
        }
    }
}

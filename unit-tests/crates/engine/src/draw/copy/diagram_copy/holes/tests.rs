use super::*;

/// The steps of a closed figure of straight lines through `corners`.
fn closed(corners: &[(f64, f64)]) -> Vec<Step> {
    let mut steps: Vec<Step> =
        corners.iter().enumerate().map(|(k, &(x, y))| if k == 0 { Step::Move(Point::new(x, y)) } else { Step::Line(Point::new(x, y)) }).collect();
    steps.push(Step::Close);
    steps
}

/// A square of side `side` whose lower left corner is at `(x, y)`.
fn square(x: f64, y: f64, side: f64) -> Vec<Step> {
    closed(&[(x, y), (x + side, y), (x + side, y + side), (x, y + side)])
}

/// A star of ten corners, the inner ones at four tenths of the outer ones, about `(x, 0)`.
fn star(x: f64) -> Vec<Step> {
    let corners: Vec<(f64, f64)> = (0..10)
        .map(|k| {
            let (angle, out) = (f64::from(k) * PI / 5.0, if k % 2 == 0 { 100.0 } else { 40.0 });
            (x + out * angle.cos(), out * angle.sin())
        })
        .collect();
    closed(&corners)
}

/// What is made of a shape whose filled sections are `walked`, within what is left of `budget`.
fn made(walked: Vec<Vec<Step>>, budget: &RowBudget) -> Option<(Vec<Part>, bool)> {
    let plain = || Section { ix: None, rows: Vec::new(), no_fill: false, no_line: false };
    let sections: Vec<Section> = walked.iter().map(|_| plain()).collect();
    let walked = walked.into_iter().map(Some).collect();
    let size = Size::new(10_000.0, 10_000.0);
    let drawn = Drawn { sections: &sections, walked, size, to_px: Affine::IDENTITY, fill: true, line: true, rounding: 0.0 };
    parts(drawn, budget)
}

/// `n` squares of 1 px standing apart in a row.
fn apart(n: u32) -> Vec<Vec<Step>> {
    (0..n).map(|k| square(f64::from(k) * 2.0, 0.0, 1.0)).collect()
}

/// What is left of the path work of `budget`, taken as it is counted.
fn path_left(budget: &RowBudget) -> usize {
    (0..32).rev().map(|bit| 1_usize << bit).filter(|&n| budget.take_path(n).is_some()).sum()
}

/// Takes what is left of the path work and of the library's work.
fn spend(budget: &RowBudget) {
    path_left(budget);
    while budget.sweep(1_000_000).is_some() {}
    while budget.sweep(1).is_some() {}
}

/// The number of parts and whether they were written without the answer about their holes.
fn outcome(parts: Option<(Vec<Part>, bool)>) -> Option<(usize, bool)> {
    parts.map(|(parts, unsettled)| (parts.len(), unsettled))
}

#[test]
fn outlines_apart_from_one_another_cost_what_the_search_does() {
    let budget = RowBudget::new(0);
    assert_eq!(outcome(made(apart(4_100), &budget)), Some((4_100, false)));
    let spent = 8_000_000 - path_left(&budget);
    assert!(spent < 500_000, "{spent} of the path work for 4,100 outlines that do not meet");
}

#[test]
fn outlines_of_many_parts_leave_room_for_the_shapes_after_them() {
    let budget = RowBudget::new(0);
    for _ in 0..20 {
        assert_eq!(outcome(made(apart(900), &budget)), Some((900, false)));
    }
    assert_eq!(outcome(made(vec![star(0.0)], &budget)), Some((1, false)));
    assert_eq!(outcome(made(vec![star(300.0)], &budget)), Some((1, false)));
}

#[test]
fn outlines_that_all_meet_are_written_part_by_part_within_their_share() {
    // 4,100 squares, one inside the other: 8,402,950 pairs that meet, more than one shape may look at.
    let nested = (1..=4_100).map(|k| square(-f64::from(k), -f64::from(k), f64::from(k) * 2.0)).collect();
    let budget = RowBudget::new(0);
    assert_eq!(outcome(made(nested, &budget)), Some((4_100, true)));
    assert_eq!(outcome(made(vec![star(0.0)], &budget)), Some((1, false)), "the shape after it is whole");
    assert!(path_left(&budget) > 6_000_000, "one shape takes no more than its share");
}

#[test]
fn with_the_budgets_spent_a_star_is_written_as_it_is_and_a_curved_outline_is_said_to_be_unsettled() {
    let budget = RowBudget::new(0);
    spend(&budget);
    assert_eq!(outcome(made(vec![star(0.0)], &budget)), Some((1, false)));
    let curved = |x: f64| {
        let at = |x, y| Point::new(x, y);
        vec![Step::Move(at(x, 0.0)), Step::Quad(at(x + 5.0, 10.0), at(x + 10.0, 0.0)), Step::Line(at(x, 0.0)), Step::Close]
    };
    assert_eq!(outcome(made(vec![curved(0.0), curved(2.0)], &budget)), Some((2, true)));
}

#[test]
fn a_ring_of_lines_that_meets_itself_nowhere_needs_no_library() {
    let ring_of = |steps: &[Step]| ring(outline::segments(steps, Affine::IDENTITY));
    let simple = |steps: &[Step]| certainly_simple(&ring_of(steps), &RowBudget::new(0));
    assert_eq!(simple(&square(0.0, 0.0, 10.0)), Some(true));
    assert_eq!(simple(&star(0.0)), Some(true));
    // A bow tie crosses itself, two triangles that touch at a corner meet there, and a side that runs back over another meets it.
    assert_eq!(simple(&closed(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)])), Some(false));
    assert_eq!(simple(&closed(&[(0.0, 0.0), (5.0, 5.0), (10.0, 0.0), (10.0, 10.0), (5.0, 5.0), (0.0, 10.0)])), Some(false));
    assert_eq!(simple(&closed(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (10.0, -5.0)])), Some(false));
    let budget = RowBudget::new(0);
    assert_eq!(crosses_itself(&ring_of(&closed(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)])), &budget), Some(true));
}

#[test]
fn an_arc_of_a_very_large_radius_is_built_of_few_curves() {
    let arc = Segment::Arc { rx: 1.0e30, ry: 1.0e30, rotation: 0.0, large: true, sweep: true, x: 1.0e30, y: 0.0 };
    let path = path_of(&[Segment::Move { x: 0.0, y: 0.0 }, arc]);
    assert!(path.elements().len() < 100, "{} elements", path.elements().len());
}

#[test]
fn an_arc_of_radii_too_small_for_its_chord_is_built_of_few_curves() {
    // Radii of 1 and 1e9 cannot span a chord of 2e18: the arc that is drawn has radii of 1e18 and 1e27.
    let arc = Segment::Arc { rx: 1.0, ry: 1.0e9, rotation: 0.0, large: false, sweep: true, x: 2.0e18, y: 0.0 };
    let path = path_of(&[Segment::Move { x: 0.0, y: 0.0 }, arc]);
    assert!(path.elements().len() < 100, "{} elements", path.elements().len());
}

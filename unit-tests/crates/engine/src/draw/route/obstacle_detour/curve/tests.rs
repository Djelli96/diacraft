use super::*;

/// How far the point `p` is inside the box, along the axis where it is least inside (negative outside).
fn inside(p: P, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> f64 {
    (p.0 - x0).min(x1 - p.0).min(p.1 - y0).min(y1 - p.1)
}

#[test]
fn a_route_of_one_leg_draws_a_line_and_one_with_a_corner_a_curve_from_end_to_end() {
    let straight = drawn_along(&[(0.0, 0.0), (4.0, 0.0)]);
    assert_eq!((straight.first(), straight.last()), (Some(&(0.0, 0.0)), Some(&(4.0, 0.0))));
    assert!(straight.iter().all(|p| p.1 == 0.0), "{straight:?}");
    let one = drawn_along(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]);
    assert_eq!(one.first(), Some(&(0.0, 0.0)));
    assert_eq!(one.last(), Some(&(4.0, 4.0)));
    // It cuts the corner and stays inside the box of the two legs.
    assert!(one.iter().any(|p| p.0 < 4.0 - 0.1 && p.1 > 0.1), "{one:?}");
    assert!(one.iter().all(|p| (-1.0e-9..=4.0 + 1.0e-9).contains(&p.0) && (-1.0e-9..=4.0 + 1.0e-9).contains(&p.1)), "{one:?}");
}

#[test]
fn the_curve_of_a_long_way_round_cuts_into_a_box_it_passes_and_the_held_one_does_not() {
    // A U round a box from x 4 to 6 and y -1 to 1: out of (0, 0), up its left side at a clearance of 0.125, over its top, down its right side.
    let (c, block) = (0.125, (4.0, -1.0, 6.0, 1.0));
    let corners = [(0.0, 0.0), (3.875, 0.0), (3.875, 1.125), (6.125, 1.125), (6.125, 0.0), (10.0, 0.0)];
    let loose = drawn_along(&corners);
    assert!(loose.iter().any(|p| inside(*p, block) > 0.0), "the curve through the corners alone goes into the box: {loose:?}");
    let held = held(&corners, 7.0 * c);
    assert!(held.len() > corners.len(), "{held:?}");
    let tight = drawn(&held);
    assert!(tight.iter().all(|p| inside(*p, block) <= 1e-9), "{tight:?}");
    assert_eq!((tight.first(), tight.last()), (Some(&(0.0, 0.0)), Some(&(10.0, 0.0))));
}

#[test]
fn a_hold_wider_than_a_leg_adds_nothing_to_it() {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0)];
    assert_eq!(held(&corners, 10.0), corners);
}

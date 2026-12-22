use super::*;

/// A frame of 2 by 1 with its lower left corner at the origin, and the same turned by 30 degrees about it.
const SQUARE: [P; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];

fn turned(p: P) -> P {
    let (s, c) = std::f64::consts::FRAC_PI_6.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

#[test]
fn four_places_at_the_middles_of_the_sides_in_turn_are_the_standard_points() {
    let [top, left, bottom, right] = [(1.0, 1.0), (0.0, 0.5), (1.0, 0.0), (2.0, 0.5)];
    // As the `.odg` reader makes them, after a flip (the other way round), and from another side (DiaCraft's Rectangle: bottom first).
    for places in [[top, left, bottom, right], [top, right, bottom, left], [bottom, right, top, left]] {
        assert!(at_side_middles(&SQUARE, places), "{places:?}");
        assert!(at_side_middles(&SQUARE.map(turned), places.map(turned)), "turned with its shape: {places:?}");
    }
    // The box of a turned shape's outline, square to the page: (-0.5, 0) to (2.5, 2).
    assert!(at_side_middles(&SQUARE.map(turned), [(1.0, 2.0), (-0.5, 1.0), (1.0, 0.0), (2.5, 1.0)]));
}

#[test]
fn other_places_are_not() {
    let [top, left, bottom, right] = [(1.0, 1.0), (0.0, 0.5), (1.0, 0.0), (2.0, 0.5)];
    // Not each beside the one before: the second is opposite the first.
    assert!(!at_side_middles(&SQUARE, [right, left, top, bottom]));
    // A BPMN task's first rows: three on the left side and one on the top.
    assert!(!at_side_middles(&SQUARE, [(0.0, 0.75), (0.0, 0.5), (0.0, 0.25), (0.5, 1.0)]));
    // The four corners.
    assert!(!at_side_middles(&SQUARE, [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]));
    // One side's point off its middle.
    assert!(!at_side_middles(&SQUARE, [(1.25, 1.0), left, bottom, right]));
    // Four places at one point, and a place that is no number.
    assert!(!at_side_middles(&SQUARE, [top; 4]));
    assert!(!at_side_middles(&SQUARE, [(f64::NAN, 1.0), left, bottom, right]));
}

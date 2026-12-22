use super::*;

/// The first shape of the readings spans 1.25 to 3.25 along the leg, the shape is 1.5 long, and the far shape's box starts at 9.25.
const FIRST: (f64, f64) = (1.25, 3.25);
const LIMIT: f64 = 9.25;

/// The shape spanning `from` to `from + 1.5` is moved by what `along_shift` says, or stays.
fn shift_from(from: f64) -> Option<f64> {
    along_shift((from, from + 1.5), FIRST, 0.375, LIMIT)
}

#[test]
fn a_shape_whose_gap_is_less_than_its_extent_is_set_the_wanted_gap_from_the_first_shape() {
    // A gap of 0.107 becomes 0.375: it goes away from the first shape.
    assert!((shift_from(3.357).unwrap() - 0.268).abs() < 1e-9);
    // A gap of 1.25 becomes 0.375: it goes toward it.
    assert!((shift_from(4.5).unwrap() + 0.875).abs() < 1e-9);
    // A shape that overlaps the first shape's box is set clear of it.
    assert!((shift_from(2.0).unwrap() - 1.625).abs() < 1e-9);
}

#[test]
fn a_shape_whose_gap_is_its_extent_or_more_stays() {
    assert_eq!(shift_from(5.75), None, "a gap of 2.5");
    assert_eq!(shift_from(5.49), None, "a gap of 2.24");
    assert_eq!(shift_from(4.75), None, "a gap of exactly its extent");
    assert!(shift_from(4.7).is_some(), "a gap just under it");
}

#[test]
fn a_shape_already_at_the_wanted_gap_stays() {
    assert_eq!(shift_from(3.625), None);
    assert_eq!(shift_from(3.625 + 1.0e-12), None, "to the last bits of a float");
}

#[test]
fn a_move_that_reaches_the_far_shape_is_not_made() {
    // With the far box starting at 5.0, a shape 1.5 long at 3.625 ends at 5.125.
    assert_eq!(along_shift((3.357, 4.857), FIRST, 0.375, 5.0), None);
    // And one that would stop short of it by less than a millionth.
    assert_eq!(along_shift((3.357, 4.857), FIRST, 0.375, 5.125 + 1.0e-7), None);
    assert!(along_shift((3.357, 4.857), FIRST, 0.375, 5.125 + 1.0e-3).is_some());
    // A move toward the first shape never meets the far box.
    assert!(along_shift((4.5, 6.0), FIRST, 0.375, 6.5).is_some());
}

#[test]
fn a_wanted_gap_that_is_not_a_length_or_a_place_that_is_not_a_number_moves_nothing() {
    assert_eq!(along_shift((3.357, 4.857), FIRST, 0.0, LIMIT), None);
    assert_eq!(along_shift((3.357, 4.857), FIRST, -0.375, LIMIT), None);
    assert_eq!(along_shift((3.357, 4.857), FIRST, f64::NAN, LIMIT), None);
    assert_eq!(along_shift((3.357, 4.857), FIRST, f64::INFINITY, LIMIT), None);
    assert_eq!(along_shift((f64::NAN, 4.857), FIRST, 0.375, LIMIT), None);
    assert_eq!(along_shift((3.357, 4.857), (1.25, f64::NAN), 0.375, LIMIT), None, "only the end of the first shape's span is read");
    assert_eq!(along_shift((3.357, 4.857), FIRST, 0.375, f64::NAN), None);
}

#[test]
fn the_span_of_points_along_a_step_is_their_least_and_greatest_place() {
    let box_ = [(1.0, 2.0), (4.0, 2.0), (4.0, 5.0), (1.0, 5.0)];
    assert_eq!(span(&box_, (1.0, 0.0)), Some((1.0, 4.0)));
    assert_eq!(span(&box_, (-1.0, 0.0)), Some((-4.0, -1.0)), "against the leg the places run the other way");
    assert_eq!(span(&box_, (0.0, 1.0)), Some((2.0, 5.0)));
    assert_eq!(span(&[], (1.0, 0.0)), None);
    assert_eq!(span(&[(f64::NAN, 0.0), (1.0, 0.0)], (1.0, 0.0)), None);
}

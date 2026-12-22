use super::*;

fn placed(want: &[f64], weight: &[f64], sep: &[f64], room: (f64, f64)) -> Vec<f64> {
    let mut out = vec![0.0; want.len()];
    place_between(want, weight, sep, room, &mut out);
    out
}

#[test]
fn a_bound_that_is_not_reached_changes_nothing() {
    let free = placed(&[1.0, 5.0], &[1.0, 1.0], &[2.0], (f64::NEG_INFINITY, f64::INFINITY));
    assert_eq!(free, [1.0, 5.0]);
    assert_eq!(placed(&[1.0, 5.0], &[1.0, 1.0], &[2.0], (0.0, 6.0)), free);
}

#[test]
fn the_first_and_the_last_stay_within_the_bounds_and_the_spaces_hold() {
    // Both want to be left of the low bound: the first stands on it and the second a space past it.
    assert_eq!(placed(&[0.0, 0.0], &[1.0, 1.0], &[2.0], (3.0, f64::INFINITY)), [3.0, 5.0]);
    // Both want to be right of the high bound: the last stands on it and the first a space before it.
    assert_eq!(placed(&[9.0, 9.0], &[1.0, 1.0], &[2.0], (f64::NEG_INFINITY, 4.0)), [2.0, 4.0]);
}

#[test]
fn a_room_too_small_for_the_spaces_begins_at_its_low_end() {
    assert_eq!(placed(&[0.0, 0.0], &[1.0, 1.0], &[2.0], (1.0, 2.0)), [1.0, 3.0]);
}

#[test]
fn one_item_in_a_room_of_no_width_takes_it() {
    assert_eq!(placed(&[7.0], &[1.0], &[], (2.5, 2.5)), [2.5]);
}

#[test]
fn no_item_is_no_work() {
    place_between(&[], &[], &[], (0.0, 1.0), &mut []);
}

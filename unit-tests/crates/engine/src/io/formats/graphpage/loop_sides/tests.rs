use super::*;

const PLACE: Place = Place { centre: (2.0, 1.0), size: (1.0, 0.5) };

/// The places of the sides of `PLACE`: top, left, bottom, right.
const TOP: P = (2.0, 1.25);
const LEFT: P = (1.5, 1.0);
const BOTTOM: P = (2.0, 0.75);
const RIGHT: P = (2.5, 1.0);

#[test]
fn a_loop_with_no_end_at_a_place_goes_from_the_right_to_the_top() {
    let begin = begin(&PLACE, None);
    assert_eq!((begin.row, begin.at), (3, RIGHT));
    let end = end(&PLACE, Some(begin.at));
    assert_eq!((end.row, end.at), (0, TOP));
}

#[test]
fn the_begin_leaves_free_the_side_the_end_stands_at() {
    for (taken, row, at) in [(RIGHT, 0, TOP), (TOP, 3, RIGHT), (LEFT, 3, RIGHT), (BOTTOM, 3, RIGHT)] {
        let found = begin(&PLACE, Some(taken));
        assert_eq!((found.row, found.at), (row, at), "the end is at {taken:?}");
    }
}

#[test]
fn the_end_leaves_free_the_side_the_begin_stands_at() {
    for (taken, row, at) in [(TOP, 3, RIGHT), (RIGHT, 0, TOP), (BOTTOM, 0, TOP), (LEFT, 0, TOP)] {
        let found = end(&PLACE, Some(taken));
        assert_eq!((found.row, found.at), (row, at), "the begin is at {taken:?}");
    }
}

#[test]
fn a_corner_is_at_no_side() {
    let corner = (2.5, 1.25);
    assert_eq!(begin(&PLACE, Some(corner)).at, RIGHT);
    assert_eq!(end(&PLACE, Some(corner)).at, TOP);
}

#[test]
fn a_node_of_no_size_has_every_side_at_one_place() {
    let point = Place { centre: (2.0, 1.0), size: (0.0, 0.0) };
    assert_eq!(begin(&point, Some((2.0, 1.0))), Side { row: 3, at: (2.0, 1.0) });
    assert_eq!(end(&point, Some((2.0, 1.0))), Side { row: 0, at: (2.0, 1.0) });
}

#[test]
fn two_places_closer_than_a_point_are_one() {
    assert!(!is_apart((1.0, 1.0), (1.0 + AT_POINT / 2.0, 1.0)));
    assert!(is_apart((1.0, 1.0), (1.0 + AT_POINT * 2.0, 1.0)));
}

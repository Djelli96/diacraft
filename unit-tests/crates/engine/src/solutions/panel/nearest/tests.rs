use super::*;
use crate::draw::panel::enclosure::{FIXED_HEIGHT, ROW_PITCH, WIDTH};

fn grid() -> Grid {
    Grid { id: 1, left: 0.0, bottom: 0.0, width: WIDTH, height: FIXED_HEIGHT + ROW_PITCH * 6.0, spaces: 12 }
}

fn taken(spaces: &[u32]) -> impl Fn(Place) -> bool + '_ {
    |place| place.spaces().all(|s| !spaces.contains(&s))
}

#[test]
fn of_two_as_near_the_lower_number_wins() {
    let g = grid();
    let at = g.middle(5);
    assert_eq!(nearest_free(&g, at, false, taken(&[5])).map(|p| p.first), Some(3), "3 and 7 are 0.52 away both");
    assert_eq!(nearest_free(&g, (at.0, at.1 - 0.001), false, taken(&[5])).map(|p| p.first), Some(7), "a hair nearer is nearer");
    assert_eq!(nearest_free(&g, at, false, taken(&[3, 5, 7])).map(|p| p.first), Some(1), "1 and 9 are 1.04 away both");
}

#[test]
fn a_pair_is_two_adjacent_spaces_of_a_side_and_both_free() {
    let g = grid();
    let at = g.centre(Place { first: 1, double: true });
    assert_eq!(nearest_free(&g, at, true, taken(&[3])).map(|p| p.first), Some(5));
    assert_eq!(nearest_free(&g, at, true, taken(&[1, 3, 5, 7, 9, 11])).map(|p| p.first), Some(2));
    assert_eq!(nearest_free(&g, at, true, taken(&[2, 3, 6, 7, 10, 11])), None, "no two adjacent of one side");
}

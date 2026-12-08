//! **The nearest free place** (owner ruling 2026-12-03, Q51 (c)): where a part goes that is put on a space another holds.
//!
//! The candidates are the free places of the same enclosure (one space for a single-pole breaker and a filler, two adjacent spaces of one side for a double-pole breaker); the distance
//! of a place is the straight line from the part's pin, where the person left it, to the pin it would have there, in the drawing's lengths; the nearest wins, and of two as near the one
//! with the lower space number (of a pair, the lower of its two). A grid has at most 24 spaces, so the search is short.

use super::enclosure::{Grid, Place, distance};
use crate::draw::route::P;

/// Two distances within this of each other are one distance (the sums of a grid's shares differ in the last digits).
const AS_NEAR: f64 = 1.0e-6;

/// The free place of `grid` nearest to `pin`, or `None` when no place of that kind is free.
pub(super) fn nearest_free(grid: &Grid, pin: P, double: bool, free: impl Fn(Place) -> bool) -> Option<Place> {
    let mut best: Option<(Place, f64)> = None;
    for place in grid.places(double).filter(|place| free(*place)) {
        let far = distance(pin, grid.centre(place));
        // The places are in the order of their lower numbers, so the first of two as near stays.
        if best.is_none_or(|(_, d)| far < d - AS_NEAR) {
            best = Some((place, far));
        }
    }
    best.map(|(place, _)| place)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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
}

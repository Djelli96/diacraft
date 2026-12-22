use super::*;

#[test]
fn the_ring_goes_round_in_both_directions_for_any_count() {
    for count in 1..=16_usize {
        for at in 0..count {
            let (next, before) = (ring_step(count, at, true), ring_step(count, at, false));
            assert!(next < count && before < count, "{count} {at}");
            assert_eq!(next, (at + 1) % count, "{count} {at}");
            assert_eq!(before, (at + count - 1) % count, "{count} {at}");
            assert_eq!(ring_step(count, next, false), at, "back from the next is where it was");
        }
    }
}

#[test]
fn a_place_past_the_end_or_no_views_still_give_a_place_among_those_there_are() {
    assert_eq!(ring_step(3, 9, true), 0);
    assert_eq!(ring_step(3, 9, false), 2);
    assert_eq!(ring_step(0, 0, true), 0);
    assert_eq!(ring_step(0, 5, false), 0);
}

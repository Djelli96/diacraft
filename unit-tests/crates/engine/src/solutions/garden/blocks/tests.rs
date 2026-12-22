use super::*;

#[test]
fn the_next_number_is_after_the_greatest_and_fills_a_gap_when_there_is_no_room_after_it() {
    assert_eq!(free_number(&BTreeSet::new()), Some(1));
    assert_eq!(free_number(&BTreeSet::from([1, 2, 7])), Some(8));
    assert_eq!(free_number(&BTreeSet::from([1, 2, MAX_BLOCK_NUMBER])), Some(3));
}

use super::*;

#[test]
fn the_calls_one_cap_of_renumbered_ends_is_the_walks() {
    // The call's counter is the walk's (`ScanWork`): the two numbers are one.
    assert_eq!(MAX_REGLUED_ENDS, MAX_RENUMBERED_ENDS);
}

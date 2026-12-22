use super::*;

fn named(was: &[&[u32]], now: &[&[u32]]) -> Option<&'static str> {
    let held = |lists: &[&[u32]]| lists.iter().map(|l| l.to_vec()).collect::<ListsHeld>();
    by_list_change(&held(was), &held(now))
}

#[test]
fn a_list_joined_wins_over_a_list_left_and_no_change_keeps_the_commands_name() {
    assert_eq!(named(&[&[]], &[&[1]]), Some(INSERT_INTO_LIST));
    assert_eq!(named(&[&[1]], &[&[]]), Some(REMOVE_FROM_LIST));
    assert_eq!(named(&[&[1]], &[&[2]]), Some(INSERT_INTO_LIST), "from one list into another");
    assert_eq!(named(&[&[1], &[]], &[&[], &[1]]), Some(INSERT_INTO_LIST), "one shape left and another joined");
    assert_eq!(named(&[&[1], &[]], &[&[1], &[]]), None, "a reorder is no change of lists");
    assert_eq!(named(&[], &[]), None);
    assert_eq!(named(&[&[1, 2]], &[&[2, 1]]), None);
}

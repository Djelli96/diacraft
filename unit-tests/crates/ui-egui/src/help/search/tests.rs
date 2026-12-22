use super::*;

#[test]
fn the_recent_list_moves_an_id_to_the_front_and_keeps_five() {
    let mut list = Vec::new();
    for id in ["a", "b", "c", "d", "e", "f"] {
        push_recent(&mut list, id, MAX_RECENT_COMMANDS);
    }
    assert_eq!(list, ["f", "e", "d", "c", "b"]);
    push_recent(&mut list, "d", MAX_RECENT_COMMANDS);
    assert_eq!(list, ["d", "f", "e", "c", "b"], "no duplicate, the new one first");
}

#[test]
fn a_reason_starts_with_a_capital() {
    assert_eq!(capital("nothing is selected"), "Nothing is selected");
    assert_eq!(capital(""), "");
}

use serde_json::json;

use super::*;

/// The `ID` under a key is read when it is a whole number an `ID` can be, and not otherwise.
#[test]
fn an_id_is_the_number_under_its_key_and_nothing_when_it_is_no_id() {
    assert_eq!(id_of(&json!({"id": 7}), "id"), Some(7));
    assert_eq!(id_of(&json!({"set": 3}), "set"), Some(3));
    for answer in [json!({}), json!({"id": -1}), json!({"id": 1.5}), json!({"id": "7"}), json!({"id": 4_294_967_296_u64}), json!(null), json!([7])] {
        assert_eq!(id_of(&answer, "id"), None, "{answer}");
    }
}

/// The list under a key keeps its order; an entry that is no `ID` is left out, and a key that holds no list is none.
#[test]
fn a_list_of_ids_keeps_its_order_and_leaves_out_what_is_no_id() {
    assert_eq!(ids_of(&json!({"ids": [3, 1, "2", -1, 4_294_967_296_u64, 5]}), "ids"), [3, 1, 5]);
    for answer in [json!({}), json!({"ids": 3}), json!({"ids": null}), json!(null)] {
        assert_eq!(ids_of(&answer, "ids"), Vec::<u32>::new(), "{answer}");
    }
}

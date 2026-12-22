use super::*;

#[test]
fn a_row_of_the_largest_whole_number_is_refused_without_a_panic() {
    let doc = diacraft_doc::Document::new_blank();
    let master = "statistical-infographic.multi-data-horizontal-bar";
    let largest = usize::MAX.to_string();
    assert_eq!(place_of(&largest), Some(usize::MAX));
    assert!(drag(master, &doc, 1, 1, &largest, (0.0, 0.0)).is_none());
}

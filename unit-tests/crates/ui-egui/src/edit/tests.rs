use super::*;

#[test]
fn lengths_sent_to_the_engine_are_rounded_to_a_millionth_of_an_inch() {
    assert_eq!(inch(0.1 + 0.2), json!(0.3));
    assert_eq!(inch(1.0 / 3.0), json!(0.333333));
}

/// A delete or a cut leaves selected what its answer says: what went leaves the selection, and the shape the answer names under `selected` is selected only when that empties
/// the selection. A selection made while a cut waited for the system clipboard is kept.
#[test]
fn after_a_removal_the_shapes_named_to_select_are_selected_only_in_place_of_what_went() {
    let answer = json!({"locked": [6], "selected": [6]});
    let state = |page: u32, ids: &[u32]| EditState { selection: ids.to_vec(), selection_page: Some(page), ..EditState::default() };
    let mut was_the_container = state(1, &[9]);
    was_the_container.after_removal(1, &answer, &[9]);
    assert_eq!(was_the_container.selection, [6]);

    let mut changed_since = state(1, &[20]);
    changed_since.after_removal(1, &answer, &[9]);
    assert_eq!(changed_since.selection, [20]);

    let mut cleared_since = state(1, &[]);
    cleared_since.after_removal(1, &answer, &[9]);
    assert!(cleared_since.selection.is_empty());

    let mut another_page = state(2, &[9]);
    another_page.after_removal(1, &answer, &[9]);
    assert_eq!(another_page.selection, [9]);

    let mut no_name = state(1, &[9]);
    no_name.after_removal(1, &json!({"locked": [6]}), &[9]);
    assert!(no_name.selection.is_empty());
}

#[test]
fn dedup_keeps_the_first_of_each() {
    assert_eq!(dedup(vec![3, 1, 3, 2, 1]), vec![3, 1, 2]);
}

#[test]
fn a_length_has_three_places_and_no_trailing_zeros() {
    assert_eq!(three_decimal(0.0), "0");
    assert_eq!(three_decimal(-0.0), "0");
    assert_eq!(three_decimal(-0.0004), "0");
    assert_eq!(three_decimal(1.625), "1.625");
    assert_eq!(three_decimal(-1.625), "-1.625");
    assert_eq!(three_decimal(1.5), "1.5");
    assert_eq!(three_decimal(1.0), "1");
    assert_eq!(three_decimal(2.0005), "2.001");
    assert_eq!(three_decimal(-2.0005), "-2.001");
    // A huge value never wraps or panics, and neither do the non-finite ones.
    assert!(!three_decimal(1e300).is_empty());
    assert_eq!(three_decimal(f64::NAN), "0");
    assert_eq!(three_decimal(f64::INFINITY), "0");
    assert_eq!(three_decimal(f64::NEG_INFINITY), "0");
}

#[test]
fn an_angle_has_two_places_no_trailing_zeros_and_deg() {
    assert_eq!(angle_text(26.565051), "26.57 deg");
    assert_eq!(angle_text(0.0), "0 deg");
    assert_eq!(angle_text(90.0), "90 deg");
    assert_eq!(angle_text(12.5), "12.5 deg");
    assert_eq!(angle_text(-45.0), "-45 deg");
    assert_eq!(angle_text(0.004), "0 deg");
    assert_eq!(angle_text(f64::NAN), "NaN deg");
    assert_eq!(angle_text(f64::INFINITY), "inf deg");
}

use super::*;

#[test]
fn a_name_is_trimmed_and_held_to_255_characters_with_no_control_character() {
    assert_eq!(checked_name("  Door  "), Ok("Door"));
    assert_eq!(checked_name(&"é".repeat(255)).map(|n| n.chars().count()), Ok(255));
    for bad_name in ["", "   ", &"é".repeat(256), "a\u{7}", "a\nb", &"x".repeat(1_000_000)] {
        assert!(checked_name(bad_name).is_err(), "{:?}", bad_name.chars().take(8).collect::<String>());
    }
}

#[test]
fn sheet_and_a_number_is_a_name_of_its_own_shape_only() {
    assert!(reads_as_another("Sheet.4", 4).is_none());
    assert!(reads_as_another("Sheet.04", 4).is_none(), "the number is the shape's");
    assert!(reads_as_another("Sheet.9", 4).is_some());
    assert!(reads_as_another("sHEET.9", 4).is_some());
    assert!(reads_as_another("Sheet", 4).is_none());
    assert!(reads_as_another("Sheet.x", 4).is_none());
    assert!(reads_as_another("Sheets.9", 4).is_none());
}

#[test]
fn a_name_is_the_same_in_any_letter_case() {
    assert!(same_name(Some("Door"), "DOOR"));
    assert!(same_name(Some("É"), "é"));
    assert!(!same_name(Some("Door"), "Door "));
    assert!(!same_name(None, "Door"));
}

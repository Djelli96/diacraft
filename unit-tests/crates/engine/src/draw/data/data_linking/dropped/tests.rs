use super::*;

#[test]
fn a_name_is_the_data_sets_with_room_for_a_number() {
    assert_eq!(name_of("Parts"), "Data - Parts");
    assert_eq!(name_of(" Parts\tof\u{FFFE}2026 "), "Data - Parts of 2026");
    assert_eq!(name_of(""), "Data -");
    assert_eq!(name_of(&"n".repeat(900)).chars().count(), MAX_NAME_CHARS - NUMBER_CHARS);
}

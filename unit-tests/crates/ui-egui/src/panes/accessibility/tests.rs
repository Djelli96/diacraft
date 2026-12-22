use super::*;

#[test]
fn the_counts_are_said_in_the_singular_where_there_is_one() {
    assert_eq!(counted(1, "error", "errors"), "1 error");
    assert_eq!(counted(0, "warning", "warnings"), "0 warnings");
    assert_eq!(counted(5, "error", "errors"), "5 errors");
}

#[test]
fn a_fix_has_the_words_of_its_button() {
    assert_eq!(fix_words("add_alt_text"), "Add Alt Text");
    assert_eq!(fix_words("rename_page"), "Rename Page");
    assert_eq!(fix_words("edit_hyperlink"), "Edit Hyperlink");
    assert_eq!(fix_words("something else"), "Fix");
}

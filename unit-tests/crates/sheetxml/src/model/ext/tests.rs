use super::*;

#[test]
fn a_keyed_name_is_a_kind_and_a_key_in_brackets_and_nothing_else_is() {
    assert_eq!(keyed_name("color", "30"), "color[30]");
    assert_eq!(keyed_name("rel", "/a|r"), "rel[/a|r]");
    assert!(is_keyed("color[30]"));
    assert!(is_keyed("a[]"));
    // An XML name has no bracket, so a name with one at the end only or at the start only is no key's.
    for name in ["", "x", "x]", "[x", "]x[", "diacraft:future", "x[y"] {
        assert!(!is_keyed(name), "{name:?}");
    }
}

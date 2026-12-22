use super::*;

#[test]
fn a_layers_name_is_its_value_trimmed_or_its_place() {
    assert_eq!(layer_name(Some("  Notes "), 3), "Notes");
    assert_eq!(layer_name(Some(""), 4), "Layer 4");
    assert_eq!(layer_name(None, 1), "Layer 1");
    assert_eq!(layer_name(Some(" \t "), 2), "Layer 2");
    assert_eq!(layer_name(Some("a\u{1b}b"), 1), "a b");
    assert_eq!(layer_name(Some(&"x".repeat(300)), 1).chars().count(), 255);
}

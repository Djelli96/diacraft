use super::*;

#[test]
fn plain_text_has_no_controls_and_is_cut_with_an_ellipsis() {
    assert_eq!(plain("  a\nb\tc  ", 20), "a b c");
    assert_eq!(plain("abcdef", 6), "abcdef");
    assert_eq!(plain("abcdefg", 6), "abcde\u{2026}");
    assert_eq!(plain("", 6), "");
}

#[test]
fn a_label_names_the_shape_and_its_id_once() {
    let mut shape = Shape::new(3);
    assert_eq!(label(&shape), "Shape 3");
    shape.name = Some("Rectangle".into());
    assert_eq!(label(&shape), "Rectangle 3");
    shape.name = Some("Rectangle.3".into());
    assert_eq!(label(&shape), "Rectangle.3");
}

#[test]
fn an_item_is_worded_by_what_each_side_holds() {
    assert_eq!(sentence("Box 1", "Data", Some("Cost"), Some("5"), Some("7")), "Box 1 \u{b7} Cost: was 5, now 7");
    assert_eq!(sentence("Box 1", "Data", Some("Cost"), None, Some("7")), "Box 1 \u{b7} Cost: added, now 7");
    assert_eq!(sentence("Box 1", "Data", Some("Cost"), Some("5"), None), "Box 1 \u{b7} Cost: removed, was 5");
    assert_eq!(sentence("Box 1", "Shape added", None, None, None), "Box 1 \u{b7} shape added");
}

#[test]
fn a_length_is_shown_in_the_page_unit_and_a_number_plainly() {
    assert_eq!(shown(ValueKind::Length, "2", Unit::Inch), "2 in");
    assert_eq!(shown(ValueKind::Scalar, "5", Unit::Inch), "5");
    assert_eq!(shown(ValueKind::Text, "  Hello ", Unit::Inch), "Hello");
    assert_eq!(shown(ValueKind::Angle, "0", Unit::Inch), "0 deg");
}

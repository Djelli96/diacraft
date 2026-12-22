use super::*;

#[test]
fn a_mapped_attribute_is_fed_by_the_cells_of_its_group_and_an_unmapped_one_by_none() {
    assert_eq!(cells_of(false, Ns::Fo, "font-size"), Some(&["Size"][..]));
    assert_eq!(cells_of(false, Ns::Style, "text-underline-style"), Some(&["Style", "DblUnderline"][..]));
    assert_eq!(cells_of(false, Ns::Style, "language-asian"), Some(&["LangID"][..]));
    assert_eq!(cells_of(true, Ns::Fo, "text-align"), Some(&["HorzAlign", "Flags"][..]));
    // Attributes the reader reads into no cell of a row: an underline's colour, the sizes of the other script types, the distance of the tab stops, a graphic property.
    for (paragraph, ns, local) in [
        (false, Ns::Style, "text-underline-color"),
        (false, Ns::Style, "font-size-asian"),
        (true, Ns::Style, "tab-stop-distance"),
        (false, Ns::Draw, "fill"),
    ] {
        assert_eq!(cells_of(paragraph, ns, local), None, "{local}");
    }
}

#[test]
fn only_the_values_the_cells_approximate_are_left_as_the_file_had_them() {
    for (local, value) in [
        ("text-align", "end"),
        ("font-size", "150%"),
        ("text-position", "super 58%"),
        ("text-transform", "lowercase"),
        ("text-underline-style", "dotted"),
        ("text-line-through-type", "none"),
        ("font-family", "'A Face'"),
    ] {
        assert!(only_approximated(local, value), "{local}={value}");
    }
    for (local, value) in [
        ("text-align", "center"),
        ("font-size", "14pt"),
        ("text-position", "sub"),
        ("text-transform", "uppercase"),
        ("text-underline-style", "solid"),
        ("text-line-through-type", "double"),
        ("font-name", "A Face"),
        ("font-weight", "bold"),
    ] {
        assert!(!only_approximated(local, value), "{local}={value}");
    }
}

#[test]
fn a_value_says_the_same_in_another_spelling() {
    for (local, a, b) in [
        ("color", "#AABBCC", "#aabbcc"),
        ("font-size", "0.25in", "18pt"),
        ("font-weight", "700", "bold"),
        ("font-weight", "300", "normal"),
        ("text-position", "super", "super 58%"),
    ] {
        assert!(same_value(local, a, b), "{local}: {a} {b}");
    }
    for (local, a, b) in
        [("font-size", "14pt", "18pt"), ("font-weight", "700", "normal"), ("font-weight", "x", "normal"), ("color", "#000000", "#ffffff")]
    {
        assert!(!same_value(local, a, b), "{local}: {a} {b}");
    }
}

#[test]
fn a_weight_that_odf_1_4_lists_no_value_for_is_the_value_it_lists_nearest() {
    assert_eq!(in_1_4_form(Ns::Fo, "font-weight", "250"), "200");
    assert_eq!(in_1_4_form(Ns::Fo, "font-weight", "bold"), "bold");
    assert_eq!(in_1_4_form(Ns::Draw, "font-weight", "250"), "250");
}

use super::*;

#[test]
fn every_style_of_the_reference_has_details_and_a_drawing_but_the_progress_bar() {
    let styles = crate::draw::data_graphic::definition::ItemType::DataBar.styles();
    let listed: Vec<&str> = styles.iter().copied().filter(|s| details(s).is_some()).collect();
    assert_eq!(listed.len(), 13);
    for style in listed {
        assert_eq!(draws(style), style != "Progress bar", "{style}");
        let rows = details(style).unwrap();
        assert_eq!(takes_fields(style), rows.iter().any(|(n, _)| field_number(n).is_some()), "{style}");
        assert!(rows.iter().enumerate().all(|(n, row)| rows.iter().skip(n + 1).all(|other| other.0 != row.0)), "{style}");
    }
}

#[test]
fn a_field_row_names_the_value_it_gives() {
    assert_eq!(field_number("Field 2"), Some(2));
    assert_eq!(field_number("field 5"), Some(5));
    for other in ["Field 1", "Field 6", "Field", "Label 2", ""] {
        assert_eq!(field_number(other), None, "{other:?}");
    }
}

#[test]
fn a_default_label_shows_in_brackets_and_a_callout_width_of_nothing_shows_0() {
    assert_eq!(shown_detail("Label", "Default"), "[Default]");
    assert_eq!(shown_detail("Label 3", "default"), "[Default]");
    assert_eq!(shown_detail("Label", "Cost"), "Cost");
    assert_eq!(shown_detail("Callout Width", "0"), "0");
    assert_eq!(shown_detail("Callout Height", "0"), "0");
    assert_eq!(shown_detail("Value Format", ""), "");
}

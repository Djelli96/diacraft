use super::*;

#[test]
fn a_style_alone_names_its_type_and_a_type_alone_takes_its_default_style() {
    let look = Look::parse(None, Some("progress BAR"), None).unwrap();
    assert_eq!((look.kind, look.style.as_str()), (ItemType::DataBar, "Progress bar"));
    let look = Look::parse(Some(ItemType::IconSet), None, None).unwrap();
    assert_eq!((look.kind, look.style.as_str()), (ItemType::IconSet, "Boxes"));
    let look = Look::parse(Some(ItemType::ColorByValue), Some(""), Some(ColoringMethod::Range)).unwrap();
    assert_eq!((look.kind, look.style.as_str(), look.coloring), (ItemType::ColorByValue, "", Some(ColoringMethod::Range)));
    assert!(Look::parse(None, None, None).is_err());
    assert!(Look::parse(Some(ItemType::Text), Some("Progress bar"), None).is_err());
    assert!(Look::parse(None, Some("no such style"), None).is_err());
    assert!(Look::parse(Some(ItemType::Text), None, Some(ColoringMethod::Unique)).is_err(), "a method goes with Color by Value alone");
}

#[test]
fn a_colour_item_of_ranges_has_four_with_no_fill_and_of_unique_values_a_row_for_each_value_ascending_with_the_generators_colours() {
    let (method, rows) = colours(ColoringMethod::Range, &[]);
    assert_eq!((method, rows.len()), (ColoringMethod::Range, 4));
    assert!(rows.iter().all(|r| r.fill.is_empty()), "a range row has no fill");
    let values: Vec<String> = ["On", "Off", "On", " ", "Idle"].iter().map(|s| (*s).to_owned()).collect();
    let (method, rows) = colours(ColoringMethod::Unique, &distinct(values.into_iter()));
    assert_eq!(method, ColoringMethod::Unique);
    let matches: Vec<&Matches> = rows.iter().map(|r| &r.matches).collect();
    assert_eq!(matches, [&Matches::Value("Idle".to_owned()), &Matches::Value("Off".to_owned()), &Matches::Value("On".to_owned())]);
    let fills: Vec<&str> = rows.iter().map(|r| r.fill.as_str()).collect();
    let want: Vec<String> = (1..=3).map(offered_fill).collect();
    assert_eq!(fills, want, "the generator's first three in the reference's form");
    assert_eq!(fills[0], "Theme(RGB(191, 64, 64))");
    let many: Vec<String> = (0..40).map(|n| n.to_string()).collect();
    assert_eq!(colours(ColoringMethod::Unique, &many).1.len(), MAX_VALUE_ROWS);
}

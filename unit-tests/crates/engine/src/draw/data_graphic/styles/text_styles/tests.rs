use super::*;
use crate::draw::data_graphic::definition::ItemType;

#[test]
fn every_text_style_is_drawn_and_has_its_rows_once() {
    for name in ItemType::Text.styles().iter().copied().filter(|s| *s != "Sail Tag") {
        assert!(draws(name), "{name}");
        if name == "Text callout" {
            continue;
        }
        let rows = table(name);
        assert!(!rows.is_empty(), "{name}");
        for (n, detail) in rows.iter().enumerate() {
            assert!(rows.iter().skip(n + 1).all(|d| d.row != detail.row && d.caption != detail.caption), "{name} {}", detail.caption);
            assert!(detail.choices.is_empty() || detail.choices.contains(&detail.default), "{name} {}", detail.caption);
            assert!(settings::of_caption(ItemType::Text, detail.caption).is_some_and(|d| d.row == detail.row), "{name} {}", detail.caption);
        }
    }
    assert!(!draws("Sail Tag") && !draws("Progress bar") && table("Sail Tag").is_empty());
}

#[test]
fn a_label_that_takes_its_fields_name_is_shown_in_brackets() {
    assert_eq!(shown_detail("Label", "Default"), "[Default]");
    assert_eq!(shown_detail("label", "default"), "[Default]");
    assert_eq!(shown_detail("Label", "Cost"), "Cost");
    assert_eq!(shown_detail("Fill Type", "Default"), "Default");
}

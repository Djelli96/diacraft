use super::*;

#[test]
fn a_typed_zoom_is_a_whole_number_from_1_to_the_top() {
    // Letter at 125% display scaling (top 2,478) and the 200 inch page (1,000).
    for (typed, percent) in [("1", 1.0), ("4", 4.0), ("117", 117.0), (" 60 % ", 60.0), ("999", 999.0), ("1250", 1250.0), ("2478", 2478.0)] {
        assert_eq!(parse_percent(typed, 2478), Ok(percent), "{typed:?}");
    }
    for refused in ["", "0", "abc", "117.5", "2479", "5000", "-20", "+5", "NaN", "inf", "%", "1e3", "5 0", "99999999999"] {
        assert_eq!(parse_percent(refused, 2478), Err("Type a whole number from 1 to 2478 percent.".to_owned()), "{refused:?}");
    }
    assert_eq!(parse_percent("1000", 1000), Ok(1000.0));
    assert!(parse_percent("1001", 1000).is_err());
}

#[test]
fn the_dialog_opens_on_the_listed_zoom_that_the_view_has() {
    assert_eq!(listed(1.0), Some(Choice::Preset(100)));
    assert_eq!(listed(4.0), Some(Choice::Preset(400)));
    assert_eq!(listed(1.17), None);
    assert_eq!(listed(f64::NAN), None);
}

#[test]
fn the_choices_are_the_nine_of_the_specification_in_order_and_each_name_is_its_own() {
    let names: Vec<&str> = CHOICES.iter().map(|(_, name, _)| *name).collect();
    assert_eq!(names, ["400", "200", "150", "100", "75", "50", "page_width", "whole_page", "percent"]);
    assert_eq!(CHOICES.get(3).map(|c| c.2), Some("100% (Actual size)"), "observed");
    assert_eq!(CHOICES.get(8).map(|c| c.2), Some("Percentage:"), "observed");
    for (choice, name, _) in CHOICES {
        assert_eq!(choice.name(), name);
    }
}

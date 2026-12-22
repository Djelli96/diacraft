use serde_json::json;

use super::*;

#[test]
fn a_count_is_a_whole_number_from_1_to_50() {
    for (text, want) in [
        ("1", Some(1)),
        (" 50 ", Some(50)),
        ("0", None),
        ("51", None),
        ("-3", None),
        ("2.5", None),
        ("", None),
        ("two", None),
        ("999999999999", None),
    ] {
        assert_eq!(side(text), want, "{text:?}");
    }
}

#[test]
fn the_line_says_how_many_and_how_far_apart() {
    assert_eq!(line("1", "5", Some("6 in")), "5 plants, centers 6 in apart");
    assert_eq!(line("1", "1", Some("6 in")), "1 plant, centers 6 in apart");
    assert_eq!(line("3", "4", Some("15 cm")), "12 plants in 3 rows of 4, centers 15 cm apart");
    assert_eq!(line("1", "5", None), "5 plants. This plant has no spacing: set Spacing in its Shape Data first.");
    assert_eq!(line("", "5", Some("6 in")), "Rows and columns are whole numbers from 1 to 50.");
    assert_eq!(line("21", "20", None), "A block holds at most 400 plants, not 420.");
    assert_eq!(line("20", "20", Some("1 in")), "400 plants in 20 rows of 20, centers 1 in apart");
}

#[test]
fn the_plant_is_named_by_its_variety_and_spaced_by_a_spacing_above_0() {
    let list = |variety: &str, value: Value, shown: &str| json!({"name": "Sheet.7", "fields": [{"row": "variety", "value": variety, "shown": variety}, {"row": "Spacing", "value": value, "shown": shown}]});
    assert_eq!(plant_words(&list("Carrot", json!(6.0), "6 in")), ("Carrot".to_owned(), Some("6 in".to_owned())));
    assert_eq!(plant_words(&list("Carrot", json!("6"), "6 in")), ("Carrot".to_owned(), Some("6 in".to_owned())));
    assert_eq!(plant_words(&list("", json!(0.0), "0 in")), ("Sheet.7".to_owned(), None));
    assert_eq!(plant_words(&list("Carrot", json!(null), "")), ("Carrot".to_owned(), None));
    assert_eq!(plant_words(&json!({})), (String::new(), None));
    // Whatever a file holds is cut short and escaped before it is drawn.
    let (name, _) = plant_words(&list(&"x".repeat(1_000), json!(1.0), "1 in"));
    assert!(name.chars().count() <= 61, "{}", name.chars().count());
}

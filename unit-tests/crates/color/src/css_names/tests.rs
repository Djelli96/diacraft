use super::*;

#[test]
fn the_table_is_sorted_and_unique() {
    assert!(NAMED.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(NAMED.iter().map(|(n, _)| n.len()).max(), Some(LONGEST));
}

#[test]
fn every_name_is_found_in_either_case() {
    for (name, rgb) in NAMED {
        assert_eq!(lookup(name), Some(rgb), "{name}");
        assert_eq!(lookup(&name.to_ascii_uppercase()), Some(rgb), "{name}");
    }
}

#[test]
fn a_name_is_a_name_and_nothing_else_is_one() {
    assert_eq!(lookup("Red"), Some([255, 0, 0]));
    assert_eq!(lookup("CornflowerBlue"), Some([100, 149, 237]));
    for no in
        ["", "transparent", "reddish", " red", "red ", "light-blue", "light blue", "light_blue", "r\u{e9}d", "\u{212a}haki", &"a".repeat(10_000)]
    {
        assert_eq!(lookup(no), None, "{no:?}");
    }
}

use super::{LONGEST, NAMED, lookup};

#[test]
fn the_table_is_sorted_and_unique_and_its_longest_name_is_the_limit() {
    assert!(NAMED.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(NAMED.iter().map(|(name, _)| name.len()).max(), Some(LONGEST));
    assert!(NAMED.iter().all(|(name, _)| name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())));
}

#[test]
fn every_name_is_found_in_either_case() {
    for (name, rgb) in NAMED {
        assert_eq!(lookup(name), Some(rgb), "{name}");
        assert_eq!(lookup(&name.to_ascii_uppercase()), Some(rgb), "{name}");
    }
}

#[test]
fn a_name_is_folded_by_its_letter_case_and_by_nothing_else() {
    for grey in ["LightGrey", "lightgrey", "LIGHTGRAY"] {
        assert_eq!(lookup(grey), Some([0xd3, 0xd3, 0xd3]), "{grey}");
    }
    assert_eq!(lookup("gray50"), Some([0x7f, 0x7f, 0x7f]));
    assert_eq!(lookup("lightblue2"), Some([0xb2, 0xdf, 0xee]));
    assert_eq!(lookup("crimson"), Some([0xdc, 0x14, 0x3c]));
    assert_eq!(lookup("webgreen"), Some([0x00, 0x80, 0x00]));
    for no in ["", "light grey", "light-grey", " red", "red ", "none", "transparent", "invis", "r\u{e9}d", "\u{212a}haki", &"a".repeat(10_000)] {
        assert_eq!(lookup(no), None, "{no:?}");
    }
}

/// And the two values where this table and the CSS one differ most.
#[test]
fn gray_is_graphvizs_and_green_is_not_the_css_one() {
    assert_eq!(lookup("gray"), Some([0xc0, 0xc0, 0xc0]));
    assert_eq!(lookup("Grey"), Some([0xc0, 0xc0, 0xc0]));
    assert_eq!(lookup("x11gray"), Some([0xbe, 0xbe, 0xbe]));
    assert_eq!(lookup("green"), Some([0x00, 0xff, 0x00]));
    assert_eq!(crate::css_named("green"), Some([0x00, 0x80, 0x00]));
}

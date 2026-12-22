use super::*;

#[test]
fn a_text_is_checked_at_the_cap_and_for_the_characters_xml_cannot_hold() {
    assert!(check_text("title", "").is_ok());
    assert!(check_text("title", &"a".repeat(MAX_TEXT_CHARS)).is_ok());
    let words = check_text("title", &"a".repeat(MAX_TEXT_CHARS + 1)).unwrap_err().message;
    assert!(words.contains("title") && words.contains("32768"), "{words}");
    // The cap counts characters, not bytes.
    assert!(check_text("title", &"\u{e9}".repeat(MAX_TEXT_CHARS)).is_ok());
    for fine in ["tab\there", "line\nbreak", "carriage\rreturn", "\u{7f}\u{85}", "\u{a0}", "emoji \u{1f600}"] {
        assert!(check_text("description", fine).is_ok(), "{fine:?}");
    }
    for bad in ["\u{0}", "\u{1}", "\u{b}", "\u{c}", "\u{1b}", "\u{1f}", "\u{fffe}", "\u{ffff}"] {
        let words = check_text("description", bad).unwrap_err().message;
        assert!(words.contains("description") && words.contains("control characters"), "{bad:?}: {words}");
    }
}

#[test]
fn a_part_is_cut_at_the_cap_and_says_how_long_the_whole_text_is() {
    let long = "x".repeat(MAX_TEXT_CHARS + 10);
    let text = diacraft_doc::alt_text::Text { text: &long, from: Where::Own, formula: None, guarded: false };
    let part = Part::of(&text);
    assert_eq!((part.text.chars().count(), part.length), (MAX_TEXT_CHARS, MAX_TEXT_CHARS + 10));
    let short = diacraft_doc::alt_text::Text { text: "caf\u{e9}", from: Where::Master(3), formula: Some("Prop.Name"), guarded: true };
    let part = Part::of(&short);
    assert_eq!(
        (part.text.as_str(), part.length, part.from, part.formula.as_deref(), part.protected),
        ("caf\u{e9}", 4, Where::Master(3), Some("Prop.Name"), true)
    );
}

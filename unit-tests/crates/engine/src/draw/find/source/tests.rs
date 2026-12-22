use super::*;

#[test]
fn a_quoted_string_formula_is_read_and_written_with_its_quotes_doubled() {
    for text in ["", "plain", "say \"hi\"", "\"", "\"\"", "a\"\"b", "tab\there", "é 🙂"] {
        assert_eq!(literal_of(&quoted(text)).as_deref(), Some(text), "{text:?}");
    }
    assert_eq!(quoted("a\"b"), "\"a\"\"b\"");
    assert_eq!(literal_of("  \"padded\"  ").as_deref(), Some("padded"), "a formula is trimmed");
    for not_a_literal in ["", "abc", "\"", "\"abc", "abc\"", "\"a\"b\"", "\"a\" & \"b\"", "Width*2", "\"a\"&\"b\"", "1"] {
        assert_eq!(literal_of(not_a_literal), None, "{not_a_literal:?}");
    }
}

#[test]
fn a_cell_of_text_may_not_become_a_number() {
    assert!(stays_text("hello") && stays_text("") && stays_text("TRUE") && stays_text("#ff0000"));
    assert!(!stays_text("42") && !stays_text("1.5") && !stays_text("-3") && !stays_text("1.#INF"));
}

#[test]
fn the_words_of_the_places_are_the_commands() {
    for kind in [Kind::Name, Kind::Text, Kind::Data, Kind::User] {
        assert_eq!(Kind::from_word(kind.word()), Some(kind));
    }
    assert_eq!(Kind::from_word("notes"), None);
    assert!(Kind::Name < Kind::Text && Kind::Text < Kind::Data && Kind::Data < Kind::User, "the order of a shape's places");
}

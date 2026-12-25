use super::super::*;
use crate::ext::payload::tests::glue;
use crate::limits::Limits;

/// An attribute value is written up to what the file's attribute holds and refused past it, in words.
#[test]
fn a_value_of_the_most_item_bytes_is_encoded_and_one_byte_more_is_refused() {
    let named = |n: usize| Tier2 { name: Some("a".repeat(n)), ..Tier2::default() };
    assert!(matches!(encode(&named(MOST_ITEM_BYTES)), Ok(Some(_))));
    assert!(encode(&named(MOST_ITEM_BYTES + 1)).is_err());
}

/// The place an end glued to a connector was written at rides in its token, and reads back.
#[test]
fn the_place_of_an_end_glued_to_a_connector_rides_in_its_token() {
    let mut g = glue(false, 6);
    g.at = (3_000_000, -6_020_000);
    let t = Tier2 { connects: vec![g.clone()], ..Tier2::default() };
    let attrs = encode(&t).unwrap().unwrap();
    let (_, text) = attrs.iter().find(|(name, _)| name == names::CONNECTS).expect("the attribute");
    assert_eq!(text, "e6:101:12:Connections_2EX2:3000000:-6020000");
    assert_eq!(decode_free(&Limits::default(), 1_000, &attrs).unwrap().0.connects, vec![g]);
    // One number of the place is no place.
    let pairs = vec![(names::CONNECTS.to_owned(), "e6:101:12:Connections_2EX2:3000000".to_owned())];
    assert!(decode_free(&Limits::default(), 1_000, &pairs).unwrap().0.connects.is_empty());
}

fn section(name: &str, ix: Option<u32>, cell: &str) -> Arc<Section> {
    let mut section = Section::new(name, ix);
    let value = diacraft_doc::Value::from_text(cell);
    section.cells.insert(diacraft_doc::CellName::new("Note"), diacraft_doc::Cell::constant(value));
    Arc::new(section)
}

/// A text put with its rows takes the place of what was carried of them and of what was said to be gone. A section of another kind stays, and of two sections of one key both are carried.
#[test]
fn a_text_and_its_rows_take_the_place_of_the_ones_carried() {
    let key = |name: &str| diacraft_doc::SectionKey::new(name, None);
    let mut t = Tier2 {
        sections: vec![section("Character", None, "old"), section("Property", None, "kept")],
        gone: vec![Gone::Text, Gone::Section(key("Paragraph")), Gone::Section(key("Control"))],
        ..Tier2::default()
    };
    let sheet = Sheet {
        sections: vec![
            section("Paragraph", None, "new"),
            section("Character", None, "new"),
            section("Character", None, "second"),
            section("User", None, "no"),
        ],
        ..Sheet::default()
    };
    let chars = |s: &str| TextPart::Chars(Arc::from(s));
    t.put_text_with_rows(&Text { parts: vec![TextPart::Cp(1), chars("a"), chars("b")], ..Text::default() }, &sheet);
    assert_eq!(t.text.as_ref().map(|t| t.parts.clone()), Some(vec![TextPart::Cp(1), chars("ab")]));
    let said: Vec<(&str, &str)> =
        t.sections.iter().map(|s| (s.name.as_str(), s.cells.get("Note").and_then(|c| c.value.as_ref()).map_or("", |v| v.text()))).collect();
    assert_eq!(said, [("Property", "kept"), ("Paragraph", "new"), ("Character", "new"), ("Character", "second")]);
    assert_eq!(t.gone, [Gone::Section(key("Control"))]);
}

/// The rows of the runs, paragraphs and fields of a text too long to ride are left to the markup, whether they were carried or said to be gone. Every other section stays, and so do all rows of
/// a text that needs no data.
#[test]
fn the_rows_left_to_the_markup_are_those_of_the_runs_and_paragraphs() {
    let key = |name: &str| Gone::Section(diacraft_doc::SectionKey::new(name, None));
    let sections = ["Character", "Field", "Property"].map(|name| section(name, None, "x")).to_vec();
    let mut t = Tier2 { sections, ..Tier2::default() };
    let mut gone = vec![key("Paragraph"), Gone::Name, key("Control")];
    let before = (t.clone(), gone.clone());
    t.leave_text_rows(Some(Riding::Unneeded), &mut gone);
    assert_eq!((t.clone(), gone.clone()), before);
    t.leave_text_rows(Some(Riding::TooLong), &mut gone);
    assert_eq!(t.sections.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Property"]);
    assert_eq!(gone, [Gone::Name, key("Control")]);
}

/// The line break that ends the text is one attribute with one value; another value of it says nothing.
#[test]
fn the_line_break_that_ends_the_text_is_written_and_read_back() {
    let t = Tier2 { text_end: true, ..Tier2::default() };
    let attrs = encode(&t).unwrap().unwrap();
    assert!(attrs.contains(&(names::TEXT_END.to_owned(), "lf".to_owned())), "{attrs:?}");
    assert_eq!(decode_free(&Limits::default(), 1_000, &attrs).unwrap().0, t);
    for other in ["", "crlf", "LF", "1"] {
        let pairs = vec![(names::TEXT_END.to_owned(), other.to_owned())];
        assert!(!decode_free(&Limits::default(), 1_000, &pairs).unwrap().0.text_end, "{other:?}");
    }
}

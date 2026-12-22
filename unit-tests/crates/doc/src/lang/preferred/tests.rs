use std::sync::Arc;

use super::*;
use crate::lang::parse;
use crate::{Cell, CellAddr, Value};

fn tag(text: &str) -> Tag {
    parse(text).expect("a tag")
}

/// A drawing that states no language is read in the preferred one; one that states one keeps it. One test: the value is the program's own, so no two tests change it.
#[test]
fn a_drawing_with_no_language_reads_the_preferred_one_and_a_stated_one_wins() {
    let mut doc = Document::empty();
    set_preferred_language(None);
    assert_eq!(reading_language(&doc).as_str(), "en-US");
    set_preferred_language(Some(tag("tr-TR")));
    assert_eq!(preferred_language(), Some(tag("tr-TR")));
    assert_eq!(reading_language(&doc).as_str(), "tr-TR");
    Arc::make_mut(&mut doc.sheet).set_cell(&CellAddr::direct("DocLangID"), Cell::constant(Value::from_text("de-DE"))).expect("a cell");
    assert_eq!(reading_language(&doc).as_str(), "de-DE", "what the drawing states wins");
    set_preferred_language(None);
}

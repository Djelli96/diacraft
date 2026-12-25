//! What the check is charged for the texts it walks to tell which rows they name: the text of a master for each shape that shows it, and a text for each section that asks about it.

use std::sync::Arc;

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::super::Compare;

/// The steps of the check of `before` against `after`, run to its end.
fn steps_of(before: &Document, after: &Document) -> u64 {
    let mut walk = Compare::new(before, after, false, u64::MAX);
    walk.run().unwrap();
    walk.steps()
}

/// A text of `marks` markers and one word.
fn long_text(marks: usize) -> Vec<TextPart> {
    let mut text = vec![TextPart::Cp(0); marks];
    text.push(TextPart::Chars(Arc::from("a")));
    text
}

#[test]
fn the_text_of_a_master_is_charged_for_each_shape_that_shows_it() {
    let (shapes, marks) = (200_u32, 5_000_usize);
    let card = ShapeBuilder::new(5).row_cell("Character", None, RowKey::Ix(0), "Size", "0.25").text_parts(long_text(marks));
    let mut page = PageBuilder::new().name("Page-1");
    for id in 1..=shapes {
        page = page.shape(ShapeBuilder::new(id).master(1).row_cell("Character", None, RowKey::Ix(1), "Style", "1"));
    }
    let doc = DocBuilder::new().master(1, MasterBuilder::new().name("M").shape(card)).page(1, page).build();
    let steps = steps_of(&doc, &doc);
    assert!(steps >= u64::from(shapes) * marks as u64, "{steps} steps for {shapes} shapes that show a text of {marks} markers");
}

#[test]
fn a_text_is_charged_for_each_section_of_one_name_that_asks_about_it() {
    let (sections, marks) = (200_u32, 5_000_usize);
    let mut shape = ShapeBuilder::new(1).text_parts(long_text(marks));
    for ix in 0..sections {
        shape = shape.row_cell("Character", Some(ix), RowKey::Ix(1), "Style", "1");
    }
    let before = DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(shape)).build();
    // The file holds none of the sections.
    let kept = ShapeBuilder::new(1).text_parts(long_text(marks));
    let after = DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(kept)).build();
    let steps = steps_of(&before, &after);
    assert!(steps >= u64::from(sections) * marks as u64, "{steps} steps for {sections} sections of a text of {marks} markers");
}

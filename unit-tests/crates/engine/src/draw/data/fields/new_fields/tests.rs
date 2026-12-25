use std::sync::Arc;

use diacraft_doc::{Page, Shape, ShapeList, Text, TextPart};

use super::*;

/// A drawing of one page whose shapes show the texts `texts`.
fn drawing(texts: Vec<Vec<TextPart>>) -> Document {
    let mut doc = Document::new_blank();
    let mut page = Page::clone(doc.pages.get(0).unwrap());
    let shapes = (1u32..).zip(texts).map(|(id, parts)| {
        let mut shape = Shape::new(id);
        shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
        Arc::new(shape)
    });
    page.shapes = ShapeList::from_vec(shapes.collect());
    doc.pages.set(0, Arc::new(page)).unwrap();
    doc
}

fn field(ix: u32) -> TextPart {
    TextPart::Fld { ix, text: Arc::from("1") }
}

/// The note counts the fields made since the file was read, and says what another program has of them and that DiaCraft keeps them.
#[test]
fn the_note_says_that_another_program_shows_the_text_of_a_new_field_and_diacraft_keeps_it() {
    let file = drawing(vec![vec![field(0)], vec![]]);
    assert_eq!(new_fields_note(&file, Some(&file)), None);
    let one = new_fields_note(&drawing(vec![vec![field(0)], vec![field(0)]]), Some(&file)).unwrap();
    assert!(one.starts_with("1 new field written as the text it shows: ") && one.contains("DiaCraft keeps the field in its own data"), "{one}");
    let two = new_fields_note(&drawing(vec![vec![field(0), field(1)], vec![field(0)]]), Some(&file)).unwrap();
    assert!(two.starts_with("2 new fields written as the text they show: ") && two.contains("DiaCraft keeps the fields in its own data"), "{two}");
}

/// A text past what an attribute of the file holds is not in DiaCraft's data: the note does not say that DiaCraft keeps its field.
#[test]
fn the_note_does_not_say_that_diacraft_keeps_the_field_of_a_text_too_long_for_its_data() {
    let long = drawing(vec![vec![TextPart::Chars(Arc::from("a".repeat(600_000))), field(0)]]);
    let note = new_fields_note(&long, None).unwrap();
    assert!(note.starts_with("1 new field written as the text it shows: ") && !note.contains("DiaCraft keeps"), "{note}");
    assert!(note.contains("a .diacraft drawing holds them all"), "{note}");
}

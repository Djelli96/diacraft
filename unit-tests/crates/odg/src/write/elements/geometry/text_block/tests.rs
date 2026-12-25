use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Text, TextPart, Value};

use super::*;

const WIDE: [(&str, f64); 4] = [("TxtPinX", 0.25), ("TxtPinY", 2.0), ("TxtWidth", 3.0), ("TxtHeight", 1.0)];

/// A shape 1 wide and 4 high with the cells `more`, which shows the words `words`.
fn shape(more: &[(&str, f64)], words: &str) -> Shape {
    let mut sheet = Sheet::default();
    for (name, value) in [("Width", 1.0), ("Height", 4.0)].iter().chain(more) {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
    }
    let mut shape = Shape::new(1);
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    shape
}

#[test]
fn a_turned_block_maps_the_pin_and_both_extents_and_one_the_file_cannot_say_stays_in_its_cells() {
    let turned = |more: &[(&str, f64)]| block_text_area(&shape(&[&WIDE[..], &[("TxtAngle", 0.5)], more].concat(), "Title"));
    assert_eq!(turned(&[]).as_deref(), Some("-27000 8100 37800 13500"));
    assert_eq!(turned(&[("Width", 0.0)]), None);
    assert_eq!(turned(&[("Width", 1e-30)]), None);
    assert_eq!(turned(&[("TxtLocPinX", 1.0)]), None, "ODF turns the rectangle about its middle");
    assert_eq!(turned(&[("TxtLocPinX", 1.5)]).as_deref(), Some("-27000 8100 37800 13500"));
    assert_eq!(turned(&[("TxtHeight", -1.0)]), None);
    // A turned text with no block of its own is the frame's, which the file says with no attribute.
    assert_eq!(block_text_area(&shape(&[("TxtAngle", 0.5)], "Title")), None);
}

#[test]
fn a_block_of_its_own_with_no_turn_is_said_wherever_its_local_pin_is_and_the_frames_own_is_not() {
    let block = |more: &[(&str, f64)]| block_text_area(&shape(more, "Title"));
    assert_eq!(block(&WIDE).as_deref(), Some("-27000 8100 37800 13500"));
    assert_eq!(block(&[]), None);
    assert_eq!(block(&[("TxtPinX", 0.5), ("TxtPinY", 2.0), ("TxtWidth", 1.0), ("TxtHeight", 4.0), ("TxtLocPinX", 0.5), ("TxtLocPinY", 2.0)]), None);
    // A name below its symbol: the pin at the lower edge and the top of the block on it.
    let below = [("TxtPinY", 0.0), ("TxtHeight", 1.0), ("TxtLocPinY", 1.0)];
    assert_eq!(block(&below).as_deref(), Some("0 21600 21600 27000"));
    // One cell is enough: the others are the frame's.
    assert_eq!(block(&[("TxtHeight", 2.0)]).as_deref(), Some("0 5400 21600 16200"));
    assert_eq!(block(&[("TxtLocPinX", 0.0)]).as_deref(), Some("10800 0 32400 21600"));
    assert_eq!(block(&[("TxtHeight", 0.0)]), None);
    // No words are seen, so none have a place.
    assert_eq!(block_text_area(&shape(&WIDE, " ")), None);
}

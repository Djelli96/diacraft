//! The way from the check's text back to the characters of the shape.

use super::*;

fn paragraph(text: &str, start: usize, fields: Vec<usize>) -> Paragraph {
    Paragraph { text: text.to_owned(), spans: Vec::new(), start, fields }
}

#[test]
fn a_field_is_a_character_of_the_check_and_none_of_the_shape() {
    // "ab[field]cd": the check's text is five characters, the shape's text four.
    let p = paragraph("ab\u{fffc}cd", 10, vec![2]);
    assert_eq!((0..=5).map(|at| p.editable(at)).collect::<Vec<_>>(), [10, 11, 12, 12, 13, 14]);
}

#[test]
fn two_fields_and_none() {
    let p = paragraph("\u{fffc}a\u{fffc}b", 3, vec![0, 2]);
    assert_eq!((0..=4).map(|at| p.editable(at)).collect::<Vec<_>>(), [3, 3, 4, 4, 5]);
    let q = paragraph("ab", 7, Vec::new());
    assert_eq!((q.editable(0), q.editable(2)), (7, 9));
}

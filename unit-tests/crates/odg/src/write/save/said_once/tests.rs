use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::{SaidOnce, SaveNote};

/// The words that other programs show otherwise have one note for the whole save, the last, with the first such shape of the drawing by the order of its pages and the number of them. The note of the outlines is the first.
#[test]
fn a_save_says_once_which_words_other_programs_show_otherwise() {
    let mut doc = Document::new_blank();
    doc.pages.get_mut(0).map(Arc::make_mut).unwrap().id = 7;
    doc.pages.push(Arc::new(Page::new(3, "Second")));
    let mut notes = vec![SaveNote::SignatureStale];
    SaidOnce::default().put(&mut notes, &doc);
    assert_eq!(notes, [SaveNote::SignatureStale]);
    let said = SaidOnce { rectangles: 2, plain_words: [(3, 1), (7, 9), (7, 4)].into() };
    said.put(&mut notes, &doc);
    let plain = SaveNote::TextShownPlain { page: 0, shape: 4, shapes: 3 };
    assert_eq!(notes, [SaveNote::OutlinesOverBudget { shapes: 2 }, SaveNote::SignatureStale, plain]);
    let words = |shapes| SaveNote::TextShownPlain { page: 0, shape: 4, shapes }.to_string();
    assert!(words(1).starts_with("the words of 1 shape have a format") && words(1).contains("(it is shape 4 on page 1)"), "{}", words(1));
    assert!(words(3).starts_with("the words of 3 shapes have a format") && words(3).contains("(the first is shape 4 on page 1)"), "{}", words(3));
}

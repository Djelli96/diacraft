//! A long paragraph is cut into pieces at white space, each with the spans of language that lie in it.

use diacraft_doc::lang::{self, Effective};
use diacraft_proof::Span;

use super::{PIECE_BYTES, cut_of, spans_within};

fn span(from: usize, to: usize, tag: &str) -> Span {
    Span { range: from..to, language: Effective::Language(lang::parse(tag).unwrap()) }
}

#[test]
fn a_short_text_is_one_piece() {
    assert_eq!(cut_of("one two"), 7);
    assert_eq!(cut_of(""), 0);
}

#[test]
fn a_long_text_is_cut_after_the_last_space_before_the_bound() {
    let text = format!("{} {}", "a".repeat(PIECE_BYTES - 10), "b".repeat(20));
    assert_eq!(cut_of(&text), PIECE_BYTES - 9, "after the space");
}

#[test]
fn a_long_text_with_no_space_is_cut_before_the_character_that_would_pass_the_bound() {
    assert_eq!(cut_of(&"a".repeat(PIECE_BYTES + 5)), PIECE_BYTES);
    // A character of three bytes that would cross the bound stays whole in the next piece.
    let text = format!("{}{}", "a".repeat(PIECE_BYTES - 1), "\u{20ac}".repeat(4));
    assert_eq!(cut_of(&text), PIECE_BYTES - 1);
    assert!(text.is_char_boundary(cut_of(&text)));
}

#[test]
fn the_spans_of_a_piece_are_counted_from_its_start_and_cut_to_it() {
    let spans = [span(0, 10, "en-US"), span(10, 30, "de-DE"), span(30, 40, "fr-FR")];
    assert_eq!(spans_within(&spans, 8, 32), [span(0, 2, "en-US"), span(2, 22, "de-DE"), span(22, 24, "fr-FR")]);
    assert_eq!(spans_within(&spans, 10, 30), [span(0, 20, "de-DE")]);
    assert!(spans_within(&spans, 40, 50).is_empty());
}

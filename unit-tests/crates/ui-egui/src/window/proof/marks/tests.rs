//! The word being typed and the places of the marks in the editor's own characters.

use diacraft_engine::proof::EditorFinding;

use super::{EditorMarks, Mark, marks_of};

fn finding(word: &str, start: usize, end: usize) -> EditorFinding {
    EditorFinding { start, end, word: word.to_owned(), language: None, repeated: false }
}

fn mark(from: usize, to: usize) -> Mark {
    Mark { chars: from..to, word: "helo".to_owned(), language: None, repeated: false }
}

fn shown(marks: &EditorMarks) -> Vec<(usize, usize)> {
    marks.shown().map(|m| (m.chars.start, m.chars.end)).collect()
}

/// An editor on `text` that typed it to `typed`, one caret after the last character, with a mark over `from..to`.
fn typed(text: &str, typed: &str, from: usize, to: usize) -> EditorMarks {
    let mut marks = EditorMarks::of(text);
    marks.follow(text, Some((0, text.chars().count())), true);
    let n = typed.chars().count();
    marks.follow(typed, Some((n, n)), true);
    marks.take(vec![mark(from, to)], Vec::new(), None);
    marks
}

#[test]
fn a_word_of_a_box_that_opens_on_it_is_marked() {
    let mut marks = EditorMarks::of("helo");
    marks.follow("helo", Some((0, 4)), true);
    marks.take(vec![mark(0, 4)], Vec::new(), None);
    assert_eq!(shown(&marks), [(0, 4)], "nothing is being typed");
}

#[test]
fn the_word_being_typed_has_no_mark_until_the_caret_leaves_it() {
    let mut marks = typed("The ", "The helo", 4, 8);
    assert_eq!(shown(&marks), [], "typing");
    // The same text in a later frame, the caret where it was.
    marks.follow("The helo", Some((8, 8)), true);
    assert_eq!(shown(&marks), []);
    marks.follow("The helo", Some((0, 0)), true);
    assert_eq!(shown(&marks), [(4, 8)], "the caret left");
    marks.follow("The helo", Some((8, 8)), true);
    assert_eq!(shown(&marks), [(4, 8)], "coming back does not hide it again");
}

#[test]
fn a_space_ends_the_word_and_typing_into_it_begins_it_again() {
    let mut marks = typed("The helo", "The helo ", 4, 8);
    assert_eq!(shown(&marks), [(4, 8)], "the caret is past the word");
    marks.follow("The heloo ", Some((9, 9)), true);
    marks.take(vec![mark(4, 9)], Vec::new(), None);
    assert_eq!(shown(&marks), [], "typing into it");
    marks.follow("The heloo ", Some((2, 5)), true);
    assert_eq!(shown(&marks), [(4, 9)], "a selection ends it");
}

#[test]
fn a_word_that_starts_where_the_caret_is_was_not_typed() {
    let marks = typed("", "a ", 2, 6);
    assert_eq!(shown(&marks), [(2, 6)]);
}

#[test]
fn the_mark_at_a_place_holds_it_or_ends_there() {
    let mut marks = EditorMarks::of("a helo");
    marks.take(vec![mark(2, 6)], Vec::new(), None);
    assert!(marks.at(2).is_some() && marks.at(4).is_some() && marks.at(6).is_some());
    assert!(marks.at(1).is_none() && marks.at(7).is_none());
}

#[test]
fn take_says_whether_anything_changed() {
    let mut marks = EditorMarks::of("");
    assert!(marks.take(vec![mark(0, 4)], Vec::new(), None));
    assert!(!marks.take(vec![mark(0, 4)], Vec::new(), None));
    assert!(marks.take(Vec::new(), Vec::new(), None));
}

#[test]
fn a_mark_stands_on_the_editors_characters_where_the_shape_drops_one() {
    // The shape holds "a teh cat"; the editor also holds two characters no text can (a carriage return and U+0001).
    let marks = marks_of("a\r teh\u{1} cat", &[finding("teh", 2, 5), finding("cat", 6, 9)]);
    let places: Vec<(usize, usize)> = marks.iter().map(|m| (m.chars.start, m.chars.end)).collect();
    assert_eq!(places, [(3, 6), (8, 11)]);
}

#[test]
fn a_finding_past_the_text_or_empty_is_left_out() {
    assert_eq!(marks_of("abc", &[finding("x", 2, 2), finding("y", 2, 9)]), []);
}

#[test]
fn a_loading_language_is_named() {
    let mut marks = EditorMarks::of("");
    assert_eq!(marks.status_words(), None);
    marks.take(Vec::new(), vec![diacraft_engine::doc::lang::parse("pt-BR").unwrap()], None);
    assert_eq!(marks.status_words().as_deref(), Some("Loading the dictionary for Portuguese (Brazil)..."));
}

#[test]
fn several_loading_languages_are_named_with_commas_between() {
    let mut marks = EditorMarks::of("");
    let tag = |text: &str| diacraft_engine::doc::lang::parse(text).unwrap();
    marks.take(Vec::new(), vec![tag("pt-BR"), tag("en-GB")], None);
    assert_eq!(marks.status_words().as_deref(), Some("Loading the dictionaries for Portuguese (Brazil), English (United Kingdom)..."));
}

#[test]
fn a_dictionary_that_will_not_come_is_said_when_none_is_on_its_way() {
    let mut marks = EditorMarks::of("");
    let note = "English proofing is not available in this build.".to_owned();
    assert!(marks.take(Vec::new(), Vec::new(), Some(note.clone())), "a note is a change");
    assert_eq!(marks.status_words().as_deref(), Some(note.as_str()));
    assert!(!marks.take(Vec::new(), Vec::new(), Some(note.clone())));
    marks.take(Vec::new(), vec![diacraft_engine::doc::lang::parse("pt-BR").unwrap()], Some(note));
    assert_eq!(marks.status_words().as_deref(), Some("Loading the dictionary for Portuguese (Brazil)..."), "a dictionary on its way is said first");
    assert!(marks.take(Vec::new(), Vec::new(), None));
    assert_eq!(marks.status_words(), None);
}

#[test]
fn a_right_press_names_the_word_it_was_on_and_the_keyboard_the_word_at_the_caret() {
    let mut marks = EditorMarks::of("a helo wrld");
    marks.take(vec![mark(2, 6), mark(7, 11)], Vec::new(), None);
    let found = |marks: &EditorMarks, caret| marks.menu_mark(caret).map(|m| m.chars);
    assert_eq!(found(&marks, Some(3)), Some(2..6), "the keyboard is at first");
    marks.pressed(Some(7..11));
    assert_eq!(found(&marks, Some(3)), Some(7..11), "the press, not the caret");
    marks.pressed(None);
    assert_eq!(found(&marks, Some(3)), None, "a press off every word");
    marks.keyed();
    assert_eq!(found(&marks, Some(9)), Some(7..11));
    assert_eq!(found(&marks, Some(1)), None);
    assert_eq!(found(&marks, None), None);
}

#[test]
fn a_change_by_the_menu_is_not_typing() {
    let mut marks = typed("The ", "The helo", 4, 8);
    marks.edited("The hello", Some((9, 9)));
    marks.take(vec![mark(4, 9)], Vec::new(), None);
    assert_eq!(shown(&marks), [(4, 9)]);
}

#[test]
fn the_suggestions_are_kept_for_one_word_in_one_language() {
    let mut marks = EditorMarks::of("");
    let en = diacraft_engine::doc::lang::parse("en-US").unwrap();
    let de = diacraft_engine::doc::lang::parse("de-DE").unwrap();
    assert_eq!(marks.kept_suggestions("teh", &en), None);
    marks.keep_suggestions("teh", &en, &["the".to_owned()]);
    assert_eq!(marks.kept_suggestions("teh", &en), Some(vec!["the".to_owned()]));
    assert_eq!(marks.kept_suggestions("teh", &de), None);
    assert_eq!(marks.kept_suggestions("Teh", &en), None);
}

#[test]
fn a_word_an_undo_brings_back_is_marked_at_once() {
    let mut marks = typed("The ", "The helo", 4, 8);
    assert_eq!(shown(&marks), []);
    marks.follow("The ", Some((4, 4)), false);
    marks.follow("The helo", Some((8, 8)), false);
    assert_eq!(shown(&marks), [(4, 8)]);
}

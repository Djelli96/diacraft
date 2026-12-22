//! A place Ignore passed over: what it holds, what changes it and how many there may be.

use super::{AROUND, Full, MAX_PASSED, PassedPlaces, Place};

const HERE: Place = Place { page: 1, id: 2, nth: 0 };

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn a_place_is_passed_once_and_only_its_own_shape_is() {
    let mut passed = PassedPlaces::default();
    let text = chars("teh cat");
    assert_eq!(passed.pass(HERE, &text, 0, 3), Ok(true));
    assert_eq!(passed.pass(HERE, &text, 0, 3), Ok(false), "not new the second time");
    assert!(passed.passes(HERE, &text, 0, 3));
    assert!(!passed.passes(Place { id: 3, ..HERE }, &text, 0, 3), "another shape");
    assert!(!passed.passes(Place { nth: 1, ..HERE }, &text, 0, 3), "another shape of the same ID");
    assert_eq!(passed.len(), 1);
}

#[test]
fn the_word_is_compared_as_the_dictionaries_key_it() {
    let mut passed = PassedPlaces::default();
    passed.pass(HERE, &chars("Teh cat"), 0, 3).unwrap();
    assert!(passed.passes(HERE, &chars("TEH cat"), 0, 3), "in any case");
    assert!(!passed.passes(HERE, &chars("teg cat"), 0, 3), "another word");
}

#[test]
fn text_far_from_the_word_leaves_it_passed_and_text_beside_it_does_not() {
    let mut passed = PassedPlaces::default();
    let far = format!("{} teh {}", "a".repeat(AROUND + 5), "b".repeat(AROUND + 5));
    let start = AROUND + 6;
    passed.pass(HERE, &chars(&far), start, start + 3).unwrap();
    // A character typed at the very start, and one at the very end, are beyond what is kept.
    let moved = format!("x{} teh {}y", "a".repeat(AROUND + 5), "b".repeat(AROUND + 5));
    assert!(passed.passes(HERE, &chars(&moved), start + 1, start + 4), "far away");
    let near = format!("{} teh c{}", "a".repeat(AROUND + 5), "b".repeat(AROUND + 4));
    assert!(!passed.passes(HERE, &chars(&near), start, start + 3), "beside it");
}

#[test]
fn a_finding_outside_its_paragraph_is_nothing_and_nothing_is_passed() {
    let mut passed = PassedPlaces::default();
    assert_eq!(passed.pass(HERE, &chars("teh"), 2, 9), Ok(false));
    assert!(passed.is_empty());
    assert!(!passed.passes(HERE, &chars("teh"), 2, 9));
}

#[test]
fn a_drawing_passes_over_at_most_so_many_places() {
    let mut passed = PassedPlaces::default();
    let text = chars("teh");
    for id in 0..u32::try_from(MAX_PASSED).unwrap() {
        assert_eq!(passed.pass(Place { id, ..HERE }, &text, 0, 3), Ok(true));
    }
    assert_eq!(passed.pass(Place { id: u32::MAX, ..HERE }, &text, 0, 3), Err(Full));
    assert_eq!(passed.pass(Place { id: 0, ..HERE }, &text, 0, 3), Ok(false), "a place held is not refused");
    passed.clear();
    assert!(passed.is_empty());
}

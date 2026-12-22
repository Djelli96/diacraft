use super::left_words;

/// The note names what was left and why first, five shapes at most, and counts the rest.
#[test]
fn the_note_names_the_shapes_left_and_their_cells_and_counts_past_five() {
    assert_eq!(left_words(&[]), None);
    let one = left_words(&[(3, "BeginX")]).unwrap();
    assert!(one.starts_with("shape 3 was left where it was: a GUARD protects its cell `BeginX`"), "{one}");
    let many: Vec<(u32, &'static str)> = (1..=7).map(|id| (id, "PinX")).collect();
    let words = left_words(&many).unwrap();
    assert!(words.starts_with("7 shapes were left where they were: a GUARD protects"), "{words}");
    assert!(words.contains("shape 5 (`PinX`), and 2 more") && !words.contains("shape 6"), "{words}");
}

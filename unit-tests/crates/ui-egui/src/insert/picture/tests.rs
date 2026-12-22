
#[test]
fn a_note_becomes_a_sentence() {
    assert_eq!(capitalised("a GIF is kept"), "A GIF is kept.");
    assert_eq!(capitalised(""), "");
}

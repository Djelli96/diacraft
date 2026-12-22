
#[test]
fn a_huge_text_is_not_walked_to_its_end() {
    // Counted, not timed (a time moves with the load on the machine): the walk stops at the character that does not fit, 65 looks for 64
    // characters shown, whatever the text holds after them.
    let huge = "x".repeat(64 * 1024 * 1024);
    let out = shown(&huge, 64);
    assert_eq!(out.chars().count(), 65);
    // And the same with escapes, which are longer than the character they stand for.
    let escapes = "\u{1b}".repeat(1_000_000);

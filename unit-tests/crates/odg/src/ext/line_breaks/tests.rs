use super::*;

#[test]
fn the_first_break_is_a_line_feed_a_carriage_return_or_the_two_as_one() {
    let found = |at, end, carriage| Some(LineBreak { at, end, carriage });
    let cases = [
        ("", None),
        ("ab", None),
        ("a\nb", found(1, 2, false)),
        ("a\rb", found(1, 2, true)),
        ("a\r\nb", found(1, 3, true)),
        ("a\n\rb", found(1, 2, false)),
        ("\r\r\n", found(0, 1, true)),
        ("\u{e9}\r\n", found(2, 4, true)),
    ];
    for (text, wanted) in cases {
        assert_eq!(first_break(text), wanted, "{text:?}");
    }
}

#[test]
fn a_break_that_two_parts_divide_is_taken_once() {
    let mut breaks = LineBreaks::default();
    let rests = ["a\r", "", "\nb", "\n", "\r", "x\n"].map(|part| breaks.rest_of(part));
    assert_eq!(rests, ["a\r", "", "b", "\n", "\r", "x\n"]);
    assert_eq!(breaks.rest_of("y\r"), "y\r");
    breaks.interrupt();
    assert_eq!(breaks.rest_of("\n"), "\n");
}

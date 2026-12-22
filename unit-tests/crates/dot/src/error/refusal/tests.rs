use super::line_of;

#[test]
fn a_line_ends_at_each_of_the_three_line_ends_and_is_counted_once() {
    let source = b"a\nb\r\nc\rd";
    assert_eq!([0, 1, 2, 3, 5, 6, 7, 99].map(|at| line_of(source, at)), [1, 1, 2, 2, 3, 3, 4, 4]);
    assert_eq!(line_of(b"", 0), 1);
}

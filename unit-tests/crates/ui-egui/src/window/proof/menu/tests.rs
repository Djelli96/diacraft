//! The characters Delete Repeated Word takes.

use super::repeat_range;

#[test]
fn delete_repeated_word_takes_the_white_space_before_it_and_no_line_break() {
    assert_eq!(repeat_range("the the cat", &(4..7)), 3..7);
    assert_eq!(repeat_range("the   the", &(6..9)), 3..9);
    assert_eq!(repeat_range("the \nthe", &(5..8)), 5..8, "a line break stays");
    assert_eq!(repeat_range("the", &(0..3)), 0..3);
}

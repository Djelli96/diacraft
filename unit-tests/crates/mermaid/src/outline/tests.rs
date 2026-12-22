use super::{Outline, bracketed, named};
use crate::cursor::Cursor;
use crate::notes::Notes;

fn read(text: &str) -> (Outline, Option<&'static str>, String) {
    let mut cursor = Cursor::new(text, 0);
    let (asked, label) = bracketed(&mut cursor).unwrap().unwrap();
    assert_eq!(cursor.rest(), "", "{text}");
    (asked.outline, asked.stands_for, label.shown("A", &mut Notes::default()))
}

#[test]
fn each_pair_of_brackets_asks_for_its_outline() {
        for text in ["a/b \\ c", "\"a/b \\ c\"", " \"a/b \\ c\" ", "\n a/b \\ c\n"] {
            assert_eq!(read(&format!("{open}{text}{close}")), (outline, stands_for, "a/b \\ c".to_owned()), "{open}{text}{close}");
        }
    }
    assert_eq!(read("[]").2, "");
    assert_eq!(read("[\"a [b] (c)\"]").2, "a [b] (c)");
}

#[test]
fn brackets_that_do_not_close_or_hold_others_are_refused() {
    for text in ["[a", "[\"a]", "[\"a\" b]", "[a (b)]", "[a|b]", "[say \"hi\"]", "[/a]", "((a)", "{{a}", "[|f:v|a]", "[a [b]]", "[/api/users]"] {
        assert!(bracketed(&mut Cursor::new(text, 0)).is_err(), "{text}");
    }
    assert_eq!(bracketed(&mut Cursor::new("--> B", 0)).unwrap(), None);
}

#[test]
fn a_name_asks_for_its_outline_and_an_unknown_one_for_a_box() {

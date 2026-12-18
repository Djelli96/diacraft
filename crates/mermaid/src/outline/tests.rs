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
    for (open, close, outline, stands_for) in [
        ("[", "]", Outline::Process, None),
        ("(", ")", Outline::Rounded, Some("round")),
        ("([", "])", Outline::Terminator, None),
        ("[[", "]]", Outline::Subroutine, None),
        ("[(", ")]", Outline::Cylinder, None),
        ("((", "))", Outline::Circle, None),
        (">", "]", Outline::Asymmetric, Some("odd")),
        ("{", "}", Outline::Decision, None),
        ("{{", "}}", Outline::Hexagon, None),
        ("[/", "/]", Outline::LeanRight, None),
        ("[\\", "\\]", Outline::LeanLeft, None),
        ("[/", "\\]", Outline::Trapezoid, None),
        ("[\\", "/]", Outline::ManualOperation, None),
        ("(((", ")))", Outline::DoubleCircle, Some("double circle")),
    ] {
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
    for (name, outline, is_exact) in [
        ("rect", Outline::Process, true),
        ("db", Outline::Cylinder, true),
        ("docs", Outline::Documents, true),
        ("lined-cylinder", Outline::Cylinder, false),
        ("stop", Outline::Circle, false),
        ("f-circ", Outline::FilledCircle, false),
        ("flip-tri", Outline::FlippedTriangle, true),
        ("text", Outline::Text, true),
        ("card", Outline::Process, false),
        ("DB", Outline::Process, false),
        ("no such shape", Outline::Process, false),
    ] {
        let asked = named(name);
        assert_eq!((asked.outline, asked.stands_for), (outline, (!is_exact).then_some(name)), "{name}");
    }
}

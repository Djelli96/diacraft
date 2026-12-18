use std::borrow::Cow;

use super::{Entity, Written, entity, has_icon, has_tag, line_break};
use crate::cursor::Cursor;
use crate::limits::MAX_LABEL_CHARS;
use crate::notes::{Notes, class};

fn shown(raw: &str) -> String {
    Written::plain(raw).shown("A", &mut Notes::default())
}

fn markdown(raw: &str) -> String {
    Written::unquoted(Cow::Owned(format!("`{raw}`"))).shown("A", &mut Notes::default())
}

#[test]
fn numbers_and_six_names_are_characters() {
    for (raw, text) in [
        ("a double quote:#quot;", "a double quote:\""),
        ("a dec char:#9829;", "a dec char:\u{2665}"),
        ("#35;#38;#lt;#gt;#amp;#apos;", "#&<>&'"),
        ("a#nbsp;", "a\u{a0}"),
        ("#99999999999999999999;", "\u{fffd}"),
        ("#55296;", "\u{fffd}"),
        ("a#0;b", "ab"),
    ] {
        assert_eq!(shown(raw), text, "{raw}");
    }
}

#[test]
fn another_name_stays_as_it_is_written_and_is_counted() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain("#copy; #x41; #copy;").shown("A", &mut notes), "#copy; #x41; #copy;");
    let noted = notes.get(class::ENTITY_UNKNOWN).unwrap();
    assert_eq!((noted.count, noted.cases.join(" ")), (3, "#copy; #x41;".to_owned()));
}

#[test]
fn a_hash_that_starts_no_code_is_text() {
    for raw in ["#", "#;", "# 35;", "#f9f", "C# is; fine", "#35", "#é;", &format!("#{};", "1".repeat(33))] {
        assert_eq!(entity(raw, raw.find('#').unwrap()), None, "{raw}");
        assert_eq!(shown(raw), raw);
    }
    assert_eq!(entity(&format!("#{};", "0".repeat(32)), 0), Some(Entity { shown: Some('\0'), length: 34 }));
}

#[test]
fn a_line_ends_at_a_br_and_at_a_line_end() {
    assert_eq!(shown("one<br>two<BR/>three<br />four\nfive"), "one\ntwo\nthree\nfour\nfive");
    assert_eq!(shown("  one  <br>\n  two  "), "one\ntwo", "each line without the blanks round it, and a line end after a br is the same one");
    assert_eq!(shown("<br>one<br>"), "one", "no empty line before or after the text");
    assert_eq!(shown("#lt;br#gt;"), "<br>", "a code is a character and no tag");
    assert_eq!(shown("one\\n(two)\\\\ \\N"), "one\n(two)\\\\ \\N", "a backslash and an n, and no other backslash");
    for other in ["<b", "<br", "<br x>", "<brr>", "<br/", "é<br"] {
        assert_eq!(line_break(other, other.find('<').unwrap()), None, "{other}");
    }
}

#[test]
fn other_tags_stay_and_the_label_is_counted_once() {
    let mut notes = Notes::default();
    assert_eq!(Written::plain("<b>x</b> <i>y</i>").shown("B", &mut notes), "<b>x</b> <i>y</i>");
    let noted = notes.get(class::LABEL_MARKUP_AS_TEXT).unwrap();
    assert_eq!((noted.count, noted.cases.as_slice()), (1, ["B".to_owned()].as_slice()));
    for (raw, has) in [
        ("a < b > c", false),
        ("a<b and c>d", true),
        ("<br>", false),
        ("</i>", true),
        ("<1>", false),
        ("<img src=x/>", true),
        ("<b", false),
        ("x>y", false),
    ] {
        assert_eq!(has_tag(raw), has, "{raw}");
    }
    assert!(!has_tag(&"<a".repeat(100_000)));
}

#[test]
fn an_icon_name_is_counted_and_stays() {
    for (raw, has) in [
        ("fa:fa-car Car", true),
        ("a fab:fa-truck", true),
        ("(fas:fa-x)", true),
        ("alfa:fa-x", false),
        ("fax:fa-x", false),
        ("fa:car", false),
        (":fa-x", false),
    ] {
        assert_eq!(has_icon(raw), has, "{raw}");
    }
    assert_eq!(shown("fa:fa-car Car"), "fa:fa-car Car");
}

#[test]
fn a_markdown_string_loses_its_marks_and_keeps_its_lines() {
    assert_eq!(markdown("This **is** _Markdown_"), "This is Markdown");
    assert_eq!(markdown("Line1\nLine 2"), "Line1\nLine 2");
    assert_eq!(markdown("***both*** and *a **b** c*"), "both and a b c");
    assert_eq!(shown("2 * 3 and **x**"), "2 * 3 and **x**", "another label keeps them");
    assert_eq!(markdown("caf\u{e9} **\u{e9}t\u{e9}** #9829;"), "caf\u{e9} \u{e9}t\u{e9} \u{2665}");
}

#[test]
fn quotes_hold_anything_but_a_quote() {
    let mut cursor = Cursor::new(" \n \"a [b] (c) {d} | --> ;\" rest", 0);
    let label = Written::quoted(&mut cursor).unwrap().unwrap();
    assert_eq!((label.shown("A", &mut Notes::default()).as_str(), cursor.rest()), ("a [b] (c) {d} | --> ;", " rest"));
    assert!(Written::quoted(&mut Cursor::new("\"open", 0)).is_err());
    assert_eq!(Written::quoted(&mut Cursor::new("none", 0)).unwrap(), None);
    assert_eq!(Written::unquoted(Cow::Borrowed("`")), Written::plain("`"), "one backtick is no Markdown string");
}

#[test]
fn a_label_holds_no_control_and_nothing_that_turns_text_round() {
    assert_eq!(shown("a\u{1}b\u{202e}c\u{2066}d\te\u{fffe}"), "abcd\te");
    assert_eq!(shown("a#8238;b"), "ab", "by its number too");
}

#[test]
fn a_long_label_is_cut_and_counted_and_no_more_of_it_is_built() {
    let mut notes = Notes::default();
    let text = Written::plain(&"x".repeat(500_000)).shown("A", &mut notes);
    assert_eq!((text.len(), text.capacity() < 4 * MAX_LABEL_CHARS), (MAX_LABEL_CHARS, true));
    assert_eq!(notes.get(class::LABEL_CUT).unwrap().count, 1);
    let mut notes = Notes::default();
    assert_eq!(Written::plain(&"é".repeat(MAX_LABEL_CHARS)).shown("A", &mut notes).chars().count(), MAX_LABEL_CHARS);
    assert_eq!(notes.get(class::LABEL_CUT), None, "a label of the most characters is whole");
}

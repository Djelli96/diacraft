//! A name before `!` with spaces and the other characters lists, written with no quotes: `Big disc.8!Width`, `a@b!Width`.
//!
//! The reading is a second one: a text that parses as it always did is read as it always was, and only one that does not parse is read again with the longest run of those
//! characters before a `!` as one name. These tests hold both halves: what the second reading finds, and that the first reading's results do not move.

use diacraft_formula::{BinaryOp, Expr, ParseErrorKind, Qualifier, parse, print, quoted_qualifiers, reference_spans};

use crate::{err, ok, shape};

/// The names of the first qualifier of a reference, as its dotted segments.
fn qualifier(src: &str) -> Vec<String> {
    match ok(src) {
        Expr::Ref(r) => match r.qualifiers.first() {
            Some(Qualifier::Path(p)) => p.iter().map(|s| s.name.to_string()).collect(),
            other => panic!("{src}: {other:?}"),
        },
        other => panic!("{src}: {other:?}"),
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn a_name_with_spaces_before_a_bang_is_one_name() {
    assert_eq!(qualifier("Big disc!Width"), words(&["Big disc"]));
    assert_eq!(shape("Big disc!Width*2"), "(* @Big disc!Width 2)");
    assert_eq!(shape("Width+Big disc!Width"), "(+ @Width @Big disc!Width)");
    assert_eq!(shape("IF(Big disc!Width>1, Big disc.2!Width, 0)"), "(call IF (> @Big disc!Width 1) @Big disc.2!Width 0)");
}

#[test]
fn a_name_that_holds_points_has_a_segment_for_each_part() {
    assert_eq!(qualifier("Big disc.8!Width"), words(&["Big disc", "8"]));
    assert_eq!(qualifier("a.b.c!Width"), words(&["a", "b", "c"]));
    assert_eq!(qualifier("Left door.7!Width"), words(&["Left door", "7"]));
}

#[test]
fn spaces_before_the_first_word_are_no_part_of_the_name_and_those_inside_it_are_kept() {
    assert_eq!(qualifier("  Big   disc!Width"), words(&["Big   disc"]));
    assert_eq!(qualifier("Big disc !Width"), words(&["Big disc"]));
    assert_eq!(qualifier("Door !Width"), words(&["Door"]));
    assert_eq!(shape("=Width + Big disc!Width"), "(+ @Width @Big disc!Width)");
}

#[test]
fn the_other_characters_of_r69_stay_in_a_name() {
    for (name, first_char_kind) in
        [("a@b", "after"), ("a?b", "after"), ("a~b", "after"), ("a#b", "after"), ("a$b", "after"), ("é€x", "outside ASCII")]
    {
        assert_eq!(qualifier(&format!("{name}!Width")), words(&[name]), "{name} ({first_char_kind})");
    }
    // The first character may also be one of `? ~ @ #`, a letter or a character outside ASCII.
    for name in ["?x", "~x", "@x", "#tag", "_x y", "€uro zone", "Étage 2"] {
        assert_eq!(qualifier(&format!("{name}!Width")), words(&[name]), "{name}");
    }
    // A digit, a point, a dollar sign and a space do not start one.
    for text in ["1x y!Width", ".x y!Width", "$x y!Width"] {
        assert!(parse(text).ast.is_err(), "{text}");
    }
}

#[test]
fn a_bare_name_follows_any_operator_bracket_comma_or_bang() {
    assert_eq!(shape("(Big disc!Width)"), "@Big disc!Width");
    assert_eq!(shape("SUM(Width, Big disc!Width)"), "(call SUM @Width @Big disc!Width)");
    assert_eq!(shape("-Big disc!Width"), "(neg @Big disc!Width)");
    assert_eq!(shape("Big disc!Width & Left door!Name"), "(& @Big disc!Width @Left door!Name)");
    // After another `!`, and after a bracket's `]` with its own `!`.
    assert_eq!(qualifier("Pages[2]!Big disc!Width"), words(&["Pages"]));
    match ok("Pages[2]!Big disc!Width") {
        Expr::Ref(r) => {
            assert_eq!(r.qualifiers.len(), 2);
            assert!(matches!(&r.qualifiers[1], Qualifier::Path(p) if p.len() == 1 && &*p[0].name == "Big disc"));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(shape("Big disc!Sheet.5!Width").matches('!').count(), 2);
}

#[test]
fn a_run_with_no_bang_after_it_is_no_name_and_fails_as_it_did() {
    for (text, kind, offset) in [
        ("Big disc", ParseErrorKind::ExpectedOperator, 4),
        ("Width Height", ParseErrorKind::ExpectedOperator, 6),
        ("a@b", ParseErrorKind::ExpectedOperator, 1),
        ("@x", ParseErrorKind::ExpectedOperand, 0),
        ("Big disc!", ParseErrorKind::UnexpectedEnd, 9),
        ("1 + Big disc", ParseErrorKind::ExpectedOperator, 8),
    ] {
        let e = err(text);
        assert_eq!((e.kind, e.offset), (kind, offset), "{text}");
    }
}

#[test]
fn an_error_value_is_no_name_and_a_colour_is_a_colour() {
    for text in ["#REF!", "=#REF!Width", "1+#NAME?", "#DIV/0!", "#N/A!", "#NUM!x", "#ref!"] {
        assert_eq!(err(text).kind, ParseErrorKind::BadHash, "{text}");
    }
    assert_eq!(shape("#FF0000"), "#FF0000");
    assert_eq!(shape("#tag!Width"), "@#tag!Width");
    // A name that starts like an error value but goes on is a name.
    assert_eq!(shape("#REFx!Width"), "@#REFx!Width");
}

#[test]
fn what_parses_without_the_second_reading_is_read_as_it_was() {
    // `GT` is a comparison here and not a part of a name: the text parses, so it is read as it always was.
    let read = ok("Width GT Height!X");
    assert!(matches!(&read, Expr::Binary(BinaryOp::ExactGt, ..)), "{read:?}");
    assert_eq!(shape("Width GT Height!X"), shape("Width _GT_ Height!X"));
    assert_eq!(shape("A LT B!C + D!E"), shape("A _LT_ B!C + D!E"));
    for text in
        ["Width !Height", "Door.7!Width", "Pages[Site-2]!Sheet.9!EndY", "'Big disc'!Width", "Sheet.12!Prop.Cost.Label", "LISTSHEETREF()!Width"]
    {
        assert!(parse(text).ast.is_ok(), "{text}");
    }
}

#[test]
fn a_formula_with_a_second_error_further_on_reports_that_one() {
    // The first reading stops at the space of the name; the second gets to the real fault.
    let e = err("Big disc!Width + )");
    assert_eq!(e.offset, 17, "{e:?}");
}

#[test]
fn the_printed_form_reads_back_to_the_same_tree() {
    for text in ["Big disc.8!Width", "a@b!Width", "Width+Big disc!Width*2", "Pages[1]!Left door!Prop.Cost.Label", "Big  disc!Width"] {
        let tree = ok(text);
        let printed = print(&tree);
        assert_eq!(ok(&printed), tree, "{text} printed as {printed}");
    }
    assert_eq!(print(&ok("Big disc.8!Width")), "'Big disc'.8!Width");
}

#[test]
fn where_a_reference_sits_counts_the_whole_run() {
    let source = "1 + Big disc.8!Width * 2";
    let spans = reference_spans(source).unwrap();
    assert_eq!(spans.len(), 1);
    assert_eq!(&source[spans[0].start..spans[0].end], "Big disc.8!Width");
    assert_eq!(spans[0].segments.len(), 1);
    // A quoted name still begins a qualifier of its own, whatever is bare beside it.
    let listed = quoted_qualifiers("'Left door'!Width + Big disc!Width").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, 0..11);
}

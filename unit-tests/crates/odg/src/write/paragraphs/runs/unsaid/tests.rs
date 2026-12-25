use super::super::*;
use crate::write::paragraphs::runs::tests::*;
use diacraft_doc::Cell;

fn unsaid(paragraph: bool, cells: &[(&str, Cell)]) -> bool {
    row_holds_unsaid(&row(cells), paragraph)
}

/// A run's size of 0 is written as another size, and of its two strike-throughs the file says one.
#[test]
fn a_run_of_no_size_or_of_both_strikes_holds_what_its_style_does_not_give_back() {
    assert!(unsaid(false, &[("Size", number(0.0))]));
    assert!(!unsaid(false, &[("Size", number(0.25))]));
    assert!(unsaid(false, &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(1.0))]));
    assert!(!unsaid(false, &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(0.0))]));
    assert!(!unsaid(false, &[("Strikethru", number(0.0)), ("DoubleStrikethrough", number(1.0))]));
    assert!(!unsaid(false, &[("Style", number(3.0)), ("SpLine", number(0.0))]), "a paragraph's cell in a run's row is no cell of it");
}

#[test]
fn a_line_spacing_of_zero_is_said_by_no_attribute() {
    assert!(unsaid(true, &[("SpLine", number(0.0))]));
    assert!(!unsaid(true, &[("SpLine", number(-1.2))]));
    assert!(!unsaid(true, &[("SpLine", number(0.3))]));
    assert!(!unsaid(true, &[("Size", number(0.0))]), "a run's cell in a paragraph's row is no cell of it");
}

/// The reader gives a later row that says no alignment the left, and the first one what the shape gives.
#[test]
fn a_later_paragraph_row_with_no_alignment_holds_what_its_style_does_not_say() {
    let later = |cells: &[(&str, Cell)]| row_holds_unsaid(&Row { ix: Some(1), ..row(cells) }, true);
    assert!(later(&[]) && later(&[("IndLeft", number(0.5))]));
    assert!(!later(&[("HorzAlign", number(1.0))]));
    assert!(!unsaid(true, &[("IndLeft", number(0.5))]), "the first row takes the shape's");
    assert!(!row_holds_unsaid(&Row { ix: Some(1), ..row(&[("Size", number(0.25))]) }, false), "a run's row has no alignment");
}

/// What a paragraph says of its bullet is the list style's, and one that shows no bullet is in no list. A cell that holds its default is no loss.
#[test]
fn the_cells_of_a_bullet_beside_no_bullet_have_no_place_in_the_file() {
    for (name, cell, default) in [
        ("BulletFontSize", number(-0.5), number(-1.0)),
        ("BulletStr", words("*"), words("")),
        ("BulletFont", words("Courier"), words("0")),
        ("BulletFont", number(4.0), number(0.0)),
    ] {
        assert!(unsaid(true, &[(name, cell.clone())]), "{name}, and no word of a bullet");
        assert!(unsaid(true, &[(name, cell.clone()), ("Bullet", number(0.0))]), "{name} beside a bullet of 0");
        assert!(!unsaid(true, &[(name, cell), ("Bullet", number(1.0))]), "{name} beside a bullet");
        assert!(!unsaid(true, &[(name, default)]), "{name} of its default");
    }
    assert!(!unsaid(true, &[("BulletFont", words("")), ("BulletFontSize", Cell::default())]), "cells that say nothing");
}

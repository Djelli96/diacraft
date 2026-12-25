use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::{Said, cells};
use crate::write::styling::stylemap::{CellVal, StyleEdit};

fn number(value: f64) -> Option<CellVal> {
    Some(CellVal { text: value.to_string(), number: Some(value), unit: None })
}

/// What the markup says after `edit` of the cells of a shape whose fill, gradient switch, sizes of the line ends and two margins hold formulas.
fn said(edit: &StyleEdit) -> Vec<(&'static str, Said)> {
    let mut sheet = Sheet::default();
    for name in ["FillPattern", "FillGradientEnabled", "BeginArrowSize", "EndArrowSize", "LeftMargin", "TopMargin"] {
        sheet.cells.insert(CellName::new(name), Cell::with_formula("1+1", Some(Value::from_text("2"))));
    }
    let mut delta = None;
    cells(edit, &sheet, &mut delta);
    delta.map(|delta| delta.restated).unwrap_or_default()
}

/// An end drawn anew says the size it is drawn in, one that is taken away says none, and an edit of neither says nothing.
#[test]
fn an_end_says_the_size_it_is_drawn_in() {
    let edit = |changes, line| StyleEdit { changes, line, ..StyleEdit::default() };
    let of = |size: f64| Said::Number(size);
    assert_eq!(said(&edit(vec![("EndArrow", number(4.0))], vec![("EndArrow", 4.0), ("EndArrowSize", 3.0)])), [("EndArrowSize", of(3.0))]);
    assert_eq!(said(&edit(vec![("EndArrow", number(4.0))], vec![("EndArrow", 4.0)])), [("EndArrowSize", of(2.0))], "medium where nothing says");
    assert_eq!(said(&edit(vec![("EndArrow", number(0.0))], vec![("EndArrow", 0.0), ("EndArrowSize", 3.0)])), [("EndArrowSize", Said::Nothing)]);
    assert_eq!(
        said(&edit(vec![("EndArrow", None)], vec![("EndArrowSize", 3.0)])),
        [("EndArrowSize", Said::Nothing)],
        "an end the shape holds no more"
    );
    assert_eq!(said(&edit(vec![("BeginArrowSize", number(1.0))], vec![("BeginArrow", 4.0)])), [("BeginArrowSize", of(1.0))]);
    assert_eq!(said(&edit(vec![("BeginArrowSize", number(1.0))], vec![])), [("BeginArrowSize", Said::Nothing)], "a size beside no end");
    assert!(said(&edit(vec![("LineWeight", number(0.1))], vec![("EndArrow", 4.0), ("EndArrowSize", 3.0)])).is_empty());
}

/// The kind of the fill that an edit writes says the pattern and the switch of the gradient.
#[test]
fn the_kind_of_a_fill_says_the_pattern_and_the_switch() {
    let both = |pattern, switch| vec![("FillPattern", pattern), ("FillGradientEnabled", switch)];
    let (zero, one) = (Said::Number(0.0), Said::Number(1.0));
    assert_eq!(said(&StyleEdit { fill_kind: Some("solid"), ..StyleEdit::default() }), both(one, zero));
    assert_eq!(said(&StyleEdit { fx_off: Some("none"), ..StyleEdit::default() }), both(zero, zero));
    assert_eq!(said(&StyleEdit { changes: vec![("FillPattern", None)], ..StyleEdit::default() }), both(Said::Unjudged, Said::Unjudged));
    assert_eq!(said(&StyleEdit { changes: vec![("FillPattern", number(0.0))], ..StyleEdit::default() }), [("FillGradientEnabled", zero)]);
    assert!(said(&StyleEdit { changes: vec![("FillForegnd", number(2.0))], ..StyleEdit::default() }).is_empty());
}

/// A cell that is a plain value is in no data, and an edit of a shape of a plain file gives it none.
#[test]
fn a_plain_cell_is_not_noted() {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("EndArrowSize"), Cell::constant(Value::from_text("2")));
    let mut delta = None;
    cells(&StyleEdit { changes: vec![("EndArrow", number(4.0))], fill_kind: Some("solid"), ..StyleEdit::default() }, &sheet, &mut delta);
    assert!(delta.is_none());
}

/// The four margins are written together, so an edit of one says what the others are written as.
#[test]
fn a_margin_says_the_others() {
    let edit = StyleEdit {
        changes: vec![("RightMargin", number(0.3))],
        margins: vec![("LeftMargin", number(0.2)), ("RightMargin", number(0.3))],
        ..StyleEdit::default()
    };
    assert_eq!(said(&edit), [("TopMargin", Said::Nothing), ("LeftMargin", Said::Number(0.2))]);
}

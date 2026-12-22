use super::*;
use diacraft_doc::Value;

fn with_data(children: Vec<RawNode>) -> Document {
    let mut doc = Document::new_blank();
    assert!(doc.set_diacraft_child_with(NEXT_SHAPE_CHILD, Some((&[], children))));
    doc
}

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
}

#[test]
fn the_cells_written_are_the_cells_read() {
    let mut sheet = Sheet::default();
    sheet.set_cell(&CellAddr::direct("FillForegnd"), Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000")))).unwrap();
    sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::constant(Value::from_text("1"))).unwrap();
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name("dash"), "Value"), Cell::constant(Value::from_text("x"))).unwrap();
    let doc = with_data(next_nodes(&sheet));
    assert_eq!(held_cells(&next_sheet(&doc), 100), held_cells(&sheet, 100));
    // In DiaCraft's prefix, to any depth.
    let child = doc.diacraft_child(NEXT_SHAPE_CHILD).unwrap();
    assert!(elements(&child.children).all(|e| e.name.starts_with("dc:")), "{child:?}");
}

#[test]
fn a_hostile_child_is_read_within_its_caps_and_only_for_what_a_shape_takes() {
    // Cells a shape does not take: the frame, an event, a section no format writes, a cell with no name.
    let doc = with_data(vec![
        el("Cell", &[("N", "PinX"), ("V", "99")], vec![]),
        el("Cell", &[("N", "EventDblClick"), ("F", "RUNMACRO(\"x\")")], vec![]),
        el("Cell", &[("V", "1")], vec![]),
        el("Section", &[("N", "Geometry"), ("IX", "0")], vec![el("Row", &[("IX", "1")], vec![el("Cell", &[("N", "X"), ("V", "1")], vec![])])]),
        el("Section", &[("N", "Character")], vec![el("Row", &[("IX", "zero")], vec![el("Cell", &[("N", "Style"), ("V", "1")], vec![])])]),
        el("Cell", &[("N", "FillForegnd"), ("V", "#00ff00")], vec![]),
    ]);
    let cells = next_cells(&doc);
    assert_eq!(cells.len(), 1, "{cells:?}");
    assert_eq!(cells[0].0, CellAddr::direct("FillForegnd"));
    // Thousands of cells: at most the cap is kept.
    let many: Vec<RawNode> = (0..5_000).map(|n| el("Cell", &[("N", &format!("Cell{n}")), ("V", "1")], vec![])).collect();
    assert_eq!(next_cells(&with_data(many)).len(), MAX_NEXT_CELLS);
}

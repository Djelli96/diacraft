//! A `.diacraft` save stores no derived connection record, and an open works it out again from the formulas.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Document, Row, Section, Shape, Value};

use crate::util::{entries, open_ok, write_doc};

fn number(n: &str) -> Cell {
    Cell { value: Some(Value::from_text(n)), ..Cell::default() }
}

fn put(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).set_cell(&diacraft_doc::CellAddr::direct(name), cell).unwrap();
}

/// A drawing of a rectangle 1 with Connection rows 1 to 3 and a line 2 whose two ends are glued to its rows 1 and 3 by formula, and the page's connections `connects`.
fn drawing(connects: Vec<Connect>) -> Document {
    let mut doc = Document::new_blank();
    let mut rect = Shape::new(1);
    for (name, v) in [("PinX", "3"), ("PinY", "5"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5")] {
        put(&mut rect, name, number(v));
    }
    let mut section = Section::new("Connection", None);
    for (ix, (x, y)) in [("0", "0.5"), ("1", "1"), ("2", "0.5")].into_iter().enumerate() {
        let mut row = Row { ix: Some(ix as u32), ..Row::default() };
        row.put_cell(&CellName::new("X"), number(x)).unwrap();
        row.put_cell(&CellName::new("Y"), number(y)).unwrap();
        section.append_row(Arc::new(row));
    }
    Arc::make_mut(&mut rect.sheet).push_section(Arc::new(section));
    let mut line = Shape::new(2);
    let glue = |row: u32| format!("PAR(PNT(Sheet.1!Connections.X{row},Sheet.1!Connections.Y{row}))");
    for (name, v, row) in [("BeginX", "2", 1), ("BeginY", "5", 1), ("EndX", "4", 3), ("EndY", "5", 3)] {
        put(&mut line, name, Cell::with_formula(&glue(row), Some(Value::from_text(v))));
    }
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.push_shape(Arc::new(rect));
    page.push_shape(Arc::new(line));
    page.connects = Connects::from_vec(connects);
    doc
}

fn connect(cell: &str, part: u32, to_part: u32, derived: bool) -> Connect {
    Connect {
        from_sheet: 2,
        from_cell: Some(Arc::from(cell)),
        from_part: Some(part),
        to_sheet: 1,
        to_cell: Some(Arc::from(format!("Connections.X{}", to_part - 99))),
        to_part: Some(to_part),
        derived,
        ..Connect::default()
    }
}

#[test]
fn a_derived_record_is_not_stored_and_an_open_derives_it_again() {
    let doc = drawing(vec![connect("BeginX", 9, 100, false), connect("EndX", 12, 102, true)]);
    let bytes = write_doc(&doc);
    let stored: usize = entries(&bytes)
        .iter()
        .filter(|(name, _)| name.contains("page"))
        .map(|(_, b)| {
            let text = String::from_utf8_lossy(b);
            text.matches("<connect ").count() + text.matches(":connect ").count()
        })
        .sum();
    assert_eq!(stored, 1, "the file's record is stored and the derived one is not");
    let (back, _) = open_ok(&bytes);
    let got: Vec<Connect> = back.pages.get(0).unwrap().connects.iter().cloned().collect();
    assert_eq!(got, vec![connect("BeginX", 9, 100, false), connect("EndX", 12, 102, true)], "the open works the end out again from its formulas");
}

#[test]
fn an_open_derives_records_for_glue_formulas_that_no_record_names() {
    let (back, _) = open_ok(&write_doc(&drawing(Vec::new())));
    let got: Vec<Connect> = back.pages.get(0).unwrap().connects.iter().cloned().collect();
    assert_eq!(got, vec![connect("BeginX", 9, 100, true), connect("EndX", 12, 102, true)]);
}

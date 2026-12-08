//! The cells of the shapes: numbers rounded to nine places (the precision the engine writes shares in), lengths in inches, angles, text,
//! rows, and the few formulas, each parsed once and shared.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellName, Cells, FormulaSlot, Row, Value};

/// A number rounded to nine places; what is no number is 0.
pub(super) fn round9(n: f64) -> f64 {
    if !n.is_finite() {
        return 0.0;
    }
    let r = (n * 1.0e9).round() / 1.0e9;
    if r.is_finite() { r + 0.0 } else { n + 0.0 }
}

fn value(n: f64) -> Value {
    Value::from_number(round9(n)).unwrap_or_else(|| Value::from_text("0"))
}

/// A plain number as a constant cell.
pub(super) fn number(n: f64) -> Cell {
    Cell::constant(value(n))
}

/// A length in inches.
pub(super) fn length(inches: f64) -> Cell {
    number(inches).with_unit("IN")
}

/// An angle in radians, shown in degrees.
pub(super) fn angle(radians: f64) -> Cell {
    number(radians).with_unit("DEG")
}

/// A text.
pub(super) fn text(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A colour as `#RRGGBB`.
pub(super) fn colour(c: Rgba) -> Cell {
    text(&format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}

pub(super) fn put(cells: &mut Cells, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// A row of the index `ix`, of a row type when one is given.
pub(super) fn row(ix: u32, kind: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: kind.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// The formulas, parsed once.
#[derive(Default)]
pub(in crate::read) struct Maker {
    parsed: HashMap<&'static str, FormulaSlot>,
}

impl Maker {
    /// A length formula with the value it gives, in inches.
    pub(super) fn formula(&mut self, source: &'static str, inches: f64) -> Cell {
        let formula = self.parsed.entry(source).or_insert_with(|| Cell::with_formula(source, None).formula).clone();
        Cell { formula, value: Some(value(inches)), ..Cell::default() }.with_unit("IN")
    }
}

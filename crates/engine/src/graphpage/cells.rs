//! The cells of a line, a fill and a size.

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellName, Sheet, Value};

use crate::stencil::{number_text, plain};

/// Points in an inch.
pub(crate) const PER_INCH: f64 = 72.0;

/// A line: its colour, its weight in points and its `LinePattern`, 0 for none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) colour: Rgba,
    pub(crate) weight: f64,
    pub(crate) pattern: u8,
}

pub(crate) fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

/// A size in points, held in inches as the model holds every length.
pub(crate) fn points(size: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(size / PER_INCH))).with_unit("PT")
}

pub(crate) fn colour(colour: Rgba) -> Cell {
    Cell::constant(Value::from_text(&format!("#{}", colour.hex())))
}

/// Writes colour `paint` in the cell `name`, and how much shows through it in `transparency` when anything does.
pub(crate) fn paint(sheet: &mut Sheet, (name, transparency): (&str, &str), paint: Rgba) {
    put(sheet, name, colour(paint));
    if paint.a < u8::MAX {
        put(sheet, transparency, plain(paint.transparency()));
    }
}

/// The line of an outline or of a connector.
pub(crate) fn line(sheet: &mut Sheet, line: &Line) {
    paint(sheet, ("LineColor", "LineColorTrans"), line.colour);
    put(sheet, "LineWeight", points(line.weight));
    put(sheet, "LinePattern", plain(f64::from(line.pattern)));
}

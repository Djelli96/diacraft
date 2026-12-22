use diacraft_doc::{Cell, CellName, Cells, FormulaSlot, Row, Section, Value};
/// A number rounded to nine places, with 0 for anything that is no number: the value a cell holds.
pub(super) fn round9(n: f64) -> f64 {
    if !n.is_finite() {
        return 0.0;
    }
    let r = (n * 1.0e9).round() / 1.0e9;
    // A value too large to be rounded this way is kept as it is; `-0` is 0.
    if r.is_finite() { r + 0.0 } else { n + 0.0 }
}

/// The value that holds `n`, rounded to nine places.
pub(super) fn value(n: f64) -> Value {
/// A plain number as a constant cell.
pub(super) fn plain(n: f64) -> Cell {
    Cell::constant(value(n))
}

/// A length in inches as a constant cell, shown in inches.
pub(super) fn length(inches: f64) -> Cell {
    Cell::constant(value(inches)).with_unit("IN")
}

/// An angle in radians as a constant cell, shown in degrees.
pub(super) fn angle(radians: f64) -> Cell {
    Cell::constant(value(radians)).with_unit("DEG")
}

/// Text as a constant cell: a colour `#RRGGBB`, a name.
pub(super) fn text(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// The formulas of the model, each parsed once and shared by every cell that holds the same text (a page of a thousand rectangles holds `Width*0.5` once).
pub(super) struct Forms<'a> {
/// Reserves the formula source and, for a shared formula, the cache key. Only whole nodes in the remaining room may be parsed.
pub(super) fn reserve_formula(mut tally: Tally, source_bytes: usize, shared: bool) -> Result<(Tally, usize), DrawioError> {
impl<'a> Forms<'a> {
    pub(super) fn new(parsed: &'a mut HashMap<String, FormulaSlot>, tally: &'a mut Tally) -> Self {
    pub(super) fn formula(&mut self, source: &str, n: f64, unit: Option<&str>) -> Result<Cell, DrawioError> {
        let mut cell = Cell { formula: self.slot(source)?, value: Some(value(n)), ..Cell::default() };
    pub(super) fn length(&mut self, source: &str, inches: f64) -> Result<Cell, DrawioError> {
    pub(super) fn text_formula(&mut self, source: &str, shown: &str) -> Result<Cell, DrawioError> {
    value(s).text().to_owned()
}

    pub(super) fn share(&mut self, of: &str, s: f64, size: f64) -> Result<Cell, DrawioError> {
            Ok(length(0.0))
/// Puts `cell` in `cells` under `name`.
pub(super) fn put(cells: &mut Cells, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// A row keyed by `IX` with a type and cells.
pub(super) fn row(ix: u32, kind: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// A row keyed by name, as the rows of `User` are.
pub(super) fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
        put(&mut row.cells, cell_name, cell);
pub(super) fn user_row(sheet: &mut diacraft_doc::Sheet, name: &str, text_value: &str) {
    let row = named_row(name, vec![("Value", text(text_value))]);
mod tests {
        assert_eq!(value(0.1 + 0.2).text(), "0.3");
        assert_eq!(value(f64::NAN).text(), "0");
        assert_eq!(value(f64::INFINITY).text(), "0");
        assert_eq!(value(-0.0).text(), "0");
        assert_eq!(value(1.0 / 3.0).text(), "0.333333333");
        assert_eq!(value(1e300).text(), "1e300");
        assert_eq!(round9(120.30000000000001 / 100.0), 1.203);
}

//! The Inventory report's own rules: what a shape's kind is,
//! which shapes count, the row DiaCraft's own connectors count in and the order of the rows. The walk is the nine's (`scan.rs`,
//! [`super::scan::walk_page`]), and the table and the file are theirs (`table.rs`, `export.rs`); only what a row is differs.
//!
//! **Each rule is one function**, so that a change of the reference's own Inventory report changes one place:
//!
//! * [`kind_name`]: a shape's kind is the `Name` of its master, else its `NameU`, as plain text; none for a shape with no master, a master the
//!   drawing does not hold, or a master whose two names are empty.
//! * [`Tally::add`]: a shape counts when it has a master's name, and so does a connector of DiaCraft's own (`is_own_connector`), by the
//!   kind [`CONNECTOR_KIND`]; a shape with no master's name, a part of a master's instance and a guide do not count.
//! * [`name_order`]: the names from A to Z by their lowercase forms, then by their exact text; a digit is a character.
//! * [`with_what_it_counts`]: the words of a run or an export that counted nothing go on to say what Inventory counts when it read shapes.
//!
//! A tally counts by the master's `ID` while the walk reads (no name is copied for each shape) and turns the masters into names once, at the end; masters
//! of one name share a row. It holds at most one entry for each shape read, so the walk's cap bounds it.
pub const CONNECTOR_KIND: &str = "Dynamic connector";
pub fn name_order(a: &str, b: &str) -> Ordering {
pub fn with_what_it_counts(report: &Report, read: usize, words: String) -> String {
pub struct Tally {
    pub fn add(&mut self, reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) {
    pub fn counted(&self) -> usize {
    pub fn rows(&self, doc: &Document) -> Vec<(String, usize)> {
/// The note of a run that keeps fewer rows than there are kinds.
pub fn kinds_note(kept: usize) -> String {
mod tests {
}

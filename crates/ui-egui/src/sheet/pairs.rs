//! How the window lays the lines of a sheet out on screen (R12 of the window's spec): **a display group is name and value pairs in several columns, filled down each column in
//! turn**, where the engine's outline has one cell a line.
//!
//! The engine numbers the lines of a sheet as `sheet.read` gives them (a header, then one cell line a cell, titles and rows), and a program reads them so. The window
//! paints **visual lines**: a group's cells (and a Geometry section's five own cells) share lines, a column of pairs holding the cells down it. How many columns there are depends on
//! the width of the list ([`pair_columns`]), so the visual lines are made again when the width changes, from the outline and nothing else: **no cell is resolved to lay them out**.
//! Scrolling, the selection and the keys all work in visual lines; the cells of the lines on view are the only ones read.

use diacraft_engine::sheetview::{Outline, line_at};

/// The least width of a pair, in points: a name right-aligned beside the box of its value.
pub const PAIR_MIN_W: f32 = 300.0;

/// The most columns of pairs (three in most of the published images).
pub const MAX_PAIR_COLUMNS: usize = 3;

/// How many columns of pairs fit a list `width` points wide: from 1 to [`MAX_PAIR_COLUMNS`], whatever the input.
pub fn pair_columns(width: f32) -> usize {
    if !width.is_finite() || width < PAIR_MIN_W {
        return 1;
    }
    (((width / PAIR_MIN_W).floor()) as usize).clamp(1, MAX_PAIR_COLUMNS)
}

pub fn column_breaks(group: &str, cells: usize, columns: usize) -> Vec<usize> {
/// One section of the visual lines.
    pub fn cell_at(&self, r: u64, c: usize) -> Option<usize> {
    pub fn engine_lines(&self, outline: &Outline, si: usize, slot: VSlot) -> EngineLines {
    pub fn line_of_offset(&self, si: usize, offset: u64) -> Option<u64> {
#[cfg(test)]
mod tests {
}

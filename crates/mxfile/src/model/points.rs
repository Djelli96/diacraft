//! Connection points (S-R31; the design's §4): the `Connection` section of a shape, and the rows the reader adds
//! for the ends of connectors that are fixed at a place of a shape where it has none.
//!
//! * **A shape has the four standard rows** the `.odg` reader gives a shape (row 0 the top middle, row 1 the left, row 2 the bottom and row 3 the right, each
//!   with its direction out of the shape and `Type` 0), **or one row for each point of `points=[[x, y], ...]`** in place of them (`X` `Width*<x>` plus the point's px offset, `Y`
//!   `Height*<1 - y>` minus it, in order; a point's third number is a perimeter toggle and its fourth and fifth are the offset in px), **or none** for `points=[]` and for `connectable=0`.
//! * **A row the reader adds** for a fixed end whose place no row has (within 0.5 px, as the page sees them) goes after the others, a share of the box so that a resize keeps it, with the
//!   direction cells the first rule reads set to **the outward normal of the side the point is nearest**, so that a right-angle route leaves the shape that way (design §4). Ties go
//!   in the order top, right, bottom, left.
//! * **A grid finds the row** an end is at: each shape that a fixed end names gets a grid of its rows' places on the page, cells half a px across, built once (the rows it has are charged
//!   when it is). Each lookup visits nine cells and charges for the rows in those cells before comparing them.
//!
//! The `points` text is read in one pass (its bytes charged by the caller), up to the rows a section holds less a room kept for the rows the reader adds.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MAX_ROWS_PER_SECTION, Row, Section};

use super::kit::{Forms, length, plain, row, value};
use super::perimeter::Xf;
use crate::error::DrawioError;
use crate::geom::{Pt, clamp_px};
use crate::report::{Reading, Unit};
pub(super) const ROOM_FOR_ADDED: usize = 1_024;

/// The most points a shape's `points` list is read to.
pub(super) const MOST_POINTS: usize = MAX_ROWS_PER_SECTION - ROOM_FOR_ADDED;
pub(super) const WITHIN: f64 = 0.5;
pub(super) struct Cp {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) dx: f64,
    pub(super) dy: f64,
    fn shares(self, w: f64, h: f64) -> (f64, f64) {
pub(super) enum Base {
    pub(super) fn of(style: &Style, cell_connectable: Option<bool>) -> Base {
    pub(super) fn count(&self) -> usize {
    pub(super) fn local(&self, k: usize, w: f64, h: f64) -> Option<Pt> {
pub(super) fn parse_points(text: &str, most: usize) -> Option<Vec<Cp>> {
pub(super) struct Added {
    pub(super) at: Pt,
pub(super) fn outward(at: Pt, w: f64, h: f64) -> (f64, f64) {
pub(super) fn base_rows(forms: &mut Forms<'_>, base: &Base, w: f64, h: f64) -> Result<Vec<Arc<Row>>, DrawioError> {
                        ("DirX", plain(dir.0)),
                        ("DirY", plain(dir.1)),
                        ("Type", plain(0.0)),
                    ];
                    Ok(row(u32::try_from(ix).unwrap_or(u32::MAX), None, cells))
                    ("DirX", plain(dir.0)),
                    ("DirY", plain(dir.1)),
                    ("Type", plain(0.0)),
                ];
                Ok(row(u32::try_from(ix).unwrap_or(u32::MAX), None, cells))
pub(super) fn added_row(forms: &mut Forms<'_>, ix: u32, a: &Added, w: f64, h: f64) -> Result<Arc<Row>, DrawioError> {
    let x = if wp > 0.0 { shifted(forms, "Width", u, w, 0.0)? } else { length(a.at.x / 100.0) };
    let y = if hp > 0.0 { shifted(forms, "Height", 1.0 - v, h, 0.0)? } else { length(h - a.at.y / 100.0) };
    let dir = outward(a.at, wp, hp);
    Ok(row(ix, None, vec![("X", x), ("Y", y), ("DirX", plain(dir.0)), ("DirY", plain(dir.1)), ("Type", plain(0.0))]))
pub(super) fn shifted(forms: &mut Forms<'_>, of: &str, share: f64, size: f64, offset: f64) -> Result<diacraft_doc::Cell, DrawioError> {
        Some(format!("-{of}*{}", value(-share).text()))
    } else {
        Some(format!("{of}*{}", value(share).text()))
        (None, true) => Ok(length(0.0)),
        (None, false) => Ok(length(offset)),
            forms.length(&format!("{b}{sign}{}", value(offset.abs()).text()), total)
pub(super) fn section(forms: &mut Forms<'_>, base: &Base, added: &[Added], w: f64, h: f64) -> Result<Option<Arc<Section>>, DrawioError> {
pub(super) struct Grid {
    /// The rows the shape has of its own.
    pub(super) base: usize,
    /// The rows the reader added, in order: `IX` is `base` plus the place in this list.
    pub(super) added: Vec<Added>,
    pub(super) fn new(base: &Base, xf: &Xf) -> Grid {
    pub(super) fn find(&self, p: Pt, reading: &mut Reading<'_>) -> Result<Option<(u32, Pt)>, DrawioError> {
    pub(super) fn has_room(&self) -> bool {
    pub(super) fn add(&mut self, local: Pt, page: Pt) -> u32 {
#[cfg(test)]
mod tests {
    use super::*;
        let mut b = super::super::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
        let mut b = super::super::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
        let mut exact = super::super::Builder::new(&mut diacraft_doc::Document::empty(), &limits);
            let mut b = super::super::Builder::new(&mut diacraft_doc::Document::empty(), &short);
        let mut b = super::super::Builder::new(&mut diacraft_doc::Document::empty(), &crate::Limits::default());
}

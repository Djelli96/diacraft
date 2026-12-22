use diacraft_doc::{MAX_NAME_CHARS, Sheet, page_name_key};
use std::collections::{HashMap, HashSet};

use super::kit::{self, round9};
use crate::error::DrawioError;
use crate::file::PageSettings;
use crate::geom::{PX_PER_IN, Pt, Rect};
use crate::report::{Reading, Unit};

    pub(super) fn with_taken(reserved: &[&str]) -> Names {
pub(super) struct Bounds {
    any: bool,
    min: Pt,
    max: Pt,
}

impl Bounds {
    pub(super) fn new() -> Bounds {
    pub(super) fn point(&mut self, p: Pt) {
    pub(super) fn turned(&mut self, r: Rect, degrees: f64) {
pub(super) struct Layout {
    /// The corner of the grid's first tile, in px.
    pub(super) origin: Pt,
    /// The width of the grid in inches (`PageWidth`).
    pub(super) width: f64,
    /// The height of the grid in inches (`PageHeight`).
    pub(super) height: f64,
    /// `pageScale`, which is 1 when the page's tile and the drawing's are one.
    pub(super) scale: f64,
}

/// The grid that covers `bounds` on a page of `settings`: one tile when there is nothing to cover.
pub(super) fn layout(settings: &PageSettings, bounds: &Bounds) -> Layout {
pub(super) fn page_sheet(base: &Sheet, layout: &Layout) -> Sheet {
    let mut sheet = base.clone();
    kit::put(&mut sheet.cells, "PageWidth", kit::length(layout.width));
    kit::put(&mut sheet.cells, "PageHeight", kit::length(layout.height));
    if layout.scale != 1.0 {
        kit::put(&mut sheet.cells, "PageScale", kit::length(1.0));
        kit::put(&mut sheet.cells, "DrawingScale", kit::length(layout.scale));
    }
    sheet
}

#[cfg(test)]
mod tests {
        assert_eq!(super::layout(&PageSettings::default(), &straight).width, 17.0);
    }
}

//! The pictures of a copy: the PNG, SVG, PDF and EMF a window offers other
//! programs beside the shapes (the EMF).
//!
//! Our rule. **A picture is of the copy as it was taken.** A copy keeps, beside its shapes, a view of its drawing that shares what the drawing
//! holds: for shapes named, a page of those shapes alone, with the page's sheet (its scale and layers), the drawing's masters, styles, themes, colours and
//! faces; for a copy of a whole page, the page and the backgrounds behind it. No shape the copy does not hold is on it, so none can show, however it lies between
//! or over the others. A picture asked for later, after the drawing changed, is of the view, and the same copy gives the same picture. A member of a group
//! copied alone is carried out of its groups on the view, as a paste carries it. A copy read from another drawing (a paste's) has no picture.
//!
//! **Size.** A picture of shapes is the box of what they draw (strokes, line ends, shadows, text and pictures included, cut to what clips them) and a pixel of
//! margin on each side, in whole pixels at 96 to the inch, transparent around them. A picture of a page is the page on white paper, as `file.export` writes it.
//! The PNG, SVG, PDF and EMF of one copy are of the same box: the EMF's frame is the PNG's pixels at 96 to the inch.
//!
//! **Bounds.** A bitmap is refused past 16,384 pixels a side or 16,000,000 pixels, before it is made; a PDF or an EMF past 200 inches
//! (an EMF also past the caps, in their words); a picture of shapes farther than
//! 40,000 inches from the page's corner; any picture past the bytes its budget names (a bitmap's pixels only where they are given as they are,
//! [`ClipboardPicture::raster`], not where a PNG or a TIFF is made from them), and a drawing the renderer cannot finish within its time and counts
//! (the format is refused, never given in part). The pictures of one write of the clipboard take at most [`PICTURE_TIME`] in all, so that a copy, and a cut
//! that waits for it, are not held for long.

use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use diacraft_doc::{Comments, Connect, Document, Owner, Page, ShapeList, ShapeRef, SharedVec};
use diacraft_fonts::FontDb;
use diacraft_render::export::{ExportError, Exported, PageLayout, TextMode, encode_png, export_limits, unpremultiply};
use diacraft_render::{Limits, Parallel, Renderer, SkipKind, Skipped, View, default_threads, page_paper_size};
use kurbo::Affine;
use super::{Clipboard, Entry, carry_out};

mod extent;
pub const PICTURE_TIME: Duration = Duration::from_secs(2);
pub(super) struct Taken {
    /// The page, and the backgrounds behind it for a whole page, in a drawing that holds what their shapes use.
    view: Document,
    page: u32,
    scope: Scope,
}
    pub(super) fn of_shapes(doc: &Document, page: u32, entries: &[Entry], connects: &[Connect], bounds: Rect) -> Option<Taken> {
        let glued = alone.connects.iter().filter_map(|c| Some((c.from_sheet, super::end_of(c.from_cell.as_deref())?))).collect();
    pub(super) fn of_page(doc: &Document, page: u32) -> Option<Taken> {
struct Area {
    left: f64,
    bottom: f64,
    right: f64,
    top: f64,
    fn layout(&self, units: f64) -> PageLayout {
    fn pixels(&self) -> (f64, f64) {
    /// The dots to the inch of the display the EMF is made for: set by the window, 96 when it is not.
    logical_dpi: AtomicU32,
}
pub struct ClipboardPicture(Arc<Shared>);

/// A bitmap of `width` by `height` pixels is within the bounds of one, or why not.
    fn renderer(&self, made: &mut Made, paper: Option<Rgba>, until: Instant) -> (Renderer, Limits) {
                let (mut renderer, _) = self.renderer(made, None, until);
        let (mut renderer, _) = self.renderer(made, self.paper(), until);
impl ClipboardPicture {
    pub(super) fn of(clipboard: &Clipboard) -> Option<ClipboardPicture> {
        ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()), logical_dpi: AtomicU32::new(96) }))

    /// holds its own bytes to them. It is within [`MAX_PICTURE_PIXELS`] all the same.
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
            title: self.0.title(&view),
            Scope::Page => diacraft_svg::export_page_within(&mut renderer, &view, self.0.taken.page, &options, limits),
                diacraft_svg::export_area(&mut renderer, &view, self.0.taken.page, area.layout(PICTURE_PPI), &options, limits)
            }
        };
        let exported = exported.map_err(from_export)?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
    }

    /// Sets the dots to the inch of the display the EMF is made for (owner ruling Q44 (b)): the window's scale times 96 on Windows.
    /// The EMF's size does not change with it.
    pub fn set_logical_dpi(&self, dpi: u32) {
        self.0.logical_dpi.store(dpi, Ordering::Relaxed);
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
            // EMF+ records beside the GDI records, always on the clipboard (owner ruling 2026-11-30, Q42 (c)).
            dual: true,
            logical_dpi: self.0.logical_dpi.load(Ordering::Relaxed),
        let exported = diacraft_emf::export_area(&mut renderer, &view, self.0.taken.page, &emf_area, &options, limits)
            .map_err(|why| if diacraft_emf::is_nothing_drawn(&why) { PictureError::Nothing } else { from_export(why) })?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = self.0.renderer(&mut made, self.0.paper(), until);
            title: self.0.title(&view),
            Scope::Page => diacraft_pdf::export_page_within(&mut renderer, &view, self.0.taken.page, &options, limits),
                diacraft_pdf::export_area(&mut renderer, &view, self.0.taken.page, layout, &options, limits)
            }
        };
        let exported = exported.map_err(from_export)?;
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()), logical_dpi: AtomicU32::new(96) }))
        for kind in
            [SkipKind::ShapeLimit, SkipKind::RowLimit, SkipKind::WorkLimit, SkipKind::TextCharBudget, SkipKind::OutOfRange, SkipKind::ViewRefused]
}

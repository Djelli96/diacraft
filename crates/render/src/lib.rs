//! DiaCraft rendering: a page of a document drawn to premultiplied RGBA pixels, on `vello_cpu`.
//!
//! [`Renderer::render`] takes a document, a page and a [`View`] and returns a [`Rendered`]: the pixels, and a list of what the frame left
//! out or drew by a stand-in ([`Skipped`]), counted and never dropped. It draws what the file saved: a shape's cells are read through the
//! document's resolver, the saved `V` stands, and nothing is recalculated. The marker `Themed` is asked of the
//! theme by `calc`'s evaluator, which is the one place a formula runs (`read.rs`).
//!
//! **Coordinates.** [`View::to_px`] takes **paper inches** (the page's lower-left corner is the origin, x right and y up, so a window flips
//! y in this transform) to device pixels. A shape's cells are in drawing units; the renderer multiplies them by the page's scale
//! (`PageScale` over `DrawingScale`) on the way, and keeps line weights, text sizes and shadow offsets
//! on paper. [`View::fit_page`] makes the usual view. No grid, ruler or guide is drawn, in this crate or in an export: the
//! window draws them over the result.
//!
//! **What draws.** Pages and their background pages; shapes in document order with groups, masters and omitted members put together;
//! layers (hidden and coloured); geometry rows of all 15 types with the page's arcs, splines and rounded corners; fills (solid, gradient in
//! the four layouts, hatch and stipple), lines (patterns, caps and joins), shadows (simple and oblique), line ends, text (laid out by
//! `text`, drawn as outlines), pictures (clipped to their frame; an EMF, EMF+ or WMF picture drawn from the display list `diacraft-metafile` reads it to).
//!
//! **Thin lines (a project rule).** A stroke narrower than one device pixel comes out of a rasteriser as a grey as light
//! as it is thin, and the pictures the target app itself publishes draw such lines a pixel wide. So a target that rasterises (the window and
//! the PNG: [`Target::min_stroke`] is 1) draws a stroke under a pixel **one pixel wide, in the line's full colour and see-through share**, and a
//! writer of SVG or PDF (0) writes the **true width** and leaves the pixels to the reader. The rule covers a shape's outline, its shadow's
//! outline, the strokes of a hollow line end, the pens of a metafile picture and the stand-in for a picture that is not drawn; it leaves the
//! hatch marks of a fill pattern (our own artwork) and the thickening of a made-up bold alone. **A thin straight run along the pixel grid is
//! drawn on the middles of pixels** on screen: where a shape's outline or a connector has a weight of at most 1.5 device pixels
//! (`dash::SNAP_MAX_PX`) and a subpath only of segments along the rows and columns, each row's line goes to the middle of the pixel row it
//! falls in (the one below, for a line on the edge of two) and each column's likewise, keeping its own width, so it shows full colour on whole
//! pixels; its ends along it, its line ends and its dashes stay where they were, and a slanted or curved subpath, a wider line, a compound
//! line and every export (including PNG) keep the drawing's place. The target app's screen draws 0.24, 0.75 and 1 point so at 100% display scaling (1.32
//! pixels and less) and 1 point (1.67 pixels) where it falls at 125%; the 1.5 between is our rule, the same at every density.
//! **What stays the line's own weight:** the size of a line end and the dashes, whose marks and gaps are laid out in weights
//! of the line, not of the width it is drawn at; the caps' share is taken out of each mark so that a mark is as long as seen as the pattern says.
//! A weight of 0 is one device pixel on a raster at any zoom and a quarter point in a file, with `S` taking weight 0. PDF's own
//! zero-width line (ISO 32000-1 8.4.3.2: the thinnest line the device draws) is not used: its width is the device's, so a file would draw a
//! 0.24 point line at a pixel on a screen and at a fraction of a point on a printer. The one number: `MIN_STROKE_PX` in `canvas.rs`.
//!
//! **Targets and exports.** The walk draws onto a [`Target`], not onto pixels: the raster canvas is one, and the SVG and PDF writers
//! (`diacraft-svg`, `diacraft-pdf`) implement the same trait, so a page is read, placed, dashed, shaded and laid out once, whatever it
//! becomes. [`Renderer::draw_onto`] draws a page onto any target; [`export`] holds what the outputs share (the page's layout, the limits of
//! an export, the errors) and the PNG. A target that writes letters as text says so ([`Target::wants_text`]) and is offered each run; one
//! that cannot write a run as text answers `false` and the walk draws its outlines, counted as [`SkipKind::TextAsOutlines`]. **A target that writes what a shape says of itself** ([`Target::wants_labels`]: its alt text, which `diacraft_doc::alt_text` finds, and its name) is told where each drawn shape begins and ends, its members' inside it ([`Target::begin_shape`], [`Target::end_shape`]); the SVG writer makes a group of each, and a raster or a recording is never asked.
//!
//! **Cost.** A frame has a budget ([`Limits`]): a time for the whole frame and one for text layout, and counts of shapes, rows and
//! characters. A frame that reaches one stops drawing, and [`Rendered::skipped`] says how much it left out. The time is read from the renderer's
//! [`Clock`], which a test can step past every deadline. **A picture that goes into a file** (the preview a save writes) is drawn within
//! [`Limits::preview`]: no time, and a budget of work charged before the work is done ([`Limits::max_work`]: shapes entered and drawn, glyphs
//! painted, dashes, hatch lines, metafile items, pictures decoded and drawn), so the same drawing gives the same pixels however loaded the machine
//! is, cut where the drawing says when it is too big. Glyph outlines and laid-out
//! blocks are kept between frames, so panning over the same text does not pay for it again.
//!
//! **Threads.** A [`Renderer`] is `Send` (a window moves it to a worker thread) but not `Sync`: a frame takes `&mut self`. A
//! `diacraft_doc::Document` is shareable, and a frame borrows it for as long as it runs.
//!
//! **A frame on several threads.** [`Renderer::set_parallel`] says how many threads the frames drawn from then on may use
//! ([`Parallel`]; [`default_threads`] is the machine's cores less one, or `DIACRAFT_THREADS`); one is the default, and **a frame is the same
//! bytes at any count**. The walk of a page is cut into shares of neighbouring top shapes, walked at once onto recordings (`share.rs`,
//! `record.rs`), and the pixels are drawn in bands of rows, each in a context in the frame's own coordinates (`par.rs`). A page with a
//! picture, or one that reaches a budget a share could not see, is walked in order on one thread, and its pixels are still drawn in
//! bands. What holds the threads to the memory of one frame: the shares stop together at a budget (a tally), a recording is capped and the
//! walk goes on onto a canvas past the cap, the bands' contexts and blur layers are budgeted, and the threads are held by the rule an open
//! and a save are held by (`diacraft_container::spare::threads_fit`: the threads whose cost fits in an eighth of what a limited process's
//! address space leaves). [`Renderer::par_stats`] counts what was done. The web build draws on one thread whatever is said.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod bevel;
mod bmp;
mod canvas;
mod clip;
mod clock;
mod corners;
mod custom_end;
mod custom_pattern;
mod dash;
mod dash_styles;
mod effects;
mod ends;
pub mod export;
mod face;
#[cfg(test)]
mod fault;
mod frame;
mod geometry;
mod gradient;
mod gray;
mod layers;
pub mod limits;
mod metafile;
mod odf_gradient;
mod par;
mod pattern;
mod picture;
mod placeholder;
pub mod print;
mod read;
mod record;
mod shape_text;
mod share;
mod sketch;
mod skips;
mod soft;
mod style;
mod target;
mod text;
mod three_d;
mod worked;

#[cfg(kani)]
mod kani_proofs;
use diacraft_doc::{Document, SheetRef};
use diacraft_fonts::FontDb;
use kurbo::Affine;

pub use bmp::no_visible_pixels;
pub use clock::Clock;
pub use custom_end::{END_PAINT_OWN, END_PAINT_ROW, END_ROW};
pub use custom_pattern::{MAX_TILE_PICTURE_PX, TilePicture, TileRepeat, fill_tile_picture};
pub use dash_styles::{BUTT, DASH_ROW, DASH_STYLES, DashStyle, ROUND, dash_style};
pub use diacraft_fonts::Face;
pub use diacraft_text::{GlyphRun, Laid, Line, PlacedGlyph};
pub use ends::line_end_reach;
pub use face::{FaceReader, with_face_reader};
pub use geometry::{geom_rows, geom_rows_worked};

    corners::round(path, radius)
}

    dash::pattern_list(number)
}
pub use limits::{Cancel, Limits};
pub use par::{MAX_THREADS, ParStats, Parallel, default_threads, threads_from};
pub use picture::pixels_decode;
pub use read::{UNSAVED_STEPS, Val as CellValue, read_cell, read_cell_within};
pub use record::{Node, Op, Recorder, Recording};
pub use shape_text::ShapeText;
pub use skips::{SkipKind, Skipped};
pub use soft::{blurred_pixels, ink_bounds};
pub use target::{Gradient, GradientKind, GradientStop, Layer, LayerPixels, Paint, Refused, ShapeLabel, Target, TextRun, TextSource};
pub use text::{TextFit, TextMeasurer, with_text_measurer};
pub use vello_cpu::Pixmap;
pub use worked::{MAX_KEPT_ANSWERS, MAX_STEPS_PER_DOCUMENT, WorkedCache};

use crate::canvas::Canvas;
use crate::frame::Frame;
use crate::limits::{MAX_BACKGROUNDS, MAX_VIEW_PIXELS, MAX_VIEW_SIDE};
use crate::read::{Cx, eval_ctx};
use crate::skips::Skips;

/// A page's `ID`.
pub type PageId = u32;
    fn raster_size(&self) -> Result<(u16, u16), Rendered> {
    /// view's `width` and `height` when a newer request stopped the frame ([`Renderer::set_cancel`], [`SkipKind::Cancelled`]).
    fn refused(first: String) -> Rendered {
/// The renderer: the fonts it lays text out in, the limits it holds a frame to, and what it keeps between frames.
pub struct Renderer {
    fonts: Arc<FontDb>,
    limits: Limits,
    paper: Option<Rgba>,
    caches: text::Caches,
    cancel: Option<Cancel>,
    /// The walk is a print's (`print.rs`): shapes marked non-printing and layers marked unprinted are left off.
    print: bool,
    /// Align thin outlines with screen pixels. A PNG export rasterises at the drawing coordinates.
    snap_strokes: bool,
    /// How the sheets of a print show their colours (`print.rs`, `gray.rs`): a page drawn for the screen or an export never reads it.
    print_color: print::PrintColor,
    only: Option<Arc<[u32]>>,
    /// How many threads a frame is drawn on (`par.rs`): one until the caller says.
    par: Parallel,
    /// What each share of a walk shared out keeps between frames (`share.rs`).
    share_caches: Vec<text::Caches>,
    stats: ParStats,
    /// Where every frame reads the time its budgets are spent against (`clock.rs`): the machine's, unless the caller says.
    clock: Clock,
    /// The work the frames drawn so far were charged, in the units of `Limits::max_work`.
    work_done: u64,
    /// What the frames of one document worked out for the cells that hold a formula and no saved value, when the caller keeps it.
    worked: Option<Arc<WorkedCache>>,
    /// The shape whose text the frames leave out ([`Renderer::set_omitted_text`]).
    omit_text: Option<(PageId, u32)>,
    /// Whether the frames draw the shapes' text at all ([`Renderer::set_words`]).
    words: bool,
}
    /// as the renderer always did. The web build draws on one whatever is said here. The caller chooses ([`default_threads`] is a fair default).

    /// How many blocks of text this renderer has laid out since it was made. A block is laid out once and kept, so a frame that draws only
    /// text already kept leaves this where it was. Like [`Renderer::images_decoded`], it is a count of work done, and clearing the caches
    fn draw(&mut self, doc: &Document, page: PageId, view: &View, w: u16, h: u16) -> Result<(Vec<u8>, Skips), String> {
    /// On one thread the walk draws straight onto the canvas. On more it is cut into shares walked at once onto recordings ([`record`], `share.rs`)
    fn rasterise(
            let mut recorder = record::Recorder::new(w, h, to_px);
    fn walk_started<T: Target>(

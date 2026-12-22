//! DiaCraft PDF export: a page of a document written as a vector PDF.
//!
//! [`export_page`] draws a page through the same walk the window uses (`diacraft_render`), onto a writer that implements the renderer's
//! `Target` over `craft-pdf`'s Krilla, so the file shows what the window shows and the list of what was left out or drawn by a stand-in is
//! the window's too ([`Exported::skipped`]). The page is the page's own size, at 72 points to the inch.
//!
//! **What the file holds.** Every fill and outline is a vector path in points; gradients are PDF shadings; clips are clipping paths; a
//! picture is an image XObject; the paper is a white rectangle ([`PdfOptions::paper`]).
//!
//! **Text is text where the font allows it** (`text.rs`): each run whose face may be embedded (its `OS/2` `fsType` allows it) is written with
//! a subset of the face embedded, one glyph at a time at the place the layout gave it, with the characters each glyph stands for, so the text can
//! be selected, searched and copied and looks as laid out on any machine. A run in a face that may not be embedded, or raised marks, are
//! outlines, counted as `TextAsOutlines`. A made-up bold or slant stays text, with the renderer's stroke and lean. [`TextMode::AsOutlines`] writes every letter as outlines.
//!
//! **Effects**: a blurred shadow, a glow, soft edges, a reflection and an inner shadow are drawn. A blur (PDF has none) is a soft
//! mask made from a picture of it at 300 dots to the inch of paper, cut to where it reaches; the shape, its text and an effect with no blur
//! stay vector, a reflection's fade being a soft mask of an axial shading. What the walk's bounds leave out or narrow is said, as in every
//! output (`ShadowApproximate`, `Glow`, `SoftEdges`, `Reflection`, `ShadowInner`).
//!
//! **Not in the file:** the grid, rulers, guides and selection, and shapes of a layer that is hidden.
//!
//! **Hostile input.** A drawing is as hostile as the file it came from. The walk bounds the shapes, rows, glyphs and time (the export's
//! limits, `diacraft_render::export::export_limits`); a path is checked against the coordinates a PDF may hold before it is written, a path
//! that reaches far past the page is cut to it (straight sides) or left out and counted; the whole export runs under `craft-pdf`'s guard, so a
//! panic in the writer is an error and not a crash; and a picture or a font the writer could not take fails the export instead of vanishing.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod print;
mod target;
mod text;

pub use crate::print::{PrintOptions, Printed, export_sheets};
pub use diacraft_render::export::{ExportError, Exported, TextMode};
struct Failure(ExportError);
#[cfg(kani)]
mod kani_proofs;
use diacraft_render::export::{PageLayout, draw_page_within, export_limits};
use crate::target::PdfTarget;


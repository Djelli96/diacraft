//! DiaCraft EMF: a part of a page written as an Enhanced Metafile, so that a copy of shapes pastes into
//! Windows programs as a vector picture at its true size.
//!
//! [`export_area`] draws the part of a page through the same walk the window uses (`diacraft_render`), onto a writer that implements the
//! renderer's `Target` ([`EmfTarget`]), so the picture shows what the copy's PNG, SVG and PDF show, and the list of what was left
//! out or drawn by a stand-in is theirs too ([`Exported::skipped`]).
//!
//! **EMF+ Dual** (owner ruling 2026-11-30, Q42 (c)): with [`EmfOptions::dual`] on, the default and always on the
//! clipboard, EMF+ records in comments go beside the GDI records and draw the same picture, so that a reader of EMF+ draws each line with
//! its exact caps and joins and each see-through fill blended, and a reader of plain EMF draws the GDI records below, which are the whole
//! picture. What EMF+ does not carry (text, pictures, gradients) is GDI in GetDC sections that both readers draw (`dual`, `plus`). With
//! `dual` off the file is the GDI records alone.
//!
//! **What the GDI records hold.** Plain EMF records: no gradient record, no shape records. Logical units are twips (1/1440
//! inch), but for the text records of a run above 12 pt (below), with the origin at the area's top-left corner, mapped to a reference device
//! of 96 pixels to the inch, so the frame is the area's size and the same copy makes the same bytes on every machine.
//! Fills are path brackets painted with solid brushes. A line
//! whose caps and join are all round and that has no dashes is GDI's own shape records—`EMR_POLYGON16`, `EMR_POLYLINE16`/`EMR_POLYLINE` and
//! `EMR_POLYBEZIER16`—drawn with a LOGPEN (`EMR_CREATEPEN`) (as amend them). Every other
//! line, a flat or square cap, a mitre or bevel join or a dash pattern, needs a geometric pen, which the reference diagramming program's
//! Ungroup drops: it is its filled outline, made by kurbo's stroker and the path library's union and written as one `EMR_POLYGON16` or
//! `EMR_POLYPOLYGON16` with `NULL_PEN`, a dashed line's dashes all in one (owner ruling 2026-11-30, Q47 (a)); no
//! `EMR_EXTCREATEPEN` and no `EMR_SETMITERLIMIT` is written. A see-through fill is opaque pieces, each its colour mixed over what lies under it
//! (as amends it, `scene`: some programs drop a clipped `EMR_ALPHABLEND`); a see-through or gradient line is its
//! outline filled the same way; a gradient is bands of solid colour under the path's clip; a picture is a bitmap
//! And text is text where a GDI font can say it, else outlines. A run of text above 12 pt is in units of a whole
//! number of twips between two viewport extent records, so that no font is more than 240 units high: the reference diagramming program's Ungroup
//! reads none higher. Each text record's `Bounds` is its own piece's cell in device pixels, whatever the units, since that Ungroup
//! places the text by it.
//!
//! **Caps** ([`limits`]): every one lies inside DiaCraft's own reader's, is checked before the bytes it would add are made, and
//! refuses the picture whole, with words ([`Refusal`]). A part of a picture is never given.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod dual;
mod gradient;
pub mod limits;
mod num;
mod path;
mod picture;
mod plus;
mod records;
mod scene;
mod target;
mod text;

use std::fmt;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::draw_page_within;
use diacraft_render::{Limits, Renderer};
use kurbo::Affine;

pub use crate::target::EmfTarget;
pub use diacraft_render::export::{ExportError, Exported, TextMode};

use crate::limits::{MAX_BYTES, MAX_INCHES, PIXELS_PER_INCH, TWIPS_PER_INCH};

/// What [`export_area`] is asked.
    /// The most bytes of the file: past it the picture is refused ([`ExportError::TooLarge`]). At most [`limits::MAX_BYTES`], which is the
    /// default.
    /// The dots to the inch of the display the picture is made for, written in a Dual file's EMF+ header (owner ruling Q44 (b)):
    /// on Windows 96 times the window's scale, else 96, the default (0 is 96). Nothing in the file is measured in it, so the picture's size
    /// does not change with it.
    pub logical_dpi: u32,
        EmfOptions { paper: Some(Rgba::WHITE), text: TextMode::AsText, max_bytes: MAX_BYTES, dual: true, logical_dpi: PIXELS_PER_INCH }
    }
}
const NOTHING_DRAWN: &str = "nothing is drawn, so there is no EMF picture";
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

#[cfg(kani)]
mod kani_proofs;

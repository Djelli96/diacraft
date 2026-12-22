//! ODF formatting properties as cells: what each property gives, given what the chain of styles it is read
//! through resolves.
//!
//! A conversion has two inputs: a [`View`], the chains of styles in the order R3 walks them (a shape's paragraph style, then its graphic
//! style, then the default styles), and the set of properties that are the converted sheet's *own* (`own`): a style sheet's are those
//! its style sets itself; a shape's are those of its automatic styles, and those of the graphic chain its text link cannot reach.
//! A cell is written when one of the properties that feed it is own; its value is computed from what the view resolves, so a property that
//! needs another to mean anything (a dash needs the stroke width and the cap, a bit of `Style` needs the other bits) reads the others along
//! the same chain. A property the chain says nothing of takes the root's value, the consumer's choice R3 ends at.
//!
//! Each property's value is read strictly (`units.rs`); a value the standard does not define is ignored and the attribute kept.

use std::rc::Rc;
use super::Reader;
use super::cells;
use super::styles::{Dash, File, Found, Kind, P, Resolved, Run, StyleSet, Tab};
use super::texts::StyleTexts;
use super::typed::{LineHeight, Marker, Name, Prop, Size, Spacing, Typed};
use super::units::{self, Length};
use crate::error::OdgError;
    fn rank(&self) -> (usize, usize) {
        (self.layer, self.found.depth)
    }
}
    let g = Kind::Graphic;
    let o = |p: P| own(g, p);
    // Fill.
        // One opacity says the marks' share, and the ground's too only where the fill draws a ground, a hatch over its colour (the owner's ruling (a)): a solid, an empty and a
    // Line.
        match cap_of(text) {
    // Shadow.
#[allow(clippy::too_many_arguments)]
pub(crate) fn character<'a>(
    r: &mut Reader,
    texts: &mut StyleTexts<'a>,
    view: &View<'a>,
    own: Own<'_>,
    size: Option<f64>,
    base: &Base,
    slot: FontSlot,
    out: &mut Out,
) -> Result<(), OdgError> {
    // The language: a cell when any of the twelve attributes is the conversion's own, whichever triplet it is in, since the type the run's letters belong to picks the triplet.
/// time (which walked it). A short text is compared as it is, at most [`cells::SHORT_TEXT`] bytes, and counted
mod tests {
        BAND_SUFFIX, DIAMOND, MARKER_PREFIX, OwnMarker, Reader, SIZE_BASES, cells, diamond_width, own_marker, parse_marker, same_cell, size_class,
        spread,
        for other in ["DiaCraft_20_end_20_013", "DiaCraft_20_end_20_+5", "DiaCraft_20_end_20_0", "DiaCraft_20_end_20_46", "DiaCraft_end_13", "Arrow"]
        {
}

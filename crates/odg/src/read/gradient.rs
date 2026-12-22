//! **The stand-in of a `draw:gradient`**: the cells DiaCraft draws another program's gradient with, made once, when the
//! definition is read, and shared by every style that names it. The definition itself is held as written (`odfdoc.rs`), and the fill that names it (`held.rs`), so nothing here is
//! written back: this is what DiaCraft **draws**, as near as its own layouts let it to what LibreOffice draws.
//!
//! **What LibreOffice 26.8.2.2 draws** (a black box, measured on our own hand-made files: the report, which add the border, the intensities, the
//! sizes and the defaults). The colours run along a **ramp** of places 0 to 1: the `loext:gradient-stop` children (`svg:offset`, `loext:color-value`), sorted by place, or, when there are
//! none, the start colour at 0 and the end colour at 1. Each colour is scaled toward black by its intensity (`draw:start-intensity` at 0, `draw:end-intensity` at 1, and between them in
//! proportion); a place outside 0 to 1 is not cut, so the ramp is the line between its stops where it crosses 0 and 1; before the first stop the first colour holds, after the last the
//! last. `draw:border` (*b*) is a band of the start colour:
//!
//! | `draw:style` | Where place *o* of the ramp is drawn | `FillGradientDir` | Places of the rows |
//! |---|---|---|---|
//! | `linear` | at *b* + *o* (1 − *b*) of the way along `draw:angle`, which turns counterclockwise from a start at the top; `0` is top to bottom | 0, with `FillGradientAngle` 90° − `draw:angle` (runs clockwise from the right) | *b* + *o* (1 − *b*) |
//! | `axial` | at *o* (1 − *b*) of the way from the axis to either edge: the start colour on the axis, a border of the end colour at the edges | 0, the same angle | ½ ∓ ½ *o* (1 − *b*), each stop twice |
//! | `radial` | on the circle of radius *r* = (1 − *b*) − *o* (1 − *b*)² of half the box's diagonal, round (`draw:cx`, `draw:cy`): the start colour outside, the end colour at the centre, and a core of the end colour inside *r* = *b* (1 − *b*) | by the centre (below) | *r* / *k* |
//! | `ellipsoid`, `square`, `rectangular` | on the contour *r* = (1 − *b*) (1 − *o*) of an ellipse through the corners, a square of the box's longer side, or the box, each round its centre (`draw:cx`, `draw:cy`) | by the centre (below) | *r* / *k* |
//!
//! A centre with no `draw:cx` or `draw:cy` is at 0 % (the top-left corner, measured), and every size is the centred one, whichever centre. **The centre** is taken to the nearest of DiaCraft's
//! origins, each of `draw:cx` and `draw:cy` read as 0, 50 or 100 % by thirds: a corner or the centre, and the middle of the top or bottom edge as a radial layout (DiaCraft has no
//! rectangular one there); the middle of the left or right edge, which DiaCraft has no layout from, as the centre. *k* is the writer's own ratio of the two programs' sizes from that origin
//! (`write::fx::lo_scale_of`: 2 from a corner, 1.58 from an edge's middle, 1 from the centre), so that a gradient DiaCraft wrote reads back as near as the writer put it.
//!
//! **What DiaCraft cannot draw** (the difference measured stays): an ellipse, a square or a rectangle whose bands keep the gap between their sides (LibreOffice's inner contours are
//! the outer one moved in, DiaCraft's are it scaled), a circle on a box that is not square, the turn of a layout that has a centre, and a centre between DiaCraft's origins. A gradient of more
//! than ten rows is drawn from ten places evenly along it.
use super::Reader;
use super::names::{LOEXT_URI, Names, Ns};
use super::units;
use crate::error::OdgError;
use crate::write::fx::lo_scale_of;
/// `FillGradientDir` for a layout with a centre at (`cx`, `cy`) percent of the box from its top left (the origins; see the module's documentation).
/// `FillGradientAngle` for a `draw:angle` of `degrees`: 90 degrees less it (against), from 0 up to a whole turn, in radians.
/// The stand-in of a definition. See the module's documentation.
fn thin(rows: Vec<(f64, Rgb)>) -> Vec<([u8; 3], f64)> {
    let out =
        |list: &[(f64, Rgb)]| list.iter().map(|(at, c)| ([byte(c[0]), byte(c[1]), byte(c[2])], super::cells::round9(at.clamp(0.0, 1.0)))).collect();
mod tests {
        s.stops.iter().map(|(c, at)| (crate::read::units::hex(*c), *at)).collect()
            [
                at(Layout::Rectangular, 0.0, 0.0),
                at(Layout::Square, 100.0, 0.0),
                at(Layout::Rectangular, 0.0, 100.0),
                at(Layout::Square, 100.0, 100.0)
            ],
            [12, 11, 9, 8]
        );
        assert_eq!(
            [
                at(Layout::Ellipsoid, 50.0, 100.0),
                at(Layout::Ellipsoid, 50.0, 0.0),
                at(Layout::Rectangular, 50.0, 100.0),
                at(Layout::Square, 50.0, 0.0)
            ],
}

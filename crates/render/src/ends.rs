//! Line ends.
//!
//! **The marks are ours.** The specification gives each number's kind, its size class and a box (how far back from the vertex it reaches,
//! how wide it spreads, where the shaft stops), not an outline (and the asset rules of `AGENTS.md`). The box is measured for 32 of
//! the 45 numbers and set by DiaCraft's own rule for the other 13 (a head of a kind no number measures takes 4's box,
//! so 8 does and 19 takes 8's; a disc takes 1.5 along; a crossbar is 1.5 long leading a mark and 0.75 behind a part; a group's reach is
//! the sum of its parts). Each mark is drawn here from plain pieces (a triangle, an open head, a disc, a bar) as shapes
//! it, in those boxes, so the canvas and a saved `.odg` draw the same shape in the same box.
//!
//! * **Where.** The tip is on the end vertex and the body lies back along the path; a disc or a square sits centred on the vertex.
//!   Nothing is drawn past the tip.
//! * **Size.** A mark's unit `S` is a base for its size class plus the line's weight, on paper and not scaled by the drawing.
//!   Class 6 has a base of 18 points, twice class 5's, and a number outside 0 to 6 is drawn as class 2.
//! * **Paint** (the owner's ruling of 2026-11-26, which supersedes): a *solid* closed part is filled in the line's colour, a *hollow* one is an outline of one line weight in the line's colour whose
//!   **inside takes the shape's own fill** (its colour, transparency, pattern or gradient; the frame paints it, from [`Ends::hollow`], before the outline), and an *open* mark has no closed part. A shape with no fill leaves the
//!   inside transparent.
//! * **The shaft** stops short of a solid or hollow mark, so that nothing shows through or past its back: 0.1 `S` inside the back of an opaque
//!   solid mark, exactly at the back otherwise. The back is the rearmost solid or hollow part's. An open mark leaves the
//!   stroke running on to the vertex. A cut never goes past a corner, a joint of two pieces where the direction turns by more than 15 degrees:
//!   when the pieces after the last corner are shorter than the cut, an opaque solid mark leaves the shaft whole to the vertex, and a hollow
//!   mark, a see-through line or a custom end stops it at the corner.
//! * **A custom end** (254) is a master the page names by `USE` (`custom_end.rs`). Here it is a [`CustomEnd`], its drawing already
//!   sized and with its pin on the origin and its x axis along the way it points: [`plan`] puts the pin on the end vertex, turns the drawing to point out of the line there (or leaves it
//!   upright), and for a turning end cuts the shaft where the drawing's back is. Any numbered end on the same path is as it was.
//! * **Which paths.** Each open path of the stroke has its two ends; a closed path has none. A vertex that repeats at
//!   an end (a `LineTo` onto the point the pen is on) is still the end: the mark sits on it, turned along the nearest segment that has a
//!   direction. A path with no such segment has none to turn by, gets no marks, and the frame says so.

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, ParamCurve, ParamCurveArclen, PathEl, PathSeg, Point, Vec2};

/// Base of each size class in paper inches: 1.44, 1.8, 2.52, 3.24, 3.96 and 9 points.
enum Form {
    fn back(&self) -> f64 {
/// One line end's art.
#[derive(Clone, Debug, PartialEq)]
struct Art {
    pieces: Vec<Piece>,
    /// How far from the vertex the shaft stops, in `S`; 0 for an open mark, whose stroke runs on to the vertex.
    stop: f64,
    fn solid_back(&self) -> bool {
/// in the box DiaCraft's own rule gives it.
/// One shape of a DiaCraft line end, drawn and sized as [`CustomEnd`] is: its fill and outline, the colours it keeps (`None`: the line's), and the width and cap of its outline.
    /// The closed parts of the hollow pieces, one path each (paper inches), the same outlines as in [`Ends::strokes`]: the frame paints the shape's fill in each, before the outline is stroked
/// Plans the line ends of `path`, which is in paper inches.
// How many segments `tangent` was asked about, for the test that holds the walk in from the ends of a path to a count. Not kept outside tests.
#[cfg(test)]
    #[cfg(test)]
    TANGENTS.with(|c| c.set(c.get() + 1));
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use kurbo::Shape as _;

    use super::*;

        TANGENTS.with(|c| c.set(0));
        let asked = TANGENTS.with(std::cell::Cell::get);
}

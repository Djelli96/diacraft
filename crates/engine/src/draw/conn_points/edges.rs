//! The edges of a shape's outline and the connection points on each (of the connection-point doubling design, §1 and §2).
//!
//! **The outline** is what the shape's `Geometry` sections draw, read as the renderer and the path functions read it: the effective rows of each section (inherited
//! from the master), turned into `diacraft_geom` rows by `diacraft_render::geom_rows` and drawn one row at a time by
//! `diacraft_geom::build_row_draws`, in the shape's own frame. A section whose `NoShow` is 1 draws nothing and gives no edge; `NoFill` and `NoLine` do not matter.
//!
//! **The edges** (§1.2): a straight step is an edge of its own; the curved steps of one row are one curved edge; a run of curved rows from one move that ends where it
//! began and turns nowhere (every join within [`CORNER_TURN`] degrees, the closing one too) is one closed edge, and so is an `Ellipse` row. An edge shorter than
//! [`MIN_EDGE`] is no edge. Edges are numbered from 0, the sections in `IX` order and then in the order drawn.
//!
//! **The points** (§2): a row of the `Connection` section is a point of an edge when it lies within [`ON_EDGE`] of it (and, on an open edge, farther than that from
//! both its ends), is an ordinary row (no formula in `D`) and takes connectors (`Type` 0 or 2). A row near two edges is the nearer's, and the lower-numbered's of two
//! as near. Every other row is kept and on no edge: a centre point, a point on a corner, an outward point, an extended row.
//!
//! **What it costs.** Everything is charged to the call's [`OutlineWork`] before it is done, by the units the loops walk: the rows of a section (counted over the
//! shape, its master and the styles before any is merged), the steps drawn, the spline work of `diacraft_geom::Bound`, and the pieces a point is tried against or a
//! length is worked out for (arc calls). A call that spends one of them stops there: the shape that met the limit and every shape after it are refused in words.

use std::sync::Arc;

use diacraft_doc::{CellAddr, EffectiveRow, FormulaSlot, RowKey, SectionKey, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{ParamCurve, ParamCurveArclen, ParamCurveArea, ParamCurveDeriv, ParamCurveNearest, PathSeg, Point, Rect, Size, Vec2};
use diacraft_geom::{Bound, DrawStep, GeomError, MAX_ROWS, RowDraw, build_row_draws, is_closed};
pub const ON_EDGE: f64 = 0.001;
/// An edge shorter than this, in inches of the shape's own frame, is no edge.
pub const MIN_EDGE: f64 = 1.0e-6;
pub const CORNER_TURN: f64 = 1.0;
/// The most `Geometry` sections of one shape that are read, counted over the shape, its master and the styles before any is merged.
pub const MAX_OUTLINE_SECTIONS: usize = 64;
pub const MAX_OUTLINE_ROWS: usize = 1_000_000;
pub const MAX_OUTLINE_WORK: u64 = 50_000_000;
/// The most points a [`Edge::sample`] gives, for a window to pick and draw an edge by.
pub const MAX_PATH_POINTS: usize = 32;

/// The limit of a call that was spent (see [`OutlineWork`]).
    pieces: Vec<Piece>,
    /// The box round every piece's control points.
    bounds: Rect,
    /// The accuracy lengths and places are worked out to: a tiny share of the section's extent.
    accuracy: f64,
    /// never less than the steps a path cell takes (measured: `tests/it/conn_points_costs.rs`).
/// What the edges of a section are collected in.
struct Builder {
    edges: Vec<Edge>,
    truncated: bool,
    sections: Vec<SectionCost>,
    fn emit_run(&mut self, run: &[Raw], sect: &Section<'_>, work: &mut OutlineWork) -> Result<Flow, Skip> {
#[cfg(kani)]
mod kani_proofs {
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    fn three_pieces() -> Edge {
    #[test]
}

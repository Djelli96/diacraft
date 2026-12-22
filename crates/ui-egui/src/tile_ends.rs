//! The line ends and the pattern of a tile.
//!
//! The tile of a one-dimensional master of DiaCraft's own (a connector, or a figure drawn along a line) is a short line with the marks the master's
//! cells resolve to: `stencil.list` gives each such master `ends: {begin, end, pattern}`, the numbers of `BeginArrow`, `EndArrow` and `LinePattern`
//! (the window knows no master by name). Each mark has the kind its number has, **drawn in code, in that
//! specification's box** (how far back from the vertex it reaches and how wide it spreads, in units of `S`), with the tip on the end
//! vertex and the body lying back along the line. A tile is not a page: the unit `S` is [`UNIT`] of the figure's longest side, whatever the
//! line's weight, and it is made smaller when two marks would take more than [`MARKS_SHARE`] of a short line.
//!
//! * **Paint.** A *solid* mark is filled with the pen's ink, a *hollow* one is an outline whose closed part is painted with the tile's fill (`Tokens::stencil_fill`, transparent in both themes,
//!   as the body of every tile is, the marks of a page taking the shape's fill), an *open* one is strokes. The tile has the graphite treatment of both themes: the
//!   colours come from the stencil ink and fill tokens and nothing else.
//! * **The line** stops short of a solid or a hollow mark so that nothing shows through or past its back, and runs on to the vertex of an open
//!   one. It follows the pattern's table (marks and gaps, in line weights); **the marks are never dashed**.
//! * **Where.** On every open path of the figure's lines, at its first vertex for the begin and its last for the end, turned along the
//!   first and the last segment that has a direction. A closed path has none.
//! * **A custom end (254) is drawn as number 4**, the plain end, as the page draws it: the list gives the number and not the master, so a
//!   tile cannot show the master's own art. A number that is no mark (past 45, and not 254) draws nothing, as on a page.
//! * **A line of pattern 0** is drawn solid: on a page it is no line, and a tile that shows nothing cannot be found.
use serde_json::Value;

use crate::edit::geom::{self, P};
use crate::stencils::Figure;
// ---- the marks ------------------------------------------------------------------------------------------------------------------------------

enum Piece {
    fn points(&self) -> &[(f64, f64)] {
struct Mark {
    pieces: Vec<Piece>,
    stop: f64,
    fn room(&self) -> f64 {
    /// Whether the rearmost closed piece, at whose back the line stops, is solid: the line then runs [`OVERLAP`] under it.
    fn solid_back(&self) -> bool {
fn mark(number: u8) -> Option<Mark> {
mod tests {
    #![allow(clippy::unwrap_used)]
    const BOXES: [(u8, f64, f64, f64, f64); 45] = [
        (1, 0.0, 1.0, 2.0, 0.0),
        (2, 0.0, 1.0, 2.0, 1.0),
        (3, 0.0, 2.0, 2.0, 0.0),
        (4, 0.0, 2.0, 2.0, 2.0),
        (5, 0.0, 2.0, 1.99, 1.75),
        (6, 0.0, 2.25, 2.02, 2.25),
        (7, 0.08, 1.84, 1.92, 0.0),
        (8, 0.0, 2.0, 2.0, 1.5),
        (9, -1.0, 1.0, 2.0, 0.0),
        (10, -0.75, 0.75, 1.5, 0.75),
        (11, -0.75, 0.75, 1.5, 0.75),
        (12, 0.0, 3.0, 2.0, 0.0),
        (13, 0.0, 3.0, 2.0, 3.0),
        (14, 0.0, 3.0, 2.0, 3.0),
        (15, 0.0, 1.0, 2.0, 1.0),
        (16, 0.0, 2.0, 2.0, 2.0),
        (17, 0.0, 2.0, 2.0, 1.75),
        (18, 0.0, 2.25, 2.02, 2.25),
        (19, 0.0, 2.0, 2.0, 1.5),
        (20, -0.75, 0.75, 1.5, 0.75),
        (21, -0.75, 0.75, 1.5, 0.75),
        (22, 0.0, 4.5, 2.24, 4.5),
        (23, 1.5, 2.5, 2.0, 0.0),
        (24, 1.5, 1.5, 1.5, 0.0),
        (25, 1.5, 2.25, 1.5, 0.0),
        (26, 1.5, 3.0, 1.5, 0.0),
        (27, 0.0, 1.5, 1.5, 0.0),
        (28, 0.0, 2.0, 1.5, 0.0),
        (29, 0.0, 3.0, 1.5, 3.0),
        (30, 0.0, 3.0, 1.5, 3.0),
        (31, 0.0, 2.25, 1.5, 1.5),
        (32, 0.0, 3.0, 1.5, 1.5),
        (33, 0.0, 3.75, 1.5, 1.5),
        (34, 0.0, 6.0, 2.24, 6.0),
        (35, 0.0, 2.25, 1.5, 1.5),
        (36, 0.0, 3.0, 1.5, 1.5),
        (37, 0.0, 3.75, 1.5, 1.5),
        (38, 0.0, 6.0, 2.24, 6.0),
        (39, 0.0, 4.0, 2.0, 4.0),
        (40, 0.0, 4.0, 2.0, 4.0),
        (41, 0.0, 1.5, 1.5, 1.5),
        (42, -0.75, 0.75, 1.5, 0.75),
        (43, 0.0, 4.0, 2.0, 0.0),
        (44, 0.0, 2.75, 2.0, 0.0),
        (45, 0.0, 4.75, 2.0, 0.0),
    ];
        for (number, from, to, spread, stop) in BOXES {
        assert_eq!(
            Ends::read(&json!({"begin": 300, "end": -1, "pattern": 99})),
            Some(Ends::PLAIN),
            "numbers that are none are no mark and a solid line"
        );
    fn line(points: &[P]) -> Vec<Vec<P>> {
        vec![points.to_vec()]
    }

    fn near(a: P, b: P) -> bool {
        length(sub(a, b)) < 1.0e-9
    }

    #[test]
    #[test]
}

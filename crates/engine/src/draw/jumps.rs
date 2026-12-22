//! Line jumps: where two connectors cross, one of them hops over the other (
//! and its sisters).
//!
//! (the rules below are the specifications' them for M3,
//! with the project rules they name). A jump is rows of the connector that carries it, written when connectors are routed, never at open
//! and never drawn by the renderer.
//!
//! * **Who takes part.** Connectors that are top-level shapes with a path of lines: made by DiaCraft or glued at an end, one-dimensional, with
//!   `MoveTo`, `LineTo`, `ArcTo` and `PolylineTo` rows only. A curved connector has none and gets none; a line that is not a connector
//!   takes no part. At most [`MAX_PARTICIPANTS`]; a page with more has no jumps made. **What the pass reads**: the routes of the page's connectors,
//!   and the old routes of those routed, are read within [`MAX_JUMP_ROWS`] rows for the pass, counted before any is merged; a route of more than a route is read for
//!   (4,096 rows) takes no part and is not read, and **a page whose routes are more than the pass may read has no jumps made**, as a page of too many connectors has
//!   none (the pass read every route whole each time a connector was routed: ten thousand routes of 4,000 rows were 16 to 40 million rows for the move of one).
//! * **When.** After a command routes connectors (`settle`, a hand edit) the routed ones are rebuilt, and so is every connector whose legs cross the
//!   old or the new route of one of them (a neighbour whose crossings changed) **that has a hop to make or take away**: one that has no hop and
//!   needs none (its rows and its new path are a `MoveTo` and `LineTo` rows only) keeps the rows it has, however they are written, **the rows the router has just
//!   written and the rows of a rebuild of every connector included** (a route is written where a hop is made, taken away or moved, and nowhere else); no other connector is
//!   touched (the `.odg` save relies on it). A command that changes the page's jump cells rebuilds every connector. Each is
//!   rebuilt from the route it has with its jumps taken out (the rows' ends with the points on a leg dropped) and the other connectors' likewise. A connector whose rows
//!   come out as they are is not written, and rows are as they are when every cell is the same and the numbers are the same numbers, however they are spelled (`-0` is `0`:
//!   the router wrote one sign of a zero, a point of the route in the connector's own frame being a hair either side of 0, and the rebuild worked out the other, and wrote
//!   the route again for nothing; a zero is `0` in the number text the editing commands write, `stencil::number_text`, and a route a file holds with a `-0` keeps its text).
//! * **A connector on a locked layer** is never rewritten, a rebuild of every connector included: it takes no jump and loses none, and a
//!   connector that crosses it carries a jump over it only where the code below gives that one the jump.
//! * **Which connector carries it** (the page's `LineJumpCode`, absent as in every file's root: 1): 0 none; 1 the flatter leg of the two, 2 the steeper;
//!   3, 4 the connector higher in the page's drawing order (3, the last one routed, stands in the order); 5 the lower; 6 and the rest none. A tie
//!   in steepness goes to the higher in drawing order. A connector's `ConLineJumpCode` overrides: 1 never carries, 2 carries where the page gives it to
//!   nobody, 3 never carries and the connector it crosses does instead, 4 neither carries.
//! * **Its size.** A chord of `LineToLineX` times `LineJumpFactorX` on a level leg and a slanted one, `LineToLineY` times `LineJumpFactorY` on an
//!   upright one (in drawing units); absent, 0.125 and 2/3, as the root holds them. No jump of no size.
//! * **Room.** A jump lies at least half a chord from both ends of its leg, and chords on a leg do not overlap: the later of two closer than
//!   a chord is not made.
//! * **Its look** (`LineJumpStyle`, `ConLineJumpStyle` overriding when not 0): an arc (0, 1, and 5 to 9 by the project rule), a gap (2: a `MoveTo`),
//!   a square (3: a `PolylineTo` with a control point half a chord above each end of the chord), two sides (4: a `PolylineTo` with one control point half
//!   a chord off the crossing). **Its side**: up on a level or slanted leg and left on an upright one by default; `PageLineJumpDirX` and
//!   `ConLineJumpDirX` 2 put it down, `PageLineJumpDirY` and `ConLineJumpDirY` 2 right. An arc's `A` is the half chord, negative to the left of the
//!   way the leg runs, and carried into the connector's own frame (a level leg running toward -x gets +).
use super::Problem;
use super::connectors::{inherited_rows, route_section_rows, write_route};
use super::hand::{MAX_ROWS, route_of_rows};
use super::read::{Pose, Reader};
use super::route::P;
use super::rows::{self, Seg};
use super::scan;
use super::style::{PathStyle, path_style};
use super::worked::Worked;
pub(super) const DEFAULT_FACTOR: f64 = 2.0 / 3.0;
/// connector and its master before any row is merged. Four rows for each of the [`MAX_TOTAL_POINTS`] points a pass takes, room for the jumps on the legs; past it
    #[cfg(test)]
    PAIRS.with(|c| c.set(c.get().saturating_add(n)));
    true
}

// The pairs of legs the tests of this file have tested, for the tests that hold the work of a rebuild to a count, and the routes a rebuild has written.
#[cfg(test)]
thread_local! {
    static PAIRS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static WRITTEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(super) fn height(reader: &Reader<'_>, page: u32) -> f64 {
/// The route of the connector at `sheet`, as [`base_route`] gives it, and whether its last row follows `Width` ([`follows_width`]), read once and charged to `rows_left`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    First,
    Second,
}

        let _ = super::settle::recalculate_written(doc, page, &rewritten, Vec::new());
pub(super) fn rewrite(doc: &mut Document, before: &Document, page: u32, rerouted: &[u32], all: bool) -> Result<Vec<ShapeRef>, Problem> {
        let mut locks = super::layers::Locks::default();
            // A connector is rewritten only when its route changes: a hop is made, taken away or moved. One that has no hop and needs none keeps the rows it has,
            // though they are not the rows this writes. For a connector the command did not route, which the rebuild reached because its legs cross the old or the
            // new route of one that was, they are a route a file made, or a point on a leg, which a rebuild takes out: rewriting them changed a connector nobody
            // had touched, and a save of the drawing wrote its path again (class F2). For one the command routed they are the router's
            // rows, which are the router's numbers: the rows this works out are worked out from the points they give, snapped and rounded again, and a unit
            // in the ninth place from the router's, so that a page of right angles that cross nothing was written again after the router, and again by every rebuild
            // after that (32 of 48 routes, and more at the second rebuild).
        #[cfg(test)]
        WRITTEN.with(|c| c.set(c.get().saturating_add(1)));
mod tests {
    /// Class F2: a connector that no command routed is rewritten by a rebuild only when a hop is made or taken away, and the test is what it has and
        assert_eq!(
            route_row_count(&document(&[("Geometry", Some(1), 3), ("User", Some(0), 4)]), &at),
            0,
            "a shape with no route holds no row of one"
        );
        use super::super::connectors::{End, attach_connector, write_route};
            PAIRS.with(|c| c.set(0));
            assert_eq!(
                route_row_count(&doc, &neighbour),
                2 + usize::try_from(extra).unwrap(),
                "{extra} points on the leg: and holds the rows it held"
            );
            (PAIRS.with(std::cell::Cell::get), doc)
        use super::super::connectors::{End, attach_connector, write_route};
        PAIRS.with(|c| c.set(0));
        refresh(&mut doc, &before, 1, &[], true).unwrap();
        let pairs = PAIRS.with(std::cell::Cell::get);
        PAIRS.with(|c| c.set(0));
            PAIRS.with(std::cell::Cell::get),
        use super::super::connectors::{End, attach_connector};
            && a.iter().zip(b).all(|(x, y)| {
                x.cells.len() == y.cells.len() && x.cells.keys().all(|name| same(&text_of(x, name.as_str()), &text_of(y, name.as_str())))
            })
        super::super::settle::settle_forced(&mut doc, &before, 1, &[], &ids, &ids).unwrap();
        WRITTEN.with(|c| c.set(0));
        super::super::settle::settle_forced(&mut doc, &before, 1, &[], &ids, &ids).unwrap();
        assert_eq!(WRITTEN.with(std::cell::Cell::get), 0, "the pass wrote routes after the router of a page where no connector crosses another");
            assert_eq!(WRITTEN.with(std::cell::Cell::get), 0, "rebuild {round} wrote routes of connectors that need no hop");
            assert_eq!(WRITTEN.with(std::cell::Cell::get), 0, "rebuild {round} of every connector wrote routes of connectors that need no hop");
        use super::super::connectors::{End, add_connector};
        WRITTEN.with(|c| c.set(0));
        refresh(&mut doc, &before, 1, &[id], false).unwrap();
        assert_eq!(WRITTEN.with(std::cell::Cell::get), 0, "a `-0` and a `0` are one number");
        use super::super::connectors::{End, add_connector};
        WRITTEN.with(|c| c.set(0));
        refresh(&mut doc, &before, 1, &[level], false).unwrap();
        assert_eq!(WRITTEN.with(std::cell::Cell::get), 1, "a number that differs is a route to write");
        use super::super::connectors::{End, add_connector};
        WRITTEN.with(|c| c.set(0));
            WRITTEN.with(std::cell::Cell::get),
        WRITTEN.with(|c| c.set(0));
        refresh(&mut doc, &before, 1, &[upright], false).unwrap();
        assert_eq!(WRITTEN.with(std::cell::Cell::get), 1, "the level connector, a neighbour that has a hop to make");
        WRITTEN.with(|c| c.set(0));
        assert_eq!(WRITTEN.with(std::cell::Cell::get), 0);
}

//! Which connectors are routed again after an edit, and which keep the route they have.
//!
//! Our rule (it replaces for the connectors a command moves). A connector is *routed again*
//! (`route.rs`) when a command has moved one of its ends and one of its ends is glued, whether DiaCraft made it or a file did. A connector made
//! by DiaCraft (it has `User.DiaCraftRoute`) is also routed when the command is about it (`connector.add`, `connector.reconnect`), whatever moved.
//! The rows a reroute writes replace the connector's `Geometry` section 0 rows and nothing else of the connector but its label (`label.rs`).
//! A drawn line is no connector and is not routed (`pen/oned.rs`), unless a command forces it.
//!
//! **When a route is fixed** (the connector's ends still follow what they are glued to, by their formulas, and the route follows its ends square, below):
//!
//! * the page's `DynamicsOff` is not 0, for a connector that follows its shape (while it is 1, edits on the page
//!   reroute nothing); a command about the connector itself still routes it;
//! * the connector's `ConFixedCode` is 1, 2 or 3: the setting [`Reroute`] gives it. 0 reroutes freely, and so do 4, 5 and
//!   6 (they mark whole-shape glue in files) and any other number (the last row). **2, never,** keeps the route it has and moves only the
//!   ends. **1, as needed, and 3, on crossover,** do the same, **except that a leg that would pass through a shape the connector is glued to makes a new
//!   route** (the second cause of 1, a placeable shape coming to cross a leg, is not built: nothing in the engine knows a shape as an obstacle
//!   but the two the connector stands on). A route made so keeps its setting: 3 is a setting and the mark of a hand edit alike. **A route that is not made
//!   again follows its ends square ([`super::hand::follow_ends`])**: its interior corners stay where they are on the
//!   page, the corner next to an end that moved goes across the end's leg, and the rows are written in the connector's new frame. The follow is a try, counted as the crossing
//!   test is, and only for a connector whose ends moved ([`ToRoute::was`]); the route is read from the document the command found, within [`MAX_CROSSING_ROWS`] rows;
//! * the connector is on a locked layer (a shape on a locked layer is not moved or edited, and the specifications say
//!   nothing of its route): it is routed by nothing, not even a forced reset, and its line jumps are not made again (`jumps.rs`);
//! * for a connector of a file, its effective route style is centre to centre (16), which does not route (a straight one
//!   (`RouteStyle` 2) and a curved one (`LineRouteExt` 2) are routed, straight and curved: `style.rs`). The connector's own
//!   `ShapeRouteStyle` and `ConLineRouteExt` win over the page's cells when they are not 0.
//!
//! A connector the command is about and names **forced** (the Connectors menu, Reset Connector: `settle_forced`) is routed whatever else holds.
//!
//! **What the crossing test costs** (the security scan's findings). The test of a fixed route set to 1 or 3 is a **try**, as a routing is
//! (`settle::route_after_within`): it counts against the most connectors an edit tries (a refit of a group's [`super::MAX_REROUTED`], a plain edit's
//! [`super::MAX_ROUTED_PER_EDIT`]), and a connector past them keeps its route and is said, as one not routed again is. A test reads at most [`MAX_CROSSING_ROWS`] rows
//! of the route; **a route of more is held not to cross, and keeps the route it has, unread** (no route a person or DiaCraft draws has that many, line jumps and all).
//!
//! **What the tests and the routings of a call share** (a move of the shape ten thousand connectors were glued to searched the page three times for each
//! connector it routed and passed over the page's `Connect` rows twice, 300 million shapes visited in 6.9 s): the glue of the ends of every connector the call tries
//! is read in **one pass over the page's `Connect` rows**, the shapes they are glued to are found with the rest of the edit's shapes ([`EndIndex`]): no test and no
//! routing searches the page. The connection points of a shape an end is glued to are **read once for the call**, and a shape past [`MAX_CROSSING_POINT_ROWS`] for the
//! call has none (an end glued to it then has no way of its own and leaves toward the other end, as an end glued to a point that faces no way does).
use super::Problem;
use super::connectors::{EndFacts, TO_PART_BASE};
use super::glue::{WHOLE_SHAPE, exit_at_among, point_way};
use super::hand::{self, Followed, MAX_HAND_POINTS, base_route_within, follow_ends};
use super::pen::oned::keeps_its_path;
use super::read::{GluedPoints, Reader};
use super::route::P;
use super::route_clear;
use super::scan::{Located, scan};
use super::style::{PathStyle, path_style};
pub const MAX_CROSSING_POINT_ROWS: usize = 256 * crate::snap::MAX_CONNECTION_ROWS;

    pub const ALL: [Reroute; 4] = [Reroute::Freely, Reroute::AsNeeded, Reroute::Never, Reroute::OnCrossover];

    /// The `ConFixedCode` that says it.
    pub const fn code(self) -> u8 {
    pub fn from_word(word: &str) -> Option<Reroute> {
    pub fn from_code(code: f64) -> Reroute {
pub fn set_reroute(doc: &mut Document, page: u32, ids: &[u32], mode: Reroute) -> Result<usize, Problem> {
    let (_, found) = super::scan::named(doc, page, ids)?;
    super::write_cells(doc, writes)?;
// How many `Connect` rows the crossing tests passed over to find the glue of the connectors they test, for the test that holds a call to one pass. Not kept outside tests.
#[cfg(test)]
thread_local! {
    pub(crate) static CONNECT_ROWS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) fn note_connect_read() {
#[cfg(not(test))]
pub(crate) fn note_connect_read() {}
/// What the crossing tests and the routings of one call share (for the tests, for the routings): where each end of the connectors the call
/// tries is glued, from **one pass over the page's `Connect` rows** (the first row on either cell of an end, as `end_connect` read it for each end, which was a pass of
    pub(super) fn targets(&self, id: u32) -> [Option<u32>; 2] {
    /// one vector, a route that was not read) is only tested, as it was before a change, if it is set to be. `extra_points_left` is what is left to the edit of
    let mut locks = super::layers::Locks::default();
            super::connectors::curved_route(old, &old_sheet, &old_pose)?
        }
        Ok(None) => return None,
        Err(_) => return None,
    };
    let native = super::label::native_text(reader, at, &sheet);
pub(super) const SAME_ROUTE: f64 = 1.0e-6;

/// [`super::settle`]), and `located` the shapes `settle` looked up. `before` is the document as the command found it. A candidate not looked up yet is in one more
#[allow(clippy::too_many_arguments)]
pub(crate) fn connectors_to_route(
    doc: &Document,
    before: &Document,
    page: u32,
    reach: &BTreeSet<u32>,
    touched: &[u32],
    extra: &[u32],
    forced: &[u32],
    located: &mut Located,
) -> Result<Vec<ToRoute>, Problem> {
    let mut locks = super::layers::Locks::default();
        // (the registry refuses a command that names it, `cmd/locked.rs`).
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

            page = page.shape(
                ShapeBuilder::new(id).cell_u("BeginX", "0", "IN").cell_u("BeginY", "0", "IN").cell_u("EndX", "1", "IN").cell_u("EndY", "1", "IN"),
            );
        super::super::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
        let tested: HashSet<u32> = (1..=wires / 2).collect();
        CONNECT_ROWS_READ.with(|c| c.set(0));
        super::super::scan::NODES_WALKED.with(|c| c.set(0));
        assert_eq!(CONNECT_ROWS_READ.with(|c| c.get()), 3 * wires as usize, "one pass over the rows");
        assert_eq!(super::super::scan::NODES_WALKED.with(|c| c.get()), wires as usize + 2, "one walk of the page");
        CONNECT_ROWS_READ.with(|c| c.set(0));
        assert_eq!(CONNECT_ROWS_READ.with(|c| c.get()), 0);
    }
}

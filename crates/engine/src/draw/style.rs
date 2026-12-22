//! A connector's path style: right-angle, straight or curved.
//!
//! Our rule where no specification settles it. What a connector draws is read from two pairs of cells, the
//! connector's own and the page's:
//!
//! | cell on the connector | page | 0 means | values |
//! |---|---|---|---|
//! | `ShapeRouteStyle` | `RouteStyle` | the page's | 1 right angle, 2 straight, 16 centre to centre, the rest (flowchart, tree, network, simple) as right angle |
//! | `ConLineRouteExt` | `LineRouteExt` | the page's | 1 straight legs, 2 curved |
//!
//! * **Straight** (`ShapeRouteStyle` 2): the route is the two ends joined, one leg that is level, upright or slanted.
//! * **Curved** (`ConLineRouteExt` 2, and not straight): the route is a smooth curve, saved as `NURBSTo` rows.
//! * **Right angle**, anything else: level and upright legs.
//! * **Centre to centre** (16) is left as it is for a connector of a file (it aims along the line between the shapes' centres, which the
//!   glue's places do not give); a command about the connector, and a connector DiaCraft made, route it straight.
//!
//! **What the Connectors menu writes** (our reading): Right-Angle writes `ShapeRouteStyle` 1 and `ConLineRouteExt` 1, Straight Lines writes 2
//! and 1, Curved Lines writes 1 and 2, on each connector selected, and routes it again, a hand edit (`ConFixedCode` 3) being undone; with no connector
//! named it writes the page's cells the same way (`RouteStyle`, `LineRouteExt`), which new connectors take and existing ones take at their next route
//! (the project rule), and reroutes nothing (asks for a reroute; the window can ask for it by naming the connectors).
//!
//! `rows.rs`, `rows/cubic.rs`: a curved connector is a clamped cubic B-spline drawn from its right-angle route, so that it starts on the begin and ends on the
//! end, tangent to the first and the last leg. Two ends in line draw a straight line.
//!
//! **The routing styles** (ours, which extends): the codes of a page's `RouteStyle` and a
//! connector's `ShapeRouteStyle` are [`RouteStyle`], a style with the direction it flows (organization chart 3, 4, 10 and 11, flowchart 5, 6, 12 and 13, tree 7, 8, 14 and 15,
//! simple 17 to 20, and 21 and 22 for the simple style's two ways with none), read by [`route_style_of`] (a 0, a number between two codes and one outside 0 to 22 read as right
//! angle) and turned back to a code and to words by [`RouteStyle::code`], [`RouteStyle::family`] and [`RouteStyle::direction`]. What a connector follows is its own code or,
//! where that is 0, the page's ([`connector_style`]). A directional style **draws as right angle** and **leans** the way it says ([`lean_of`],
//! "a router should prefer the direction and may leave it", which the router takes up later). The Connectors menu's three choices stay the three of [`StyleChoice`];
//! `connector.style` takes the other words too, writing the style's code and straight legs (`ConLineRouteExt` 1).
use super::read::Reader;
use super::route::Dir;
use super::scan;
use super::settle::settle_forced;
use super::{Problem, write_cells};
use crate::error::shown;
    fn cells(self) -> (f64, f64) {
pub fn set_connector_style(doc: &mut Document, page: u32, ids: &[u32], choice: StyleChoice) -> Result<usize, Problem> {
pub fn set_connector_route_style(doc: &mut Document, page: u32, ids: &[u32], style: RouteStyle) -> Result<usize, Problem> {
pub fn set_page_style(doc: &mut Document, page: u32, choice: StyleChoice) -> Result<bool, Problem> {
pub fn set_page_route_style(doc: &mut Document, page: u32, style: RouteStyle) -> Result<bool, Problem> {
    super::require_page(doc, page)?;
    const fn code_in(self, row: (u8, u8, u8, u8)) -> u8 {
enum Way {
    Flow(Flow),
    LevelFirst,
    UprightFirst,
}

impl Way {
    fn of_word(word: &str) -> Option<Way> {
    const fn word(self) -> &'static str {
        match self {
    super::require_page(doc, page)?;
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

//! The page's routing scene, kept by the session and put right by pointer (the connector routing design section 3).
//!
//! **What it is.** For one page, what the router needs and the cells would otherwise be read for at every edit: each shape a route may go round, as the router's
//! [`Obstacles`], and the legs of the page's connectors, as its [`Wires`], with the glue of their ends, their setting and their style; and the page's routing cells.
//! Nothing here routes. [`Scene::put_right`] makes the scene the drawing's. The engine's first detour search consumes [`Scene::obstacles`]; [`Scene::wires`] is for wire spacing.
//! [`Scene::set_legs`] lets a
//! route made in an edit be a wire to the next, and [`Scene::settings`] gives the router the page's clearance, stub and spacings, its costs in drawing units and the one paper
//! inch its first area reaches past the ends (`diacraft_route::Settings::margin`).
//!
//! **How it stays right: nothing depends on it being right** (as `calc_index` does for the readers of the page). Every time it is put right, the page's top-level shapes are
//! walked and **each is compared by pointer** with the allocation the scene read: a shape whose pointer is the one the scene holds is not read again; one whose pointer differs, or
//! that is new, is read again; one that is gone is taken out. A pointer is kept as a weak reference ([`Mark`]): it keeps the allocation's address from being given to another shape,
//! holds nothing of the shape's contents, and a shape that is written, however it is written, is another allocation. So is **a shape whose cell reads another shape's** (`Sheet.2!PinX`), with no
//! list of what reads what: the scene reads the values cells hold, and the edit that moves the shape read works the one that reads it out and writes the values it gets into it, which is
//! another allocation, so the compare reads it again (the scene is put right after the page is recalculated, the connector routing design's section 3.4; `tests/links.rs` and the property
//! test hold it). So an undo, a redo, a command that failed and was put back, a file
//! opened over the drawing, or another session's document costs a walk of the page's top-level pointers and the reads of what differs, **and never a wrong scene**. The walk reads no
//! cell. **What differs reads the page whole**: the page's sheet (the layers, the routing cells and the style the page sets), the document's styles, masters and sheet, from which
//! every shape's cells are inherited; a first read; a repeated shape `ID` (the first shape holds it, and the page is read whole at every put right while the repeat lasts: always right,
//! and bounded by the caps); and work that ran out in the middle of a put right. What a `Connect` row changes reads **no shape**: the glue is read again in one pass over the rows (a
//! shape is an obstacle or not by what its facts and the glue say, [`ObstacleFacts::check`], so a glue makes one with no read of it), and a connector that was no wire because it was glued to
//! nothing and is glued now is read. How a put right goes, step by step, is in `put.rs`.
//!
//! **What an obstacle is, and what a wire.** The shapes are the (`obstacle.rs`: [`candidates_below`] keeps every two-dimensional shape of a top-level shape and of the
//! members of a group that holds 8 and not 1, **whether or not it is an obstacle now**, so that a connector glued to a shape, or a layer shown, changes what is an obstacle with no
//! read of the shape). A wire is a top-level one-dimensional shape that DiaCraft made (`User.DiaCraftRoute`) or that is glued at an end, with the legs of its route as
//! `hand::base_route_within` reads them; a plain line is none, and a connector inside a group is none (the scene is the page's top level). A leg that is neither level nor upright
//! is the router's to leave out.
//!
//! **What it reports** ([`Changed`], for cause C): the obstacles that **came, moved, changed their box, were shown or hidden, or went**, each with the
//! box the scene last settled on and the box it has now. **A setting is no change:** a shape made placeable or not by its `ObjType` (`shape.set_behavior`), or by a glue, keeps
//! the box it was settled on, and is reported with the next change of its box (item 3: "cause C asks the next time the shape changes"). The scene being put right
//! in between, by any edit, does not settle it: the box a shape is settled on moves only when its own box does. An undo, a redo and a command that failed put the scene right with the
//! document they bring and report nothing of it (`kept.rs`: [`KeptScenes::sync`]). **A put right that stops settles nothing:** when its work runs out, or a repeated `ID` makes it begin
//! again, the candidates are put back as the last put right that was complete left them (`put.rs`: `restore_baseline`), so that the next one reports from those boxes however many stops came
//! between, and the retry reports the moves the pass that met the repeat had read.
//!
//! **What it costs.** A put right walks the page's top-level pointers (at most [`Caps::shapes`] plus [`Caps::lines`]) and reads the shapes that differ; the first edit of a page reads every
//! shape (10 microseconds a shape, 100 to 150 ms for 10,000) and each edit after it pays the walk and what changed. Every pointer walked, shape looked at, shape whose kind was told by its
//! cells, `Connect` row passed and route row read is one step of the [`Work`] it is given (the edit's), **charged before the read** (a group's members one by one: a put right with one step
//! left for them reads one, however many the group holds), and a put right that is given no more work stops and says so ([`Changed::incomplete`]). **What is read is capped** ([`Caps`]), each in page order: [`MAX_SCENE_SHAPES`] two-dimensional top-level shapes and group members;
//! [`MAX_SCENE_LINES`] one-dimensional ones (a number the design did not give); [`MAX_SCENE_ROUTE_ROWS`] rows of routes, none of a route of more than [`MAX_SCENE_ROWS_EACH`]; and
//! [`MAX_SCENE_CONNECT_ROWS`] `Connect` rows (another number the design did not give). A shape past its cap is held with its pointer and read no more (**skipped**), so one that did not change
//! costs a compare however far past the cap the page goes. A page past a cap is routed with what was read, and [`Scene::take_notice`] says so once.
//!
//! **What it holds** is counted by [`Scene::held_bytes`] (the counts of what it keeps at the prices of `route_scene/price.rs`, pinned by tests and measured by an ignored one), and
//! is charged to the session's hold on the process's ledger (`kept.rs`).

#![allow(dead_code, reason = "the spacing between connectors reads the wires and the settings' spacings, and is not built yet")]

mod kept;
mod price;
mod put;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};

use diacraft_doc::{Connect, Document, Master, Page, Shape, Sheet, Style};
use diacraft_route::{Obstacle, Obstacles, Overlap, Point, Rect, Separate, Settings, Wire, Wires, Work};

use super::obstacle::ObstacleFacts;
use super::reroute::Reroute;
use super::style::PathStyle;

pub(crate) use kept::{InUse, KeptScenes, with_scene};
pub const MAX_SCENE_SHAPES: usize = 10_000;
/// The most one-dimensional top-level shapes the scene looks at, in page order: a number the design did not give, ten times the connectors an edit routes ([`super::MAX_ROUTED_PER_EDIT`]), so that the
/// table of them is bounded whatever a file holds. A connector past it has no wire, and is said.
pub const MAX_SCENE_LINES: usize = 100_000;
/// The most rows of routes the scene reads for the legs of the page's connectors, counted over each connector and its master before any is merged (the jump pass's
/// [`super::MAX_JUMP_ROWS`]). A page past it is routed with the wires read, in page order.
pub const MAX_SCENE_ROUTE_ROWS: usize = 400_000;
/// The most rows one connector's route may have to be read: a connector with more is no route a person or DiaCraft draws, has no wire, and is said.
pub const MAX_SCENE_ROWS_EACH: usize = 4_096;
/// The most `Connect` rows the scene passes over to find the glue of the page's connectors: a number the design did not give, so that the table of glue is bounded whatever a file holds.
pub const MAX_SCENE_CONNECT_ROWS: usize = 400_000;
/// The costs of item 6, in paper inches: a bend, a crossing of a wire's leg. The near cost is per unit of length and a lean is later.
/// What a scene could not read in full, said once ([`Scene::take_notice`]).
    /// A two-dimensional top-level shape or a group member past [`Caps::shapes`] was not read.
    pub shapes: bool,
    /// A one-dimensional top-level shape past [`Caps::lines`] was not read: a connector among them has no wire.
    pub lines: bool,
    /// A connector past [`Caps::route_rows`] rows of routes has no wire.
    pub route_rows: bool,
    /// A connector of more than [`Caps::rows_each`] rows has no wire.
    pub long_routes: bool,
    /// `Connect` rows past [`Caps::connect_rows`] were not read.
struct Inputs {
    fn of(doc: &Document, page: &Page) -> Inputs {
    fn same(&self, doc: &Document, page: &Page) -> bool {
struct PageCells {
    /// What a route keeps from a shape it goes round: half of `AvenueSize`.
    clearance: (f64, f64),
    /// The stub of an end: `LineToNode`.
    stub: (f64, f64),
    spacing: (f64, f64),
    separate: Separate,
    overlap: Overlap,
    per_inch: f64,
struct Glue {
    /// By connector: the shape its begin and its end are glued to, the first row on either cell of an end.
    from: HashMap<u32, [Option<u32>; 2]>,
    /// The shapes a connector has an end glued to (a shape glued to itself left out).
    to: HashSet<u32>,
struct Cand {
    /// The top-level shape it was read with: its own `ID`, or its group's.
    top: u32,
    facts: ObstacleFacts,
    /// Whether it is in the router's obstacles now.
    obstacle: bool,
    /// The box the scene last settled on (`None` for a shape that was no obstacle then): the old box of the next report.
    base: Option<Rect>,
enum Class {
enum Body {
struct Line {
    ours: bool,
    wired: bool,
    held: usize,
    state: LegsState,
    setting: Reroute,
    style: PathStyle,
    glue: [Option<u32>; 2],
    legs: Vec<(Point, Point)>,
struct Top {
    mark: Mark<Shape>,
    /// The put right that last saw it in the page.
    epoch: u64,
    body: Body,
    /// The shapes looked at to read it (the shape, and its members).
    cost: u32,
    /// The shapes of budget a read of its members was cut with (`Some`), so that it is valid only when as many are left.
    limit: Option<u32>,
    page: u32,
    caps: Caps,
    inputs: Option<Inputs>,
    shapes: Mark<Vec<Arc<Vec<Arc<Shape>>>>>,
    connects: Mark<Vec<Connect>>,
    /// `Connect` rows past [`Caps::connect_rows`] were left unread at the last read of the glue.
    connects_cut: bool,
    cells: PageCells,
    glue: Glue,
    tops: HashMap<u32, Top>,
    cands: HashMap<u32, Cand>,
    obstacles: Obstacles,
    wires: Wires,
    /// Connectors whose legs [`Scene::set_legs`] changed: read again at the next put right whatever their pointer says.
    dirty: HashSet<u32>,
    epoch: u64,
    cut: Cut,
    collided: bool,
    /// The work ran out in a put right: the scene is not the drawing's.
    broken: bool,
    reads: Reads,
    pending_cut: bool,
}

            dirty: HashSet::new(),
    /// Makes `legs` the legs of connector `id`, so that the connectors routed after it in the edit see them (those routed before are wires to those routed after). The
    /// connector is read again at the next put right, whatever its pointer says. → `false` for a shape the scene does not hold as a connector (one inside a group, one that is not
    /// there, a plain line): nothing is changed.
    pub(crate) fn set_legs(&mut self, id: u32, legs: Vec<(Point, Point)>) -> bool {
        self.set_legs_of(id, legs)
    }

    /// The settings the router is given for this page (item 6): the clearances and spacings clamped, the costs in drawing units (paper inches times
    /// the page's scale), the two cells that say which wires a route keeps apart from, and the first area's margin of one paper inch. No lean: that is.
    pub(crate) fn page(&self) -> u32 {
        self.page
    }
}


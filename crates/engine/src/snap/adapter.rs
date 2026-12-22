//! The engine's side of `craft-snap`: what a page gives the shared library as targets, what a query asks of it, and what it gives told in the
//! engine's words ([`Snapped`], [`Hit`]).
//!
//! **The targets** of a page are built once for a gesture or a command and kept on the [`SnapPage`] (`TargetsCache`), keyed by the shapes that move
//! (they are never targets) and whether any shape is read at all: the guides and the page margins as lines, and each indexed top-level shape that does
//! not move as an object framed by its corners on the page, with the box round them as its bounds. A snap that needs no shape reads none.
//!
//! **The policy** is the engine's and is passed as data on each query: the document's [`Strength`] (in `SnapSettings`) as the pulls, as priorities, places before lines, a shape lines
//! up with another's box by any of its edges and middle, the alignment of a shape reaches the larger of [`ALIGN_REACH`](super::ALIGN_REACH) and a pull's worth of inches round the
//! subject, equal spacing as `Beyond`/`Neighbour` (today's rule), and marks that are only what was snapped to. Settings and the kinds a query may use
//! come from [`SnapSettings`] as they did before the library.
//!
//! **What stays here:** the shapes' cells (frames, connection points, outlines under their budgets), `InhibitSnap`, the Snap and Glue switches, and
//! the mapping of a hit to [`Target`], [`Anchor`], [`Glue`] and [`Hold`]. The old function is kept test-only as the oracle (`oracle.rs`) that `equal.rs`
//! holds this one equal to.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{BezPath, Point, Rect as KRect, Vec2};

use super::Nudge;
use super::extend;
use super::geometry::{self, outline};
use super::index::{Item, MAX_VISITS};
use super::label;
use super::offers;
use super::{
    Anchor, Axis, DEFAULT_ZOOM, Edges, Extras, Glue, Hit, Hold, MAX_CANDIDATES, MAX_CONNECTION_ROWS, MAX_CONNECTION_ROWS_PER_QUERY,
    MAX_LIBRARY_QUERIES, MAX_OUTLINE_SHAPES, MAX_OWN_POINTS, MAX_PATH_PAIRS, MAX_TARGET_PIECES, MAX_TARGET_POINTS, OwnFrame, P, Query, Rect,
    SPACING_REACH, SnapMark, SnapPage, SnapSettings, Snapped, Strength, Subject, Target, Turn, Use,
};
use crate::draw::Reader;

mod guide_point;
mod room;

/// The rules of the design's table that the engine decides besides its pulls, as data: [`Policy::TODAY`] is the snapping as it was before the library (what the
/// harness holds the adapter equal to), and [`Policy::ADOPTED`] is what the engine does now, each field moved by one row of the design's table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Policy {
    /// The row of equal gaps: today's rule is the strip as wide across as the subject, the neighbour on each side, then the next box wholly beyond it.
    /// A shape that draws no line (`LinePattern` 0) offers no alignment lines (row 15).
    pub no_line_is_no_target: bool,
    /// Which marks are given: only what was snapped to (today), or every target the landed box lies on (row 8).
    pub marks: cs::MarkRule,
    /// How far a line mark runs: across every shape on it (today), or from the box to the nearest (row 8).
    pub line_span: cs::LineSpan,
    /// A resize stops at the width or height of another shape (row 6), looking at the shapes in the view when the call has one.
    pub size_match: bool,
    /// A turned shape lines up by the box round its paths, not round its corners (row 14).
    pub path_boxes: bool,
    /// Places (connection points, vertices, outlines, crossings) pull a move held to a page axis where they lie on the line it travels along (row 1).
    pub locked_places: cs::TravelPlaces,
    /// Places stop an arrow key where they lie on the line it travels along (row 4).
    /// snaps along its own axes (row 3): the objects offer their own lines, the library's own directions are on, and a call that is told its subject's frame
    /// ([`Extras::frame`]) is asked by it.
    #[cfg(test)]
    pub(super) const TODAY: Policy = Policy {
    /// Each row of the design's table that is built moves one field. Row 13 (spec): a side lines up with the same side of another shape. Row 12: a box lines up with shapes anywhere on the page. Row 9: a box may repeat any gap of its row. Row 15: a shape with no line is no alignment target.
    pub(super) const ADOPTED: Policy = Policy {
        // Row 9: a row is the shapes whose boxes share a band across the axis, and the subject may repeat any gap of it. The spec names the band and
        // documents no staircase chain, so the library's `Linked` mode is not used; `Beyond` was today's rule only.
        // Row 15: a shape with no line is no alignment target; it stays in equal-gap rows.
        no_line_is_no_target: true,
        // Row 8: every line the landed box lies on is marked, each from the nearest shape on one side of the box to the nearest on the other.
        // Row 6: a resize stops at the width or height of a shape in the view.
        size_match: true,
        // Row 14: a turned shape lines up by the box round its paths.
        // Row 3: a turned shape lines up by its own sides and snaps to slanted guides parallel to them.
// Extended (the design's table): the order kinds of target win in, strongest first. An extension point ranks as a vertex and an extension line as an alignment
// `offers.rs` weighs them.
const PRIORITY_CONNECTION_POINT: u8 = 0;
const PRIORITY_VERTEX: u8 = 1;
const PRIORITY_HANDLE: u8 = 2;
const PRIORITY_INTERSECTION: u8 = 3;
const PRIORITY_GUIDE: u8 = 4;
const PRIORITY_OUTLINE: u8 = 5;
const PRIORITY_ALIGNMENT: u8 = 6;
const PRIORITY_GRID: u8 = 7;
const PRIORITY_RULER: u8 = 8;

pub(super) struct TargetsCache {
    held: Mutex<Option<Cached>>,
    /// How many sets were built for this page: a drag's moves are one.
    builds: std::sync::atomic::AtomicUsize,
}
    #[cfg(test)]
    pub(super) fn report(&self) -> Option<cs::BuildReport> {

    pub(super) fn builds(&self) -> usize {
    pub(super) fn held_bytes(&self) -> usize {
        let Ok(held) = self.held.lock() else { return 0 };
        held.as_ref().map_or(0, |c| price(c.built.targets.report()))
    }
}

/// What a built set of targets takes in memory for each thing it holds, in bytes: **measured** (of the re-review, which found the first prices 2.4 times too
pub(super) const BYTES_PER_POINT: usize = 160;
pub(super) const BYTES_PER_LINE: usize = 240;
pub(super) const BYTES_PER_PATH: usize = 96;
pub(super) const BYTES_PER_PATH_ELEMENT: usize = 48;

/// What a target set that holds what `report` says takes in memory, in bytes (the prices above).
pub(super) fn price(report: &cs::BuildReport) -> usize {
struct Cached {
    /// The `ID`s of the shapes that move, sorted.
    moving: Vec<u32>,
    objects: bool,
    /// Whether the guides that lie along no axis are in the set: a subject with sides of its own turned off the page's axes is told them, and a point is not.
    slanted: bool,
    /// The policy the set was built by: a shape that draws no line has no lines (`no_line_is_no_target`), and a turned shape is bounded by its paths (`path_boxes`).
    policy: Policy,
    built: Built,
}

/// A target set, and how many of its objects are bounded by their corners where their paths were meant, for what the paths cost: turned targets, not moving, that the
/// page's budget could not pay for. A result that lines something up by them is `truncated`.
#[derive(Clone)]
struct Built {
    targets: Arc<cs::Targets>,
    by_corners_for_cost: usize,
    /// The shapes whose layers allow no glue: a connector's end is pulled to none of their connection points or outlines and glued to none of them.
    no_glue: Arc<std::collections::HashSet<u32>>,
}

/// What one call of [`snap`] spent over all the library queries it made (a box asked on each axis alone, outlines asked apart, a resize asked side by side):
/// the budgets of the engine are the call's, so a query that asks the library more than once is charged as one.
struct Spent {
    /// The rows of `Connection` sections the call may still merge.
    rows_left: usize,
    /// The shapes whose outlines were read.
    outlined: usize,
    /// What building the outlines cost.
    geometry: geometry::Budget,
    /// The outlines already built in this call, by the shape's `ID`: a later query of the call that asks for the same shape (the outlines are asked apart when the moving
    /// shapes have places of their own, after the vertices and crossings were asked for) is given the paths of the first and is charged nothing, so the budgets above are
    /// for the call's distinct shapes, as they were for the one query the old function made.
    outlines_read: HashMap<u32, Vec<BezPath>>,
    /// Whether the detail source left something out for its cost.
    cut: bool,
    /// The library queries made.
    queries: u32,
    examined: u64,
    visited: u64,
    candidates: u64,
    points: u64,
    pieces: u64,
    flattened: u64,
    pairs: u64,
    /// The containers a question for a room looked at.
    rooms_looked: usize,
    /// The pairs of a line guide and a connection point of the moving shapes weighed for a pull (`guide_point.rs`).
    guide_pairs: usize,
}

/// What a query does about the outlines of other shapes (`Kind::Nearest`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum OutlineMode {
    Normal,
    /// The outlines are not pulled to.
    Without,
    /// Only the outlines are pulled to, and only by the nine places of the box: the library offers each point of an outline to every place of the subject, the
    /// moving shapes' own connection points among them, and the engine always paired a point with the place it was found for and left the own places out.
    Alone,
}

/// As a number: the lower wins, whatever the strengths are (a strength is how far a kind reaches, never where it stands).
pub(super) fn rank_of(target: Target) -> u8 {
#[cfg(test)]
thread_local! {
    /// What the library gave for the last query of this thread, for the harness to print when the answers differ.
    pub(super) static LAST: std::cell::RefCell<Option<cs::Snapped>> = const { std::cell::RefCell::new(None) };
}

impl Spent {
    fn new() -> Spent {
        Spent {
            rows_left: MAX_CONNECTION_ROWS_PER_QUERY,
            outlined: 0,
            geometry: geometry::Budget::new(),
            outlines_read: HashMap::new(),
            cut: false,
            queries: 0,
            examined: 0,
            visited: 0,
            candidates: 0,
            points: 0,
            pieces: 0,
            flattened: 0,
            pairs: 0,
            rooms_looked: 0,
            guide_pairs: 0,
        }
    }

    /// The library's budget for the next query: the engine's caps less what the call has spent.
    fn budget(&self) -> cs::Budget {
        let left = |cap: usize, spent: u64| u32::try_from((cap as u64).saturating_sub(spent)).unwrap_or(u32::MAX);
        cs::Budget {
            window_visits: MAX_VISITS as u32,
            candidates: MAX_CANDIDATES as u32,
            own: MAX_OWN_POINTS as u32,
            points: left(MAX_TARGET_POINTS, self.points),
            outlines: MAX_CANDIDATES as u32,
            pieces: left(MAX_TARGET_PIECES, self.pieces),
            pairs: left(MAX_PATH_PAIRS, self.pairs),
            row: MAX_CANDIDATES as u32,
            ..cs::Budget::default()
        }
    }

    fn add(&mut self, work: &cs::Work) {
        self.queries = self.queries.saturating_add(1);
        self.examined = self.examined.saturating_add(work.examined);
        self.visited = self.visited.saturating_add(work.visited);
        self.candidates = self.candidates.saturating_add(work.candidates);
        self.points = self.points.saturating_add(work.points);
        self.pieces = self.pieces.saturating_add(work.pieces);
        self.flattened = self.flattened.saturating_add(work.flattened);
        self.pairs = self.pairs.saturating_add(work.pairs);
    }

    /// The counters of the call, told in the engine's words.
    fn tell(&self, out: &mut Snapped) {
        out.examined = to_usize(self.examined);
        out.visited = to_usize(self.visited);
        out.candidates = to_usize(self.candidates);
        out.points = to_usize(self.points);
        out.pieces = to_usize(self.pieces);
        out.flattened = to_usize(self.flattened);
        out.rooms_looked = self.rooms_looked;
        out.guide_pairs = self.guide_pairs;
        out.queries = to_usize(u64::from(self.queries));
        out.outline = self.geometry.spent();
        out.truncated |= self.cut;
    }
}

/// One call of [`snap`]: what it is asked by, and what it has spent.
struct Call<'a> {
    policy: Policy,
    doc: &'a Document,
    page: &'a SnapPage,
    settings: &'a SnapSettings,
    extras: Extras,
    spent: Spent,
    /// The room of the container the subject would join, once asked for (`room.rs`): the outer `None` is not asked yet.
    room: Option<Option<Arc<room::RoomCall>>>,
fn id_of(id: u32) -> cs::Id {
    cs::Id(u64::from(id))
}

fn axis_of(axis: Axis) -> cs::Axis {
    match axis {
        Axis::X => cs::Axis::X,
        Axis::Y => cs::Axis::Y,
    }
}

/// The frame of a shape from its corners on the page (in the order of its own frame), if they make a rectangle with a size: its size is the shape's
/// width and height as drawn, its angle that of its own x edge.
pub(super) fn frame_of(corners: &[P; 4]) -> Option<cs::TurnedBox> {
    let p = |i: usize| corners.get(i).map(|c| Point::new(c.0, c.1));
    let (c0, c1, c2, c3) = (p(0)?, p(1)?, p(2)?, p(3)?);
    let (u, v) = (c1 - c0, c3 - c0);
    let (w, h) = (u.hypot(), v.hypot());
    let skew = (c2 - c1 - v).hypot().max((c3 + u - c2).hypot());
    // A billionth of the sides and the rounding of the corners (at 1e8 inches a corner is known to 1.5e-8, and the sides of a turned shape were no longer square).
    let noise = super::index::corner_noise(corners);
    let tol = 1.0e-9 * (w + h).max(1.0) + 4.0 * noise;
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) || noise >= w.min(h) || u.dot(v).abs() > tol * w.max(h) || skew > tol {
        return None;
    }
    Some(cs::TurnedBox { centre: c0.midpoint(c2), size: kurbo::Size::new(w, h), angle: u.y.atan2(u.x) })
}

/// [`frame_of`] with the direction of the shape's own x axis taken from its cells (`cells`, in radians) when the corners agree with it within the rounding of their numbers: the
/// corners' `atan2` is known to the rounding of the corners over the shape's size, which is a few steps of the pin's distance from the origin, and a line along a side that is
/// off by that angle is off by it times the distance (a slanted guide, whose angle is exact, then does not meet the shape's side where it is drawn).
pub(super) fn frame_from(corners: &[P; 4], cells: f64) -> Option<cs::TurnedBox> {
    let mut f = frame_of(corners)?;
    let d = (f.angle - cells).rem_euclid(std::f64::consts::TAU);
    let d = d.min(std::f64::consts::TAU - d);
    if cells.is_finite() && d <= 1.0e-6 + 8.0 * super::index::corner_noise(corners) / f.size.width.min(f.size.height) {
        f.angle = cells;
    }
    Some(f)
}

/// The own frame of a shape from its corners on the page (and the direction of its own x axis by its cells, `cells`), when it is turned by other than whole quarter turns and the
/// corners make a rectangle with a size.
pub(super) fn own_frame(corners: &[P; 4], cells: f64) -> Option<OwnFrame> {
    if !super::index::is_turned(corners) {
        return None;
    }
    let f = frame_from(corners, cells)?;
    Some(OwnFrame { centre: (f.centre.x, f.centre.y), width: f.size.width, height: f.size.height, angle: f.angle })
}

fn targets_for(doc: &Document, page: &SnapPage, moving: &[u32], objects: bool, slanted: bool, policy: Policy) -> Built {
    super::reads::count(|c| c.target_builds += 1);
struct DocDetail<'a> {
    doc: &'a Document,
    page: &'a SnapPage,
    reader: Reader<'a>,
    points: bool,
    outlines: bool,
    spent: &'a mut Spent,
    /// For a connector's end: the shapes whose layers allow no glue, whose points and outlines are not read.
    no_glue: Option<&'a std::collections::HashSet<u32>>,
impl Kinds {
    fn any(&self) -> bool {
    fn outlines(&self) -> bool {
        self.vertices || self.outline || self.crossings
    }
}

fn lattice(x: Option<super::Marks>, y: Option<super::Marks>, kind: cs::Kind) -> Option<cs::Lattice> {
    if x.is_none() && y.is_none() {
        return None;
    }
    let line = |m: &Option<super::Marks>| m.map_or((0.0, 0.0), |m| (m.origin, m.pitch));
/// The kinds of target a query uses, each with its pull and rank.
struct Rules {
    strength: Strength,
    kinds: Kinds,
    lines_up: bool,
    spacing: bool,
    size: bool,
    /// A turn matches another shape's angle, and falls to a step.
    angle: bool,
    step: bool,
    guides: bool,
    /// The page has guide points that this query may be pulled to.
    guide_points: bool,
    margins: bool,
    grid: bool,
    ruler: bool,
}

impl Rules {
    fn table(&self) -> cs::KindTable {
/// The library's settings for a query: the engine's policy (as priorities and the ranked choice, places before lines, the spacing reach, and what the policy
/// says of places on a line of travel) and the rules of the query (`rules`). `align_reach` is how far across another shape may be and still be lined up with: `None`
/// anywhere on the page.
fn settings_of(policy: Policy, rules: &Rules, align_reach: Option<cs::Reach>) -> cs::Settings {
    cs::Settings {
        kinds: rules.table(),
        choose: cs::Choose::Ranked,
        places: cs::Places::First,
        matching: policy.matching,
        frames: cs::Frames { page: true, own: policy.turned_sides },
        align_reach,
        spacing_reach: cs::SpacingReach { times: 4.0, at_least: SPACING_REACH },
        spacing_row: policy.spacing_row,
        spacing_gaps: policy.spacing_gaps,
        size_axes: cs::SizeAxes::SameAxis,
        angle_period: std::f64::consts::TAU,
        marks: policy.marks,
        coincide: cs::Coincide::default(),
        line_span: policy.line_span,
        locked_places: policy.locked_places,
        nudge_places: policy.nudge_places,
    }
}

}

/// Snaps the subject of `query` on `page` of `doc`, by `settings` (its options and its [`Strength`]).
pub(super) fn snap(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    snap_ext(doc, page, settings, query, Extras::default())
}

/// [`snap`] with the `Extras` of a command.
pub(super) fn snap_ext(doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>, extras: Extras) -> Snapped {
    snap_in(Policy::ADOPTED, extras, doc, page, settings, query)
}

/// [`snap`] by a policy, for the harness.
#[cfg(test)]
pub(super) fn snap_with(policy: Policy, doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
fn snap_in(policy: Policy, extras: Extras, doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    let mut call = Call { policy, doc, page, settings, extras, spent: Spent::new(), room: None };
    let mut out = call.solve(query);
    if let Subject::Point(p) = query.subject {
        call.offer(query, p, &mut out);
    }
    call.spent.tell(&mut out);
    out
}

    fn offer(&mut self, query: &Query<'_>, p: P, out: &mut Snapped) {
        let zoom = if super::takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
    fn crossings(&mut self, asked: &offers::Asked<'_>) -> Vec<(Point, u32)> {
    fn subject_frame(&self) -> Option<OwnFrame> {
        let (doc, page, settings, policy) = (self.doc, self.page, self.settings, self.policy);
        let strength = settings.strength;
        let zoom = if super::takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
        // The shapes of the page are targets of the Snap switch (and are all off under `InhibitSnap`), and, for the end of a connector, of the Glue switch.
        // A shape being placed is pulled by the options of SnapSettings (snap to handles, vertices, connection points and outlines), and a connector's end by
        // those of GlueSettings: the shape's box and its connection points are what is pulled (ours).
            strength,
        // The subject's own frame: told by the caller (the move's or the resize's), and used only where the policy has own sides and the subject has sides (not a point).
        let frame = self.subject_frame().filter(|_| !matches!(query.subject, Subject::Point(_)));
        let built = targets_for(doc, page, query.moving, objects, frame.is_some(), policy);
        let targets = built.targets;
            rules
            rules.ruler.then(|| lattice(page.grid.ruler(Axis::X, k, zoom), page.grid.ruler(Axis::Y, k, zoom), cs::Kind::Ruler)).flatten(),
        // The shapes that line up with a subject are those within the reach of its box and of the places of the shapes that move with it: the reach grows by
        // how far those places lie outside the box.
        let overhang =
            own.iter().map(|p| (region.x0 - p.x).max(p.x - region.x1).max(region.y0 - p.y).max(p.y - region.y1).max(0.0)).fold(0.0, f64::max);
        let align_reach = if policy.align_anywhere { None } else { Some(cs::Reach::Document(super::alignment_reach(&strength, zoom, overhang))) };
        let settings_cs = settings_of(policy, &rules, align_reach);
                    frame: frame.map_or_else(|| to_frame(&r), to_turned),
                    bounds: frame.map(|_| KRect::new(r.x0, r.y0, r.x1, r.y1)),
                frame: frame.map_or_else(|| to_frame(&r), to_turned),
                bounds: frame.map(|_| KRect::new(r.x0, r.y0, r.x1, r.y1)),
                u: cs::Anchors::ALL,
                v: cs::Anchors::ALL,
                own: &own,
            },
            Subject::Edges(r, e) => cs::Subject::Edges {
                frame: frame.map_or_else(|| to_frame(&r), to_turned),
        // The shapes the person sees, for a size match: one counted scan of the objects' bounds against the view (once for this query).
        let view_index =
            self.extras.view.filter(|v| rules.size && v.iter().all(|c| c.is_finite())).map(|v| targets.in_view(KRect::new(v[0], v[1], v[2], v[3])));
        let q = cs::Query {
            subject,
            zoom,
            settings: &settings_cs,
            lattices: &lattices,
            view: view_index.as_ref(),
            budget: self.spent.budget(),
        };
        let no_glue = gluing.then_some(&*built.no_glue);
        let mut detail = DocDetail {
            doc,
            page,
            reader: Reader::new(doc),
            points: kinds.connection_points,
            outlines: kinds.outlines(),
            spent: &mut self.spent,
            no_glue,
        };
        let res = cs::snap(&targets, &q, &mut detail);
        #[cfg(test)]
        LAST.with(|l| *l.borrow_mut() = Some(res.clone()));
        self.spent.add(&res.work);
        // Cut: the page holds more shapes than the index reads, or a query met a cap, or a turned target is lined up by its corners because its paths cost more than the page's
        // budget.
        out.truncated = (objects && (page.shapes(doc).truncated || built.by_corners_for_cost > 0)) || res.work.truncated || self.spent.cut;
        self.map_result(&query, &res, gluing, &mut out);
        // An end is glued to no shape whose layers allow no glue, whatever pulled it there (a handle or a vertex of the box): it stays free.
        if out.glue.is_some_and(|glue| built.no_glue.contains(&glue.shape())) {
            out.glue = None;
        }
        // A key press with no place ahead moves by the tick it was told (the library's fallback), which is no hit: the result is the whole press, whatever the caller (the
        // command, a window's preview) does with it.
        // A connection point of the moving shapes is pulled to a line guide as an edge or a middle is.
        if self.policy.points_to_guides {
            out = self.with_guide_points(&query, opts, &own, out);
        }
        // The lines of the room of the container the shape would join, where the dynamic grid is on (to 3).
        if let Some(room) = self.policy.room_lines.then(|| self.room_for(&query)).flatten() {
            out = self.with_room(&query, &q, opts, &room, out);
        }
        out
    fn solve(&mut self, query: &Query<'_>) -> Snapped {
    fn queries_left(&self) -> bool {
struct Opts {
    constraint: cs::Constraint,
    outline: OutlineMode,
    nudge: Option<Nudge>,
}

impl Opts {
    fn new() -> Opts {
fn with_marks_of(first: Vec<SnapMark>, from: &[SnapMark], axis: Axis) -> Vec<SnapMark> {
fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// The engine's target kind of a library kind.
fn target_of(kind: cs::Kind) -> Option<Target> {
    Some(match kind {
        cs::Kind::Guide => Target::Guide,
        cs::Kind::Edge | cs::Kind::Centre => Target::Alignment,
        cs::Kind::Layout => Target::PageMargin,
        cs::Kind::Grid => Target::Grid,
        cs::Kind::Ruler => Target::Ruler,
        cs::Kind::Spacing => Target::Spacing,
        cs::Kind::Size => Target::Size,
        cs::Kind::Angle => Target::Angle,
        cs::Kind::AngleStep => Target::AngleStep,
        cs::Kind::Point(_) => Target::ConnectionPoint,
        cs::Kind::Corner | cs::Kind::SideMiddle => Target::Handle,
        cs::Kind::Vertex => Target::Vertex,
        cs::Kind::Nearest => Target::Outline,
        cs::Kind::Intersection => Target::Intersection,
        _ => return None,
    })
}

/// The page axis nearer to a direction (the normal of a family of lines): the axis of a line along an axis, and for any other direction the one it is closer to.
fn axis_back(d: cs::Direction) -> Axis {
    let a = d.angle();
    if a < std::f64::consts::FRAC_PI_4 || a >= 3.0 * std::f64::consts::FRAC_PI_4 { Axis::X } else { Axis::Y }
}

/// The page axis a direction is, within the library's tolerance for two directions to be one; `None` for any other (a turned shape's own side, a slanted guide).
fn page_axis(d: cs::Direction) -> Option<Axis> {
    let (a, tol) = (d.angle(), cs::Coincide::default().angle);
    if a <= tol || std::f64::consts::PI - a <= tol {
        Some(Axis::X)
    } else if (a - std::f64::consts::FRAC_PI_2).abs() <= tol {
        Some(Axis::Y)
    } else {
        None
    }
}

/// The angle of the normal of a direction that is not a page axis (the `turn` of a hit or a mark).
fn normal_of(d: cs::Direction) -> Option<f64> {
    page_axis(d).is_none().then(|| d.angle())
}

impl Call<'_> {
    fn map_result(&self, query: &Query<'_>, res: &cs::Snapped, gluing: bool, out: &mut Snapped) {
        let (doc, page, settings, policy) = (self.doc, self.page, self.settings, self.policy);
        // A resize of a shape with a frame of its own is told in its own axes.
        if matches!(query.subject, Subject::Edges(..)) && self.subject_frame().is_some() {
            return self.map_turned_edges(query, res, out);
        }
        let region = subject_rect(&query.subject);
        // How far the subject moved on an axis; for a resize the movement of each side, from the box it comes to.
        let after = res.frame.map(|f| f.bounds());
        let moved = |axis: Axis, anchor: Anchor| -> f64 {
            match (&query.subject, after) {
        };
        let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
            if let Some(direction) = h.direction {
                    continue;
                };
                let d = finite(moved(axis, anchor));
                match axis {
                    Axis::X => dx = d,
                    Axis::Y => dy = d,
                }
                out.hits.push(hit);
            } else {
                // A place: it pulled both axes at once.
                let Some(at) = res.marks.iter().find_map(|m| match m {
                }) else {
                    continue;
                };
                dx = finite(res.delta.x);
                dy = finite(res.delta.y);
            }
        }
        // A size match: for each width or height the box was pulled to, the side that moved is the one the resize moves on that axis (one, on each axis, in a query).
        if let Subject::Edges(r, e) = query.subject {
                    _ => finite(moved(axis, anchor)),
                    Axis::X => dx = d,
                    Axis::Y => dy = d,
                }
            }
        }
        // A turned subject is moved by the library's correction, which a line along one of its own sides makes along that line's normal: both numbers are the move.
        if self.subject_frame().is_some() {
            (dx, dy) = (finite(res.delta.x), finite(res.delta.y));
        }
        out.holds = holds_of(&out.hits, (out.dx, out.dy), settings, page, query);
        out.marks = marks_of(res, page);
/// The library's marks in the engine's words. A mark of a kind the engine has no word for is left out; one along a direction that is not a page axis is told with its `normal`.
fn marks_of(res: &cs::Snapped, page: &SnapPage) -> Vec<SnapMark> {
    let unit = page.grid.ruler_unit;
    let p = |p: Point| (p.x, p.y);
    let shape = |id: Option<cs::Id>| id.and_then(|i| u32::try_from(i.0).ok());
    res.marks
        .iter()
        .filter_map(|m| match m {
            cs::Mark::Line { direction, offset, segment, kinds, first, count, hit } => {
                let mut targets: Vec<Target> = Vec::new();
                for t in kinds.iter().filter_map(|k| target_of(*k)) {
                    if !targets.contains(&t) {
                        targets.push(t);
                    }
                }
                Some(SnapMark::Line {
                    axis: axis_back(*direction),
                    normal: normal_of(*direction),
                    at: *offset,
                    from: p(segment.p0),
                    to: p(segment.p1),
                    targets,
                    shape: shape(*first),
                    count: *count,
                    hit: *hit,
                })
            }
            cs::Mark::Gap { direction, segment, value, chain, subject, hit } => Some(SnapMark::Gap {
                axis: axis_back(*direction),
                normal: normal_of(*direction),
                from: p(segment.p0),
                to: p(segment.p1),
                value: *value,
                label: label::length(*value, page.k, unit),
                chain: *chain,
                own: *subject,
                hit: *hit,
            }),
            cs::Mark::Size { value, side, matched, count, hit } => Some(SnapMark::Size {
                value: *value,
                label: label::length(*value, page.k, unit),
                side: (p(side.p0), p(side.p1)),
                matched: matched.and_then(|(id, l)| Some((u32::try_from(id.0).ok()?, (p(l.p0), p(l.p1))))),
                count: *count,
                hit: *hit,
            }),
            cs::Mark::Angle { pivot, angle, matched, step, hit } => Some(SnapMark::Angle {
                pivot: p(*pivot),
                degrees: angle.to_degrees(),
                label: label::angle(angle.to_degrees()),
                matched: shape(*matched),
                step: step.map(f64::to_degrees),
                hit: *hit,
            }),
            cs::Mark::Place { at, kind, id, number, hit } => {
                let target = target_of(*kind)?;
                Some(SnapMark::Place {
                    at: p(*at),
                    target,
                    shape: shape(*id),
                    point: number.filter(|_| target == Target::ConnectionPoint),
                    hit: *hit,
                })
            }
        })
        .collect()
}

fn holds_of(hits: &[Hit], moved: (f64, f64), settings: &SnapSettings, page: &SnapPage, query: &Query<'_>) -> Vec<Hold> {
/// A turn by the rotation handle (`snap_turn`): one library query on the page's angles and the step, charged like any call.
pub(super) fn snap_turn(doc: &Document, page: &SnapPage, settings: &SnapSettings, moving: &[u32], turn: Turn) -> Snapped {
    let mut out = Snapped::default();
    let finite = [turn.pivot.0, turn.pivot.1, turn.angle, turn.radius].iter().all(|v| v.is_finite());
    if !finite {
        return out;
    }
    let zoom = if super::takes_zoom(turn.zoom) { turn.zoom } else { DEFAULT_ZOOM };
    let policy = Policy::ADOPTED;
    // The step is the handle's, and needs no switch; matching another shape's angle is a snap, and needs the Snap switch (and a page that does not inhibit it).
    let matching = settings.snap && !page.inhibit;
    let step = super::rotation_step(turn.radius.max(0.0) * zoom).to_radians();
    let rules = Rules {
        strength: settings.strength,
        kinds: Kinds::default(),
        lines_up: false,
        spacing: false,
        size: false,
        angle: matching,
        step: true,
        guides: false,
        guide_points: false,
        margins: false,
        grid: false,
        ruler: false,
    };
    let call = Call { policy, doc, page, settings, extras: Extras::default(), spent: Spent::new(), room: None };
    let targets = targets_for(doc, page, moving, matching, false, policy).targets;
    let settings_cs = settings_of(policy, &rules, None);
    let q = cs::Query {
        subject: cs::Subject::Rotate {
            pivot: Point::new(turn.pivot.0, turn.pivot.1),
            angle: turn.angle,
            radius: turn.radius.max(0.0),
            step: Some((step, 0.0)),
        },
        zoom,
        settings: &settings_cs,
        constraint: cs::Constraint::None,
        rounding: cs::Rounding::None,
        lattices: &[],
        view: None,
        budget: call.spent.budget(),
    };
    let res = cs::snap(&targets, &q, &mut cs::NoDetail);
    out.truncated = res.work.truncated || (matching && page.shapes(doc).truncated);
    out.turned = res.angle.filter(|a| a.is_finite());
    for h in &res.hits {
        let Some(target) = target_of(h.kind) else { continue };
        let degrees = out.turned.map_or(0.0, f64::to_degrees);
        out.hits.push(Hit {
            target,
            axis: None,
            normal: None,
            line: degrees,
            at: None,
            anchor: Anchor::Point,
            shape: h.id.and_then(|i| u32::try_from(i.0).ok()),
            point: None,
            span: None,
            gap: None,
            extension: None,
        });
    }
    out.marks = marks_of(&res, page);
    let mut spent = call.spent;
    spent.add(&res.work);
    spent.tell(&mut out);
    out
}

#[cfg(test)]
mod frame_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert!(
            (f.angle.abs() - std::f64::consts::PI).abs() < 1e-12 && (f.size.width - 2.0).abs() < 1e-12 && (f.centre.x - 5.0).abs() < 1e-12,
            "{f:?}"
        );
}

#[cfg(test)]
mod spent_tests {
    use super::*;

    #[test]
}

#[cfg(test)]
mod marks_tests {
}

#[cfg(test)]
mod direction_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    use super::*;

    fn d(angle: f64) -> cs::Direction {
}

#[cfg(test)]
mod policy_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        let query = Query {
            subject: Subject::Box(Rect { x0: 2.0, y0: 4.0, x1: 3.0, y1: 5.0 }),
            using: Use::Place,
            moving: &[1],
            zoom: 96.0,
            own_points: &[],
        };
        // The box (2, 4) to (3, 5); shape 2 (0, 5.5) to (2, 6.5) has its right edge on the box's left edge and its middle behind it; shape 3 (4.5, 5.5) to (6.5, 6.5)
        // is 1.5 inches ahead of the box's right side. For each side the nearest line of its kind is behind or at the side (shape 2's edges at 2 and 0, its middle at 1), and the policy of
        // before the library, which looks at the shapes within 2 inches of the box, read that nearest line, dropped it for not being ahead and never looked at shape 3: the key went on to
        // the page's right margin, 16.75 inches on, a stop that is not limited by the reach (with nothing ahead at all it would have moved the tick). The library now asks for the nearest
        // line strictly past the side, so the press stops at shape 3's left edge, 1.5 inches on (the box's right side onto it: any side meets any line under that policy). The adopted
        // policy, which sees the whole page and has no reach, always found shape 3, and lines a side up with the same side of it: the left side, 2.5 inches on.
        // Past the reach (shape 3 at 7.5, 4.5 inches ahead of the side and beyond the 2 inches round the box), the old policy does not see it and the press goes to the margin; the
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of a box held to a guide point: [`point_holds`].
    //!
    //! * `a_box_on_a_guide_point_is_held_by_the_guide_on_both_axes_or_not_at_all`: for any finite box, point and shift, two holds or none; both name the guide, the
    //!   first is along x and the second along y, each at the point's coordinate;
    //! * `the_x_hold_names_the_part_on_the_point_on_a_grid` and `the_y_hold_names_the_part_on_the_point_on_a_grid`: along one axis, the other put on the point, a
    //!   hold names the part of the box that the shift puts within [`ON_POINT`] of the point, the middle before the low edge and the low edge before the high one, for
    //!   the box edges, shifts and points of a grid;
    //! * `only_a_box_is_held_to_a_guide_point`: a point, or a box whose edges are dragged, is held by nothing.
    //!
    //! **Not proved here:** the part a hold names for any finite box, point and shift. With every number free, the law ran past 600 seconds (the checker matches
    //! the sums of the law against those of the function as circuits), on both axes and on one; the grid takes its place.
}

#[cfg(test)]
mod tests;

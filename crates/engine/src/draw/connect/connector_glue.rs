//! A connector's end glued to another connector or a line (ours).
//!
//! * **The form and the place.** An end `{id, x, y}` is glued to the one-dimensional shape `id` (T) at the point of its drawn path nearest (`x`, `y`) on the page. A
//!   connector or a line of ours is read as the route the router wrote (a hop is no part of it); any other path is read as it is drawn, a curve flattened, so the nearest point of a
//!   curved connector is on the curve. A place at a connection point T already has (within 1E-6 inch) is glued to that point and adds none. A shape that is not
//!   one-dimensional is refused in words: a place is glued to on a connector or a line only.
//! * **The row.** Else a `Connection` row is appended to T's own section (never a master's): `X` and `Y` plain values in T's frame, `DirX`, `DirY`, `Type` and `AutoGen` 0, as
//!   the files' rows are. T's `ObjType` is not written (is for two-dimensional shapes). The end is then glued to the row by point glue, as to any connection point.
//! * **The refusals,** in words and with nothing changed: T is the connector itself; T's own ends are glued, directly or through connectors, to the connector (a loop); T
//!   holds [`MAX_ROWS`] connection points already; T's layers allow no glue; as for any end.
//! * **Following.** When an edit changes T's route or frame (T moved, routed again, stretched, turned, flipped or reversed) each row of T that holds plain values
//!   and that an end is glued to is placed again, in the same edit and before the connectors glued to T are routed: at the same share of T's path length that it had on T's path as the
//!   edit found it (1 minus that share when the edit swapped T's ends, so the glued end stays where it is on the page), with the new values written in T's new frame. A row that holds a
//!   formula (a draw.io file's, a master's points) is left as it is. The connectors glued to T are routed after T, in rounds, as a draw.io page's chains are placed
//!   Each round routes the connectors whose targets are done, and a loop a file holds is routed together.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, CellEdit, CellName, Document, FormulaSlot, Owner, Row, RowKey, Rows, Section, ShapeRef, SheetRef, Value};
use kurbo::PathEl;

use super::connectors::TO_PART_BASE;
use super::read::Reader;
use super::reroute::{MAX_CROSSING_ROWS, ToRoute};
use super::route::P;
use super::scan::Located;
use super::{Problem, require_shape, shape_mut, write_cells};
use crate::snap::geometry::{self, Budget, Purpose};
use crate::stencil::number_text;

/// The most rows a connector's or a line's `Connection` section holds, added ones and its master's together: the draw.io reader's own limit.
pub(crate) const MAX_ROWS: usize = 4_096;

/// The most rounds of followers one edit makes: a chain longer than this is routed in its last round together.
pub(super) const MAX_ROUNDS: usize = 64;


/// How far a place may be from a connection point and be at it, in inches.
const SAME_POINT: f64 = 1.0e-6;

/// How far a row may be from where it should be and be left where it is, in inches.
const SAME_PLACE: f64 = 1.0e-9;

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

fn dot(a: P, b: P) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn distance(a: P, b: P) -> f64 {
    let d = sub(a, b);
    d.0.hypot(d.1)
}
    pieces: Vec<Vec<P>>,
            && let Ok(Some(points)) = super::hand::base_route_within(reader, &sheet, &reader.pose(&sheet), MAX_CROSSING_ROWS)
// ------------------------------------------------------------------------------------------------------------------------------------------------ following

/// How far an end may be from where it was and be there: a ten-millionth of an inch.
const SAME_END: f64 = 1.0e-7;


/// A place on a one-dimensional shape that an end is glued to: where it is on the page, the connection point it is (if the shape has one there), and else the place in the shape's frame
/// that a row is added at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Spot {
    pub at: P,
    pub index: Option<u32>,
    pub local: P,
}

    pub changed: Cells,
    pub targets: BTreeSet<u32>,
    pub moved: BTreeSet<u32>,
}

/// How the rows of a connector or a line that ends are glued to are placed again after an edit, and the order its followers are routed in.
pub(super) struct Follow {
    /// The ends glued to a point of each shape: target, then the connectors that hold an end on it.
    on: HashMap<u32, Vec<u32>>,
    /// The shapes each connector's ends are glued to by a point.
    from: HashMap<u32, Vec<u32>>,
    /// The one-dimensional shapes the edit changed, whose rows are placed in the first round.
    changed: BTreeSet<u32>,
    /// The connectors routed or placed in the rounds so far, and those that wait for a round.
    pub done: HashSet<u32>,
    /// The connectors that follow a shape the edit changed, through any number of connectors: the ones whose ends may move after they are routed.
    affected: HashSet<u32>,
    /// The ends each of them had when it was routed last: begin x and y, end x and y.
    routed_ends: HashMap<u32, [f64; 4]>,
}

/// The cells an edit wrote.
type Cells = Vec<(SheetRef, CellAddr)>;

/// What placing the rows of a round did: the cells written, the shapes whose rows were looked at (the followers glued to them are routed after), and those whose rows were written.
pub(super) struct Placed {
impl Follow {
    /// The follower pass of an edit that changed the shapes `interest` (the shapes it named and every connector it tries to route), or `None` when no connector is glued to a
    /// point of a one-dimensional shape among them: one pass over the page's `Connect` rows asks, and builds nothing until one is found.
    pub(super) fn new(doc: &Document, page: u32, located: &Located, interest: &BTreeSet<u32>) -> Option<Follow> {
        let p = doc.page(page)?;
        let reader = Reader::new(doc);
        let one_d: BTreeSet<u32> = interest.iter().copied().filter(|id| located.get(id).is_some_and(|at| takes_places(&reader, at))).collect();
        let glued = |c: &diacraft_doc::Connect| {
            c.to_part.is_some_and(|part| part >= TO_PART_BASE) && matches!(c.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))
        };
        if one_d.is_empty() || !p.connects.iter().any(|c| glued(c) && one_d.contains(&c.to_sheet)) {
            return None;
        }
        let mut on: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut from: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in p.connects.iter().filter(|c| glued(c) && c.from_sheet != c.to_sheet) {
            let ons = on.entry(c.to_sheet).or_default();
            if !ons.contains(&c.from_sheet) {
                ons.push(c.from_sheet);
            }
            let froms = from.entry(c.from_sheet).or_default();
            if !froms.contains(&c.to_sheet) {
                froms.push(c.to_sheet);
            }
        }
        // The connectors that hang, on a point of a connector that hangs, on a point of a changed one: a round routes each after what it hangs on, and the end of one can still move once a later
        // round has moved a connector it hangs on through (a frame that moves moves its rows).
        let mut affected: HashSet<u32> = HashSet::new();
        let mut queue: Vec<u32> = one_d.iter().copied().collect();
        while let Some(target) = queue.pop() {
            for follower in on.get(&target).into_iter().flatten() {
                if affected.insert(*follower) {
                    queue.push(*follower);
                }
            }
        }
        Some(Follow { on, from, changed: one_d, done: HashSet::new(), affected, routed_ends: HashMap::new() })
    }

    /// Notes the ends the connectors of `ids` that follow the edit have now: they were just routed.
    pub(super) fn note_routed(&mut self, doc: &Document, page: u32, ids: &[u32]) {
        for id in ids.iter().filter(|id| self.affected.contains(*id)) {
            if let Some(ends) = ends_of(doc, page, *id) {
                self.routed_ends.insert(*id, ends);
            }
        }
    }

    /// The connectors for the round that comes next: the followers of the shapes whose rows were looked at ([`Follow::followers_of`]), and those routed before whose ends are not where they
    /// were when they were routed (a shape they hang on moved after, with no row of it written).
    pub(super) fn next_round(&self, doc: &Document, page: u32, targets: &BTreeSet<u32>, moved: &BTreeSet<u32>) -> BTreeSet<u32> {
        let mut out = self.followers_of(targets, moved);
        out.extend(
            self.routed_ends
                .iter()
                .filter(|(id, was)| ends_of(doc, page, **id).is_some_and(|now| now.iter().zip(was.iter()).any(|(a, b)| (a - b).abs() > SAME_END)))
                .map(|(id, _)| *id),
        );
        out
    }

    /// Whether any connector has an end on a point of shape `id`.
    fn has_followers(&self, id: u32) -> bool {
        self.on.contains_key(&id)
    }

    /// `pending` split into the connectors to route in this round and those that wait: one waits while a shape its ends are glued to is itself waiting (or is to be routed in this round
    /// too). When every one waits (a loop a file holds) all are routed together.
    pub(super) fn split(&self, pending: Vec<ToRoute>) -> (Vec<ToRoute>, Vec<ToRoute>) {
        let ids: HashSet<u32> = pending.iter().map(|next| next.id).collect();
        let waits = |next: &ToRoute| {
            self.from.get(&next.id).is_some_and(|targets| targets.iter().any(|t| *t != next.id && ids.contains(t) && !self.done.contains(t)))
        };
        let (ready, later): (Vec<ToRoute>, Vec<ToRoute>) = pending.into_iter().partition(|next| !waits(next));
        if ready.is_empty() { (later, Vec::new()) } else { (ready, later) }
    }

    /// The connectors whose ends are on a point of a shape of `targets`, for the follower round that comes next: those not routed yet, and **those routed already when the rows of the shape
    /// they are on moved** (`moved`, the shapes whose rows the placing wrote): a connector that an earlier round routed because its other end moved has its end elsewhere now.
    pub(super) fn followers_of(&self, targets: &BTreeSet<u32>, moved: &BTreeSet<u32>) -> BTreeSet<u32> {
        let mut out = BTreeSet::new();
        for t in targets {
            for g in self.on.get(t).into_iter().flatten() {
                if g != t && (!self.done.contains(g) || moved.contains(t)) {
                    out.insert(*g);
                }
            }
        }
        out
    }

    /// Places the rows of the connectors and lines in `routed` (and, in the first round, the shapes the edit changed) again: each row of plain values that an end is
    /// glued to goes to the same share of the new path that it had of the old, in `before`. → the cells written, the shapes whose rows were looked at, which the followers glued to
    /// them are routed after, and those whose rows were written.
    pub(super) fn place(&mut self, doc: &mut Document, before: &Document, page: u32, routed: &[u32], first: bool) -> Result<Placed, Problem> {
        let mut targets: BTreeSet<u32> = routed.iter().copied().filter(|id| self.has_followers(*id)).collect();
        if first {
            targets.extend(self.changed.iter().copied().filter(|id| self.has_followers(*id)));
        }
        self.done.extend(routed.iter().copied());
        let (changed, moved) = place_rows(doc, before, page, &targets)?;
        Ok(Placed { changed, targets, moved })
    }
}

/// Whether the ends of connector `target` are glued, directly or through other connectors, to `connector`: a loop, if `connector` were glued to `target`. One pass over the page's `Connect`
/// rows builds the map; the walk visits each shape once.
fn hangs_on(doc: &Document, page: u32, target: u32, connector: u32) -> bool {
    let Some(p) = doc.page(page) else { return false };
    let mut next: HashMap<u32, Vec<u32>> = HashMap::new();
    for c in p.connects.iter() {
        next.entry(c.from_sheet).or_default().push(c.to_sheet);
    }
    let mut seen: HashSet<u32> = HashSet::new();
    let mut stack = vec![target];
    while let Some(id) = stack.pop() {
        if id == connector {
            return true;
        }
        if seen.insert(id) {
            stack.extend(next.get(&id).into_iter().flatten().copied());
        }
    }
    false
}

/// Whether the shape at `at` is one that an end is glued to at a place of its path: a connector or another one-dimensional shape, or **a line the Line tool drew** (and an arc or a stroke,
/// which are open paths too): a shape with no members whose first path is open (`NoFill`). A box, a group and any shape whose path is closed are refused.
pub(super) fn takes_places(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    reader.is_one_d(&sheet)
        || (reader.doc().shape(at).is_some_and(|shape| shape.children.is_empty())
            && reader.addr_number(&sheet, &CellAddr::in_section("Geometry", Some(0), "NoFill")) != 0.0)
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
}

/// The place of the one-dimensional shape `id` (at `at`) that an end let go near `toward` is glued to: the point of its path nearest `toward` (its middle when there is
/// nothing to face), or the connection point it has there. `connector` is the connector being glued, which T may not be and may not hang on.
pub(super) fn spot(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef, toward: Option<P>, connector: Option<u32>) -> Result<Spot, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    if !takes_places(reader, at) {
        return Err(Problem::bad(format!("shape {id} is not a connector or a line: a place is glued to on a connector or a line only")));
    }
    if let Some(connector) = connector {
        if connector == id {
            return Err(Problem::bad("a connector's end is not glued to its own line"));
        }
        if hangs_on(reader.doc(), page, id, connector) {
            return Err(Problem::bad(format!(
                "shape {id} hangs on connector {connector} (an end of it is glued to it, directly or through other connectors): gluing connector {connector} to it would make a loop"
            )));
        }
    }
    let k = super::units_per_inch(reader.doc(), page);
    let path = DrawnPath::of(reader, at, k)
        .ok_or_else(|| Problem::failed(format!("the path of shape {id} cannot be read, so no place on it is glued to")))?;
    let middle = path.at(path.length() / 2.0);
    let wanted =
        toward.filter(|p| p.0.is_finite() && p.1.is_finite()).or(middle).ok_or_else(|| Problem::failed(format!("shape {id} has no path")))?;
    let (place, _) = path.nearest(wanted).ok_or_else(|| Problem::failed(format!("shape {id} has no path")))?;
    let points = reader.connection_points(at);
    if let Some(held) = points.iter().find(|p| distance((p.x, p.y), place) <= SAME_POINT * k) {
        return Ok(Spot { at: (held.x, held.y), index: Some(held.index), local: (0.0, 0.0) });
    }
    if points.len() >= MAX_ROWS {
        return Err(Problem::bad(format!("shape {id} holds {MAX_ROWS} connection points already: no more is added to it")));
    }
    let local = reader.pose(&sheet).down(reader.point_from_page(at, place));
    if !(local.0.is_finite() && local.1.is_finite()) {
        return Err(Problem::failed(format!("shape {id} has no frame to put a point in")));
    }
    Ok(Spot { at: place, index: None, local })
}

fn length_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn zero_cell() -> Cell {
    Cell::constant(Value::from_text("0"))
}

/// The row an end is glued to, added to shape `id`'s own `Connection` section at `local` (the form: plain values, `DirX`, `DirY`, `Type` and `AutoGen` 0).
fn append_row(doc: &mut Document, page: u32, path: &[u32], ix: u32, local: P) -> Result<(), Problem> {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in [
        ("X", length_cell(local.0)),
        ("Y", length_cell(local.1)),
        ("DirX", zero_cell()),
        ("DirY", zero_cell()),
        ("Type", zero_cell()),
        ("AutoGen", zero_cell()),
    ] {
        row.put_cell(&CellName::new(name), cell).map_err(|e| Problem::failed(format!("the connection point cannot be put on the connector: {e}")))?;
    }
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    let held = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Connection" && s.ix.is_none());
    let mut section = match held.and_then(|i| counted.sheet.sections.get(i)) {
        Some(section) => Section::clone(section),
        None => Section::new("Connection", None),
    };
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().collect();
    rows.push(Arc::new(row));
    section.replace_rows(Rows::from(rows));
    let section = Arc::new(section);
    match held.and_then(|i| counted.sheet.sections.get_mut(i)) {
        Some(slot) => *slot = section,
        None => {
            counted.push_section(section);
        }
    }
    Ok(())
}

/// The connection point of shape `shape` that an end at `at` (on the page) is glued to: the one the shape has there already (within 1E-6 inch), else a row appended at `local`, with
/// the next number. For an end whose row was not there when its spot was worked out (a second end of one connector, let go at the place of the first).
pub(super) fn point_at(doc: &mut Document, page: u32, shape: u32, at: P, local: P) -> Result<u32, Problem> {
    let path = require_shape(doc, page, shape)?;
    let k = super::units_per_inch(doc, page);
    let next = {
        let reader = Reader::new(doc);
        let points = reader.connection_points(&path);
        if let Some(held) = points.iter().find(|p| distance((p.x, p.y), at) <= SAME_POINT * k) {
            return Ok(held.index);
        }
        if points.len() >= MAX_ROWS {
            return Err(Problem::bad(format!("shape {shape} holds {MAX_ROWS} connection points already: no more is added to it")));
        }
        points.iter().map(|p| p.index).max().map_or(0, |last| last.saturating_add(1))
    };
    append_row(doc, page, &path.path, next, local)?;
    Ok(next)
}

/// The begin and the end of the connector `id` on `page`, as its cells hold them: `None` for a shape that is not there.
fn ends_of(doc: &Document, page: u32, id: u32) -> Option<[f64; 4]> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    let reader = Reader::new(doc);
    Some(["BeginX", "BeginY", "EndX", "EndY"].map(|name| reader.number(&sheet, name)))
}

/// Whether the cell holds a plain value: no formula of its own and no marker for an inherited one.
fn plain(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent) && cell.value.is_some()
}

/// The `IX`es of the rows of the shape at `at` that hold plain values in `X` and `Y` in the shape's own `Connection` section.
fn own_plain_rows(doc: &Document, at: &ShapeRef) -> BTreeSet<u32> {
    let Some(shape) = doc.shape(at) else { return BTreeSet::new() };
    let Some(section) = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && s.ix.is_none()) else { return BTreeSet::new() };
    section
        .rows
        .iter()
        .filter(|row| !row.del)
        .filter_map(|row| {
            let ix = row.ix?;
            let held = |name: &str| row.cells.get(&CellName::new(name)).is_some_and(plain);
            (held("X") && held("Y")).then_some(ix)
        })
        .collect()
}

/// The `IX`es of the points of shape `id` that an end is glued to, from the page's `Connect` rows.
fn glued_rows(doc: &Document, page: u32, ids: &BTreeSet<u32>) -> HashMap<u32, BTreeSet<u32>> {
    let mut out: HashMap<u32, BTreeSet<u32>> = HashMap::new();
    if let Some(p) = doc.page(page) {
        for c in p.connects.iter() {
            if let Some(index) = c.to_part.and_then(|part| part.checked_sub(TO_PART_BASE))
                && ids.contains(&c.to_sheet)
            {
                out.entry(c.to_sheet).or_default().insert(index);
            }
        }
    }
    out
}

/// Whether the ends of the shape `at` are where `old` has them swapped: the edit reversed it.
fn reversed(reader: &Reader<'_>, at: &ShapeRef, old: &Reader<'_>, was: &ShapeRef, tolerance: f64) -> bool {
    let (now, then) = (SheetRef::Shape(at.clone()), SheetRef::Shape(was.clone()));
    let ends = |r: &Reader<'_>, s: &SheetRef| ((r.number(s, "BeginX"), r.number(s, "BeginY")), (r.number(s, "EndX"), r.number(s, "EndY")));
    let ((begin, end), (was_begin, was_end)) = (ends(reader, &now), ends(old, &then));
    distance(was_begin, was_end) > tolerance && distance(begin, was_end) <= tolerance && distance(end, was_begin) <= tolerance
}

/// Places again the rows of plain values that an end is glued to, on each of `targets` that is a one-dimensional shape on the page before and now. → the cells written, and the shapes they
/// belong to.
fn place_rows(doc: &mut Document, before: &Document, page: u32, targets: &BTreeSet<u32>) -> Result<(Cells, BTreeSet<u32>), Problem> {
    if targets.is_empty() {
        return Ok((Vec::new(), BTreeSet::new()));
    }
    let k = super::units_per_inch(doc, page);
    let rows = glued_rows(doc, page, targets);
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let mut moved: BTreeSet<u32> = BTreeSet::new();
    {
        let (now, then) = (Reader::new(doc), Reader::new(before));
        for id in targets {
            let (Some(at), Some(was)) = (doc.find_shape(Owner::Page(page), *id), before.find_shape(Owner::Page(page), *id)) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            if !takes_places(&now, &at) {
                continue;
            }
            let own = own_plain_rows(doc, &at);
            let wanted: Vec<u32> = rows.get(id).into_iter().flatten().copied().filter(|ix| own.contains(ix)).collect();
            if wanted.is_empty() {
                continue;
            }
            let (Some(old_path), Some(new_path)) = (DrawnPath::of(&then, &was, k), DrawnPath::of(&now, &at, k)) else { continue };
            let swapped = reversed(&now, &at, &then, &was, SAME_POINT * k);
            let (was_points, now_points) = (then.connection_points(&was), now.connection_points(&at));
            let pose = now.pose(&sheet);
            for ix in wanted {
                let (Some(was_row), Some(now_row)) = (was_points.iter().find(|p| p.index == ix), now_points.iter().find(|p| p.index == ix)) else {
                    continue;
                };
                let Some(share) = old_path.share((was_row.x, was_row.y)) else { continue };
                let share = if swapped { 1.0 - share } else { share };
                let Some(place) = new_path.at(share * new_path.length()) else { continue };
                if distance(place, (now_row.x, now_row.y)) <= SAME_PLACE * k {
                    continue;
                }
                let local = pose.down(now.point_from_page(&at, place));
                if !(local.0.is_finite() && local.1.is_finite()) {
                    continue;
                }
                for (name, value) in [("X", local.0), ("Y", local.1)] {
                    writes.push((sheet.clone(), CellAddr::in_row("Connection", None, RowKey::Ix(ix), name), CellEdit::Cell(length_cell(value))));
                }
                moved.insert(*id);
            }
        }
    }
    if writes.is_empty() {
        return Ok((Vec::new(), BTreeSet::new()));
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    Ok((changed, moved))
}

/// Places again the rows of plain values that ends are glued to, on each of `targets` that is a connector or a line on the page before and now (Reverse Ends, which routes its own followers).
pub(super) fn place_again(doc: &mut Document, before: &Document, page: u32, targets: &BTreeSet<u32>) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    place_rows(doc, before, page, targets).map(|(changed, _)| changed)
}

/// The changes a placing of rows made, for the recalculation that brings the ends glued to them up to date.
pub(super) fn changes_of(changed: Vec<(SheetRef, CellAddr)>) -> Changes {
    Changes { cells: changed, only_if_read: true, ..Changes::default() }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

//! Where the nodes and the connectors of a page stand: its values worked out, its connectors routed, and a graph with no layout of its own laid out by Re-Layout Page's flowchart style with
//! the page fitted round it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, ReaderIndex, Scope, changes_between_with, commit_changed_with, commit_in};
use diacraft_doc::{Cell, Document, Shape, ShapeList, Value};
use diacraft_layout::{Direction, Style};

use super::cells::put;
use super::{LABEL_SPACE, NoMemory};
use crate::draw::relayout::{self, Request, Routing};
use crate::draw::{self, Beside, MAX_ROUTED_PER_EDIT, TextExtent};
use crate::drawiofile::room::Room;
use crate::stencil::number_text;

/// The part of the way between its ends that an edge beside another one runs on its own line: it leaves the first quarter for its bend, and the last (`draw::set_beside`).
const OWN_LINE: f64 = 0.5;

/// The white space round a drawing that an import lays out, on every side of the page, in inches. A file that gives the places keeps them, with none.
pub(crate) const MARGIN: f64 = 0.5;

/// What the arranging did beside placing the drawing.
#[derive(Default)]
pub(crate) struct Arranged {
    /// Why the graph was not laid out, or its page not fitted, in the words of the command that would not.
    pub(crate) refused: Option<String>,
    /// The connectors that keep a straight first guess, past the most one open routes.
    pub(crate) left_unrouted: u64,
}

/// What of the connectors the arranging works on.
#[derive(Default)]
pub(crate) struct Drawn {
    /// The connectors the file gives no path.
    pub(crate) unrouted: Vec<u32>,
    pub(crate) texts: Vec<TextExtent>,
    /// The connectors to draw beside each other.
    pub(crate) bundles: Vec<Vec<Beside>>,
    /// The labels of the connectors from one node to another that the file gives no path.
    pub(crate) names: Vec<Named>,
}

/// A connector with a label, and what the label needs room for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Named {
    pub(crate) id: u32,
    /// The width of the label's lines and the height of their letters, from the top of the first line's to the foot of the last's, in inches.
    pub(crate) size: (f64, f64),
    /// How far in from its end the longer of the connector's marks reaches, in inches.
    pub(crate) reach: f64,
}

impl Drawn {
    /// The least space between two ranks in which every label fits: `level` says whether the ranks follow each other across the page, where the width of a label counts, or up and down it,
    /// where its height does. A label stands in the middle of its edge, so both ends leave it the room of the longer mark. An edge beside another has its label on its own line, and the
    /// edge they are beside has it between their bends.
    pub(crate) fn way(&self, level: bool) -> f64 {
        let beside: HashSet<u32> = self.bundles.iter().flatten().map(|one| one.id).collect();
        let need = |name: &Named| {
            let along = if level { name.size.0 + 2.0 * LABEL_SPACE.0 } else { name.size.1 };
            let between_marks = along + 2.0 * name.reach;
            if beside.contains(&name.id) { between_marks.max(along / OWN_LINE) } else { between_marks }
        };
        self.names.iter().map(need).fold(0.0, f64::max)
    }
}

/// How a graph with no layout of its own is laid out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flowing {
    /// The way the ranks follow each other.
    pub(crate) direction: Direction,
    /// The least space between the nodes of a rank, and between two ranks, in inches.
    pub(crate) gaps: (f64, f64),
    /// `ShapeRouteStyle` and `ConLineRouteExt` of the connectors.
    pub(crate) routes: (f64, f64),
    /// A straight connector bends at the lane the layout kept for it (`relayout::Request::straight_bends`).
    pub(crate) straight_bends: bool,
}

impl Flowing {
    /// Whether the ranks follow each other across the page.
    fn is_level(&self) -> bool {
        matches!(self.direction, Direction::LeftToRight | Direction::RightToLeft)
    }
}

/// Runs `arrange`, which works the values of `doc` out and moves things, within `room` bytes for the drawing and the work. `arrange` says nothing when the memory ran out under it.
pub(crate) fn within<T>(doc: &mut Document, room: u64, arrange: impl FnOnce(&mut Document) -> Option<T>) -> Result<T, NoMemory> {
    crate::drawiofile::show_in(doc, &[], crate::template::system_units());
    let meter = Room::new(doc, room).ok_or(NoMemory)?;
    // A page worked out in parts needs far less than the whole of it would.
    if doc.pages.iter().all(|page| page.shapes.len() <= TOGETHER) && !meter.finish_fits(doc) {
        return Err(NoMemory);
    }
    let arranged = meter.enter(|| arrange(doc));
    arranged.filter(|_| meter.accepted(doc)).ok_or(NoMemory)
}

/// Most connectors whose values are worked out together. What the evaluator remembers of a page grows with its shapes and is let go when a commit ends, so the connectors of a large page are
/// worked out in parts: the largest graphs would not fit in the memory otherwise.
const TOGETHER: usize = 2_048;

/// Works out every value of `page`. `None` when the memory ran out.
pub(crate) fn work_out(doc: &mut Document, page: u32) -> Option<()> {
    work_out_in_parts(doc, page, TOGETHER)
}

/// [`work_out`] of at most `together` connectors at a time. The shapes before the first connector are worked out with none of them on the page, and each part of them is put on it after the
/// parts before: a connector reads the shapes it is glued to and nothing reads a connector, so no value is worked out twice.
fn work_out_in_parts(doc: &mut Document, page: u32, together: usize) -> Option<()> {
    let shapes = &doc.page(page)?.shapes;
    let is_whole = shapes.len() <= together;
    let first = shapes.iter().position(|shape| shape.sheet.cell("BeginX").is_some()).filter(|_| !is_whole).unwrap_or(shapes.len());
    let connectors: Vec<Arc<Shape>> = shapes.iter().skip(first).cloned().collect();
    if !connectors.is_empty() {
        let nodes = shapes.iter().take(first).cloned().collect();
        draw::page_mut(doc, page)?.shapes = ShapeList::from_vec(nodes);
    }
    let done = commit_in(doc, &Budget::default(), crate::measure::eval_options(), Scope::Page(page));
    if done.memory_exhausted {
        return None;
    }
    let mut index = ReaderIndex::new();
    for part in connectors.chunks(together.max(1)) {
        let before = doc.clone();
        let held = draw::page_mut(doc, page)?;
        part.iter().for_each(|shape| held.push_shape(Arc::clone(shape)));
        let changes = changes_between_with(&mut index, &before, doc, page);
        let done = commit_changed_with(&mut index, doc, &Budget::default(), crate::measure::eval_options(), page, &changes);
        if done.memory_exhausted {
            return None;
        }
    }
    Some(())
}

/// Moves what `page` shows, the labels of the connectors included, to where the fit of the page wants it, before its values are worked out: the fit then has no shape to carry, which it does
/// for so many shapes only and beside the shapes as they were. `margin` is the white space the fit leaves round the drawing. A page the fit will refuse is left as it is.
pub(crate) fn to_margins(doc: &mut Document, page: u32, drawn: &Drawn, margin: f64) {
    let round = draw::texts_box(doc, page, &drawn.texts);
    let Ok(Some(plan)) = draw::plan_around(doc, page, None, round, margin) else { return };
    let Some(held) = draw::page_mut(doc, page) else { return };
    let shapes: Vec<Arc<Shape>> = held.shapes.iter().map(|shape| moved(shape, plan.moved)).collect();
    held.shapes = ShapeList::from_vec(shapes);
}

/// `shape` at the top of a page, `by` from where it is. What a formula gives keeps its formula, and holds what that will give once everything has moved.
fn moved(shape: &Arc<Shape>, by: (f64, f64)) -> Arc<Shape> {
    let mut shape = Shape::clone(shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, by) in [("PinX", by.0), ("BeginX", by.0), ("EndX", by.0), ("PinY", by.1), ("BeginY", by.1), ("EndY", by.1)] {
        let Some(cell) = sheet.cell(name) else { continue };
        if let Some(number) = cell.value.as_ref().and_then(Value::number) {
            let cell = Cell { value: Some(Value::from_text(&number_text(number + by))), ..cell.clone() };
            put(sheet, name, cell);
        }
    }
    Arc::new(shape)
}

/// Routes the connectors `ids`, as many as one open routes. → how many keep the straight line they have.
pub(crate) fn route(doc: &mut Document, page: u32, ids: &[u32]) -> u64 {
    let tried = ids.get(..ids.len().min(MAX_ROUTED_PER_EDIT)).unwrap_or(ids);
    if tried.is_empty() {
        return 0;
    }
    let mut steps = Budget::DEFAULT_STEPS;
    // A page the engine will not route is as it was: its connectors keep the line they have.
    let routed = draw::route_imported(doc, page, tried, &HashMap::new(), &mut steps).map_or(0, |done| done.routed);
    u64::try_from(ids.len().saturating_sub(routed)).unwrap_or(u64::MAX)
}

/// Draws the connectors between the same two ends beside each other. Where the engine will not, they lie on each other, as it routes them.
pub(crate) fn part(doc: &mut Document, page: u32, drawn: &Drawn) {
    if !drawn.bundles.is_empty() {
        let _ = draw::set_beside(doc, page, &drawn.bundles);
    }
}

/// Fits the page round what is on it, the labels of the connectors included, with `margin` inches of white space on every side. The page is as it was where this is refused, in words.
pub(crate) fn fit(doc: &mut Document, page: u32, drawn: &Drawn, margin: f64) -> Result<(), String> {
    let before = doc.clone();
    let round = draw::texts_box(doc, page, &drawn.texts);
    draw::fit_around(doc, page, round, margin).map(|_| ()).map_err(|problem| {
        *doc = before;
        problem.message
    })
}

/// Lays the page out and fits it with [`MARGIN`] round it, with more space between the ranks than `flowing` asks for where a label needs it. Where a page cannot hold that, the space is the one asked for.
pub(crate) fn lay_out(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn) -> Arranged {
    let way = drawn.way(flowing.is_level());
    if way > flowing.gaps.1 {
        let before = doc.clone();
        let arranged = lay_out_with(doc, page, flowing, drawn, way);
        if arranged.refused.is_none() {
            return arranged;
        }
        *doc = before;
    }
    lay_out_with(doc, page, flowing, drawn, flowing.gaps.1)
}

/// Lays the page out with the space `between` two ranks, and fits it with [`MARGIN`] round it. A graph past what a layout takes keeps the grid it stands in, with its connectors routed by their glue.
fn lay_out_with(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn, between: f64) -> Arranged {
    let beside = flowing.gaps.0;
    let request = Request {
        style: Style::Flowchart(flowing.direction),
        // Along x and along y: the nodes of a rank stand beside each other across the way the ranks go.
        avenue: if flowing.is_level() { (between, beside) } else { (beside, between) },
        cells: Vec::new(),
        routing: Routing::Everywhere(flowing.routes.0, flowing.routes.1),
        resize_page: None,
        org: false,
        keep_glue: true,
        straight_bends: flowing.straight_bends,
    };
    let before = doc.clone();
    let mut arranged = Arranged::default();
    if let Err(problem) = relayout::relayout(doc, page, None, &request) {
        *doc = before;
        arranged = Arranged { left_unrouted: route(doc, page, &drawn.unrouted), refused: Some(problem.message) };
    }
    part(doc, page, drawn);
    if let Err(why) = fit(doc, page, drawn, MARGIN) {
        arranged.refused.get_or_insert(why);
    }
    arranged
}

#[cfg(test)]
mod tests;

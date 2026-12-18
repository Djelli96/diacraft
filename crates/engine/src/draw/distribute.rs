//! Distribute: three or more shapes spaced evenly along one axis between the outermost two.
//!
//! * A shape is measured by the box Align measures ([`super::arrange`]'s: its box carried through its pose and its groups', and for a connector
//!   the box of its ends). For an edge or a middle the shapes are put in order by that coordinate, **the first and the last stay**, and the others take equal steps between. For equal gaps
//!   the order is by the middles, the first and the last stay, and the gap is what is left between them less the sizes of the others, shared out; it may be below zero, and the shapes then
//!   overlap by equal amounts. Ties keep the page's drawing order. Only the one coordinate changes. **Down the page the measuring runs from the top**: the first shape is the highest, the edge
//!   of the lower coordinate is the top edge, and equal gaps are held by the top edge, as across the page they are held by the left one.
//! * Also says what takes part: a group counts as one shape (a shape named with its group is left to it), and a guide, and a connector or a line glued at both ends, are
//!   not counted and not moved. Fewer than three that count is refused in words.
//! * A shape goes no further than its move locks let it, and those the locks held are listed; the others are placed as if it had moved.

use diacraft_doc::{Document, ShapeType};

use super::arrange::{Rect, SAME_PLACE, Target, glued_ends, outermost, page_points, targets};
use super::read::Reader;
use super::route::P;
use super::shapes::{ShapesMoved, move_each_held};
use super::{Problem, checked};

mod guided;

pub use guided::{Guided, distribute_with_guides};

/// The fewest shapes a distribution takes.
pub const LEAST: usize = 3;

/// The way along which shapes are spread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    /// Across the page, left to right: the shapes move along `x`.
    Horizontal,
    /// Down the page, top to bottom: the shapes move along `y`.
    Vertical,
}

/// What stays even between the shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The gaps between neighbouring boxes.
    Spacing,
    /// The edge of the lower coordinate in the way of measuring: the left edges across the page, the top edges down it.
    Low,
    /// The middles of the boxes.
    Middle,
    /// The edge of the higher coordinate: the right edges across the page, the bottom edges down it.
    High,
}

/// A shape's extent along the axis of a distribution, in drawing units. Across the page the axis is `x`; down it the axis is `y` turned over, so that `low` is the top edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Span {
    pub(super) id: u32,
    pub(super) low: f64,
    pub(super) high: f64,
    /// Where the shape is in the page's drawing order among the shapes that take part: ties in the key keep it.
    pub(super) rank: usize,
}

impl Span {
    fn middle(&self) -> f64 {
        (self.low + self.high) / 2.0
    }

    fn size(&self) -> f64 {
        self.high - self.low
    }

    /// The line of the shape the way spreads: its low edge for even gaps (the first gap runs from the first box's high edge to the next box's low one), or the edge or middle named.
    fn key(&self, way: Way) -> f64 {
        match way {
            Way::Spacing | Way::Low => self.low,
            Way::Middle => self.middle(),
            Way::High => self.high,
        }
    }
}

/// Where a distribution puts the shapes: in order along the axis, the line of each (see [`Span::key`]) and, for even gaps, the sizes of the boxes before it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Layout {
    pub(super) order: Vec<Span>,
    /// The line of each shape of `order` once placed, in drawing units.
    pub(super) keys: Vec<f64>,
    /// The sizes of the boxes before each shape of `order` added up: all 0 along the edges, where the sizes do not count.
    pub(super) before: Vec<f64>,
}

/// The order and the places of `spans` for `way`: `None` when there are fewer than [`LEAST`] or a number is not finite.
pub(super) fn layout(spans: &[Span], way: Way) -> Option<Layout> {
    let n = spans.len();
    if n < LEAST || spans.iter().any(|s| !(s.low.is_finite() && s.high.is_finite())) {
        return None;
    }
    let mut order = spans.to_vec();
    let by = |s: &Span| if way == Way::Spacing { s.middle() } else { s.key(way) };
    order.sort_by(|a, b| by(a).total_cmp(&by(b)).then(a.rank.cmp(&b.rank)).then(a.id.cmp(&b.id)));
    let (first, last) = (order.first()?, order.last()?);
    let steps = (n - 1) as f64;
    let mut keys = Vec::with_capacity(n);
    let mut before = Vec::with_capacity(n);
    let mut behind = 0.0;
    if way == Way::Spacing {
        let interior: f64 = order.iter().take(n - 1).skip(1).map(Span::size).sum();
        let gap = (last.low - first.high - interior) / steps;
        let mut at = first.low;
        for (i, s) in order.iter().enumerate() {
            let low = if i == 0 || i + 1 == n { s.low } else { at };
            keys.push(low);
            before.push(behind);
            behind += s.size();
            at = low + s.size() + gap;
        }
    } else {
        let (from, to) = (first.key(way), last.key(way));
        for (i, s) in order.iter().enumerate() {
            keys.push(if i == 0 || i + 1 == n { s.key(way) } else { from + (to - from) * (i as f64) / steps });
            before.push(0.0);
        }
    }
    keys.iter().chain(before.iter()).all(|v| v.is_finite()).then_some(Layout { order, keys, before })
}

impl Layout {
    /// The distance each shape that is not in place moves, along the axis, in the order of the shapes: the first and the last never do.
    fn shifts(&self, way: Way) -> Vec<(u32, f64)> {
        self.order
            .iter()
            .zip(&self.keys)
            .filter_map(|(s, key)| {
                let by = key - s.key(way);
                (by.abs() > SAME_PLACE).then_some((s.id, by))
            })
            .collect()
    }
}

/// The shapes that take part in a distribution, each with its extent along the axis.
pub(super) struct Taking {
    pub(super) spans: Vec<Span>,
}

/// The shapes `ids` that take part in a distribution along `along`, each with its extent on the page. Refused in words when there are fewer than [`LEAST`].
pub(super) fn taking(doc: &Document, page: u32, ids: &[u32], along: Along) -> Result<Taking, Problem> {
    let reader = Reader::new(doc);
    let all = targets(doc, &reader, page, ids)?;
    let named = all.len();
    let mut kept: Vec<Target> = outermost(all).into_iter().filter(|t| counts(doc, page, t)).collect();
    if kept.len() < LEAST {
        return Err(Problem::failed(format!(
            "Distribute needs three shapes or more: {} of the {named} named can be distributed (a connector or a line glued at both ends, a guide, and a shape named with its group are not counted)",
            kept.len()
        )));
    }
    // The page's drawing order: a shape's place in the lists that hold it, the page's first.
    kept.sort_by(|a, b| a.at.path.cmp(&b.at.path));
    let mut spans = Vec::with_capacity(kept.len());
    for (rank, t) in kept.iter().enumerate() {
        let r = Rect::of(page_points(&reader, t))?;
        spans.push(match along {
            Along::Horizontal => Span { id: t.id, low: r.x0, high: r.x1, rank },
            Along::Vertical => Span { id: t.id, low: -r.y1, high: -r.y0, rank },
        });
    }
    Ok(Taking { spans })
}

/// Whether a shape named counts: it is no guide, and no connector or line glued at both ends (it follows the shapes it is glued to, and has nothing to move).
fn counts(doc: &Document, page: u32, t: &Target) -> bool {
    if doc.shape(&t.at).is_some_and(|s| s.kind == ShapeType::Guide) {
        return false;
    }
    let (begin, end) = glued_ends(doc, page, t.id);
    !(t.one_d && begin && end)
}

/// How many of the shapes `ids` of a page a distribution counts: the window greys its rows below [`LEAST`]. 0 when a shape named is not on the page.
pub fn distribute_count(doc: &Document, page: u32, ids: &[u32]) -> usize {
    let reader = Reader::new(doc);
    targets(doc, &reader, page, ids).map_or(0, |all| outermost(all).into_iter().filter(|t| counts(doc, page, t)).count())
}

/// What a distribution did: how many shapes moved, which the locks held, and the layout the shapes were meant to take.
pub(super) struct Done {
    pub(super) moved: ShapesMoved,
    pub(super) layout: Layout,
}

/// Spreads the shapes along `along` by `way` and moves them; nothing is touched when every shape is in place.
pub(super) fn spread(doc: &mut Document, page: u32, ids: &[u32], along: Along, way: Way) -> Result<Done, Problem> {
    let spans = taking(doc, page, ids, along)?.spans;
    let layout = layout(&spans, way).ok_or_else(|| Problem::failed("the shapes' boxes are not numbers"))?;
    let mut moves: Vec<(u32, P)> = Vec::new();
    for (id, by) in layout.shifts(way) {
        let by = checked("shift", by)?;
        moves.push((id, if along == Along::Horizontal { (by, 0.0) } else { (0.0, -by) }));
    }
    let moved = if moves.is_empty() { ShapesMoved::default() } else { move_each_held(doc, page, &moves)? };
    Ok(Done { moved, layout })
}

/// Distributes the shapes `ids` of a page along `along` by `way`. → what moved, and the shapes the move locks held.
pub fn distribute_shapes(doc: &mut Document, page: u32, ids: &[u32], along: Along, way: Way) -> Result<ShapesMoved, Problem> {
    spread(doc, page, ids, along, way).map(|done| done.moved)
}

#[cfg(test)]
mod tests;

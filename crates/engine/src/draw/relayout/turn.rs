//! Rotate Diagram and Flip Diagram (Home, Arrange, Position).
//!
//! The four ways turn the **places** of the shapes that connectors join; no shape turns, flips or changes size.
//!
//! * **what moves**: only the shapes that a connector joins to another shape (`scope::read_diagram`). A loose shape never moves, selected or not, and neither does a
//!   connector or a line with a free end. With nothing selected every joined set of the page turns. With a selection the shapes selected turn, a shape that is not selected and
//!   hangs further down the chain from one of them goes along without turning (it keeps its offset from the shape it hangs from), and a shape upstream of the selection stays.
//!   One shape selected that hangs from another turns about that one, and takes along what hangs from it, unturned; one with nothing upstream of it moves nothing, and the call is
//!   still a step;
//! * **upstream and downstream** follow the connectors from their begin to their end. A shape hangs from the shape that reaches it first in a walk that starts at the
//!   shapes nothing leads into; a ring of shapes starts at the first of them in the drawing;
//! * **the pivot**. With nothing selected, each joined set turns about the middle of the box that holds its shapes, which stays. A selection turns about the shape it
//!   hangs from, which stays; a selection that holds its own first shape (nothing upstream of it) keeps that shape's place;
//! * **a link** turns the way of the gesture and **turns the gaps between the edges of its two shapes**, across the page and up and down it, and keeps
//!   the offset of their middles where the two overlap ([`link_after`]); a flip mirrors it, which keeps every distance;
//! * **a covered shape**: where a turned part of a selection, or a turned joined set with nothing selected, would cover a shape that stays, the whole part goes on, the
//!   way its first turned link now runs, until its edges are [`CLEARANCE_INCHES`] clear of it. The shapes that stay are those the gesture does not move (a loose shape, one on a
//!   locked layer); a set is not pushed off another set that turns in the same gesture, and a shape the part overlapped before the gesture is none it comes to cover. A set that
//!   is pushed no longer keeps the middle of its box;
//! * **the glue of a connector**. **No turn and no flip glues an end again**, with or without a selection (the reference application's readings of Rotate Right and Rotate
//!   Left with nothing selected, and the owner's ruling of 2026-12-12 for the flips and a selection's turn): an end glued to a connection point stays
//!   on the same point of the same shape, though the shape may now face the other way, and an end glued to the whole of a shape stays so and is placed on the side that faces the
//!   other shape, as after any move. A connector whose two shapes turned about each other, so that the way from one to the other is not the way it was ([`turned_about`]), is
//!   routed again by the settling of the edit, and a hand edit of its route is taken off; the others follow their shapes as they do after any move. Re-Layout Page's own
//!   re-glue is not part of this;
//! * what moves goes with its callouts and a container's members, a group is one shape, a shape on a locked layer is left and listed, a move lock is not read (as the other
//!   layouts read none, `draw/move_lock.rs`), and the glued connectors are routed again.
//!
//! The command records one undo step even when nothing moves (`cmd/relayout.rs`).
//!
//! **What it costs.** One read of the scope, one walk of its links (each once from each end), one pass over the page's top list for the shapes that stay and at most
//! [`MAX_PUSH_PAIRS`] pairs of a moving and a staying shape for each part; a part with more is not pushed. Then one pass over the connectors for those to route again.

use std::collections::{HashSet, VecDeque};

use diacraft_doc::Document;
use diacraft_sort::SharedSort as _;

use super::scope::{self, Diagram, Piece, Scope, Wire};
use super::{Problem, move_all, write_connectors};
use crate::draw::route::P;
use crate::draw::settle::settle_forced;
use crate::draw::{MAX_COORD, units_per_inch};

/// The room left between the edges of a part that was pushed clear of a shape and that shape, in paper inches (the census's one gesture left 0.125 in).
const CLEARANCE_INCHES: f64 = 0.125;

/// The most pairs of a moving shape and a staying one that the push looks at.
pub(super) const MAX_PUSH_PAIRS: usize = 1_000_000;

/// Boxes that only touch do not cover one another.
pub(super) const TOUCH: f64 = 1.0e-9;

/// The most the sine of the angle between two ways between a pair of shapes may be while they are the same way: rounding, not a turn.
const SAME_WAY: f64 = 1.0e-6;

/// What [`rotate_diagram`] did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiagramTurned {
    /// The joined shapes of the page that could turn.
    pub shapes: usize,
    /// Those that moved.
    pub moved: usize,
    /// The joined shapes on a locked layer that were left (the first of them).
    pub locked: Vec<u32>,
    /// How many shapes named are inside a group, and so are left to it.
    pub inside_groups: usize,
    /// How many shapes go along with another and so have no place of their own turned.
    pub followers: usize,
    /// Whether the document changed.
    pub changed: bool,
}

/// The links between the shapes of a diagram, by their places in the list: `down` from the begin of a connector to its end, `up` the other way.
struct Graph {
    down: Vec<Vec<usize>>,
    up: Vec<Vec<usize>>,
}

/// What a turn makes of the diagram: the new middle of each shape, and each part of it that turned (a selection's turned part, or a joined set with nothing selected): its shapes and where
/// its first turned link now runs.
struct Turned {
    places: Vec<P>,
    parts: Vec<(Vec<usize>, P)>,
}

/// A box as `(x0, y0, x1, y1)`.
pub(super) type Rect = (f64, f64, f64, f64);

    fn turned(self, (x, y): P) -> P {
impl Graph {
    fn new(shapes: usize, links: &[(usize, usize)]) -> Graph {
        let mut g = Graph { down: vec![Vec::new(); shapes], up: vec![Vec::new(); shapes] };
        for &(a, b) in links {
            if let Some(list) = g.down.get_mut(a) {
                list.push(b);
            }
            if let Some(list) = g.up.get_mut(b) {
                list.push(a);
            }
        }
        g
    }

    /// Whether nothing leads into shape `n`.
    fn is_first(&self, n: usize) -> bool {
        self.up.get(n).is_some_and(Vec::is_empty)
    }

    /// A walk, breadth first, from `starts` down the links (`both_ways`: up them too): each shape it reaches with the shape it was reached from, `None` for a start. A shape marked
    /// in `seen` is not reached again, and each shape reached is marked, so each shape and each link is gone through once.
    fn walk(&self, starts: &[usize], both_ways: bool, seen: &mut [bool]) -> Vec<(usize, Option<usize>)> {
        let mut found: Vec<(usize, Option<usize>)> = Vec::new();
        let mut todo: VecDeque<usize> = VecDeque::new();
        let mut take = |n: usize, from: Option<usize>, seen: &mut [bool], todo: &mut VecDeque<usize>| {
            if let Some(mark) = seen.get_mut(n)
                && !*mark
            {
                *mark = true;
                found.push((n, from));
                todo.push_back(n);
            }
        };
        for &n in starts {
            take(n, None, seen, &mut todo);
        }
        while let Some(n) = todo.pop_front() {
            for &m in self.down.get(n).into_iter().flatten() {
                take(m, Some(n), seen, &mut todo);
            }
            if both_ways {
                for &m in self.up.get(n).into_iter().flatten() {
                    take(m, Some(n), seen, &mut todo);
                }
            }
        }
        found
    }
}

/// Where the middle of a link's second shape is from the middle of its first after the gesture, given where it is before (`offset`) and the sizes of the two boxes.
/// The boxes keep their sizes and do not turn. A flip mirrors the offset, which keeps every distance. A quarter turn turns **the gap between the edges of
/// the two boxes on each axis** (census): the gap across the page becomes the gap up or down it and the other way round, each with the sign the gesture gives it, and
/// each new distance between the middles is that gap and half of each box along its new axis ([`moved_to_axis`]). On an axis where the boxes overlap, the offset of their middles
/// is kept as it is and turns with the gesture (census). So shapes in line stay in line and square boxes turn as their middles do. A quarter turn and the opposite
/// one, and four quarter turns the same way, give the offset back unless a coordinate on which the boxes overlap is at least half the sizes added up on the other axis: there
/// the boxes come apart after the turn, and the next turn keeps that gap (a limit of the rule as read, [`moved_to_axis`]).
fn link_after(way: Way, offset: P, first: P, second: P) -> P {
    let turned = way.turned(offset);
    if way.is_flip() {
        return turned;
    }
    let half = ((first.0 + second.0) / 2.0, (first.1 + second.1) / 2.0);
    // A quarter turn puts what was up and down the page across it, and what was across it up and down.
    (moved_to_axis(turned.0, half.1, half.0), moved_to_axis(turned.1, half.0, half.1))
}

/// A coordinate `v` of the offset between the middles of two boxes, on an axis where half of their sizes add up to `from`, as it is on an axis where they add up to `to`, its sign
/// kept. Where the boxes are apart or touch (`|v| >= from`), the **gap between their edges**, `|v| - from`, is kept (census), so boxes that touch keep touching.
/// Where they overlap, the distance between the middles is kept (census), so middles in line stay in line. Moving the result back from `to` to `from` gives `v`
/// again, but for rounding, when the boxes are apart or touch on the first axis or `|v|` is less than `to`; a `|v|` at least `to` but less than `from` is a gap on the second
/// axis, and so does not come back. Touching counts as apart because a gap is never negative: a gap too small to add to `to` is lost to rounding, and the result is `to`
/// exactly, which must read as a gap of 0 on the way back and not as an offset of the middles (that would put the boxes `from - to` further out).
fn moved_to_axis(v: f64, from: f64, to: f64) -> f64 {
    let size = v.abs();
    if size >= from { (size - from + to).copysign(v) } else { v }
}

/// The box of a shape of size `size` with its middle at `at`.
pub(super) fn rect_at(at: P, size: P) -> Rect {
    (at.0 - size.0 / 2.0, at.1 - size.1 / 2.0, at.0 + size.0 / 2.0, at.1 + size.1 / 2.0)
}

/// The middle of the box that holds `rects`; `None` for none.
fn middle(rects: impl Iterator<Item = Rect>) -> Option<P> {
    let hull = rects.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))?;
    Some(((hull.0 + hull.2) / 2.0, (hull.1 + hull.3) / 2.0))
}

/// Whether two boxes cover some of each other.
pub(super) fn overlap(a: Rect, b: Rect) -> bool {
    a.0 < b.2 - TOUCH && a.2 > b.0 + TOUCH && a.1 < b.3 - TOUCH && a.3 > b.1 + TOUCH
}

/// The place of shape `n` from the place of the shape it was reached from, along its link turned.
fn turned_place(way: Way, nodes: &[Piece], places: &[P], n: usize, from: usize) -> Option<(P, P)> {
    let (a, b, at) = (nodes.get(from)?, nodes.get(n)?, places.get(from)?);
    let d = link_after(way, (b.centre.0 - a.centre.0, b.centre.1 - a.centre.1), a.size, b.size);
    Some(((at.0 + d.0, at.1 + d.1), d))
}

/// Nothing selected: every link of each joined set turns, and the set goes where the middle of the box that holds its shapes stays. → the new middle of each shape, and each
/// set with where its first turned link now runs, the first link of the walk from its first shape (the way a set that covers a shape that stays is pushed).
fn turn_whole(nodes: &[Piece], graph: &Graph, way: Way) -> Turned {
    let mut places: Vec<P> = nodes.iter().map(|n| n.centre).collect();
    let mut parts: Vec<(Vec<usize>, P)> = Vec::new();
    let mut found = vec![false; nodes.len()];
    let mut turned = vec![false; nodes.len()];
    for i in 0..nodes.len() {
        if found.get(i).copied().unwrap_or(true) {
            continue;
        }
        // The shapes of the set `i` is in, and the one the turn starts from: the first of the drawing that nothing leads into, or the first of them.
        let set: Vec<usize> = graph.walk(&[i], true, &mut found).into_iter().map(|(n, _)| n).collect();
        let first = set.iter().copied().filter(|n| graph.is_first(*n)).min().unwrap_or(i);
        let mut runs: Option<P> = None;
        for (n, from) in graph.walk(&[first], true, &mut turned) {
            let Some(from) = from else { continue };
            if let Some((to, d)) = turned_place(way, nodes, &places, n, from)
                && let Some(place) = places.get_mut(n)
            {
                *place = to;
                runs.get_or_insert(d);
            }
        }
        let was = middle(set.iter().filter_map(|n| nodes.get(*n)).map(Piece::bounds));
        let is = middle(set.iter().filter_map(|n| Some(rect_at(*places.get(*n)?, nodes.get(*n)?.size))));
        let (Some(was), Some(is)) = (was, is) else { continue };
        for n in &set {
            if let Some(place) = places.get_mut(*n) {
                *place = (place.0 + was.0 - is.0, place.1 + was.1 - is.1);
            }
        }
        if let Some(runs) = runs {
            parts.push((set, runs));
        }
    }
    Turned { places, parts }
}

/// A selection: a link turns when the shape it leads to is selected (`chosen`), about the shape it comes from; a shape that is not selected goes as far as the
/// shape it hangs from; the shapes nothing leads into stay.
fn turn_selection(nodes: &[Piece], graph: &Graph, chosen: &[bool], way: Way) -> Turned {
    let mut places: Vec<P> = nodes.iter().map(|n| n.centre).collect();
    let mut seen = vec![false; nodes.len()];
    let firsts: Vec<usize> = (0..nodes.len()).filter(|n| graph.is_first(*n)).collect();
    let mut order = graph.walk(&firsts, false, &mut seen);
    // The rings that no shape leads into.
    for n in 0..nodes.len() {
        order.extend(graph.walk(&[n], false, &mut seen));
    }
    // For each shape: the tree it is in (the shape the tree starts at), and whether it is in a turned part: selected, or below a shape that is.
    let mut tree = vec![0_usize; nodes.len()];
    let mut goes = vec![false; nodes.len()];
    // For each tree a link of which turned, where its first turned link now runs, in the order found.
    let mut runs: Vec<(usize, P)> = Vec::new();
    let mut ran: HashSet<usize> = HashSet::new();
    for (n, from) in order {
        let selected = chosen.get(n).copied().unwrap_or(false);
        let (root, below) = match from {
            None => (n, false),
            Some(from) => (tree.get(from).copied().unwrap_or(from), goes.get(from).copied().unwrap_or(false)),
        };
        if let (Some(t), Some(g)) = (tree.get_mut(n), goes.get_mut(n)) {
            (*t, *g) = (root, selected || below);
        }
        let Some(from) = from else { continue };
        let to = if selected {
            let Some((to, d)) = turned_place(way, nodes, &places, n, from) else { continue };
            if ran.insert(root) {
                runs.push((root, d));
            }
            to
        } else {
            let (Some(own), Some(a), Some(now)) = (nodes.get(n), nodes.get(from), places.get(from)) else { continue };
            (own.centre.0 + now.0 - a.centre.0, own.centre.1 + now.1 - a.centre.1)
        };
        if let Some(place) = places.get_mut(n) {
            *place = to;
        }
    }
    let mut members: Vec<(usize, usize)> =
        (0..nodes.len()).filter(|n| goes.get(*n).copied().unwrap_or(false)).filter_map(|n| Some((*tree.get(n)?, n))).collect();
    members.shared_sort_by(|a, b| a.cmp(b));
    let parts = runs
        .into_iter()
        .map(|(root, d)| {
            let from = members.partition_point(|(t, _)| *t < root);
            let shapes: Vec<usize> = members.iter().skip(from).take_while(|(t, _)| *t == root).map(|(_, n)| *n).collect();
            (shapes, d)
        })
        .collect();
    Turned { places, parts }
}

/// How far the boxes `moving` must go along `way_on` (a step of 1 along x or y) so that none of them covers one of the boxes `staying`, with `room` between their edges: 0 where none
/// covers one, else the least such distance.
fn clear_by(moving: &[Rect], staying: &[Rect], way_on: P, room: f64) -> f64 {
    // A box as it lies along the way (growing the way the boxes go) and across it.
    let along = |r: &Rect| -> (f64, f64) {
        if way_on.0 > 0.0 {
            (r.0, r.2)
        } else if way_on.0 < 0.0 {
            (-r.2, -r.0)
        } else if way_on.1 > 0.0 {
            (r.1, r.3)
        } else {
            (-r.3, -r.1)
        }
    };
    let across = |r: &Rect| -> (f64, f64) { if way_on.0 == 0.0 { (r.0, r.2) } else { (r.1, r.3) } };
    let mut covers = false;
    // The distances at which a moving box would be nearer than `room` to a staying one, each as an open interval.
    let mut shut: Vec<(f64, f64)> = Vec::new();
    for m in moving {
        let (a, c) = (along(m), across(m));
        for s in staying {
            let (sa, sc) = (along(s), across(s));
            if c.0 < sc.1 - TOUCH && c.1 > sc.0 + TOUCH {
                covers |= a.0 < sa.1 - TOUCH && a.1 > sa.0 + TOUCH;
                shut.push((sa.0 - room - a.1, sa.1 + room - a.0));
            }
        }
    }
    if !covers {
        return 0.0;
    }
    shut.shared_sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut far = 0.0_f64;
    for (from, to) in shut {
        if from >= far - TOUCH {
            break;
        }
        far = far.max(to);
    }
    far
}

/// Pushes each turned part that covers a shape that stays on, the way its first turned link now runs, until it is clear. A shape the part overlapped before the
/// gesture (a frame around it, a background) is none it comes to cover. **Every shape of every part is going**, so a part is not pushed off another that turns in the same gesture.
fn push_clear(doc: &Document, page: u32, nodes: &[Piece], turned: &mut Turned) -> Result<(), Problem> {
    if turned.parts.is_empty() {
        return Ok(());
    }
    let going: HashSet<u32> = turned.parts.iter().flat_map(|(shapes, _)| shapes).filter_map(|n| nodes.get(*n)).map(|n| n.id).collect();
    let staying = scope::staying_boxes(doc, page, &going)?;
    let room = CLEARANCE_INCHES * units_per_inch(doc, page);
    for (shapes, runs) in &turned.parts {
        let step = if runs.0.abs() >= runs.1.abs() { (runs.0.signum(), 0.0) } else { (0.0, runs.1.signum()) };
        if runs.0.abs().max(runs.1.abs()) <= TOUCH || shapes.len().saturating_mul(staying.len()) > MAX_PUSH_PAIRS {
            continue;
        }
        let was: Vec<Rect> = shapes.iter().filter_map(|n| nodes.get(*n)).map(Piece::bounds).collect();
        let others: Vec<Rect> = staying.iter().copied().filter(|s| !was.iter().any(|w| overlap(*w, *s))).collect();
        let moving: Vec<Rect> = shapes.iter().filter_map(|n| Some(rect_at(*turned.places.get(*n)?, nodes.get(*n)?.size))).collect();
        let far = clear_by(&moving, &others, step, room);
        if far > 0.0 {
            for n in shapes {
                if let Some(place) = turned.places.get_mut(*n) {
                    *place = (place.0 + step.0 * far, place.1 + step.1 * far);
                }
            }
        }
    }
    Ok(())
}

/// Whether the way from one shape to another is not the way it was (`was` and `is` run from the middle of the first to the middle of the second): the two turned, or were mirrored,
/// about each other. Shapes that lie on one another have no way between them.
fn turned_about(was: P, is: P) -> bool {
    let lengths = was.0.hypot(was.1) * is.0.hypot(is.1);
    if lengths.is_nan() || lengths <= TOUCH {
        return false;
    }
    let cross = was.0 * is.1 - was.1 * is.0;
    let dot = was.0 * is.0 + was.1 * is.1;
    dot < 0.0 || cross.abs() > SAME_WAY * lengths
}

/// The connectors to route again by the sides that face each other: those that join two shapes of the scope that turned about each other, now that the shapes are to go to `places`.
fn turned_wires(scope: &Scope, places: &[P]) -> Vec<Wire> {
    let between = |a: P, b: P| (b.0 - a.0, b.1 - a.1);
    scope
        .wires
        .iter()
        .filter(|wire| {
            let [Some(a), Some(b)] = wire.ends else { return false };
            match (scope.nodes.get(a), scope.nodes.get(b), places.get(a), places.get(b)) {
                (Some(first), Some(second), Some(&to), Some(&and)) => turned_about(between(first.centre, second.centre), between(to, and)),
                _ => false,
            }
        })
        .cloned()
        .collect()
}

/// Turns or mirrors the places of the joined shapes of page `page` as one edit (see the module documentation). `ids` are the shapes selected, `None` for every joined set.
pub fn rotate_diagram(doc: &mut Document, page: u32, ids: Option<&[u32]>, way: Way) -> Result<DiagramTurned, Problem> {
    let before = doc.clone();
    let Diagram { scope, links, selected } = scope::read_diagram(doc, page, ids)?;
    let nodes = &scope.nodes;
    let graph = Graph::new(nodes.len(), &links);
    let places = match &selected {
        None => {
            let mut turned = turn_whole(nodes, &graph, way);
            push_clear(doc, page, nodes, &mut turned)?;
            turned.places
        }
        Some(selected) => {
            let chosen: Vec<bool> = nodes.iter().map(|n| selected.contains(&n.id)).collect();
            let mut turned = turn_selection(nodes, &graph, &chosen, way);
            push_clear(doc, page, nodes, &mut turned)?;
            turned.places
        }
    };
    let mut paths = Vec::new();
    for (node, to) in nodes.iter().zip(&places) {
        if !(to.0.abs() <= MAX_COORD && to.1.abs() <= MAX_COORD) {
            return Err(Problem::failed(format!(
                "the diagram would put shape {} more than {MAX_COORD} units from the page's origin: turn part of the diagram",
                node.id
            )));
        }
        let d = (to.0 - node.centre.0, to.1 - node.centre.1);
        if d.0.abs() > TOUCH || d.1.abs() > TOUCH {
            paths.push((node.id, node.at.clone(), d));
        }
    }
    let mut out = DiagramTurned {
        shapes: nodes.len(),
        moved: paths.len(),
        locked: scope.locked.clone(),
        inside_groups: scope.inside_groups,
        followers: scope.followers,
        changed: false,
    };
    let touched = move_all(doc, page, &paths)?;
    if !touched.is_empty() {
        let again = turned_wires(&scope, &places);
        // No end is glued again: the connectors only lose a hand edit of their route, and are routed again by the settling below.
        write_connectors(doc, page, &again, None, None, None)?;
        // The connectors glued to the shapes that moved are routed again, and those whose shapes turned about each other are forced to choose their sides again.
        let forced: Vec<u32> = again.iter().map(|w| w.id).collect();
        settle_forced(doc, &before, page, &touched, &[], &forced)?;
    }
    out.changed = *doc != before;
    Ok(out)
}

#[cfg(kani)]
mod kani_proofs {
    //! Kani harnesses of the arithmetic of Rotate Diagram and Flip Diagram: the four ways a vector goes ([`Way::turned`]) and whether two shapes turned about
    //! each other ([`turned_about`]).
    //!
    //! * `four_right_turns_are_no_turn`, `a_left_turn_undoes_a_right_turn_and_a_right_turn_a_left` and `each_flip_applied_twice_is_no_flip`: bit for bit, for every vector;
    //! * `a_way_of_no_length_or_of_no_number_has_not_turned` and `a_way_and_its_opposite_have_turned`. `f64::hypot` is a function of the C library, which Kani does not
    //!   model: these harnesses put in its place [`any_length_of`], which gives any length within bounds every C library keeps, so what they prove holds for the real one;
    //! * `four_right_turns_bring_back_any_link_between_two_boxes_of_2_by_1` and `..._between_boxes_of_2_by_1_and_1_by_1`: four quarter turns of `link_after` give back the
    //!   offset of any link whose boxes are apart along it, diagonal links included, where each coordinate of the offset is one on which the boxes are
    //!   apart or touch, or is less than the smaller of the two half-size sums. Before a change the diagonal links failed: each turn read the link along
    //!   the axis on which the boxes were further apart and kept the offset across it as a distance between middles, so two 2 by 1 boxes whose middles were 8.25 apart
    //!   across the page and 7.9375 down it came back 10.25 across and 9.9375 down. Now each axis's gap goes to the other axis and back (census), and an offset
    //!   where the boxes overlap is kept as it is (census);
    //! * `a_coordinate_moved_to_the_other_axis_and_back_twice_comes_back_*`: what four quarter turns do to one coordinate of an offset, [`moved_to_axis`] there and back twice,
    //!   for each pair of half sizes of those boxes. A turn moves each coordinate alone, and the sign only goes along, so these are the four-turn law one axis at a time. Their
    //!   first run found boxes that touch read as overlapping: a gap of a part in 2^52 of an inch above boxes whose half heights add up to 1 was lost to rounding on the axis
    //!   where the widths add up to 2, and read there as an offset of the middles of 2, so four turns put the boxes 1 inch further out. Touching now counts as apart.
    //!
    //! **The limit of the rule as read** (not a harness): a coordinate on which the boxes overlap but which is at least the other axis's half-size sum does not come back.
    //! Between two 2 by 1 boxes, (1.5, -5) comes back as (2.5, -5): after the first turn the 1.5 lies up and down, past the 1 half the heights add up to, and the next turns
    //! keep that gap of 0.5 (unit test `an_offset_across_a_link_is_kept_as_a_distance_between_the_middles`).
    //!
    //! **Not proved here:**
    //! * that the same way twice, or a way and a positive multiple of it, have not turned: the cross product `x * y - y * x` is 0 only because a product does not depend on the
    //!   order of its factors, which the solver must prove of two different multiplier circuits. Both ran past 600 s, also with one coordinate from a list of four numbers.
    /// A vector of any two numbers: NaN, the infinities and both zeros included.
    fn any_vector() -> P {
        (kani::any(), kani::any())
    }
    fn back(d: P, offset: P) -> bool {
    /// coordinate where the boxes overlap is less than the smaller half-size sum). Before a change it failed:
    /// between two 2 by 1 boxes the offset (8.25, -7.9375) came back as (10.25, -9.9375), and between a 2 by 1 box and a 1 by 1 box (-256, -255.749...) as
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        // The census's gesture: a 2 by 1 box at (2, 3) lies on another there, and goes down 1.125 with 0.125 between the edges.
        let sizes =
            [((2.0, 1.0), (2.0, 1.0)), ((2.0, 1.0), (1.0, 1.0)), ((1.5, 1.0), (1.0, 2.0)), ((0.25, 3.0), (5.0, 0.5)), ((1.0, 1.0), (1.0, 1.0))];
}

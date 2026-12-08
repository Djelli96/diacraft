//! What a scene keeps for the one built after it.
//!
//! The page's scene is built again after every change of the drawing, and a page of 400 crops holds 5,000 shapes whose cells each build read, nearly all of them the cells the build before
//! had read. **A top-level shape and everything below it is read once for as long as it is the very shape the document holds**: the document shares what an edit did not write
//! (`SharedVec`, `Arc<Shape>`), so a shape whose `Arc` is the one the last build read has the cells it had, and so have its members, which it holds. The scene keeps that `Arc` (so the
//! address names this one shape for as long as the scene lives, and a write to the shape copies it), and the items the shape gave, by place; the next build copies them where it would
//! have read them. A shape that an edit wrote is another `Arc` and is read again, and so is a group with a member that was written.
//!
//! **What a read depends on, and what makes the copy the same as the read.** The cells a read looks at are the shape's own, the master's it inherits from and the styles': the
//! document's masters and styles, which the scene keeps as the lists it read, and the unit of the page. A cell that holds a formula and no saved value is worked out in one reader for
//! the whole page ([`Worked`]), and what it gives depends on any cell of the document and on the steps left, so **a shape that asked for such a cell is never kept**. Four numbers are
//! shared by the whole page and run down as it is read ([`Room`]): the members, the vertices and bytes of `PolylineTo` constructors and the looks into text blocks. A copy takes the
//! same from them, so that what comes after reads as it did. A read that the room did not bind (the room it left was more than any shape could ask for) is the same read at any room
//! that is as big; one that the room did bind is copied only where the room was the same to the unit.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use diacraft_engine::doc::{Master, Shape, SharedVec, Style};

use super::{Item, MAX_MEMBERS, MAX_SHAPE_VERTICES, Reading, VERTEX_BYTES};

/// The most bytes of one `PolylineTo` constructor that a shape's room lets be read: more is refused whatever the page has left.
const SHAPE_CONSTRUCTOR_BYTES: usize = (MAX_SHAPE_VERTICES + 1) * VERTEX_BYTES;

/// What the shapes of one page share, and how much is left of it: the members read so far, and what is left of the vertices and bytes of constructors and of the looks into the
/// text blocks of members that are not read as items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Room {
    members: usize,
    vertices: usize,
    bytes: usize,
    visits: usize,
}

/// What reading one top-level shape and its members took of the [`Room`].
#[derive(Clone, Copy, Debug)]
struct Spent {
    members: usize,
    vertices: usize,
    bytes: usize,
    visits: usize,
}

impl Room {
    /// The room that is left in `reading` when `members` members have been read.
    pub(super) fn of(reading: &Reading<'_>, members: usize) -> Room {
        Room { members, vertices: reading.polylines.vertices.get(), bytes: reading.polylines.bytes.get(), visits: reading.visits.get() }
    }

    fn spent_to(self, end: Room) -> Spent {
        Spent {
            members: end.members.saturating_sub(self.members),
            vertices: self.vertices.saturating_sub(end.vertices),
            bytes: self.bytes.saturating_sub(end.bytes),
            visits: self.visits.saturating_sub(end.visits),
        }
    }

    /// Whether the room that is left after a read that [`Span::ample`] says no limit of the page bound is still more than any limit could bind in a read of the same shape: the very read,
    /// then, whatever the room at its start.
    fn spares(self, spent: &Spent) -> bool {
        self.members.saturating_add(spent.members) < MAX_MEMBERS
            && self.vertices >= spent.vertices.saturating_add(MAX_SHAPE_VERTICES)
            && self.bytes >= spent.bytes.saturating_add(SHAPE_CONSTRUCTOR_BYTES)
            && self.visits > spent.visits
    }

    /// Whether what the page shares is as much as a read that left `self` could have been bound by none of: the room at the end of a read, for [`Span::ample`].
    fn is_ample(self) -> bool {
        self.members < MAX_MEMBERS && self.vertices >= MAX_SHAPE_VERTICES && self.bytes >= SHAPE_CONSTRUCTOR_BYTES && self.visits >= 1
    }
}

impl Reading<'_> {
    /// Takes from what the page shares what a read that is copied took when it was made, so that the shapes after it read as they did.
    fn spend(&self, spent: &Spent) {
        let take = |cell: &std::cell::Cell<usize>, by: usize| cell.set(cell.get().saturating_sub(by));
        take(&self.polylines.vertices, spent.vertices);
        take(&self.polylines.bytes, spent.bytes);
        take(&self.visits, spent.visits);
    }
}

/// One top-level shape of a page as the scene read it: the shape, the room it was read at and what it took, and where its item and its members are in the scene.
#[derive(Clone, Debug)]
pub(super) struct Span {
    /// The shape itself, kept so that its address is its alone while the scene lives.
    shape: Arc<Shape>,
    start: Room,
    spent: Spent,
    /// Whether no limit of the page bound the read (`Room::is_ample` at its end).
    ample: bool,
    /// The place of its item among the scene's `items`; `None` for a shape that gave none.
    pub(super) item: Option<usize>,
    /// The places of its members among the scene's `members`.
    pub(super) members: Range<usize>,
}

/// What a scene's read of a page depends on besides the shapes: the page and its unit, whether every group's members were read, and the lists of masters and styles that the cells are
/// inherited through.
pub(super) struct Stamp {
    pub(super) page: u32,
    pub(super) per_inch: f64,
    pub(super) all_members: bool,
    pub(super) masters: SharedVec<Arc<Master>>,
    pub(super) styles: SharedVec<Arc<Style>>,
}

/// The shapes of one scene, as it read them, for the scene built after it.
pub(super) struct Carry {
    stamp: Stamp,
    spans: Vec<Span>,
    by_shape: HashMap<*const Shape, usize>,
}

impl Carry {
    /// A carry for the shapes read under `stamp`, none yet.
    pub(super) fn new(stamp: Stamp) -> Carry {
        Carry { stamp, spans: Vec::new(), by_shape: HashMap::new() }
    }

    /// Whether what this carry's shapes were read under is what `stamp` is: the same page and unit, the same masters and styles (the very lists), and members read the same way.
    pub(super) fn fits(&self, stamp: &Stamp) -> bool {
        let (had, now) = (&self.stamp, stamp);
        had.page == now.page
            && had.per_inch.to_bits() == now.per_inch.to_bits()
            && had.all_members == now.all_members
            && had.masters.is_same_list_as(&now.masters)
            && had.styles.is_same_list_as(&now.styles)
    }

    /// The span that read `shape`, if the shape is the one it read and a read of it now, with `room` left, gives what it gave: the room is the one it was read at, or it is one no limit
    /// binds, as the read's was.
    pub(super) fn find(&self, shape: &Arc<Shape>, room: Room) -> Option<&Span> {
        let span = self.spans.get(*self.by_shape.get(&Arc::as_ptr(shape))?)?;
        (span.start == room || (span.ample && room.spares(&span.spent))).then_some(span)
    }

    /// Notes the read of `shape` that took the room from `start` to `end` and gave the item at `item` and the members at `members`. Only for a read that asked for no cell that holds a
    /// formula and no saved value.
    pub(super) fn note(&mut self, shape: &Arc<Shape>, (start, end): (Room, Room), item: Option<usize>, members: Range<usize>) {
        let span = Span { shape: Arc::clone(shape), start, spent: start.spent_to(end), ample: end.is_ample(), item, members };
        self.by_shape.insert(Arc::as_ptr(shape), self.spans.len());
        self.spans.push(span);
    }

    /// Notes the copy of `span` that was made at `start`, giving the item at `item` and the members at `members`, and takes from `reading` what the read it copies took.
    pub(super) fn note_copy(&mut self, reading: &Reading<'_>, span: &Span, start: Room, item: Option<usize>, members: Range<usize>) {
        reading.spend(&span.spent);
        let copy = Span { start, item, members, ..span.clone() };
        self.by_shape.insert(Arc::as_ptr(&copy.shape), self.spans.len());
        self.spans.push(copy);
    }
}

/// A copy of an item of the scene before, as a read would have given it: the glue of a connector is the page's `Connect` rows, which the build reads again.
pub(super) fn copy_of(item: &Item) -> Item {
    Item { glue: [None, None], ..item.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers a limit could be at, and the ones round it.
    fn around(limit: usize) -> Vec<usize> {
        vec![0, 1, limit.saturating_sub(1), limit, limit + 1, limit * 2, limit * 3]
    }

    /// The room a read spent from `start` leaves: what the build takes from the shared room as it reads.
    fn left(start: Room, spent: &Spent) -> Room {
        Room {
            members: start.members + spent.members,
            vertices: start.vertices.saturating_sub(spent.vertices),
            bytes: start.bytes.saturating_sub(spent.bytes),
            visits: start.visits.saturating_sub(spent.visits),
        }
    }

    /// The rule a copy rests on: where a copy is allowed by room (`spares`), the read it copies would have left ample room, so that no limit of the page could have bound it. Checked over the
    /// numbers each limit is at, and the ones round it, together.
    #[test]
    fn a_room_that_spares_a_read_is_one_the_read_leaves_ample() {
        let mut checked = 0_u32;
        for members in around(MAX_MEMBERS) {
            for vertices in around(MAX_SHAPE_VERTICES) {
                for bytes in around(SHAPE_CONSTRUCTOR_BYTES) {
                    for visits in [0, 1, 2, 50] {
                        let spent = Spent { members: 3, vertices: 100, bytes: 5_000, visits: 1 };
                        let start = Room { members, vertices, bytes, visits };
                        if start.spares(&spent) {
                            assert!(left(start, &spent).is_ample(), "{start:?} spares {spent:?} and leaves {:?}", left(start, &spent));
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 0);
    }

    /// And the other way: a room spares a read exactly when the read leaves ample room, and the room had that much to give: a room that does not spare it is one a read of the same size could
    /// leave bound.
    #[test]
    fn a_room_spares_a_read_exactly_when_the_read_leaves_ample_room() {
        let spent = Spent { members: 3, vertices: 100, bytes: 5_000, visits: 1 };
        for members in around(MAX_MEMBERS) {
            for vertices in around(MAX_SHAPE_VERTICES) {
                for bytes in around(SHAPE_CONSTRUCTOR_BYTES) {
                    for visits in [0, 1, 2, 50] {
                        let start = Room { members, vertices, bytes, visits };
                        // Ample at the end asks one visit more than the read took (`visits > spent`), and the other limits as much as a shape could ask for: the two agree.
                        assert_eq!(
                            start.spares(&spent),
                            left(start, &spent).is_ample()
                                && start.vertices >= spent.vertices
                                && start.bytes >= spent.bytes
                                && start.visits >= spent.visits,
                            "{start:?}"
                        );
                    }
                }
            }
        }
    }

    /// A read that took the room to the limit is not ample, and one that left every limit untouched is.
    #[test]
    fn ample_means_every_limit_has_room_left() {
        let full = Room { members: 0, vertices: 1_000_000, bytes: 32 * 1024 * 1024, visits: 20_000 };
        assert!(full.is_ample());
        assert!(!Room { members: MAX_MEMBERS, ..full }.is_ample());
        assert!(!Room { vertices: MAX_SHAPE_VERTICES - 1, ..full }.is_ample());
        assert!(!Room { bytes: SHAPE_CONSTRUCTOR_BYTES - 1, ..full }.is_ample());
        assert!(!Room { visits: 0, ..full }.is_ample());
    }
}

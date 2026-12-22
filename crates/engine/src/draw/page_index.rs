//! What a drop asks of the shapes of a page, kept chunk by chunk.
//!
//! **Why.** A drop asks the highest `ID` of the page and how many shapes it holds (the new shape's `ID` and the page's limit), where the shape it made is, and whether a shape of the
//! page may be a container it falls into. Each was answered by a walk of the whole list, some by a read of each shape's cells too, so a drop cost more on every shape the page already
//! held (0.9 ms at 2,000 shapes and 17 ms at 20,000).
//!
//! **What is kept.** For each chunk of a shape list ([`diacraft_doc::SharedVec`], 64 shapes) that was asked about: the lowest and highest `ID` and the count of the shapes in it and in
//! their groups, the masters its shapes name, whether a shape of it could be a container, and a mark of each shape's name, which a drop, a paste and Change Shape ask about (
//! `names.rs`). Nothing here is a second truth: every figure is read off the chunk it is kept for, and a
//! figure that is not kept is read again.
//!
//! **Why it cannot be stale.** The index holds a `Weak` to each chunk it read. A list writes a chunk through `Arc::make_mut`, which gives a chunk that is watched by a `Weak` (or
//! shared with another copy of the document) a new allocation, and never changes it in place; nothing else reaches the shapes of a chunk to change them. While the `Weak` lives no other
//! chunk is given its allocation. So what is kept at an address is what the chunk at that address holds. Nothing is told of an edit: an undo, a redo, a command that is put back or a file
//! opened over the drawing leave the chunks the index knows as they were, and the others are read. **The walks of the model stop at [`MAX_SHAPE_DEPTH`] levels**, and one chunk can stand at
//! several depths (an ungroup, an undo, a list two documents share): what was read of a chunk is used at another depth only when nothing in it was left unread and all of it is within the
//! bound there. A chunk that reaches the bound (no file and no command nests so deep; an edit of the model can) is read again at each other depth.
//!
//! **What it costs.** The first question about a list reads every shape of it. A question after an edit reads the chunks the edit replaced (a drop replaces the last of the page's) and
//! looks the others up, one lookup for each 64 shapes.
//!
//! **Whose it is.** The session keeps one and enters it ([`InUse`]) for the time of an edit, as it does its index of the readers of the page's cells (`calc_index.rs`), and for the
//! questions it asks of a page outside one (`Session::id_floor`, `Session::page_stats`); a call with no session's index in use reads the whole list. Chunks that are gone are let go of once
//! there are twice as many entries as the last such look left. A session's index charges its table and retained chunks to the process read budget as it fills, including outside edits.
use std::sync::{Arc, Mutex, PoisonError, Weak};

use diacraft_doc::{CHUNK, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeList, ShapeRef, Sheet};
use diacraft_sheetxml::model::cost::law_bytes;
/// What the shapes of one chunk say.
#[derive(Debug)]
struct Facts {
    /// The lowest and highest `ID` among the shapes of the chunk and those inside them.
    lowest: u32,
    highest: u32,
    /// How many shapes the chunk and the groups in it hold.
    count: usize,
    /// A shape of the chunk itself has a `Relationships` cell or a `User.msvStructureType` row of its own.
    ties_or_type: bool,
    /// A shape of the chunk or inside one has a `User.msvStructureType` row of its own: of a master's list, that an instance of it may inherit one.
    typed_inside: bool,
    /// A shape of the chunk itself holds a `BeginX` of its own: it may be one-dimensional (every 1-D shape DiaCraft makes or a file holds has its ends of its own).
    ends: bool,
    /// The masters the shapes of the chunk itself name, each once.
    masters: Box<[u32]>,
    /// How many levels of shapes were read, the chunk's own the first.
    levels: usize,
    /// A group at the bound of the walks ([`MAX_SHAPE_DEPTH`]) was not looked into, here or further in: the figures are those of the depth they were read at.
    cut: bool,
    names: Box<[u64]>,
    inner: Box<[Arc<Facts>]>,
}

    fn may_name(&self, mark: u64) -> bool {
    fn names_something(&self) -> bool {
        !self.names.is_empty() || !self.inner.is_empty()
    }
}

#[derive(Debug)]
struct Entry {
    /// The chunk the facts are of: held so that its allocation is not given to another chunk, and is not changed in place.
    chunk: Weak<Vec<Arc<Shape>>>,
    /// The depth the chunk stood at when it was read: 1 for a chunk of a page's or a master's own list.
    depth: usize,
    facts: Arc<Facts>,
    fn allocation_bytes(&self) -> u64 {
    fn retain_for(&self, charge: Option<&mut Charge>) -> bool {
    fn stands_at(&self, depth: usize) -> bool {
/// The facts of the chunks read, by the address of the chunk.
#[derive(Debug)]
struct Charge {
    hold: Hold,
    /// Allocations behind the entries currently in the table.
    entries: u64,
    /// The largest allocation for the table: pruning dead entries does not shrink it.
    table: u64,
    fn inserted(&mut self, old: u64, new: u64, capacity: usize) -> u64 {
        #[cfg(test)]
        SHAPES_READ.with(|read| read.set(read.get().saturating_add(chunk.len())));
pub(crate) struct KeptPageIndex(Arc<Mutex<PageIndex>>);

// How many shapes the index has read on this thread, for the tests that hold a command to reading a page once and not once for each shape of it.
#[cfg(test)]
thread_local! {
    pub(crate) static SHAPES_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]


    use super::*;
    use crate::draw::page_mut;
                .args(["--exact", "draw::page_index::tests::a_read_reserves_only_what_the_retained_page_index_leaves", "--nocapture"])
            (self.0 % n.max(1) as u64) as usize
        }
    }
}

#[cfg(kani)]
mod kani_proofs;

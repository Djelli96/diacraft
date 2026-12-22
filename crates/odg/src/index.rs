//! Which element of the file each shape came from (the plan's shared interfaces): a save maps
//! shapes back to the elements of their page through it, and splices an edit into the element and nothing else.
//!
//! **Numbering.** The reader numbers each page's drawing shapes 1, 2, 3, ... in document order, a group before its members and members in
//! order (pre-order), and a shape takes that ordinal as its `ID`, unless its own automatic style carries a DiaCraft id (`diacraft:id`) that no
//! earlier shape on the page carries, in which case it takes that id and the numbering skips it. Every drawing
//! shape element is numbered, those this reader keeps without modelling them (a hyperlink wrapper and what it holds) included, so the numbers
//! of the others do not move when a later reader models more. A new shape takes an `ID` above the
//! page's high-water mark ([`ShapeIndex::next_id`]), which counts every number and every DiaCraft id the page holds.
//!
//! **What the index holds**: for each page of the document, in the order of `Document::pages`, where it came from ([`PageSource`]), the
//! ordinal of each modelled shape's element by `ID`, the ordinals of the elements kept unmodelled, and the high-water mark. An element kept
//! unmodelled has no shape in the model, so a writer keeps its bytes; it is not a deleted shape.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page};

/// The element a page of the document came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageSource {
    /// The `draw:page` with this ordinal among the drawing's pages, from 0.
    Page(usize),
    /// The `style:master-page` with this ordinal among the master pages, from 0: a master page holding shapes, read as a background page.
    MasterPage(usize),
}

    /// The keys of the tier-2 items of each shape that tier 3 found stale (the native outputs they rested on changed) and the reader dropped, by the shape's `ID`
    saved: Option<SavedPage>,
    /// lost its hop is written when it is not the file's (the milestone-1 rerun's). A route a save writes has no entry: the file holds the model's.
    page_id: Option<u32>,
pub(crate) struct SavedPage(pub(crate) Arc<Page>);

    pub fn has_run_colour_formula(&self, id: u32, section: Option<u32>, row: Option<u32>) -> bool {
    pub fn face_of_group(&self, group: u32) -> Option<u32> {
#[cfg(kani)]
#[cfg(kani)]
impl<T: From<(u64, u64)> + 'static> FixedHashSeed<T> {
/// An accepted local expression is matched by its exact source, cell name and shape ID.
#[cfg(kani)]
#[cfg(kani)]
/// Counted (`tests/it/memory_counted.rs`, what the model and its index keep, byte by byte and allocation by allocation), by the law the
pub(crate) const ITEM_BYTES: u64 = 64;

/// Bytes of memory a parsed tree costs for each item (element, attribute or text) in it: measured at 210 (`limits.rs`).
pub(crate) const TREE_NODE_BYTES: u64 = 210;
    /// Items of the largest tree the read parsed, as far as the read's counts say: elements, attributes and events, at most the reader's cap.
/// What a save knew of the parts it made, for a later save to find out that the index it is given is the one that goes with the bytes: the checksum
/// and the size each of `content.xml` and `styles.xml` has in the package's directory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub content: (u32, u64),
    pub styles: (u32, u64),
}

/// Where each page's shapes came from. See the [module documentation](self).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeIndex {
    pages: Vec<PageShapes>,
    cost: ReadCost,
    /// The parts of the package a save made this index for; none for an index a read made.
    fingerprint: Option<Fingerprint>,
}

#[derive(Clone, Copy, Debug)]
pub struct OriginalPackage<'a> {
    /// The file's bytes, as read.
    pub bytes: &'a [u8],
    /// The index the read gave, or the one the last save gave.
    pub index: &'a ShapeIndex,
}

impl ShapeIndex {
    pub(crate) fn push(&mut self, page: PageShapes) {
        self.pages.push(page);
    }

    /// An index of these pages, in the order of the document's, with the cost of the read it stands for.
    pub(crate) fn from_pages(pages: Vec<PageShapes>, cost: ReadCost) -> ShapeIndex {
        ShapeIndex { pages, cost, fingerprint: None }
    }

    /// The parts of the package the save that made this index wrote, when one did.
    pub(crate) fn fingerprint(&self) -> Option<&Fingerprint> {
        self.fingerprint.as_ref()
    }

    /// Notes the parts of the package this index goes with.
    pub(crate) fn with_fingerprint(mut self, fingerprint: Fingerprint) -> ShapeIndex {
        self.fingerprint = Some(fingerprint);
        self
    }

    /// What the read that made the model cost: see [`ReadCost`]. All zeros for an index no read made.
    pub fn read_cost(&self) -> &ReadCost {
        &self.cost
    }

    /// Sets what the read cost.
    pub(crate) fn set_read_cost(&mut self, cost: ReadCost) {
        self.cost = cost;
    }

    /// Records the figures of the model the read made.
    pub(crate) fn set_figures(&mut self, figures: crate::figures::Figures) {
        self.cost.figures = figures;
    }

    /// The shapes of the page at `page` in `Document::pages`.
    pub fn page(&self, page: usize) -> Option<&PageShapes> {
        self.pages.get(page)
    }

    /// The index with its entries in the order of the pages of a model whose `ID`s are `ids`: the entry of each page, found by the `ID` the index recorded for it, and an
    /// entry that holds no shape for a page the index lacks (a page the model added, whose every shape is new). A caller that goes through the index by the place of the
    /// model's pages (the engine's flattening of the shapes a save writes) reads the entry of the page it is looking at after the pages were added, taken away or put
    /// in another order. `None` when the entries already stand as the `ID`s say, and when the index does not say which page each entry is (an entry made without an
    /// `ID`): the index is then read by place, as it always was.
    pub fn aligned_to(&self, ids: &[u32]) -> Option<ShapeIndex> {
        let same = ids.len() == self.pages.len() && self.pages.iter().zip(ids).all(|(entry, id)| entry.page_id() == Some(*id));
        if same || self.pages.iter().any(|entry| entry.page_id().is_none()) {
            return None;
        }
        let mut places: HashMap<u32, usize> = HashMap::with_capacity(self.pages.len());
        for (at, entry) in self.pages.iter().enumerate() {
            if let Some(id) = entry.page_id() {
                places.entry(id).or_insert(at);
            }
        }
        let pages = ids
            .iter()
            .map(|id| match places.get(id).and_then(|at| self.pages.get(*at)) {
                Some(entry) => entry.clone(),
                None => PageShapes::new(PageSource::Page(usize::MAX)).with_page_id(*id),
            })
            .collect();
        Some(ShapeIndex { pages, cost: self.cost, fingerprint: None })
    }

    /// Gives the entry at `at` the `ID` of the page of the model it stands for.
    pub(crate) fn set_page_id(&mut self, at: usize, id: u32) {
        if let Some(page) = self.pages.get_mut(at) {
            page.page_id = Some(id);
        }
    }

    /// **Holds the pages of `doc` as the pages the save was given**, in place of the ones the entries were made with: the model writer splices a copy of its caller's
    /// drawing with what DiaCraft's document file carries taken out of its pages (a VSDX page's relationship, part name, attributes and elements), and its caller saves **its own** drawing next, which
    /// a read of the file gives back whole. Held as the copy, every page of a VSDX drawing saved as an `.odg` was "not that page" to the next save, which wrote it again as a new page, with no edit made.
    /// Each entry that holds a page takes the page of `doc` at its place when that page has the entry's `ID`; any other entry is left as it is. One look at each entry, and no copy.
    pub(crate) fn hold_pages_of(&mut self, doc: &Document) {
        for (entry, page) in self.pages.iter_mut().zip(doc.pages.iter()) {
            if entry.saved.is_some() && entry.page_id == Some(page.id) {
                entry.saved = Some(SavedPage(Arc::clone(page)));
            }
        }
    }

    /// How many pages the index holds: as many as the document.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// The ordinal of the element of shape `id` on the page at `page`, from 1 in the page's document order.
    pub fn ordinal(&self, page: usize, id: u32) -> Option<u32> {
        self.page(page)?.ordinal(id)
    }

    /// The page's high-water mark: no shape on it has a larger `ID`.
    pub fn high_water(&self, page: usize) -> Option<u32> {
        self.page(page).map(PageShapes::high_water)
    }

    /// The `ID` a new shape on the page takes: one above the high-water mark, or `None` past `u32::MAX` or for a page the index does not
    /// hold.
    pub fn next_id(&self, page: usize) -> Option<u32> {
        self.high_water(page)?.checked_add(1)
    }
}

/// A package as it was read, for a save that splices an edit into it (the plan's shared interfaces; the writer is).
#[cfg(test)]
mod tests {
    use super::*;
}

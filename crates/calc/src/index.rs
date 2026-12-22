//! **Why.** To say which cells an edit reaches, [`crate::affected`] needs, for a cell, the cells that read it through another sheet (a qualified
//! reference, a function that carries a point between frames, a `Connect` row), the cells that read what their text does not name, and the cells whose
//! reference finds no sheet. Those are found by asking every formula of the page whether it reads beyond its own sheet, which an edit of one shape of
//! twelve thousand (168,000 formulas, 1.6 million small objects of the model) did again for every edit, and which was nine tenths of the work of the
//! edit (measured it with a profiler). The answer for a formula does not change when another shape is edited, so the **graph is kept**: it is
//! made once for a page, and an edit finds the shapes it replaced, by pointer, and puts right what it read of those and nothing else.
//!
//! **What is kept.** A [`ReaderIndex`] holds the graph of the page the last edit was on, the page it was made for (the allocation, held, so that a pointer to
//! it is never another page's), and what the graph reads of the rest of the document: the masters, the styles and the names of the pages. For each sheet that
//! reads beyond itself it holds what the sheet put in the graph, so that the sheet's old entries can be taken out when its formulas change. A page with no
//! formula that reads beyond its sheet holds an empty graph, and a document that reads none is held for nothing. **Beside it** (F40) it holds
//! the graphs of the pages a change reached through a cell that names a page (`Pages[..]`), each made when a change first reached a cell of the page and kept in step
//! the same way, up to [`MAX_KEPT_PAGES`]; and the listing of the sheets of every page that name a page, which `pages.rs` makes and keeps.
//!
//! **How it is brought up to date** ([`ReaderIndex::sync`]), whatever the edits since it was made (a command's edit, its undo, a redo, a file opened over
//! the one it was made for):
//!
//! * the page, the masters, the styles and the names of the pages are looked at by pointer first (an edit copies only what it writes), and the shapes
//!   of the page are walked beside the shapes the graph was made for, **skipping every list and every shape that is the same allocation**. The walk costs
//!   what the edit replaced, a chunk of 64 shapes and the shape;
//! * a shape that is the same shape in the same place (its `ID`, names, kind and master links are as they were) whose sheet is another allocation is
//!   **a replaced sheet**; anything else that differs (a shape added among the others or in a group, taken out, moved, given another master or another name,
//!   a master, a style or a page name changed, the `Connect` rows) is **a change the graph does not follow**, and it is made again whole, as every edit made it
//!   before;
//! * **shapes added at the end of the page** (a drop, a paste, a copy) are classified, each with its members, after the others: a walk of the
//!   page lists them last, so a reference that found a sheet finds the same one, and the sheets with a reference that found none are classified again, since
//!   it may name one of them. A `Connect` row that named no shape of the page may name one of them too, and the graph is then made again whole. A drop used
//!   to make the graph again whole, so that each drop on a page cost a walk of every formula of it, and the drops of a chart each more than the one before;
//! * a replaced sheet whose formulas are as they were (an edit that writes values: a move, a fill, the results of a recalculation) changes nothing
//!   in the graph. One whose formulas changed is classified again, and its old entries are taken out first;
//! * a replaced sheet that gained, lost or retyped a row or a section changes what a reference to a row of it may be spelled as, so the sheets that read
//!   it through another are classified again too. They are found by the keys of that sheet, which the graph lists by sheet.
//!
//! **The same graph a walk would have made.** Entries are kept in the order a walk of the whole page lists them (the sheets in the order of
//! `walk_page`, the cells of a sheet in the order of its formulas, the inherited formulas after them, the `Connect` rows after all), so that the cells an
//! edit reaches are handed out in the order they always were. `affected/oracle.rs` keeps the walk this replaced, and the tests hold the two to the same
//! cells, in the same order, over generated pages and edits.
//!
//! **What it costs, and what it is charged.** The graph is charged as the walk charged it, each entry by the same figure, to the budget of the commit
//! that makes it; a commit that uses a graph that is kept is charged the whole graph first ([`ReaderIndex::held_bytes`]), so a graph that was made
//! within a budget is within it again. What the engine's session holds of it is counted with the session's (`Session::held_memory`). A graph that is more
//! than [`MAX_KEPT_BYTES`] is not kept, and the next edit makes it again. A budget that runs out while a graph is made or brought up to date leaves none.
use crate::affected::{Found, Key, KeyCell, MasterCross, Reader, classify_sheet, pose_keys};
use crate::changes::{KnownShapes, SectionFormulas, each_own_cell, each_section_cell, end_cells};
use crate::eval::Evaluator;
use crate::pages::PageLinks;
/// What the tests count of the paths a graph is brought up to date by, so that a property test can say it went down every one of them.
#[cfg(test)]
pub(crate) mod tally {
    pub fn bump(counter: &'static LocalKey<Cell<u64>>) {
        counter.with(|c| c.set(c.get() + 1));
    }

}
    ord: u64,
    members_only: bool,
    dangling: bool,
    bytes: u64,
}

/// The readers of one page: see the module documentation.
    connects_unfound: HashSet<u32>,
}

impl Graph {
    /// Puts what a sheet found in the graph.
    fn install(&mut self, sheet: &SheetRef, found: Found) {
    fn install_connects(&mut self, (found, unfound): (Found, HashSet<u32>)) {
    fn remove(&mut self, sheet: &SheetRef) -> u64 {
    /// Whether [`Graph::readers_into`]'s places by sheet are the keys of `cross`, each once: what the tests hold a graph kept through edits to.
    #[cfg(test)]

    /// The sheets that read a cell of `target` through another sheet's formula (not by a `Connect` row, which names no row): the keys on `target` are looked up, and no other.
    fn readers_into(&self, target: &SheetRef) -> Vec<SheetRef> {
struct Built {
    pages: SharedVec<Arc<Page>>,
    graph: Graph,
}

    fn make(ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>) -> Option<Built> {
    fn bring_up_to_date(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>) -> bool {
        if Arc::ptr_eq(&self.page, page) && self.same_environment(doc) {
            #[cfg(test)]
            tally::bump(&tally::SAME_PAGE);
        let Some(appended) = replaced_or_appended(&self.page.shapes, &page.shapes, owner, &mut replaced, ev) else { return false };
        let added = match appended {
            0 => HashSet::new(),
            _ => match added_ids(&page.shapes, page.shapes.len().saturating_sub(appended), ev) {
                Some(added) => added,
                None => return false,
            },
        };
        let mut note = |sheet: SheetRef, again: &mut Vec<SheetRef>| {
            if known.insert(sheet.clone()) {
                again.push(sheet);
            }
        };
        if appended > 0 {
            #[cfg(test)]
            tally::bump(&tally::APPENDED);
                note(sheet, &mut again);
            }
        }
        for r in &replaced {
            if !same_rows(&r.was, &r.now) {
                #[cfg(test)]
                tally::bump(&tally::ROWS_CHANGED);
                for reader in self.graph.readers_into(&r.sheet) {
                    note(reader, &mut again);
                }
            }
            match same_formulas(ev, &r.was, &r.now) {
                Some(true) => {
                    #[cfg(test)]
                    tally::bump(&tally::VALUES_ONLY);
                }
                Some(false) => note(r.sheet.clone(), &mut again),
                None => return false,
            }
        }
        for sheet in &again {
            #[cfg(test)]
            tally::bump(&tally::RECLASSIFIED);
        // The shapes added, each with every member: their entries go after the others', where a walk of the page lists them.
        #[cfg(test)]
        tally::bump(&tally::PUT_RIGHT);
        !ev.ctx.stats.budget_exhausted
    }
}
/// The most pages whose graphs are kept at once beside the one an edit is on: the pages a change reached through a `Pages[..]` reference, which a later edit reaches again.
pub const MAX_KEPT_PAGES: usize = 256;

/// The readers of the cells of the pages an edit reaches, kept from one edit to the next: see the module documentation. A new one holds nothing and the first commit
/// together past [`MAX_KEPT_PAGES`] or [`MAX_KEPT_BYTES`], the page of the edit last, so a document with no formula that names a page keeps what it always did.
                #[cfg(test)]
                tally::bump(&tally::GIVEN_UP);
            }
        }
        if built.is_none() && !ev.ctx.stats.budget_exhausted {
            #[cfg(test)]
            tally::bump(&tally::MADE);

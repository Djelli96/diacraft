//! The cells of other pages that read an edit (gap F40; for the rest).
//!
//! **The gap.** The graph of the readers of a page's cells ([`crate::ReaderIndex`], `index.rs`) is made for one page, the page an edit is on, so a cell of page 2 that names a cell of
//! page 1 (`Pages[Page-1]!Sheet.10!Width`) is found by no write to the cell it reads, and kept the value it had until its own page was worked out. A graph of every page would fix that, and
//! is not affordable: a document of a hundred pages of twelve thousand shapes would walk and classify a million and a half formulas to answer the first edit.
//!
//! **What is kept instead** is [`PageLinks`]: for each page, the sheets that hold a formula that names a page (a `Pages[..]` before a reference), and **which page names they use**
//! ([`Designator`]), found by a walk that looks at the text of each formula and at the tree of those that may matter, a step each. It holds no cell and **resolves nothing**: what a
//! `Pages[Site-2]!Sheet.9!EndY` reaches is decided when it is asked, against the document as it is then (a shape added before the one it names moves its place, a page renamed leaves the
//! name, and a reader is never left reading where a shape was). A document of one page has none for its pages, and one whose formulas name no page holds an empty list for each page and
//! costs a pointer comparison for each page to a commit that finds the pages as they were.
//!
//! **What else the listing holds**, so that no formula that can read a page is left out:
//!
//! * **the sheets no page holds**: the document's sheet, each style's, each master's page sheet and the shapes of each master. A cell of those that names a page is a reader as any is, and
//!   it is worked out when the cell it reads changes. They are kept by the allocation of what they were made for, put right for the master or the style an edit replaced and no other;
//! * **the formulas an instance inherits** from a master shape that names a page: the instance's sheet is listed with the names its master shape holds, so the instance reads the page
//!   through the formula it inherits as it reads one of its own. **Each instance is charged for each name it inherits** (a place in the index of names for each: the names are shared, the places are
//!   not), so that the memory of a listing is what it is charged, and a master that names thousands of pages with thousands of instances ends the commit as out of memory before the index is built. This is looked at only for a drawing in which some master shape names a page, and a page's listing made before the
//!   masters changed in that way is made again ([`LinkGlobal::epoch`]);
//! * **the formulas that read at run time** (`EVALTEXT`, `EVALCELL`): their text does not say which page they read, so a sheet that holds one is read as **naming every page** ([`Named::wild`]),
//!   and its cells that read at run time are worked out once, after the first change to a cell of any page ([`PageLinks::wild_readers`]). The other calls whose reads the text does not name
//!   (`LISTSHEETREF`, `CONTAINERSHEETREF` and the like) read the shapes of their own page, which the rule of the page already follows;
//! * **the formulas that read the list of pages** (`PAGENAME()`, `PAGENUMBER()`, `PAGECOUNT()`, `BKGPAGENAME()`): no name in their text, and no change to a cell reaches them, but a page
//!   renamed, added, taken away, moved or made a background does ([`Named::list`], [`PageNames`]). A page that is **only renamed** gives another reading to `PAGENAME()` and `BKGPAGENAME()` and not to
//!   `PAGENUMBER()` or `PAGECOUNT()`, which read the order of the pages ([`ListReads`]), so the value one of those holds is kept.
//!
//! **What else it holds**, so that the last of the cells that read what a commit worked out is found:
//!
//! * **the sheets that name a sheet no page holds** (`TheDoc!`, `Styles!Name!`, `Masters[Name]!`: [`Unpaged`], and [`Target`] for what a change is read through): a cell of the document's sheet, of a
//!   style or of a master (or its shapes) that a commit worked out is read by those sheets **on every page**, found by the listing as the cells that name a page are, and classified for the commit
//!   ([`CrossMap::make`]) when first asked. A sheet of the commit's own page is answered by that page's graph and left out of the answer ([`PageLinks::naming_unpaged`]);
//! * **the formulas a sheet inherits from a style**: a cell a sheet holds as `Inh` whose formula the chain finds on a style is that formula, worked out on the sheet. [`StyleReach`] says which styles hold a
//!   formula the listing or the graph looks at (and which are based on one), and [`style_given`] asks a sheet for its inherited cells **only if a link of the sheet (or of its master shape) names such a
//!   style**, a step each, so a drawing whose styles hold none asks nothing of any sheet. The listing of a page made before a style changed is made again ([`LinkGlobal::epoch`]) when a style gave a sheet such a
//!   formula before the change or does after it, and a sheet given another link is classified again (`index::same_formulas`).
//!
//! **How it is kept up to date** ([`PageLinks::sync`]), whatever the edits since it was made: a page is looked at by pointer first, and a page that is another allocation than the one it was
//! made for is put right by what the edit replaced (the shapes of the page are walked beside the shapes the list was made for, skipping every list and every shape that is the same allocation, as the
//! reader index does, `index::replaced_in`); a sheet that was replaced and whose formulas are as they were (an edit that writes values: a move, a fill, the results of a recalculation) changes
//! nothing in it; a page whose shapes are not the same shapes in the same places (one added, taken out, moved) is made again whole, as the graph of a page is.
//!
//! **How it is used** ([`crate::affected`]): when a cell changes, the cells that read it on other pages are the readers in the sheets that name its page. Those sheets are classified when
//! first asked, for one commit, by the classification of a page's graph (`affected::classify_sheet`), and the entries that name a cell of the page are what [`CrossMap`] keeps. A formula the
//! listing does not name is a formula that names no page: **no formula that names no page reads another page** but the ones the list above says. When the pages themselves change, [`PageNames`]
//! says which names found another page (or none) and [`PageLinks::readers_naming`] the cells that name them, which [`commit_changed_across`] works out in the one commit.
//!
//! **What reads what this does not hold**: a cell that reads a style's or a master's cell by taking its value is found from the cell that changed, by the sheets that take it
//! (`heirs.rs`), and a master or a style renamed, added or taken away is a change of the names a formula finds it by, whose readers a walk finds ([`crate::PartNames`], `parts.rs`), as a page's is
//! ([`PageNames`]).
//!
//! **Not followed.** A string a cell holds and another reads **as a formula** (a text converted to a number) is read where it is found.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Links, Master, Owner, Page, ShapeRef, Sheet, SheetRef, Source, Style};
use diacraft_formula::{Call, Expr, Formula, Index, Qualifier};

use crate::affected::{Found, Key, MasterCross, Reader, classify_sheet, page_of, reaches_beyond_own_sheet};
use crate::changes::{Changes, SectionFormulas, each_formula};
use crate::commit::{CommitReport, commit_changed_with};
use crate::eval::{Budget, EvalCtx, EvalOptions, EvalStats, Evaluator};
use crate::index::{ReaderIndex, Replaced, replaced_in, same_formulas};
use crate::parts::PartNames;
use crate::recalc::{walk_master, walk_page};
use crate::rules::{self, KEY_BYTES};
    fn of(index: &Index) -> Designator {
    fn naming(page: &Page) -> Vec<Designator> {
    doc: bool,
    styles: bool,
    masters: bool,
}

impl Unpaged {
    /// Every sheet no page holds.
    const ALL: Unpaged = Unpaged { doc: true, styles: true, masters: true };

    fn any(self) -> bool {
        self.doc || self.styles || self.masters
    }

    fn or(self, other: Unpaged) -> Unpaged {
    fn and(self, other: Unpaged) -> Unpaged {
    names: Arc<[Designator]>,
    /// A formula calls `EVALTEXT` or `EVALCELL`: it works a text out as a formula, which may name any page. The sheet is read as naming every page.
    wild: bool,
    /// A formula calls `PAGENAME`, `PAGENUMBER`, `PAGECOUNT` or `BKGPAGENAME`: it reads the list of pages with no name in its text, the names of the pages or their order.
    list: ListReads,
    /// A formula names the document's sheet, a style's or a master's.
    unpaged: Unpaged,
}

impl Named {
    fn is_empty(&self) -> bool {
    fn bytes(&self) -> u64 {
    fn masked(self, gates: Unpaged) -> Named {
    fn with(&self, other: &Named) -> Named {
struct ListReads {
    names: bool,
    order: bool,
    fn any(self) -> bool {
    fn or(self, other: ListReads) -> ListReads {
    fn of(call: &Call) -> ListReads {
    fn is_changed_by(self, changed: ListReads) -> bool {
/// **The formulas a sheet inherits from a style** (as the ones it inherits from a master shape are): a cell the sheet holds as `Inh` whose formula the chain finds on a style is that formula,
    fn of(ev: &mut Evaluator<'_, '_>) -> StyleReach {
struct Gather {
    fn add(&mut self, one: &Named) {
    fn done(self) -> Named {
/// The cells of a sheet whose formulas (held, or given by a style) read something the listing looks for, each with what it reads: found by the walk of [`scan_sheet`], for the readers of a change to the pages.
struct Inherits {
    shapes: HashMap<SheetRef, Named>,
    gates: Option<Unpaged>,
}

type MasterShapes = Inherits;

impl Inherits {
    fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    fn get(&self, sheet: &SheetRef) -> Option<&Named> {
        self.shapes.get(sheet)
    }
}

struct LinkPage {
    page: Arc<Page>,
    sheets: Vec<Entry>,
    /// What the entries are charged, as accounted.
    bytes: u64,
    /// The listing of the master shapes the instances were looked at under ([`LinkGlobal::epoch`]).
    epoch: u64,
}

    fn make(ev: &mut Evaluator<'_, '_>, doc: &Document, page: &Arc<Page>, masters: &MasterShapes, epoch: u64) -> Option<LinkPage> {
    fn bring_up_to_date(&mut self, ev: &mut Evaluator<'_, '_>, page: &Arc<Page>, masters: &MasterShapes) -> Update {
struct Part<T> {
    part: Arc<T>,
    sheets: Vec<Entry>,
    bytes: u64,
}

impl<T> Part<T> {
    fn new(part: &Arc<T>) -> Part<T> {
    fn add(&mut self, ev: &mut Evaluator<'_, '_>, entry: Option<Entry>) -> bool {
/// The sheets no page holds, in the listing: the document's sheet, each style's, each master's page sheet and its shapes. See the module documentation.
#[derive(Debug, Default)]
struct LinkGlobal {
    sheet: Option<Part<Sheet>>,
    styles: HashMap<u32, Part<Style>>,
    masters: HashMap<u32, Part<Master>>,
    /// The master shapes that name something, for the instances that inherit from them, and which sheets no page holds a chain can change ([`Inherits`]).
    master_shapes: MasterShapes,
    /// Whether some style held a formula the listing looks at ([`StyleReach`]) when the styles were last put right.
    epoch: u64,
    /// What the entries are charged, as accounted.
    bytes: u64,
    fn sync(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document) -> Option<bool> {
        let mut changed = false;
        let none = MasterShapes::default();
        if !self.sheet.as_ref().is_some_and(|held| Arc::ptr_eq(&held.part, &doc.sheet)) {
            changed = true;
        }
        let mut seen: HashSet<u32> = HashSet::new();
        let mut styles_replaced = false;
        // **A formula a shape inherits from a style**: the listing of a page holds, for a shape, what the formulas it gets from a style name, which an edit of a style (or of what it is based on)
        // changes without the page's own sheets changing. A page's listing made under the styles as they were is made again, when a style gave a sheet a formula that is looked at before the edit
        // or does after it (a drawing whose styles hold none has nothing to put right).
            changed = true;
        }
    /// The entries of the sheets no page holds, in the order of the document: its sheet, the styles, the masters.
    fn each_entry<'a>(&'a self, doc: &'a Document, mut f: impl FnMut(&'a Entry)) {
/// The sheets that name a page, for every page of a document and the sheets no page holds, kept from one edit to the next: see the module documentation.
    of_masters: Vec<SheetRef>,
    out: Vec<Reader>,
/// pages makes it from the document before and the one after** ([`PageNames::between`]) and puts it in [`Changes::page_names`], and [`commit_changed_across`] works out the cells that name them.
    names: Vec<Designator>,
    list: ListReads,
}


#[cfg(test)]
mod tests;

/// **A change to the pages themselves** ([`Changes::page_names`]) is turned into the cells that name them first ([`PageLinks::readers_naming`], in the budget of the call), and they are worked out
            let mut ev = Evaluator::new(&*doc, &mut ctx);
                index.sync_links_for_pages(&mut ev, &*doc);
                readers.extend(crate::parts::readers(&mut ev, &changes.part_names));
            }
            readers
        };
        probe = ctx.stats;
        crate::work::stepped(probe.steps);
            return CommitReport { stats: probe, ..CommitReport::default() };
        }
        if only_names && let Some(first) = more.reread.iter().find_map(|(sheet, _)| page_of(sheet)).filter(|first| doc.page(*first).is_some()) {
            page = first;
        }
        named = Some(more);
        let mut ev = Evaluator::new(&*doc, &mut ctx);
        index.sync_links(&mut ev, &*doc);
    if readers.is_empty() || ctx.stats.budget_exhausted {
    // And not for being on the list.

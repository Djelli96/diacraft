//! The readers of the cells of a page, kept from one edit to the next.
//!

/// The most a graph that is kept may be charged, as accounted: past it the graph is made again by each edit, as it was before it was kept. A figure
/// to bound what a session holds of it, about 125,000 entries (each is held for far less than the 512 bytes it is charged).
pub const MAX_KEPT_BYTES: u64 = 64 << 20;

/// What a page's graph is ordered by: the phase in the high half and the place in the low. The formulas of the sheets are phase 0, in the order
/// of the walk of the page; the `Connect` rows are phase 1, after every sheet.
const PHASE_SHIFT: u32 = 32;

/// that is given it makes the graph.
///
/// **One page's graph is the rule and others are the exception**: the page an edit is on has its graph made and kept, as it always had; a page that a change
/// reaches through a formula that names it (`pages.rs`) has its own made when the change first reaches a cell of it, and kept in step with the edits since the same way. They are let go of
#[derive(Debug, Default)]
pub struct ReaderIndex {
    built: HashMap<u32, Built>,
    /// The page the last commit was for: its graph is the last to go.
    primary: Option<u32>,
    /// The sheets that name a page, for every page (`pages.rs`).
    pub(crate) links: PageLinks,
    /// What [`crate::changes_between_with`] remembers of the page's shapes between one call and the next.
    known: KnownShapes,
}

impl ReaderIndex {
    /// An index that holds nothing.
    pub fn new() -> ReaderIndex {
        ReaderIndex::default()
    }

    /// What the graphs kept are charged, as accounted (`0` when none is kept): what a session counts of them, and what a commit that uses one is charged first.
    pub fn held_bytes(&self) -> u64 {
        self.built.values().map(|b| b.graph.bytes).fold(self.links.bytes, u64::saturating_add)
    }

    /// Lets the graphs go, and what is remembered of the page's shapes.
    pub fn clear(&mut self) {
        self.built.clear();
        self.primary = None;
        self.links.clear();
        self.known = KnownShapes::default();
    }

    /// What `changes_between_with` remembers of the page's shapes.
    pub(crate) fn known_shapes(&mut self) -> &mut KnownShapes {
        &mut self.known
    }

    /// Brings the graph to the state of page `page_id` of `doc` and gives it, made again whole if it was not for this page or changed in a way it does not
    /// follow. The graph is charged to the commit's budget (what it held, then what the work of this edit adds). `None`, and no graph kept, when the budget
    /// ran out or the page is not there. This is the page the commit is for.
    pub(crate) fn sync(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, page_id: u32) -> Option<&Graph> {
        self.primary = Some(page_id);
        self.sync_page(ev, doc, page_id);
        self.graph_of(page_id)
    }

    /// The graph of `page_id` as it was last brought up to date, if one is kept.
    pub(crate) fn graph_of(&self, page_id: u32) -> Option<&Graph> {
        self.built.get(&page_id).map(|b| &b.graph)
    }

    /// Brings the listing of the sheets that name a page to the state of `doc` (`pages.rs`).
    pub(crate) fn sync_links(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document) {
        self.links.sync(ev, doc, false);
    }

    /// [`ReaderIndex::sync_links`] for a change to the pages themselves: the sheets of a drawing of one page are listed too, since a page deleted down to one leaves cells that name a page
    /// that is not there.
    pub(crate) fn sync_links_for_pages(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document) {
        self.links.sync(ev, doc, true);
    }

    /// [`ReaderIndex::sync`] for any page: whether its graph is kept, up to date.
    pub(crate) fn sync_page(&mut self, ev: &mut Evaluator<'_, '_>, doc: &Document, page_id: u32) -> bool {
        let kept = self.built.remove(&page_id);
        let Some(page) = doc.pages.iter().find(|p| p.id == page_id).map(Arc::clone) else { return false };
        let mut built: Option<Built> = None;
        if let Some(mut old) = kept {
            if !ev.ctx.hold_bytes(old.graph.bytes) {
                return false;
            }
            if old.bring_up_to_date(ev, doc, &page) {
                built = Some(old);
            } else {
                // Given up: what the commit was charged for the graph is given back, and the graph that is made again is charged afresh.
                ev.ctx.release_bytes(old.graph.bytes);
            built = Built::make(ev, doc, &page);
        }
        match built {
            Some(kept) => {
                self.built.insert(page_id, kept);
                true
            }
            None => false,
        }
    }

    /// Ends a commit: graphs that are more than [`MAX_KEPT_BYTES`] or [`MAX_KEPT_PAGES`] are let go of.
    pub(crate) fn finish(&mut self) {
        self.finish_within(MAX_KEPT_BYTES);
    }

    /// [`ReaderIndex::finish`] for graphs that may be `most` bytes: the pages other than the commit's go first, then its own.
    pub(crate) fn finish_within(&mut self, most: u64) {
        if self.built.len() > MAX_KEPT_PAGES || self.held_bytes() > most {
            let primary = self.primary;
            self.built.retain(|id, _| Some(*id) == primary);
        }
        if self.held_bytes() > most {
            self.built.clear();
            self.links.clear();
        }
    }
}
/// The place of the `ordinal`-th formula of a sheet in a walk of the page.
pub(crate) fn walk_ord(ordinal: u32) -> u64 {
    u64::from(ordinal)
}


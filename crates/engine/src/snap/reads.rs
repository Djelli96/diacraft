//! The pages a session keeps read for the snap (the review), and the counts of the work a thread does reading them.
//!
//! **Why.** A snapped command (a release, an arrow key, a turn, a resize, a drop) used to read the page for itself: the guides and the grid, then, on its first query, the index of
//! the page's shapes and the targets the library is given. On a page of 10,000 shapes that is 240 milliseconds on the thread that runs the command, against 10 for the same
//! move with no snap (the review's measurement). The window makes the index and the targets off its own thread (`ui-egui` `snap_reader.rs`), so what the commands need is to
//! **find that read, and not make it again.**
//!
//! **What is kept.** A [`SnapPage`] with the index and the target set the reader left on it, **one for each page**, keyed by the document's revision ([`crate::Session::revision`]),
//! the page, and the document's Snap and Glue settings (the options that decide which targets a query reads). An edit moves the revision, so the read is no longer
//! the document's and is dropped the next time it is asked for; undo and redo, a new document and an opened file move it too. **A read taken while a command runs is never kept**:
//! a command that fails puts the revision back, and the revision it reached on the way may be reached again by another document.
//!
//! **Who makes it and who finds it.** [`crate::Session::snap_page`] makes the read and keeps it: the window asks for it when a gesture begins, and its reader's thread makes the index
//! and the targets on that very read. A command looks with [`crate::Session::kept_snap_page`] and, **finding none (a cold page), reads as it did before**: correct, and slower. A
//! command that finds a read the reader is still working on waits for the reader's work (the index is made once, whoever asks first), which is no longer than making it itself.
//!
//! **What it costs in memory** is charged: [`SnapPage::held_bytes`] counts the index and the target set, the cache holds **about** [`MAX_KEPT_BYTES`] of them and drops the page used
//! longest ago when the sum is over. It is an estimate counted by the number of entries, at prices **measured from the process's resident memory** (the first
//! prices were 2.4 times too low) and rounded up, not the allocator's figure. **"About"**: the sum is checked when a read is kept and when one is found, and a read grows after it
//! is kept (the window's reader makes the index and the targets then), so between two asks the sum may pass the cap by what one page of [`super::index::MAX_INDEXED`] shapes comes to
//! (about 19 MiB for the review's page of 10,000 turned stock shapes), and no more: the reader works on the page being dragged, and one page is asked for at a time. A new or opened
//! drawing drops every read ([`PageReads::clear`]).
//!
//! **To check the prices** when they change (the object, point and line prices of `adapter.rs`, the index's of `index.rs`): the gate holds each price and the sum of a page's parts by
//! pure counts (`each_price_of_a_set_of_targets_is_pinned_and_they_add_up` and its fellows), which do not depend on the allocator. What a page really holds is measured by four
//! tests that are **ignored** because a process's resident memory is the allocator's (the charge over the memory held of turned stock shapes is 1.26 here, and 1.05 with
//! `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`): from the repository, with the engine's lib tests under nextest,
//! `cargo nextest run -p diacraft-engine --lib --run-ignored only --no-capture -E 'test(/snap::reads::tests::(measure_|a_page_of_.*in_memory)/)'` runs all four. The two named
//! `measure_...` print the bytes a shape (`SNAP_MEASURE_KIND` 0 to 3 chooses the kind of page and `SNAP_MEASURE_N` the number of shapes; the kinds are in `measured_doc`) and the
//! two named `a_page_of_..._in_memory` assert that the charge of a page is over what it holds. Set the prices from the first, and see the second two pass.
//!
//! **Counts.** [`counts`] says, for the calling thread, how many pages were read, how many indexes and target sets were built and how many reads were found: a test holds the work of
//! the thread that runs a command to a number, never to a time (the counters are per thread, so the reader's thread is not the window's).

use std::cell::Cell;
use std::sync::{Arc, Mutex, MutexGuard};

use diacraft_doc::Document;

use super::{DEFAULT_ZOOM, Edges, Extras, Hovered, OwnFrame, Query, Rect, SnapPage, SnapSettings, Subject, Turn, Use, hover, snap_ext, snap_turn};

/// About the most bytes the kept reads of a session hold in all (checked when a read is kept or found: see the module's "about"). A page of [`super::index::MAX_INDEXED`] shapes is
/// about 19 MiB by [`SnapPage::held_bytes`] (the review's page of 10,000 turned stock shapes, at the measured prices), so three of them fit and a drawing of several big pages keeps the
/// ones in use and none of the rest.
pub const MAX_KEPT_BYTES: usize = 64 * 1024 * 1024;

thread_local! {
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { page_reads: 0, index_builds: 0, target_builds: 0, kept_found: 0, kept_missing: 0, drops: 0, room_reads: 0 }) };
}

/// What a thread has done reading pages for the snap since [`reset_counts`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Pages read (`SnapPage::read`: the guides and the grid).
    pub page_reads: usize,
    /// Indexes of a page's shapes built (the 10 to 20 microseconds a shape).
    pub index_builds: usize,
    /// Target sets built for the library (every line of every indexed shape, sorted).
    pub target_builds: usize,
    /// Times a command looked for the kept read of its page and found it, and times it found none and read the page itself.
    pub kept_found: usize,
    pub kept_missing: usize,
    /// Drops made on a copy of the document to find the shape a master's drop makes (`snap::drop_preview`: the window's ghost and the places it is pulled by, U49).
    pub drops: usize,
    /// Reads of a page's containers for the dynamic grid inside them (`snap/rooms.rs`): one for a page read that is asked, whatever the moves.
    pub room_reads: usize,
}

/// What a drag will ask of its page: which kind of query it makes. A subject with sides of its own turned off the page's axes (`framed`) is told the guides that lie along no axis
/// too, so its set of targets is not the one of a subject without.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The box of shapes that move (or of a shape dropped, or of a text box) is snapped.
    Box { framed: bool },
    /// A resize's edges.
    Edges { framed: bool },
    /// A point: a drawing tool's, or the end of a connector.
    Point(Use),
    /// A turn by the rotation handle.
    Turn,
}

/// Makes `page` ready for the queries of `kind` by the shapes `moving` (sorted, each once): **one query whose answer is thrown away**, at the origin where a box of no size is near
/// nothing. The library's index and the target set live on the shared [`SnapPage`] and are keyed as a query keys them (the shapes that move, whether shapes are read, whether the
/// subject has sides of its own), so the queries that come after, by a window's drag or by the command that sends its release, find them made. It is the work of the window's reader
/// thread (`ui-egui` `snap_reader.rs`), and of a test that makes a page ready as the window does.
/// One kept read.
struct Entry {
    page: u32,
    revision: u64,
    settings: SnapSettings,
    read: Arc<SnapPage>,
    /// The tick of the last time it was asked for, for the one used longest ago to go first.
    used: u64,
}

#[derive(Default)]
struct Kept {
    entries: Vec<Entry>,
    clock: u64,
}

/// The reads a session keeps: at most one for each page, and at most `cap` bytes of them by [`SnapPage::held_bytes`].
pub struct PageReads {
    cap: usize,
    kept: Mutex<Kept>,
}

impl PageReads {
    /// A cache that holds at most `cap` bytes (the engine's is [`MAX_KEPT_BYTES`]; a test gives a small one to see what goes).
    pub fn with_cap(cap: usize) -> PageReads {
        PageReads { cap, kept: Mutex::new(Kept::default()) }
    }

    /// The lock, taken even when a thread panicked holding it: what it guards is a list of reads, each of which is whole or not there.
    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The read of `page` kept for this revision and these settings. **A kept read for the page of another revision or settings is dropped here**: the page has one entry, and an
    /// edit has made the old one of no use.
    pub fn get(&self, revision: u64, page: u32, settings: &SnapSettings) -> Option<Arc<SnapPage>> {
        let mut kept = self.lock();
        let at = kept.entries.iter().position(|e| e.page == page)?;
        let current = kept.entries.get(at).is_some_and(|e| e.revision == revision && e.settings == *settings);
        if !current {
            kept.entries.swap_remove(at);
            return None;
        }
        kept.clock = kept.clock.saturating_add(1);
        let clock = kept.clock;
        let entry = kept.entries.get_mut(at)?;
        entry.used = clock;
        let read = Arc::clone(&entry.read);
        // The read may have grown since it was kept (the reader makes its index after the window has it): charged again, whoever is asked.
        trim(&mut kept, self.cap);
        Some(read)
    }

    /// Keeps `read` as the read of `page` for this revision and these settings, in place of the one the page had, and drops what is over the cap.
    pub fn keep(&self, revision: u64, page: u32, settings: SnapSettings, read: Arc<SnapPage>) {
        let mut kept = self.lock();
        kept.entries.retain(|e| e.page != page);
        kept.clock = kept.clock.saturating_add(1);
        let used = kept.clock;
        kept.entries.push(Entry { page, revision, settings, read, used });
        trim(&mut kept, self.cap);
    }

    /// What the kept reads hold, by [`SnapPage::held_bytes`].
    pub fn held_bytes(&self) -> usize {
        self.lock().entries.iter().map(|e| e.read.held_bytes()).sum()
    }

    /// How many pages have a kept read: at most one each.
    pub fn len(&self) -> usize {
        self.lock().entries.len()
    }

    /// Whether no page has a kept read.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Drops every kept read.
    pub fn clear(&self) {
        self.lock().entries.clear();
    }
}

impl Default for PageReads {
    fn default() -> PageReads {
        PageReads::with_cap(MAX_KEPT_BYTES)
    }
}

/// What the calling thread has read since [`reset_counts`].
pub fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

/// Starts the calling thread's count again from nothing.
pub fn reset_counts() {
    COUNTS.with(|c| c.set(Counts::default()));
}

/// Changes the calling thread's count.
pub(crate) fn count(change: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut now = c.get();
        change(&mut now);
        c.set(now);
    });
}

pub fn make_ready(doc: &Document, page: &SnapPage, settings: &SnapSettings, moving: &[u32], kind: Kind) {
    let at = Rect { x0: 0.0, y0: 0.0, x1: 0.0, y1: 0.0 };
    // Any frame that has a size and numbers: the targets are keyed by whether there is one, not by what it is.
    let frame = |framed: bool| framed.then_some(OwnFrame { centre: (0.0, 0.0), width: 1.0, height: 1.0, angle: 0.5 });
    match kind {
        Kind::Box { framed } => {
            let query = Query { subject: Subject::Box(at), using: Use::Place, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras { frame: frame(framed), ..Extras::default() });
        }
        Kind::Edges { framed } => {
            // A resize that moves one side, spelled out: leaving the side out is a build error, and not a query that asks of no side.
            let edges = Edges { left: false, bottom: false, right: true, top: false };
            let query = Query { subject: Subject::Edges(at, edges), using: Use::Place, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras { frame: frame(framed), ..Extras::default() });
        }
        Kind::Point(using) => {
            let query = Query { subject: Subject::Point((0.0, 0.0)), using, moving, zoom: DEFAULT_ZOOM, own_points: &[] };
            snap_ext(doc, page, settings, &query, Extras::default());
            // What the extension lines of the shapes under the pointer are looked for in, while their option is on.
            hover(doc, page, settings, Hovered::default(), (0.0, 0.0), DEFAULT_ZOOM, moving);
        }
        Kind::Turn => {
            snap_turn(doc, page, settings, moving, Turn { pivot: (0.0, 0.0), angle: 0.0, radius: 1.0, zoom: DEFAULT_ZOOM });
        }
    }
}

/// Drops the entry used longest ago until the sum is within `cap`. The entry used last goes only when it is over the cap alone.
fn trim(kept: &mut Kept, cap: usize) {
    let mut sizes: Vec<usize> = kept.entries.iter().map(|e| e.read.held_bytes()).collect();
    while sizes.iter().sum::<usize>() > cap {
        let Some(oldest) = kept.entries.iter().enumerate().min_by_key(|(_, e)| e.used).map(|(i, _)| i) else { break };
        kept.entries.swap_remove(oldest);
        sizes.swap_remove(oldest);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    use super::*;

    /// Each price of a set of targets, one at a time and together: the charge was held only to a bound on its sum, and a price changed by a mutant passed (the
    /// re-review's survivors). The prices are measured (`adapter.rs`), and a change of them is a change of these numbers.
    /// `make_ready` makes, for each kind of query, what a query of that kind asks for: the index of the shapes and **one** set of targets, which the query that comes after finds
    /// (the survivor of the re-review that left `right` out of the edges a ready page is asked for: a page made ready for a resize that asked of no side built no set).
        text.lines()
            .find_map(|l| l.strip_prefix("RssAnon:"))
            .and_then(|r| r.split_whitespace().next())
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0)
            * 1024
    /// `pages` pages of `n` shapes each, of the kind `kind`: 0 upright 1 by 1 boxes, 1 the same turned (no paths), 2 stock shapes turned, 3 stock shapes upright.
    fn measured_doc(pages: u32, n: u32, kind: u32) -> diacraft_doc::Document {
        let masters: Vec<_> = crate::stencil::all_masters().filter(|m| !m.is_connector()).collect();
        let mut doc = diacraft_testkit::fixtures::blank_document();
        let held: Vec<u32> = masters.iter().map(|m| crate::draw::drop_shape(&mut doc, 1, m, 0.0, 0.0).unwrap().master).collect();
    /// What `pages` pages of `n` shapes of a kind hold when read and made ready, page after page in one process: by the process's resident memory (bytes a page, the first page's work
    /// left out, since it makes the heap's own growth), and by the estimate the cache charges.
        let (mut index_bytes, mut target_bytes, mut counted) = (0u64, 0u64, 0u64);
            let after_read = anon_bytes();
            let _ = page.shapes(&doc);
            let after_index = anon_bytes();
            crate::snap::make_ready(&doc, &page, &settings, &[1], crate::snap::Kind::Box { framed: false });
            let after_targets = anon_bytes();
            if p > 1 {
                counted += 1;
                index_bytes += after_index.saturating_sub(after_read);
                target_bytes += after_targets.saturating_sub(after_index);
            }
            reads.push(page);
        }
            index_real: index_bytes as f64 / counted as f64,
            targets_real: target_bytes as f64 / counted as f64,
    /// A measurement, not a test: what a page's index and set of targets hold, by the estimate and by the process's resident memory, page after page in one process. Run with
    #[ignore = "a measurement, not a test: SNAP_MEASURE_KIND=0..3 SNAP_MEASURE_N=<shapes> prints bytes per page by the estimate and by RssAnon; run with --ignored --nocapture"]
    /// **The charge is over what a page holds** (of the re-review, which measured 12 to 18 MiB held a page against 6.1 charged): five pages of 4,000 shapes
    /// of the kinds the measurement found dearest and cheapest, in one process (a test of nextest is a process of its own), the index and the targets by the resident memory against
    /// the charge. Where the process cannot say its memory (no `/proc`), there is nothing to compare. **Run by hand** (the two tests below are ignored: what a process holds depends
    /// on its allocator, and the margin of the dearest kind, 1.26 on this machine's, is 1.05 under `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`); see the module's "To check the prices".
    fn assert_charged_over_held(kind: u32) {
        if real == 0.0 {
            return;
        }
        assert_charged_over_held(0);
        assert_charged_over_held(2);
    }
}

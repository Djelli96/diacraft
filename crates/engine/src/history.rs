//! Undo and redo by whole-document snapshots.
//!
//! A step is the document as it was before an edit, and the edit's name. A document is a handful of
//! shared lists (pages, masters, styles, themes) of `Arc`s, so a step costs one pointer for each list
//! the edit did not write to, however long it is, and for the one it did, the chunk pointers of that
//! list, the chunk and the nodes on the way to what changed (a page, a shape, a sheet): not a copy of
//! the document, and not of a page's shapes or connects.
//!
//! **The history is bounded by the bytes it holds as well as by steps.** A count of steps says nothing of memory: an edit
//! that rewrites 5,000 members of a group (a member moved past the group's edge, the group refitted) leaves a step of
//! about 20 MB of address space (the review's measure: a process of 3 GB aborted after about 137 such moves), which the price below puts at about 41 MB (measured
//! 2026-11-20: four steps priced 164,608,634 bytes), and a move of 4,096 shapes about 16 MB, so 1,000 such steps are 16 to 41 GB. Each step is
//! **charged what it keeps that the next version does not** (`odgfile::hold::unshared_bytes`, priced as the save gate prices what the
//! history holds), and the oldest steps are let go while the steps of a direction hold more than [`History::DEFAULT_BYTES`]
//! (the newest step is always kept, whatever it holds: it is one edit's own memory). When steps were let go for their bytes, **an
//! undo past the ones that are left is refused in words** ([`History::undo_refusal`]): nothing is lost silently.
//!
//! **The figure, and the 3 GB it comes from.** DiaCraft 0.2 holds a drawing to about 3 GB of address space (`docs/diacraft-format.md`, the reader's
//! caps; the child tests run under `ulimit -v 3000000`, 2.86 GiB). Beside the history the process holds: the **model**, up to 960 MiB at the open of a `.diacraft`
//! (1,344 MiB of a drawing with no pictures; an edit grows it, to the figure of an edit); a **save**, which holds the model a second time and what a read holds beside it (the writer's
//! gate counts them against 2.9 GB, with the history's measured bytes among them); the **snap reads** and indexes of a page (a few tens of MiB at
//! the most a page holds); and the **render** (a frame of the window, 64 MiB at 4k, and the paths and glyphs it keeps, a few hundred MiB). The history is
//! two directions, an undo and a redo, each bounded alone: 2 x 192 MiB = 384 MiB. 960 (model) + 384 (history) + 960 (a save's second model) + 300 (render and
//! snap) is 2.54 GiB, under the 2.86 GiB of the child tests (a drawing of more than that is held by the figure of an edit and the save's own peak check, which refuse in words), with
//! about 0.3 GiB to spare for the allocator, the stacks and a save's package. A step of the
//! worst edit the commands allow (4,096 shapes of 4 KB: 16 MB) leaves room for 12 steps in a direction.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::Document;

    fn bytes(&self) -> u64 {
    /// Most bytes the undo steps hold (and the redo steps, each alone): 192 MiB. The module's words give the arithmetic.

    pub fn byte_limit(&self) -> u64 {
    pub fn redo_refusal(&self) -> String {
    /// Whether undo steps were let go of to keep the drawing within its memory.
    pub fn drawing_was_cut(&self) -> bool {
        self.drawing_cut
    }

mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

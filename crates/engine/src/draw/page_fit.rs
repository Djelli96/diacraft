//! Auto Size: a page that grows by itself, a sheet of its printer paper at a time, when a shape is put or moved past its edge.
//!
//! "with Auto Size on, working past the edge extends the page, page breaks show the sheet
//! divisions, and paper size and orientation set those divisions", and V1: "given Auto Size on, Letter paper and a shape dragged past the right
//! edge, expect the page to extend past its old edge ... and the paper size to stay Letter".
//!
//! **Where it hooks.** [`fit_page`] is called by the commands that put a shape somewhere or change where it reaches, inside the command's own
//! edit, so the growth is part of its one undo step: `shape.drop` (and a drop from a stencil file), `shape.move`, `shape.resize`, `shape.rotate`,
//! `shape.flip`, `shape.align`, `edit.paste`, `shape.duplicate`, `shape.transfer_page` (the page the shapes go to), `text.box` and `connector.autoconnect`. It is given the shapes the command named or made, and no other: a shape that
//! was past the edge before is left where it is, and the page does not grow for it.
//!
//! Our rule. The page grows by **whole sheets** of its printer paper: one sheet is the paper (`PaperKind`) held the way
//! `PrintPageOrientation` says, on paper, in drawing units (times the page's drawing units per paper inch). A page that says nothing of the way
//! its sheet is held has it held the way the page is when it first grows, and that growth writes `PrintPageOrientation`, so that the sheets do
//! not turn as the page grows taller than wide. On each side that a shape's box passes
//! (its four corners carried through its turn and its groups), the page gains as many sheets as take it in: `ceil(overshoot / sheet)`. A shape that
//! only touches the edge does not make the page grow.
//!
//! Our rule. A page's origin is its lower-left corner, so growing on the **left or bottom** moves the origin:
//! every top-level shape is carried by the growth (the shapes of groups go with their groups), as a move of all of them is, and the shape that
//! made the page grow ends inside it. They are carried together, so the drawing is not changed: connector routes are not made again, a glued
//! end follows its shape, and what reads a pose cell is worked out again (the way a paste or a group does, `draw::settle::settle_kept`). Growing on
//! the right or the top moves nothing.
//!
//! **What it costs.** With Auto Size off the hook reads two cells. With it on, it finds the shapes (one of them by the session's index of the page, `page_index.rs`; several by one walk of
//! the page, `scan`), reads their boxes, and writes two cells (three the first time: `PrintPageOrientation`) when the page grows. A shift is linear in the top-level shapes and the `Connect` rows, once, and is made
//! only for the growth that needs it; a page of more than [`MAX_SHIFT_SHAPES`] top-level shapes is not shifted, so it does not grow on the left or
//! the bottom (the shape stays off the page) and still grows on the other sides.
//!
//! **Limits.** A page does not grow past [`MAX_PAGE_INCHES`] on paper or [`MAX_COORD`] drawing units on a side: a shape that would need more is
//! left off the page, and the command still succeeds. A growth that cannot be made (the page size or a shape's pin is protected by `GUARD`, a
//! number is out of range) is dropped and the command goes on without it.
use super::group::glued_ends;
use super::lift::{Affine, Lift, lift};
use super::page_setup::{MAX_PAGE_INCHES, auto_size_on, geometry};
use super::read::Reader;
use super::route::P;
use super::scan::scan;
use super::settle::settle_kept;
use super::{MAX_COORD, Problem};
/// What the page needs to take in the shapes `ids`: the sheets to add on each side and one sheet's size. `None` when Auto Size is off
    let (sheet_w, sheet_h) = g.tile();
        [one] => super::page_index::find_shape(doc, page, *one).into_iter().collect(),
pub(super) fn shift_contents(doc: &mut Document, page: u32, (dx, dy): P) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
/// done", and the page grows as Auto Size grows it, by whole sheets of its printer paper). → whether it grew.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        // Counted, not timed (`tests/it/page_setup_cost.rs` held this to seconds). With Auto Size on, finding where one new shape is asks the index of the page, which with no session's index to ask reads
        crate::draw::scan::NODES_WALKED.with(|c| c.set(0));
        crate::draw::read::FINDS.with(|c| c.set(0));
        assert_eq!(crate::draw::scan::NODES_WALKED.with(std::cell::Cell::get), 0, "no walk of the page for one shape");
        assert_eq!(crate::draw::read::FINDS.with(std::cell::Cell::get), 0, "no search from the top of the page for the shape");
        let grew = fit_page(&mut doc, 1, &[1, n]).unwrap();
        assert!(!grew);
        assert_eq!(crate::draw::scan::NODES_WALKED.with(std::cell::Cell::get), n as usize, "one visit to each shape of the page for two shapes");
        assert_eq!(crate::draw::read::FINDS.with(std::cell::Cell::get), 0, "no search from the top of the page for the shapes");
    }
}

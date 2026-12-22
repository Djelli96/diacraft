//! The list of pages: delete a page and put pages in another order, copy a page, and the background pages.
//!
//! The rows of the page tabs: a foreground page may be taken out or moved among the others;
//! background pages have no order among themselves and "background tabs cannot be moved", and in a file they come
//! before every foreground page, so the order a person sees and moves is the order **of the foreground pages**, and a move leaves every
//! background page in the place it has in the list.
//!
//! * Our rule. A page is taken out with its shapes. A drawing keeps at least one foreground page: the last is refused, since a
//!   drawing with only backgrounds has no page to open. A page that named the deleted one as its background
//!   (`BackPage`) names none after it, unless another page of the same `ID` is still there. Nothing else is rewritten.
//! * Our rule. `to` is the place the page has among the foreground pages after the move, counted from 0. With `renumber`
//!   every foreground page that has a default name, `Page-` and a number,
//!   is named for the place it has now: `Page-1` for the first foreground page, `Page-2` for the second, and so on. A name a person gave is
//!   left alone. `NameU` is not touched, as `page.rename` leaves it.
//! * Our rule. A copy of a page ("a copy of the page on view, with its shapes, for separate
//!   editing") is the page whole: its page cells (so its layers, its size and its scale), its shapes with their ids, its connects and what it names as its
//!   background. It has an `ID` of its own, one past the highest. A copy of a page that is not a background takes **the name a new page would take** (
//!   census: `Page-N` as `page.add` names one, `Page-5` when `Page-1` to `Page-4` exist, not its source's name and a number) and stands **right after its
//!   source** in the list. A copy of a background page is a background page called `Background-N`, N the number of background pages plus one or the next number no page is
//!   called by, and goes **after the last background page** (census). A background page copied along with its source, because its size
//!   follows the source's, is named `VBackground-N` as `page.add {background}` names one and stands with the backgrounds (DiaCraft's own). What belongs to the place the page had in its package (its part, its relationship, the `Rel` its row held, the unknown markup of its
//!   ODF page element) is left behind, and the file the drawing is saved into gives the copy a part of its own. **A picture or an object that a file names by a relationship of its page's
//!   part is copied with the page**: the VSDX writers give the copy's new part a row for every picture, object and other part its shapes name, leading to the parts the
//!   source's rows lead to (one part, two rows), so both pages show it after a save and a reopen, through either writer. A picture with no relationship (one that came from another
//!   format) is copied as the source holds it, and a save gives it a part of its own. (The clipboard still pastes a shape with a picture of a file only on the page it was copied from.)
//! * Our rule. A page of Type Background is a page with `Background` on, and it may be given one background page of its own like any page
//!   A background page that is added is named `VBackground-N` for the first number that no page has taken, and is
//!   put **before the first page that is not a background**, as a file lists them. **A page names only a background page, never itself and never a page that
//!   names it back** (a `BackPage` that names a foreground page is forbidden by MS-VSDX, and a loop is one the renderer stops at). A page that goes back to the
//!   foreground is let go of by the pages that named it, as a deleted one is, and is put after every other page; a page that becomes a background
//!   goes where an added one does; and a drawing keeps one page that is not a background, so the last is not turned into one. The attributes of the page's row that
//!   hold what the model's fields hold (`Background`, `BackPage`, kept in `raw` when they were spelled in a way the model does not write back) are taken out of `raw`
//!   with the change, as a writer lets a kept spelling win.
use super::Problem;
/// The pages that name `id` as their background no longer do. → how many were let go of.
pub fn delete_page(doc: &mut Document, id: u32) -> Result<Deleted, Problem> {
/// The name a copy of a background page is given (census): `Background-N`, N the number of background pages plus one, or the next
pub(super) fn background_name(doc: &Document) -> Option<String> {
pub fn put_page_after(doc: &mut Document, id: u32, after: u32) -> Result<(), Problem> {
pub fn add_background_page(doc: &mut Document, name: Option<&str>) -> Result<u32, Problem> {
pub fn set_background(doc: &mut Document, id: u32, back: Option<u32>) -> Result<bool, Problem> {
pub fn move_page(doc: &mut Document, id: u32, to: usize, renumber: bool) -> Result<Moved, Problem> {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert_eq!(
            raw_of(&doc, 1),
            [("ViewScale".to_owned(), "1.5".to_owned())],
            "the spelling went with the assignment, the rest of the row stayed"
        );
}

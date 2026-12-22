//! Where text typed on a group goes.
//!
//! A group's `IsTextEditTarget` says whether the group takes the text typed on it (TRUE) or sends it to the member on top of the stack, the last in
//! document order (FALSE). The cell is found by inheritance and reads TRUE where nothing gives one (the root style holds 1); **a cell that holds a formula and no value saved
//! anywhere on the way to it reads what its formula works out to** (`=FALSE` is FALSE, as the picture reads such a cell). **The window reads it
//! when an edit begins** (the cell changes where later typing goes, and moves no text that is already there), so an edit that is open stays where
//! it opened. The members hold the text of a group made from a master of stacked parts, such as a class with its name, attributes and operations:
//! typing on the selected class edits its name, the last of its members (design call of the second stencil batch).
//!
//! **Assumed (no specification says): the walk goes on through a member that is a group with its own cell FALSE**, as it does through the first, so
//! that a group of groups ends at a shape that holds text; a member group whose cell is TRUE takes the text itself. A member that is not drawn (deleted
//! from its master, or a guide) is passed over: typing cannot be seen there.
use super::scene::MAX_GROUP_DEPTH;
pub(super) fn text_target(doc: &Document, page: u32, id: u32) -> u32 {
mod tests {
    #![allow(clippy::unwrap_used)]

}

//! The ends and the length of a line or a connector, typed: what the Size & Position window's Begin X, Begin Y, End X, End Y and Length
//! fields send. The rules are named here and in `docs/editing-commands.md`:
//!
//! * Our rule. [`set_end`]
//!   puts one end of a one-dimensional shape at a place on the page, either coordinate or both, the other keeping its place. It is the work of
//!   `connector.reconnect` to a point ([`reconnect_connector`]) and no other path: the two cells of the end become plain places, `Width` and `Angle`
//!   follow by their formulas, a route DiaCraft wrote is made again and so is the label's place, a hand edit of the path is
//!   undone. The place is a point of the page, carried down through the groups the shape is in to the frame its cells are in
//!   **An end that is glued is refused, in words**: a plain write replaces the end's glue formula and so breaks the
//!   glue, and a person who types into a field of a glued end has not asked for that; `connector.reconnect` to a point is the way to take the glue off,
//!   and the window offers it as its own act. A place the end is at already is no change.
//! * Our rule (the window shows Length for a line, and "a line takes the angle from its begin point"). [`set_length`]
//!   sets the distance between the ends **keeping the direction**: the end that is not glued moves along the line, away from or towards the other,
//!   and the other stays. With no end glued it is the end that moves, and the begin stays; with the end glued and the begin free, the begin moves and
//!   the glued end stays (as ROTATE-1D-1 turns the free end about the glued one); with both glued the shapes they join set the length, and the
//!   command is refused. The direction is that of the ends in the shape's parent's frame, and for a line whose ends are one place, the cell `Angle`
//!   (a line of no length has no direction of its own). A length of 0 or less is refused: the angle of a line of no length is not defined by its
//!   ends, and a person who wants an end elsewhere types its place. The move is `connector.reconnect`'s too ([`reconnect_connector`]).
//!
//! **The locks** (owner ruling 2026-11-30, `draw/protect.rs`): an end whose `LockBegin` or `LockEnd` is set, and either end of a line whose `LockWidth` is set (it
//! keeps its length and its direction), is not moved by either, which is refused in words.
//!
//! Both are for one shape, as `connector.reconnect` is, and Auto Size is the command's: the end moves, so a page that grows takes it in
//! (`draw::fit_page`, in the same undo step).

use diacraft_doc::{Document, SheetRef};

use super::arrange::{SAME_PLACE, glued_ends};
use super::connectors::{End, Which, reconnect_connector};
use super::read::Reader;
use super::route::P;
use super::{MAX_COORD, Problem, checked, require_shape};
    if let Some(refusal) = super::protect::end_refusal(doc, page, id, which == Which::Begin)? {
    if let Some(refusal) = super::protect::end_refusal(doc, page, id, which == Which::Begin)? {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

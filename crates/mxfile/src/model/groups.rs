//! Groups and their frames.
//!
//! A vertex with child vertices or connectors is a group whose members are its children in file order, to the model's depth. **A member is measured in its group's frame**:
//! its `PinX` is the distance from the group's left side to the member's centre, and its `PinY` the distance from the member's centre up to the group's bottom, in inches.
//!
//! **A turned group**: in draw.io a group's `rotation` does not turn its children, which are saved already turned, where the model's group transform does reach its
//! members. So a member is put where it was before the group's turn: its centre, as an offset from the group's centre on the page, is turned back by the group's `rotation`, and its own
//! `Angle` is −(its `rotation` − the group's). Both come from the group's own page rotation and not from a chain of them (the offset of a grandchild from its parent, turned back by the
//! parent's rotation, is where the parent's own frame holds it), so a group inside a turned group is measured the same way. A group's `flipH` and `flipV` give it no flip cell: its own
//! outline is mirrored instead, and its members are measured unflipped.
//!
//! **A collapsed container opens expanded**: its box is its `alternateBounds` and its children are shown, though draw.io hid them when it folded the container. The box moves
//! with the alternate bounds' corner, and the children with it.

use crate::geom::{PX_PER_IN, Pt, Rect};
pub(super) struct Frame {
    pub(super) rect: Rect,
    pub(super) rotation: f64,
pub(super) fn turn(p: Pt, degrees: f64) -> Pt {
pub(super) fn member_pin(group: &Frame, member: &Rect) -> (f64, f64) {
pub(super) fn frame_point(group: &Frame, p: Pt) -> (f64, f64) {
pub(super) fn page_pin(origin: Pt, page_height: f64, member: &Rect) -> (f64, f64) {
pub(super) fn page_point(origin: Pt, page_height: f64, p: Pt) -> (f64, f64) {
mod tests {
}

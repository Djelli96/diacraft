//! What a nested instance holds of its group.
//!
//! The specification counted what the files hold on a shape nested in a group that takes its cells from a master: an instance in a group (`Master`) holds
//! `Width`, `Height`, `PinX` and `PinY` locally, almost all as formulas that refer to the enclosing group's own sheet by its `ID` (14,765, 14,596, 14,777 and
//! 14,728 of 16,020 shapes), and a member of an instance (`MasterShape` alone) holds the same in 6,022 to 6,232 of 141,440. So a grouped instance's size and place are
//! formulas of its group's, which is how the members follow the group when it is resized.
//!
//! **The form.** R50 says what the formulas refer to, by kind and never by text; gives the shape of a formula that scales with a shape:
//! `Sheet.<id>!Width` or `Sheet.<id>!Height` times a constant. So a member's `Width` and `PinX` are `Sheet.<group>!Width*<factor>` and its `Height` and `PinY`
//! are `Sheet.<group>!Height*<factor>`, the factor being the member's number over the group's, which gives the number the cell held, so that the picture does
//! not change. The cell keeps its cached value (the number it held) and its unit, and `IN` when it had none. **Nothing else is invented.**
//!
//! **Where the specification gives no form the value is kept** (the group size rule in `docs/editing-commands.md` lists them):
//! * a one-dimensional instance: its size and pin are formulas of its ends;
//! * `Width` and `Height` of a member that is turned by other than a half turn: its width lies along the group's height, and no count says which the files tie it to;
//! * a cell of the member that holds a formula of its own already (a file's, or one that passes a number on): it is data the file holds;
//! * a cell with no number anywhere, or a group whose extent along the axis is nothing (a vertical line of boxes of no width), which no factor can reach.
//!
//! **What is not written here, on purpose.** No `Geometry` section, no `LocPinX`, no `LocPinY`: the project rule adds an inherited cell only after an evaluation
//! changes its result, and `calc` does that when a member is resized (instances at their master's size hold a local `Geometry` in
//! 11 of 114, resized ones in 14,336 of 14,506, and then only `Inh` cells in 13,918 of 14,347).
use super::Problem;
use super::arrange::same_angle;
use super::read::Reader;

// What a call costs, for the tests that hold it to a count: one for each member looked at and each cell considered. Not kept outside tests.
#[cfg(test)]
thread_local! {
    pub(crate) static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn note_work(n: usize) {
    WORK.with(|w| w.set(w.get().saturating_add(n)));
}

#[cfg(not(test))]
fn note_work(_: usize) {}
/// Writes `Width`, `Height`, `PinX` and `PinY` of each of `members` (the shapes in the group `group_id`, at `group`, which came from the group `parent` when
/// they were in one) that is an instance of a master, or a member of one, as formulas of the group. → how many cells were written. A
/// guarded cell is kept as it is, and so is any cell R50 gives no form for (the module documentation lists them). The cost is a fixed number of lookups
/// for each member.
pub(super) fn untie(doc: &mut Document, group_id: u32, members: &[ShapeRef]) -> Result<usize, Problem> {
pub(super) struct Tie {
    at: ShapeRef,
    name: &'static str,
    axis: Axis,
}

pub(super) fn ties_to(doc: &Document, group_id: u32, members: &[ShapeRef]) -> Vec<Tie> {
pub(super) fn retie(doc: &mut Document, group_id: u32, ties: &[Tie], extent: (f64, f64)) -> Result<usize, Problem> {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert_eq!(
            tied_cell(None, Some(&bare), 7, Axis::X, 4.0, None).unwrap().unit.as_deref(),
            Some("IN"),
            "a cell with no unit is a length in inches"
        );
        WORK.with(|w| w.set(0));
        WORK.with(|w| w.get())
            WORK.with(|w| w.set(0));
            inner = group_shapes(&mut doc, 1, &[inner, id], 0).unwrap().id;
            seen.push(WORK.with(|w| w.get()));
        WORK.with(|w| w.set(0));
        WORK.with(|w| w.get())
}

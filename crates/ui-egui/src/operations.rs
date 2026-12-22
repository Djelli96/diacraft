//! **The window only sends commands.** Each entry runs one of the window's `operations.*` commands, which names the page the selection was made on and the
//! shapes selected, and is refused in words when that is not the page shown (`selection_target`). It sends the engine's `shape.union`, `shape.combine`,
//! `shape.fragment`, `shape.intersect`, `shape.subtract`, `shape.join`, `shape.trim`, `shape.offset` or `shape.fit_curve` (`docs/editing-commands.md`, "Shape operations",
//! "Join and Trim" and "Offset and Fit Curve"). **The last two take a number**: `operations.offset {distance}` and `operations.fitCurve {tolerance, flags?}` run with it, and the
//! menu's rows open their dialogs (`operations.offsetDialog`, `operations.fitCurveDialog`: `operations_dialog.rs`), whose OK runs them.
//! The engine makes the work one undo
//! step, and a refusal changes nothing and adds no step.
//!
//! **The order of `ids` is the order the selection is kept in** (project rule SHAPEOPS-PRIMARY), and the
//! first shape is the one a result takes its text and formatting from (and, for Subtract, the one that stays):
//!
//! * a **click selection keeps its click order**: a press on a shape selects it alone, and a Shift-click or a Ctrl-click adds a shape at the end
//!   (`EditState::selection` is a list, "the one chosen first leading"), so the shape clicked first is first;
//! * a **rubber band lists the shapes it takes in the page's drawing order**, back to front (`Scene::inside` goes through the page's shapes in order),
//!   so the backmost of them is first; a Shift-rubber-band adds them after what was selected. **Select All** is the same list;
//! * a selection made by `edit.select {ids}` is in the order of the `ids`.
//!
//! **An entry is enabled only when the engine says the operation can run on the selection**: [`DiacraftApp::shape_op_verdict`] asks
//! `diacraft_engine::draw::check_shape_ops`, which reads the shapes' geometry and so costs what reading them costs (13 ms on the worst input the engine's
//! tests make). **It is asked when the selection or the drawing changes and never for a frame**: the answer for each operation is kept for the drawing's
//! generation (**a file that is opened starts its revision at 1 again**, so the revision alone would find the old drawing's answers in the new one), its
//! revision, the page and the shapes selected, and an operation is asked about only when something draws or asks whether it can run (the Operations
//! menu's button asks for the first that is enabled, the menu for each of the nine). A refusal at the click (Intersect of shapes that do not meet passes
//! the check and is refused by its result) is the engine's own words in the status bar, and the drawing stays as it was.
//!
//! **Nothing stays selected** after any of the nine (the originals are gone, and a Subtract's first shape stays but is not selected; Offset keeps its originals and,
//! as the others, leaves nothing selected: SHAPEOPS-ORDER; Fit Curve changes the shapes in place and leaves nothing selected too), as the specification has it; Undo brings the
//! originals back and the window selects nothing then either (a selection is the window's).

use std::cell::RefCell;
use crate::format::SELECTION_ELSEWHERE;
pub const UPDATE_ALIGNMENT_BOX: &str = "operations.updateAlignmentBox";

/// The window command that runs `op` on the shapes selected.
pub const fn command_of(op: Op) -> &'static str {
pub const fn dialog_of(op: Op) -> Option<&'static str> {
/// The operation a window command runs, if it is one of the nine.
pub fn op_of_command(id: &str) -> Option<Op> {
    OPERATIONS.into_iter().find(|op| command_of(*op) == id)
}

pub fn op_of_enabled_command(id: &str) -> Option<Op> {
/// The answers the engine gave for one drawing, revision, page and selection.
struct Held {
    generation: u64,
    revision: u64,
    page: u32,
    ids: Vec<u32>,
    /// One for each operation, asked for only when something wants it.
    answers: [Option<Verdict>; 9],
}

impl Held {
    fn is_for(&self, generation: u64, revision: u64, page: u32, ids: &[u32]) -> bool {
pub struct OpsState {
    fn answer(&self, key: (u64, u64, u32), ids: &[u32], op: Op, ask: impl FnOnce() -> Verdict) -> Verdict {
    /// every frame the ribbon is drawn.
    /// (`selection_target` refuses a selection that is not of the page on view). Nothing is selected after it.
#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
            assert_eq!(
                state.answer(other, &ids, Op::Union, || ask(Err("and again".into()))),
                Err("new".to_owned()),
                "{other:?} {ids:?} a third time"
            );
}

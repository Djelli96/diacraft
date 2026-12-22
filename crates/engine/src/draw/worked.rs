//! Cells that hold a formula and no saved value, read as the picture draws them, **for the readers that edit and pick** (a follow-up of public issue 14).
//!
//! A file may leave the value out beside a formula (`<Cell N="PinX" F="1+1"/>`), and the renderer draws such a cell by what its formula works out to
//! (`crates/render/src/read.rs`). The readers of the editing commands, of the pointer (`ui-egui`'s `Scene`), of the snap and of the group's text target read a cell's saved value,
//! which such a cell has none of: a shape pinned at `=1+1` was drawn at 2 inches and picked, moved, snapped and shown as if it sat at the origin. A [`Worked`] is what they read it
//! with: [`Worked::number_of`] gives the saved number of a cell that has one, and the answer of the formula for a cell that holds a formula and no value saved anywhere on the way
//! to it ([`diacraft_doc::Resolved::holds_unsaved_formula`]). Nothing is written to the document: the answer is read and not stored in a cell, so a save still writes no value for a
//! cell the file had none for. **A value another sheet saved is worked out the same way** (`Resolved::needs_working_out`: a master's or a style's value beside a call that answers for
//! the shape), and it stands where the shape has no answer. **A number whose value is the marker `Themed`** (the `Theme` style's `THEMEVAL()`,
//! which a shape of a themed page reads its fill, line, shadow and effects from) has no number of its own, and is asked of the theme as the picture asks it, the root style's cell standing
//! where the theme gives no answer ([`Worked::number_of`]); a text is read as saved, the marker itself.
//!
//! **A reader holds one, and it costs nothing until a cell needs it.** The evaluator that works the formulas out is made on the first cell that holds a formula and no value, and
//! **kept for the reader's life**: what it builds (the lists of the page's shapes, the names, the memo of the cells it has worked out) is built once, and not for each cell, which
//! on a page of thousands of shapes is the cost of a hang. The answers are kept per cell for the same reason, so a cell is worked out once however many times it is read (a corner
//! of a box is read through the poses of the shape and its groups, a score of reads of the same eight cells).
//!
//! **The steps are bounded for all the readers of one operation, not for each.** Every [`Worked`] takes the steps it works with from a [`WorkedBudget`]: the one of the scope it
//! was made in ([`WorkedBudget::enter`]; the session enters a new one for every command it runs, and the window's scene holds its own), or, made outside any
//! scope, one of its own. It takes them a part at a time ([`CHUNK`]), so a reader made while another is alive still finds some, and gives back what it did not spend when it ends.
//! **When they run out, a cell is read as it was before** (as saved, which is no value), the readers go on with what they have, and nothing is cut short or fails: that is the
//! fallback for a hostile file. A single formula that needs more than a part is given up on (it is read as saved, and not tried again by this reader); a reader that gives up on
//! [`MAX_GIVE_UPS`] cells stops working cells out. The evaluator's memory is capped ([`WORKED_BYTES`]), and an evaluator that fills it is let go of and made again, which empties its
//! memo, so that a page of 30,000 shapes read whole is worked out in pieces and not held whole.
//!
//! **One rule for a formula that cannot be worked out**. A formula that gives no value (an error, a function the evaluator lacks, steps that ran out, a formula that
//! needed more than a part of them) is no [`Answer`], and every reader reads such a cell by [`Worked::unanswered`]: as a cell that holds no value anywhere on the way, which is the root
//! style's value for a shape's cell that the root style holds ([`diacraft_doc::Resolver::root_standin`], the function the renderer's reading and the formatting controls call as well),
//! and the reader's own default for any other. The renderer read such a cell that way and these readers as saved (0), so a cell could be drawn one way and picked, moved or reported
//! another; a test holds the two to each other. A colour, a text and `#N/A` are answers ([`Answer::Colour`], [`Answer::Text`], [`Answer::Empty`]) and no failure: a reader that wants a number
//! finds none in them, and nothing stands in.
//!
//! **What a reader reads through it.** A number ([`Worked::number_of`]), a text ([`Worked::text_of`]), the cells of a row by name ([`RowView`], for shape data, hyperlinks, a connector's
//! route, a container's cells and a layer's) and the rows of a geometry section ([`Worked::geom_rows`], which takes a constructor's text as well). **A reader keeps at most
//! [`MAX_ANSWER_TEXT`] bytes of one answer's text and [`MAX_ANSWER_BYTES`] of text in all**: a text a formula gives may be a megabyte, and a reader keeps its answers.
//!
//! **What is counted** ([`counts`]) is for the tests, which hold the work to a number: the formulas run, the answers found again, the cells left to their saved reading, and the
//! evaluators made.

use std::rc::Rc;
use diacraft_doc::{CellAddr, CellName, Document, EffectiveRow, Resolved, Resolver, RowKey, SectionKey, SheetRef, Value};
    fn take(&self, most: u64) -> u64 {
    fn give_back(&self, steps: u64) {
        self.0.set(self.0.get().saturating_add(steps));
    }
}
    previous: Option<WorkedBudget>,
/// The steps a reader holds out of its budget: what it took and has not spent, given back when the reader ends. **This is a type of its own, with no lifetime, so that the
/// reader's end is not a use of the document it reads**: the commands read with a [`Reader`](super::Reader) and write to the same document when they are done with it, which a
/// `Drop` on a type that borrows the document would not let them do until the end of the scope.
struct Held {
    budget: WorkedBudget,
    steps: u64,
    pub fn document(&self) -> &'a Document {
        self.doc
    }

    /// How many times the reader has been asked what a cell that holds a formula and no saved value works out to, whether it worked the cell out, found the answer it had kept or had none
    /// The number a cell whose value is the marker `Themed` reads as, **the picture's reading** (`crates/render/src/read.rs`):
    /// the theme's answer, the cell's own formula (`THEMEVAL()`) worked out on `sheet`, and where the theme gives no answer (an error, a function the evaluator lacks, steps that ran
    /// out) the root style's cell of the same name. `#N/A`, a colour and a text are no number. The marker has no number of its own, so every reader of this kind read
    /// a themed `FillPattern` or `LinePattern` as 0, and a draw.io file of a themed drawing was written with no fill and no line.
    /// **The one rule for a formula that cannot be worked out** (an error, a function the evaluator lacks, steps that ran out, a formula that needed more than a part of them), which is the
    /// picture's: the cell reads as a cell that holds no value anywhere on the way, and that is **the root style's value for a shape's cell that the root style holds**
    /// ([`Resolver::root_standin`], the very function the renderer's reading and the formatting controls call), and the reader's own default for any other. This gives the root's value, if
    /// there is one: `found` is what the resolver gave for the cell, which the caller has found to hold a formula and no saved value. The renderer read a formula that failed
    /// as the root's value and these readers as saved, so a cell could be drawn one way and picked, moved or reported another.
    pub fn resolver(&self) -> &Resolver<'a> {
/// A row of a section as a reader of shape data, of hyperlinks, of a connector's route or of a container sees it: the cells of the effective row, each read by name as the picture reads it
/// ([`Worked::number_of`], [`Worked::text_of`]), so that a cell that holds a formula and no saved value is what its formula works out to. Made by [`Worked::row`].
pub struct RowView<'r, 'a> {
    worked: &'r Worked<'a>,
    sheet: &'r SheetRef,
    section: &'r SectionKey,
    row: &'r EffectiveRow<'a>,
    /// The number the cell holds: saved, or worked out for a cell that holds a formula and no saved value ([`Worked::number_of`]). `None` for a cell the row lacks.
    /// The text the cell holds: saved, or worked out ([`Worked::text_of`]). `None` for a cell the row lacks and one that holds no value.
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    }

                PageBuilder::new().shape(
                    ShapeBuilder::new(1).set(user("A"), DocCell::with_formula("2+3", None)).set(pin_x(), DocCell::with_formula("User.A*2", None)),
                ),
    /// A number cell whose value is the marker `Themed` reads as the picture reads it: a Process of a Basic Flowchart drawing and a connector reach some
    /// thirty of them through the `Theme` style, and each is the number the renderer draws with. The marker has no number of its own, and read as none it made the draw.io writer
    /// write a shape with no fill and no line, and the snap and the window take a themed shape for one that draws no line.
}

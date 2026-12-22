//! The memory the engine holds beside the drawing an `.odg` save is given, **measured**, never priced by a ratio.
//!
//! The writer's gate (`diacraft_odg::write`, `Limits::max_write_memory`) counts what the save holds: the model it is given, the file read again beside it, the
//! package it makes and what the model has grown by since the read. It cannot see what the **engine** holds beside the model:
//!
//! * the **undo and redo steps**: earlier versions of the drawing, which share with it what no edit since has changed and hold what has (an edit of every shape
//!   of a drawing of 350,000 leaves a second whole drawing in the history);
//! * the **pages the last save was given** (the writer's index holds them, and the next save compares the model with them): the copy of the drawing with its new
//!   shapes flattened, so they hold the flattened shapes and, after an undo, shapes the model has since dropped;
//! * the **shapes the last save flattened**, with the model's shape each was made from (the next save reuses a copy of a shape that has not changed);
//! * the **copies this save makes**: a shape replaced in the copy of the drawing is still in the model.
//!
//! **What is counted.** Every allocation is reached from a version of the drawing through shared pointers, so what a version holds that nothing nearer holds is the
//! set of chunks of shape lists, shapes and pages it reaches that the drawing and the versions counted before it do not (the pointers are the identity: a chunk or a
//! shape two versions share is one allocation, counted once). The walk starts from the drawing, marking what it holds; then each other version is walked,
//! skipping at once any page, chunk or shape already marked, and **the members of a group are walked as the shapes of a page are** (a group that was edited is the
//! members it holds, not one shape: the first version of this counted a group as one shape, and a drawing of 175,000 members in groups edited four times aborted the
//! save). Each shape that is new to the walk is **priced by what it holds** ([`shape_bytes`]: its cells, rows, sections, text and the attributes it keeps), not by a
//! share of the model's cost over its shapes (which, after a delete of 3,990 of 4,000 shapes, priced each of the 4,000 the history holds at 4,000 times what it is).
//!
//! **What it costs.** One look at each shape, chunk and page of the drawing, then at each shape and chunk that is *new* to the walk, and at nothing that is shared:
//! at most the shapes the process holds, since each costs a real allocation, and the walk stops as soon as the sum passes the memory a save may hold.

use diacraft_doc::{
    Cell, CellName, Connect, Document, Ext, ExtData, FormulaSlot, Kept, Master, OdfRow, OdfShape, Page, Row, Section, Shape, ShapeList, SharedVec,
    Sheet, Style, Text, TextPart, Theme, VsdxRest,
};
/// What prices shapes: the formulas it has priced already, by the pointer each is shared by. A formula is behind an `Arc` and the reader gives every cell that has
/// the same text one (`cells::Forms`), so a drawing of 350,000 shapes whose cells hold `Width*0.5` holds that tree once; a formula nobody else shares is priced
/// in full, at the tree's cost (about 25 times its text, the reader's own measure), whatever the hostile text.
    /// share is one allocation, priced once (ten thousand connectors that shared a route of 4,000 rows, routed again, priced it ten thousand times).
    priced: HashSet<usize>,
}

// The rows the pricing of this thread looked at (priced, or passed over to mark the formulas a new version holds still), for the tests that hold an edit's
// pricing to the rows it changed. Not kept outside tests.
#[cfg(test)]
thread_local! {
    pub(crate) static ROWS_LOOKED_AT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn note_rows(n: usize) {
    ROWS_LOOKED_AT.with(|c| c.set(c.get().saturating_add(n as u64)));
}

#[cfg(not(test))]
fn note_rows(_: usize) {}
    fn cell(&mut self, name: &CellName, cell: &Cell) -> u64 {
    fn section(&mut self, section: &Section) -> u64 {
        note_rows(section.rows.len());
    /// is one allocation however many hold it). A move of ten thousand connectors that shared a route of 4,000 rows priced the route for each of them, forty
    /// million rows for a step that holds their cells, and so charged the step thousands of times what it holds. With no `kept`, every section is priced, as [`Sizer::sheet`]
    /// [`Sizer::shape`], less the sections the sheet `kept` (the next version's) holds behind the same pointer ([`Sizer::sheet_beside`]).
    fn shape_beside(&mut self, shape: &Shape, kept: Option<&Sheet>) -> u64 {
        bytes = bytes.saturating_add(self.sheet_beside(&shape.sheet, kept));
        bytes = bytes.saturating_add(shape.text.as_ref().map_or(0, |t| text_bytes(t)));
        bytes = bytes.saturating_add(shape.foreign.as_ref().map_or(0, |_| NODE_BYTES));
}

/// What the text of a shape holds: **each part is a [`TextPart`] of its own** (`size_of::<TextPart>()` bytes in the vector, whatever the part says), and a text
/// edit clones the whole vector. A run of characters and a field also hold their text behind an `Arc`; a kept node is an allocation of its own. (A part was priced
/// at the bytes of its characters, one byte for a one-letter run: 100,000 such runs in a 9 KB file were 100,000 parts of 48 bytes and a history that said 48 MiB
/// held 2.7 GB.)
    fn document(&mut self, doc: &Document, price: bool) {
    fn share(&mut self, sheet: &Sheet) {
            note_rows(section.rows.len());
/// **masters**, the **themes** (their bytes), the colour and font tables, the title and the properties, each when a step replaced it. **Not priced:** the parts of the
/// package (macro projects, the thumbnail), the elements the model keeps as they were read, and the VSDX header: no command rewrites them.
/// **What it costs:** a look at the chunks of the lists the edit changed and at each shape in a chunk that is not shared, no more than the edit wrote; a list of
/// styles, masters or themes that was replaced is looked at whole once (65,536 pointers at the most).
                let mut walk = Walk { seen: Seen::default(), sizer: Sizer::default(), bytes: 0, stop: u64::MAX, steps: 0 };
            }
        }
    }
    diff.bytes
}

/// The walk of [`unshared_bytes`].
struct Unshared {
    sizer: Sizer,
    bytes: u64,
}

impl Unshared {
    fn add(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    /// What the document holds besides its pages that `new` does not: its sheet, styles, masters, themes, tables, title and properties, each when replaced.
    fn document(&mut self, old: &Document, new: &Document) {
    fn sheet(&mut self, old: &Arc<Sheet>, new: &Arc<Sheet>) {
    fn style(&mut self, old: &Style, new: Option<&Arc<Style>>) {
        self.add(bytes.saturating_add((old.raw.iter().count() as u64 + old.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES)));
    fn master(&mut self, old: &Master, new: Option<&Arc<Master>>) {
    fn page(&mut self, old: &Page, new: &Page) {
    /// A shape `old` that `new` replaced: what `old` holds of its own that `new` does not (the sections `new` holds behind the same pointer are its too), and what
    /// is in its members.
        let bytes = self.sizer.shape_beside(old, Some(&new.sheet));
#[cfg(test)]
#[cfg(test)]
mod unshared_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_doc::{CellAddr, CellEdit, CellWrite, Owner, SheetRef, Value, WriteOrigin};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    use super::*;

    /// A shape with a handful of cells, one a formula.
    fn shape(id: u32) -> ShapeBuilder {
        after
    }

    fn page_of(n: u32) -> Document {
    fn written(doc: &Document, ids: &[u32], value: &str) -> Document {
    fn own(doc: &Document, id: u32) -> u64 {
    fn formula_tree() -> u64 {
        ("Width*0.5".len() as u64) * FORMULA_TREE + NODE_BYTES
    }
    const PAGE_AND_CHUNK: u64 = ARC + size_of::<Page>() as u64 + CHUNK_BYTES;
        // The old shape's cells are its own, and the tree of `Width*0.5` is held by the new shape's cell still, so it is not charged again.
        assert_eq!(
            unshared_bytes(&before, &copied),
            held + 5 * (size_of::<Connect>() as u64 + NODE_BYTES),
            "a list of its own costs a row of it each"
        );
        assert_eq!(
            unshared_bytes(&before, &after),
            PAGE_AND_CHUNK + own(&before, 2) - formula_tree(),
            "shape 2 only: 1 and 3 are the same allocations"
        );
    fn copies_sharing_a_section(n: u32, rows: u32) -> (Document, Arc<Section>) {
    /// them, and the step is not charged for them (a move of ten thousand connectors charged each its route of 4,000 rows). Its cells are charged as before.
        ROWS_LOOKED_AT.with(|c| c.set(0));
        assert_eq!(ROWS_LOOKED_AT.with(std::cell::Cell::get), 100 + 10 * 100);
        ROWS_LOOKED_AT.with(|c| c.set(0));
        unshared_bytes(&before, &after);
        assert_eq!(ROWS_LOOKED_AT.with(std::cell::Cell::get), 100, "the shared section, once");
    }

    fn text_of(parts: Vec<TextPart>) -> Text {
        Text { parts, ..Text::default() }
    }
        assert_eq!(
            text_bytes(&text_of(vec![TextPart::Chars(Arc::from("abc"))])),
            ARC + part + ARC + 3,
            "a run: the part, and its text behind an Arc"
        );
}

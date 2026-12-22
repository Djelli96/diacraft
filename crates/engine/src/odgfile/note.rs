//! The save note of an `.odg` (the `.odg` design's decision 8).
//!
//! **When.** The note appears **only when the drawing holds behaviour a LibreOffice save would drop**, which is cross-shape formulas and shape data (the design also
//! lists master links; the owner ruled them out of the trigger, 2026-11-17: a shape dropped from a stencil is linked to a master in every session, and the note
//! would be said after every first drop): DiaCraft keeps those in its own markup, LibreOffice does not run them, drops what is kept outside the shapes' styles
//! And does not update what stays. A drawing of plain shapes, text, styles, pages and connectors, which a LibreOffice
//! save keeps whole, gets none. The note is about **the drawing as the file holds it**: the copy the writer is given, in which each new shape is what a new shape of an
//! `.odg` is (its links to its master kept, no data rows: `flatten.rs`), and the shapes the file already had.
//!
//! * **cross-shape formulas**: a shape one of whose cells (its own, or a cell of a row of one of its sections) holds a formula that names another shape (`Sheet.<ID>`
//!   with another shape's `ID`), but the ends and triggers of a connector, which are its glue (ODF holds glue, and a LibreOffice save keeps it);
//! * **shape data**: a shape with a `Property` row (the section the model keeps shape data in, as the VSDX reader builds it), or a `User` row but the `DiaCraftRoute` that marks a connector's route (the engine's own, and the reader gives every
//!   connector one) and the `DiaCraftAddedPoints` that records which connection points a doubling made (the engine's own too: a save that drops it leaves every point
//!   an original, which is safe and no data of a person's).
//!
//! A shape that is an instance of a master is **not** counted.
//!
//! **Words.** The probe's sentence, after what the drawing holds. **Where.** Programs get the note as `notes` in the result of `file.save` and
//! `file.save_as` for an `.odg`: an array, empty when there is none, of `{class, words, cross_shape_formulas, shape_data}`. It is never a warning
//! (`warnings` says what a save did not write); the window shows it once per session.
//!
//! **Cost.** A shape, a cell, a section, a row and each 64 bytes of a formula is a step, held to [`MAX_STEPS`] like the flattening's: past it the count stops and what
//! was found stands (the note is for information, and a drawing that large has long since shown it).
use serde_json::{Value, json};

use super::flatten::MAX_STEPS;
/// Whether a formula that parsed reads a shape other than the one it is in (the review: the note looked for `Sheet.<ID>` in the text and missed
/// What the shape holds that a LibreOffice save would drop: (a formula that names another shape, shape data). `None` when the count stopped.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use diacraft_doc::{Shape, ShapeList};
        for (formula, own, names) in [
            ("Sheet.2!Width", 1, true),
            ("sheet.2!Width*2", 1, true),
            ("SHEET.17!PinX+Sheet.1!PinX", 1, true),
            ("Sheet.1!Width", 1, false),
            ("Sheet.1!Width+Sheet.1!Height", 1, false),
            ("Width*0.5", 1, false),
            ("Sheet.!Width", 1, false),
            ("Sheet.x!Width", 1, false),
            ("Sheet.99999999999!Width", 1, false),
            ("Sheet.", 1, false),
            ("Sheet.2", 1, true),
            ("Sheet.2", 2, false),
            ("Sheets.2!Width", 1, false),
            ("", 1, false),
            ("Sheet.Sheet.3!X", 1, true),
        ] {
        assert!(
            note["words"].as_str().unwrap().contains("renumbers shape ids, glue points and style names, and recomputes connector routes"),
            "{note}"
        );
    /// A session with `n` rectangles dropped on the first page: each an instance of the master the drop adds.
        for (formula, own, name, another) in [
            ("Sheet.2!Width", 1, Some("A"), true),
            ("Sheet.1!Width", 1, Some("A"), false),
            ("sheet.1!Width", 1, None, false),
            ("B!Width", 1, Some("A"), true),
            ("b!Width", 1, Some("B"), false),
            ("B!Width", 1, None, true),
            ("B.2!Width", 2, Some("B"), false),
            ("B.2!Width", 3, Some("B"), true),
            ("B.2!Width", 2, Some("A"), true),
            ("A.1!Width", 1, Some("A"), false),
            ("ThePage!PageWidth", 1, Some("A"), false),
            ("TheDoc!Width", 1, Some("A"), false),
            ("Styles!Normal!LineColor", 1, Some("A"), false),
            ("Pages[1]!A!Width", 1, Some("A"), true),
            ("Masters[1]!Sheet.1!Width", 1, Some("A"), true),
            ("LISTSHEETREF(2)!Width", 1, Some("A"), true),
            ("Width*2", 1, Some("A"), false),
            ("Prop.Cost", 1, Some("A"), false),
            ("1+B!Width", 1, Some("A"), true),
            ("-B!Width", 1, Some("A"), true),
            ("B!Width%", 1, Some("A"), true),
            ("IF(1,2,B!Width)", 1, Some("A"), true),
            ("MAX(1,MIN(2,Sheet.9!X))", 1, Some("A"), true),
            ("MAX(1,MIN(2,Width))", 1, Some("A"), false),
            ("LISTSHEETREF(Sheet.9!X)!Width", 1, Some("A"), true),
            // A qualifier with an index that is no `Pages` or `Masters`, and a name after `Styles`, name no shape (and set nothing for the qualifier that follows).
            ("Foo[1]!B!Width", 1, Some("B"), false),
            ("Styles!Normal.3!LineColor", 1, Some("A"), false),
            ("Foo[1].5!Width", 1, Some("A"), false),
            ("Foo.5[2]!Width", 1, Some("A"), false),
            ("Styles!Normal!LineColor", 1, Some("A"), false),
        ] {
}

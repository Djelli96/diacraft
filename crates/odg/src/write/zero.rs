//! Zero-width elements and kept fields in a paragraph written whole.
//!
//! A bookmark, a reference mark (each a point or a range's two ends), a soft page break and a field the model holds as plain text hold no characters or only
//! characters the model has, and the model has no place for the element: it keeps the element's bytes, and when its paragraph is written whole the writer
//! puts the element back, where R10 says. This module is the part of that rule that needs no bytes of the part (the part holds the paragraph's text, the
//! elements hold their own bytes):
//!
//! * **What an element is** ([`mark_name`], [`field_name`]): the local names the writer places. A name R10 does not name (a change mark, an index mark, a link,
//!   any other field) is no element of this module, and a paragraph that holds one is refused in words where the writer cannot keep it.
//! * **Where an element goes** ([`land`], [`Mapping`]): an element's offset in the model's text (as the reader counts) is carried over by the block's common
//!   prefix and suffix (item 3), to the paragraph the new text has there, or, when the new side holds no paragraph, to the start of the next paragraph the plan
//!   keeps, or the end of the last (item 3); a field is kept when its characters lie wholly in the prefix or the suffix (item 4). **A field the model holds as a field
//!   whose characters a refresh changed** keeps its element too, written again around the new characters where the model has them (the changed fields of a
//!   block and the model's fields no kept field lands on are paired in order, when there are as many of each; anything else is item 4's plain text and note).
//! * **How the characters round it are written** ([`Spaces`], item 6): a paragraph with elements is written in one pass over its characters, and a space is
//!   written as `text:s` where a plain one would not read back as one space: after another space with only elements between, at the start of the paragraph
//!   after elements alone, after a field, and at its end.

use std::collections::HashMap;

use crate::read::readback::MOST_SPACES;
use diacraft_sort::SharedSort as _;
/// Carries the elements of the old paragraphs of one block over to where the new text has them (R10 item 3 and 4), adding them to `landed` in the order they stood
/// in, and the names of the fields whose characters changed (written as the new characters, without the element) to `plain`. `steps` counts the characters
/// compared. `Err` in words for what is not placed.
    let mut changed = 0usize;
    for ((index, _), (start, len)) in block.old.iter().zip(&old_at) {
        let Some(zeros) = anchors.get(index) else { continue };
            out.push_str(&super::text::escape_text(plain));
    /// Notes that an element was written that shows `len` characters **the last of which is no white space** (the model writer's fields, [`crate::write::text::model`]): a space after it
mod tests {
    use super::*;

    fn zero(at: usize, len: usize, field: Option<&'static str>, seq: usize) -> Zero {
        for name in ["bookmark", "bookmark-start", "bookmark-end", "reference-mark", "reference-mark-start", "reference-mark-end", "soft-page-break"]
        {
    fn land_one(
        old: &[&str],
        new: &[&str],
        zeros: Vec<(usize, Zero)>,
        before: Option<usize>,
        after: Option<usize>,
    ) -> (Vec<Landed>, Vec<&'static str>) {
}

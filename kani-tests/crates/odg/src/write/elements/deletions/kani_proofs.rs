//! Kani proof of whether a section says a deletion ([`says_a_deletion`]).
//!
//! **Not proved here:** [`rows_left`], which copies the section and drops rows from the copy: out of reach (`docs/proofs.md`). The unit tests hold it.

use std::mem::ManuallyDrop;
use std::sync::Arc;

use diacraft_doc::Row;

use super::*;

/// [`says_a_deletion`] of a section of three rows, **any** of them deleted, and the section too or not: true exactly when one of the four is.
#[kani::proof]
#[kani::unwind(4)]
fn a_section_says_a_deletion_exactly_when_it_or_a_row_of_it_is_deleted() {
    let (deleted, gone): ([bool; 3], bool) = (kani::any(), kani::any());
    // Nothing is dropped: what a row and a section hold beside their fields is dropped by glue that calls itself.
    let mut section = ManuallyDrop::new(Section::new("Geometry", Some(0)));
    section.del = gone;
    let rows = deleted.map(|del| Arc::new(Row { del, ..Row::default() }));
    std::mem::forget(std::mem::replace(&mut section.rows, Vec::from(rows).into()));
    let got = says_a_deletion(&section);
    assert!(got == (gone | deleted[0] | deleted[1] | deleted[2]));
    kani::cover!(!got, "nothing deleted");
    kani::cover!(got & !gone & !deleted[0] & !deleted[1], "the last row deleted alone");
}

//! **Where they live.** A sheet's **title** is the value of the `Value` cell of the row `visAltText` of its `User` section, and its **description** is the same for the row
//! `visAltDescription` (the names the public files use, exactly, and no other row is alt text). There is no second source of truth: the texts are cells, so the formats,
//! undo and the ShapeSheet window see them as any `User` row.
//!
//! **How they inherit.** The text is **found, not copied**: a sheet's own row if it has one that is not deleted, else its master shape's (for an instance and for
//! a member of one), else nothing. [`read`] asks the document's resolver for the `Value` cell, which already walks the sheet and then its master shape; a row
//! deleted here (`Del`) hides the master's. **A master's page sheet is not a master shape**: an instance never inherits from it, and the resolver does not walk to it.
//! A text found in a style, or in the root style, is not alt text either: only the sheet and its master shape are looked at.
//!
//! **What a text is.** The cell's value as it is, with no trimming; a number is its text; an error value or a missing value is the empty text. **A sheet has alt text** when its
//! title or its description holds a character that is not white space (Unicode `White_Space`: [`is_blank`]).
//!
//! **What a read costs.** One resolution of two cells on a sheet, through the resolver the caller holds: a walk of a page's shapes asks for each shape with the one resolver, so the
//! maps of masters are built once. The text is borrowed from the document, never copied.

use std::sync::Arc;

use crate::cell::{Cell, FormulaSlot};
use crate::name::CellName;
use crate::resolve::{Located, Resolver, Source};
use crate::sheet::{CellAddr, Row, RowKey};
use crate::sheet_ref::{Owner, SheetRef};
use crate::value::Value;
/// One of the two texts of a sheet, as [`read`] finds it.
/// The title and the description of `sheet`, found as R13 says: the sheet's own row, else its master shape's, else nothing. A sheet that is not in the document has none.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

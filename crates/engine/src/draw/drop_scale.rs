//! Dropping a master on a page of another drawing scale: the range of eight.
//!
//! A master carries a drawing scale of its own on its page sheet, and the page it is dropped on carries another. A scale is `PageScale` over `DrawingScale` (both
//! in inches), the master's *s*<sub>m</sub> and the page's *s*<sub>p</sub>; the ratio is *r* = *s*<sub>m</sub> / *s*<sub>p</sub>, and *k* is the greater of *r* and 1/*r*.
//!
//! * **Within the range** (*k* up to 8: a relative 1E-9 above 8 still counts, so that 1:12 against 1:96 is within after a division): the
//!   instance keeps the master's size in drawing units and **nothing is written**.
//! * **Beyond it**: the instance keeps the master's size on paper. The drop writes `DropOnPageScale` = *r* (a plain value with all its digits, no unit) on the
//!   top-level shape, and `Width` and `Height` as the master's times *r*.
//! * **A size formula**: one that a `GUARD` protects stays inherited and is recalculated, and so does one that the shape's lock keeps (`LockWidth` or
//!   `LockHeight` set and the cell a formula: the height of a group of compartments, which a resize keeps too); a plain value or an unguarded formula is replaced by the scaled
//!   value, as a resize replaces it. A one-dimensional shape's `Width` is the distance between its ends, so a formula of the ends is left to follow them and only a plain `Width`
//!   is scaled.
//! * **A one-dimensional master** (**DROPSCALE-1D-1**): its ends lie along the master's direction, the master's length times *r* apart, centred on the drop point.
//! * **Members**: only the top-level shape is written; the members of a group follow by their own formulas. **A master of several top-level
//!   shapes** is the one exception: the members that stand for its top-level shapes are written as the top-level shape is, and their offsets from
//!   the instance's local pin are the master's times *r*.
//! * **What is never written**: text size, line weight, geometry, connection points, the local pin of a shape, constants in formulas. A recalculation follows
//!   the cells written, so a formula that reads `Width` or `DropOnPageScale` has its result.
//! * **Unusable scales**: a `PageScale` or `DrawingScale` that is absent, 0, negative or not a number reads as one inch, each by itself.
//! * **Bounds**: a ratio that is not a finite number above 0, or a size, end or factor that would not be finite or would pass [`MAX_COORD`],
//!   drops the master as within the range, with words in the answer.
//! * **What is not a drop**: a paste, a duplicate, a move, Change Shape ([`Follow::Never`]) and a later change of the page's
//!   scale write none of this.
//!
//! The function that tells within from beyond ([`class_of`]) and the ones that read a scale ([`usable_length`], [`scale_of`]) are small, pure and total.

use diacraft_calc::Changes;
use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, Shape, ShapeRef, Sheet, SheetRef, Value};

use super::read::{Pose, Reader};
use super::worked::Worked;
use super::{MAX_COORD, Problem, checked, shape_mut};
pub const EDGE_TOLERANCE: f64 = 1.0e-9;
/// of [`Scaling::of`] says so in words.
/// The size, in drawing units, of a built-in master (drawn at 1:1) of `width` by `height` dropped on a page of `k` drawing units to a paper inch, **for a drop that is made by code
/// and not by an instance of the master** (BPMN's Pool, `cmd/swimlane.rs`): the master's own size within the range of eight, and beyond it its size on paper, which is its times the ratio,
    super::settle::commit(doc, page, &Changes { cells: changed, ..Changes::default() })
    let at = super::page_index::find_shape(doc, page, id).ok_or_else(|| Problem::failed("the new shape went away"))?;
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        for (master, page) in
            [(1.0e300, 1.0e-300), (1.0e-300, 1.0e300), (f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (1.0, 0.0), (0.0, 1.0)]
        {
        assert_eq!(
            none.scale(f64::INFINITY),
            Some(f64::INFINITY),
            "a value that is not scaled is passed on as it is: the caller's own checks refuse it"
        );
    }
}

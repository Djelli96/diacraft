//! `_ELLIPSE_THETA` and `_ELLIPSE_ECC`: the two reserved functions that fill the `C` and `D` cells of an
//! elliptical arc's row, the axis angle and the axis ratio of the arc's ellipse once its shape is resized. About
//! 418,000 saved cells call them; the rules were fitted on saved values and tested on repositories the fit did not use,
//! and the application describes neither.
//!
//! **The arguments** are the old angle `c` (radians), the old axis ratio `d`, the old width and height `w0` and `h0`, and the new width and height
//! `w1` and `h1`; `_ELLIPSE_ECC` takes a seventh, `a`, the angle to measure along (the row's `C`). Before the resize
//! the arc's ellipse has a half-axis of length `d` along `c` and one of length 1 across it. The resize scales x by `sx = w1 / w0` and y by
//! `sy = h1 / h0`, so the half-axes become `u = (sx·d·cos c, sy·d·sin c)` and `v = (-sx·sin c, sy·cos c)`.
//!
//! **`_ELLIPSE_THETA`** is the direction of the resized ellipse's longer axis, put between -pi and 0 (step 3), after two steps that stop first
//! A width or height collapsed to 0 with the other above 0 gives 0 (step 1), and a ratio of exactly 1, a circle whose angle means nothing, gives
//! 0 (step 2), both before anything is divided. **`_ELLIPSE_ECC`** is the ratio `along / across` of the resized ellipse measured along `a` and
//! across it, 1 for a collapsed size when `a` is 0.
//!
//! **Project rules, as the spec tags them.** An exact 0 from the axis step stays 0 and is not moved to -pi. An argument that is an error
//! comes back as the result (the registry does it), a wrong count is `#VALUE!` (the registry), and every other invalid argument is `#NUM!`: a
//! value that is not finite, a ratio or an old size of 0 or less, a negative new size, both new sizes 0, a collapsed size with a seventh argument
//! other than 0, and a scale that is not finite, and so is a sum of squares of the axes that overflows (the same rule for a finite scale whose
//! square is not: a finite wrong angle must not come out of an infinity). `_ELLIPSE_ECC` with an `across` of 0 outside the collapsed case is `#NUM!`. A seventh
//! argument that is no axis of the resized ellipse is measured as written all the same.
//!
//! **Cost.** Constant: a few dozen multiplications, a step for the call. The comparison of the two cells by the curve they describe together is in
//! `compare.rs` and uses [`theta`] and [`ecc`] as they are.
use crate::eval::{Evaluator, Site};
use crate::registry::{FnDef, eager};
use crate::value::{CellError, Value};

type Slots<'a> = &'a [Option<Value>];

/// `_ELLIPSE_THETA(c, d, w0, h0, w1, h1)`: the direction of the resized ellipse's longer axis, from -pi to 0.
/// `_ELLIPSE_ECC(c, d, w0, h0, w1, h1, a)`: the ratio of the resized ellipse measured along `a` and across it.
#[cfg(test)]
mod tests {
}

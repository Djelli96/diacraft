//! The selection writer: cells, as the engine maps a selection of a drawing to them, written as the
//! XML of one model (`mxGraphModel`, its root cell `0` and its layer `1` first), and that XML percent-encoded as a URI component, the text a copy puts on the clipboard.
//! The writer of whole files ([`crate::write_file`]) shares its cell, its escaping, its numbers and its style strings.
//!
//! Our rule. *What is written.* This module writes only what it is given: the engine says what each shape is (its box in px, its style's keys, its label,
//! its link, its connector's ends and points), the inverse of the reader's mapping, and this module writes it as the reader reads
//! it (a cell, its geometry, a wrapper `UserObject` for a link). Every value is escaped for an attribute: `&`, `<`, `>`, `"` and the
//! three white-space characters as references, and the characters XML cannot hold (R11 step 4's) left out. Every number is finite, rounded to a hundredth of a px, a share to four decimals.
//! A style's keys never hold `;` or `=` and its values never `;` (one is left out with the character), so a style reads back as it was written (S-R1: a key ends at its
//! first `=`, and the value is all the rest; W-R10).
//!
//! **Budgets.** At most [`MAX_CELLS`] cells; the XML and its encoding each at most the bytes the caller gives, checked as they grow, so that nothing past the cap is
//! ever held. A write past either is refused, with what was passed.

use std::fmt::Write as _;

use crate::decode::keep_char;
/// A text that grows within a cap of bytes.
struct Capped {
    out: String,
    cap: usize,
}

impl Capped {
    fn check(&self) -> Result<(), WriteError> {
mod tests {
        for (n, text) in [
            (0.0, "0"),
            (-0.001, "0"),
            (1.5, "1.5"),
            (2.0 / 3.0, "0.67"),
            (-12.345, "-12.35"),
            (f64::NAN, "0"),
            (f64::INFINITY, "0"),
            (1e6, "1000000"),
        ] {
}

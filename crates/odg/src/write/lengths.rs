//! Lengths as the writer writes them (design, "Lengths"): the shortest decimal that reads back to the cell's value, in
//! the attribute's own unit, never with an exponent.
//!
//! The reader turns `n` of a unit into inches by one division (`read::units::length`), so the writer asks the reader's own function whether a
//! candidate reads back, and does not repeat its arithmetic. A candidate is the value in the unit, rounded to 1, 2, 3, ... significant digits;
//! the first that reads back wins. **A value that came from a file is reached exactly** (`2.5cm` is 2.5 divided by 2.54, and 2.5 is the
//! first candidate that gives that number back), which is what a round trip needs. A value a calculation made (a pin and half a width, taken
//! away again) can differ from a decimal's reading by the last bit or two, and then no short decimal gives it back to the bit and a long one
//! is not what a person wrote: up to 11 digits a candidate that reads back within [`TOLERANCE`] of the value is taken as the value (a
//! millionth of a millimetre at the size of a page, below what any producer writes), and beyond them only an exact reading is, up to the
//! 17 digits that always give a double back. A value with no decimal that reads back to the bit within those, and the last 17 digits of it
//! are the nearest there is, is written as the 17.

use crate::read::units::{LenUnit, length};
mod tests {
}

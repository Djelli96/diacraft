//! Kani proofs of group K3 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! Two pieces of the EMF+ reader that take sizes and counts from the file.
//! - `Cursor`, over the optional data of a pen or a brush, for **every** place, length and size: an offset it gives starts bytes that end
//!   within its length (so it is below the length unless nothing is asked), it moves by exactly what it gave and otherwise stays, it never
//!   moves back, and no sum overflows; `take_if` takes only when its bit is set, and then as `take`.
//! - `merge_positions`, for **every** list of up to four code units and every count of up to four positions: it reads nothing past either
//!   list and keeps the position of the first unit of each character the standard library's decoder makes of the units (the second of a
//!   surrogate pair is dropped), then one for each position past the units. When there are as many positions as units, as in the reader,
//!   there is exactly one position per character. The positions are distinct values that tell which was kept: the code only copies them.

use super::{Cursor, merge_positions};
use crate::kani_proofs::{MOST_UNITS, char_starts};

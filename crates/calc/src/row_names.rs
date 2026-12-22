//! A row named in another letter case.
//!
//! **The rule.** A row's name in a reference matches without regard to letter case. Where more than one row of a section would match, the
//! exact spelling wins, then the lower `IX` (a tie-break with no sample, as no file holds two rows that differ only in case); a row of a nearer
//! sheet (the shape, then its master's shape, then the styles) comes before one of a farther sheet, as it does in any lookup.
//! A cell's name inside the row still matches exactly.
//!
//! **How it is found.** The exact lookup is the resolver's and is tried first, on the sheet itself, for it is the common case. Only when that finds
//! nothing is the section's index built: every spelling its rows have, and for each name folded to lower case the row that wins, listed once for a
//! sheet and a section and kept (`Evaluator::respell_row`). A lookup is then a hash of the name and no scan of the rows, however many a hostile
//! section holds. The listing is charged by the rows and bytes it walks, as it is built.
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
}

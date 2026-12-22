//! The arithmetic of a doubling and a halving: portions, places, generations, the rows after a halving, the formulas of a new point and the successor of a removed one
//! (design §3 to §6). Nothing here reads a document: the functions take
//! numbers and give numbers or text, so each can be checked on its own.
//!
//! * **Portions and places.** A doubling puts a new point in the middle, by arc length, of every portion of an edge ([`new_places`]): an open edge's N points have N + 1 portions
//!   (the stretches between points and from each end to the point nearest it), a closed edge's N points have N gaps round the curve (the last one past the start), and an empty
//!   closed edge gets two points, its start and halfway round. [`doubling_adds`] counts them and [`fits`] holds the sum to the cap.
//! * **Generations.** A doubling's points are one generation newer than the newest of the edge ([`next_generation`]); a halving takes the newest ([`halving_picks`]) and never an
//!   original, which is generation 0.
//! * **Rows.** A halving closes the gaps its removed rows leave ([`close_gaps`]).
//! * **Formulas.** A new point on a straight edge is a share of the box where both ends of its edge are shares, a plain length where both are plain lengths and a formula over the
//!   cells of the two ends otherwise ([`blend`]); a share is written as the masters write one ([`share_text`]).
    pub fn of_number(number: f64, is_share: bool, size: f64) -> EndAxis {
pub fn common_way_out(ways: &[(f64, f64)]) -> Option<(f64, f64)> {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}

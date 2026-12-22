//! The obstacles and the wires, in the buckets of a uniform grid (the layout of the engine's snap index: uniform cells, a list of big boxes every query looks at, and
//! each visit counted), and the bounded queries the search asks of them.
//!
//! Nothing here iterates a hash map: the buckets are a `BTreeMap`, so every answer is the same on every machine.

use crate::work::{Step, Work};

/// The most bucket entries one query visits (a box in several buckets is an entry in each). A query that reaches it is cut, and says so.
pub const MAX_QUERY_VISITS: usize = 4_096;
/// The most buckets one box may cover before it is a big box, one of a list every query looks at.
pub const MAX_BUCKETS_PER_BOX: i64 = 16;
/// The most entries the search's area query visits: it reads every box and leg of an area, at most 2,048 boxes and 4,096 legs, a few buckets each.
pub(crate) const MAX_AREA_VISITS: usize = 16_384;
/// The most legs one wire may have, and the most legs all the wires may have: a wire past either is left out and counted.
pub const MAX_WIRE_LEGS: usize = 4_096;
pub const MAX_WIRES_LEGS: usize = 400_000;

/// The bucket a coordinate falls in: no overflow for any input, and a number that is not finite goes to the outermost bucket on its side (NaN to the middle one).

/// The size of a bucket for boxes with these longer sides: twice the median, and never below a millionth.
fn cell_for(mut sides: Vec<f64>) -> f64 {
    sides.retain(|s| s.is_finite() && *s > 0.0);
    sides.sort_by(f64::total_cmp);
    let median = sides.get(sides.len() / 2).copied().unwrap_or(1.0);
    (2.0 * median).clamp(1.0e-6, 1.0e6)
}

struct Index {
    fn new(cell: f64) -> Index {
    fn insert(&mut self, slot: u32, r: &Rect) {
    fn remove(&mut self, slot: u32, r: &Rect) {
    /// The slots in the buckets the window touches, each once and in order, at most [`MAX_QUERY_VISITS`] entries looked at and each charged. `true` when the query was cut.
    fn gather(&self, window: &Rect, work: &mut Work, out: &mut Vec<u32>, cap: usize) -> bool {
    pub fn query_into(&self, window: &Rect, work: &mut Work, hits: &mut Vec<Obstacle>) -> bool {
    skipped: usize,
    live: usize,
    built_for: usize,
}

impl Wires {
    /// The wires of `list`, bucketed. A wire of more than [`MAX_WIRE_LEGS`] legs, or past [`MAX_WIRES_LEGS`] legs in all, is left out and counted, and so is a repeated `id`.

#[cfg(kani)]
mod kani_k9;

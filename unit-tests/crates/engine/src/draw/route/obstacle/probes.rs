//! Test-only reads of the shapes a walk of the obstacles reaches.

use diacraft_route::Work;

use super::{Found, HiddenLayers, Reader, ShapeRef, candidates_below, read_candidate};

/// Every two-dimensional shape a walk of the obstacles reaches from the top-level shape `top`, read here with the rest (no work refused), in document order.
pub(crate) fn candidates_of(reader: &Reader<'_>, top: &ShapeRef, layers: &HiddenLayers, budget: &mut usize) -> Found {
    if let Ok(facts) = read_candidate(reader, top, layers) {
        return candidates_below(reader, top, facts, layers, budget, &mut Work::new(u64::MAX));
    }
    // A shape that is never an obstacle is looked at all the same: it takes one from the budget.
    let cut = *budget == 0;
    *budget = budget.saturating_sub(1);
    Found { cut, ..Found::default() }
}

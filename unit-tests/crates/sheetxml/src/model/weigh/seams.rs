//! What the tests read of the counts of a model: the walks made whole.

use std::cell::Cell as Counter;

use super::WALKS;

/// How many times the calling thread has counted documents **whole** ([`held_bytes_of`](crate::model::held_bytes_of)): the tests hold the work an edit does to a count of this, which a time does not
/// tell from the load of the machine. An edit that keeps the count it had ([`grown`](super::grown), [`Released`](super::Released)) walks what it changed and does not move this.
#[must_use]
pub fn whole_walks() -> u64 {
    WALKS.with(Counter::get)
}

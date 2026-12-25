//! What the tests read of a read of a file: how many blobs threads inflated before the decode asked for them. Nothing else of the read depends on it.

use std::cell::Cell;

thread_local! {
    static AHEAD: Cell<usize> = const { Cell::new(0) };
}

/// Takes the number of blobs a read inflated on threads before its decode asked for them.
pub(crate) fn inflated_ahead(count: usize) {
    AHEAD.with(|ahead| ahead.set(count));
}

/// How many blobs the last read of the calling thread inflated ahead: none at one thread.
pub fn blobs_ahead() -> usize {
    AHEAD.with(Cell::get)
}

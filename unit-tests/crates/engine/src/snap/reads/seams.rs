//! What the tests of the pages' reads reset: the calling thread's count.

use super::{COUNTS, Counts};

/// Starts the calling thread's count again from nothing.
pub fn reset_counts() {
    COUNTS.with(|c| c.set(Counts::default()));
}

//! The time a read of the system clipboard is given. It is real time, on the thread that reads, not the window's clock: a host drives the
//! read off the window's thread, and a test of the window drives its own.

use web_time::Instant;

/// Whether `deadline` has passed.
pub(super) fn passed(deadline: Instant) -> bool {
    Instant::now() >= deadline
}

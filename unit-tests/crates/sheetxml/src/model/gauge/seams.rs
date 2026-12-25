//! What the tests read of the gauges: the text they have measured.

use super::SCANNED;

/// How many bytes of text the calling thread's gauges have read to measure its XML: the tests hold the work of a walk to the bytes the drawing holds, and not the places that share them.
#[must_use]
pub fn gauge_bytes_read() -> u64 {
    SCANNED.with(std::cell::Cell::get)
}

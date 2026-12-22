#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{cluster_step, face_search, glyph_copy, shaper_call};
#[cfg(feature = "test-support")]
pub use on::{cluster_steps, face_searches, glyph_copies, reset, shaper_calls};

#[cfg(not(feature = "test-support"))]
pub(crate) fn cluster_step() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn shaper_call() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn face_search() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn glyph_copy(_n: usize) {}

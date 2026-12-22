#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{asked, cells_walk, committed, stepped};
#[cfg(feature = "test-support")]
pub use on::{cells_walked, commits, formulas_asked, reset, steps};

#[cfg(not(feature = "test-support"))]
pub(crate) fn committed(_: u64) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn stepped(_: u64) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn asked() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn cells_walk(_: usize) {}

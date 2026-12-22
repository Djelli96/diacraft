#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub use on::{name_bytes, name_comparisons, reset};
#[cfg(feature = "test-support")]
pub(crate) use on::{name_bytes_looked_at, name_comparison};

#[cfg(not(feature = "test-support"))]
pub(crate) fn name_comparison(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn name_bytes_looked_at(_: usize) {}

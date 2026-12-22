#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{file_bytes, language_tag, language_tag_char, path_elements_held};
#[cfg(feature = "test-support")]
pub use on::{file_bytes_read, language_tag_chars, language_tags, longest_tag_read, peak_path_elements, reset};

#[cfg(not(feature = "test-support"))]
pub(crate) fn language_tag() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn language_tag_char() {}
#[cfg(all(not(feature = "test-support"), not(target_arch = "wasm32")))]
pub(crate) fn file_bytes(_: u64) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn path_elements_held(_: usize) {}

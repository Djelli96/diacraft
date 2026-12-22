#[cfg(feature = "test-support")]
mod on {
}

#[cfg(feature = "test-support")]
pub(crate) use on::{bracket_points_held, clip_parts, clip_points_moved, object_points, points, region_rects, slot_passed};
#[cfg(feature = "test-support")]
pub use on::{
    clip_parts_copied, clip_points_transformed, object_points_made, peak_bracket_points, points_gathered, region_rects_gathered, reset, slots_passed,
};

#[cfg(not(feature = "test-support"))]
pub(crate) fn points(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn slot_passed() {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn region_rects(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn clip_parts(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn clip_points_moved(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn bracket_points_held(_: usize) {}
#[cfg(not(feature = "test-support"))]
pub(crate) fn object_points(_: u64) {}

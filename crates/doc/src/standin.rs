//! The pictures a drawing holds that are not drawn from their own bytes, SVG and WebP, and the PNG that stands in for one
//! (owner ruling of 2026-12-04).
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use crate::shape::Media;
/// The pixels to the inch of a drawn stand-in.
pub const STAND_IN_PPI: f64 = 150.0;

/// The longest side of a drawn stand-in, in pixels.
pub const STAND_IN_MAX_SIDE: u32 = 4096;
const MAX_STAND_IN_BYTES: u64 = 512 * 1024 * 1024;

/// The size in pixels of the stand-in of a frame `width` by `height` inches on paper: [`STAND_IN_PPI`] pixels to the inch, the longer side at most
/// [`STAND_IN_MAX_SIDE`] and each side at least 1.
mod tests {
    use super::*;

    fn media(content_type: &str, bytes: &[u8]) -> Arc<Media> {
}

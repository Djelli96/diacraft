//! The gradient the fill of a shape is, worked out to numbers.

/// The gradient the fill of a shape is, worked out to numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownGradient {
    /// The layout as `FillGradientDir` says it, 0 to 13.
    pub dir: u8,
    /// The angle of a linear one in radians, as `FillGradientAngle` says it.
    pub angle: f64,
    /// The colour of each stop as `0xRRGGBB` and its place from 0 to 1, in the order of the places. Ten at the most count.
    pub stops: Vec<(u32, f64)>,
}

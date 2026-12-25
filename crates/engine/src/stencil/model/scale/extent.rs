//! A size a source gives, in millimetres.

/// A size a source gives, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Extent {
    /// A box, width by height.
    Box(f64, f64),
    /// A one-dimensional shape, its ends this far apart.
    Line(f64),
    /// The width alone.
    Width(f64),
}

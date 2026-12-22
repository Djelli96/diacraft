//! Gradients.
//!
//! A gradient is laid over a **box**: the extents of the shape's fillable paths in the gradient's frame. The frame is the shape's
//! own when the gradient turns with it (`RotateGradientWithShape` 1) and the page's when not.
//!
//! * Linear (direction 0): laid out in the box's unit square and stretched with it: `t = 0.5 + (u - 0.5) cos a + SIGN (v - 0.5) sin a`,
//!   `u` and `v` the shares of the box's width and height from its lower left, so the bands lean with a box that is not square. A box with no extent
//!   one way (a straight line's stroke) has no unit square: the stops run along the other way, over its length. The sign is
//!   [`GRADIENT_ANGLE_SIGN`](crate::style::GRADIENT_ANGLE_SIGN). Another program's gradient from an `.odg` keeps its bands square to the angle
//!   (`odf_gradient.rs`): `t = 0.5 + (p - centre) . d / (W|cos a| + H|sin a|)`, opposite corners at 0 and 1.
//! * Radial (1 to 7): the distance in shares of the box from the origin of the table, over the distance to the farthest corner, so the
//!   bands are ellipses on a box that is not square.
//! * Rectangular (8 to 12) is stepped in nested rectangles: the rasteriser has no such gradient.
//! * Along the path (13) paints as direction 10 (the fallback).
//!
//! Colours blend as the straight RGB bytes and alpha, not premultiplied.
use crate::limits::RECT_GRADIENT_BANDS;
use crate::style::{GRADIENT_ANGLE_SIGN, GradientSpec, Stop};
use crate::target::{Gradient, GradientKind, GradientStop, Paint};

/// How `t` of a linear gradient at `angle` grows along x and y of a box `w` by `h`, per unit of the frame (x right, y up)
/// `t = 0.5 + (u - 0.5) cos a + SIGN (v - 0.5) sin a`, with `u` and `v` shares of the box, or, when `square_bands`, bands square to the angle that reach
/// from corner to corner. `None` for a box with no extent either way, and where the numbers do not make a gradient.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        // As the owner ruled it: 2 by 1, 45 degrees.
}

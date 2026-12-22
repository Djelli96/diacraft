//! What a metafile reads to: a display list in **frame coordinates**, which are device pixels with the origin at the frame's top-left
//! corner, x right and y down. `render` stretches the frame's rectangle onto the picture box and needs no knowledge of EMF.
//!
//! Paths are stored in 32-bit floats: a picture can hold a million items and the list is kept between frames. Every number in a
//! [`Picture`] is finite.

use std::sync::Arc;

/// A point in frame coordinates.
pub type Pt = [f32; 2];

/// One step of a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(Pt),
    Line(Pt),
    Cubic(Pt, Pt, Pt),
    Close,
}


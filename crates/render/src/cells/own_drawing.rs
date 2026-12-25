//! Where a shape's own drawing, its outline and its words, is painted by its `DisplayMode`: one rule for the renderer and for a writer
//! that must show what the page shows.

/// Where a shape's own drawing is painted among its members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnDrawing {
    /// Not painted: neither outline nor words.
    Hidden,
    /// Before the members.
    Behind,
    /// After the members, which is what a shape with no `DisplayMode` has.
    InFront,
}

impl OwnDrawing {
    /// The place `DisplayMode` `mode` gives.
    pub fn of(mode: f64) -> OwnDrawing {
        if mode >= 1.5 {
            OwnDrawing::InFront
        } else if mode >= 0.5 {
            OwnDrawing::Behind
        } else {
            OwnDrawing::Hidden
        }
    }

    /// Whether the drawing is painted before the members, and whether after them.
    pub fn behind_and_in_front(self) -> (bool, bool) {
        (self == OwnDrawing::Behind, self == OwnDrawing::InFront)
    }
}

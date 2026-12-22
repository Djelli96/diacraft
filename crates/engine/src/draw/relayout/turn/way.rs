/// How the places turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A quarter turn clockwise.
    Right,
    /// A quarter turn counter-clockwise.
    Left,
    /// Mirrored left to right.
    FlipHorizontal,
    /// Mirrored top to bottom.
    FlipVertical,
}

impl Way {
    /// Whether this way mirrors (Flip Diagram) and does not turn (Rotate Diagram).
    pub fn is_flip(self) -> bool {
        matches!(self, Way::FlipHorizontal | Way::FlipVertical)
    }

    /// Where the vector `v` points after the gesture (y goes up the page).
        match self {
            Way::Right => (y, -x),
            Way::Left => (-y, x),
            Way::FlipHorizontal => (-x, y),
            Way::FlipVertical => (x, -y),
        }
    }
}


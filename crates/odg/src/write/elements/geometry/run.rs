/// The rows of a section from one `MoveTo` to the next: a run of the stroke.
#[derive(Clone, Debug, PartialEq)]
}

impl Run {
    fn end(&self) -> Pt {
        match self.pieces.last() {
            Some(Piece::Line(p) | Piece::Arc { to: p, .. } | Piece::Cubic { to: p, .. } | Piece::Quad { to: p, .. }) => *p,
            None => self.start,
        }
    }

    /// A run that goes on and ends where it began.

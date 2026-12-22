    Line { a: Point, b: Point },
    Curve { start: Point, end: Point, els: Vec<PathEl> },
}

impl Piece {
        match self {
            Piece::Line { a, .. } => *a,
            Piece::Curve { start, .. } => *start,
        }
    }


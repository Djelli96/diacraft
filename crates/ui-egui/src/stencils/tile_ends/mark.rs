
/// One line end: its pieces, and how far from the vertex the line stops (0 for an open mark).
#[derive(Clone, Debug, PartialEq)]
}

impl Mark {
    /// How far back from the vertex the mark reaches, and how far the line stops: the longer of the two, for the room two marks take.
        let reach = self.pieces.iter().flat_map(|p| p.points().iter().map(|q| q.0)).fold(0.0_f64, f64::max);
        reach.max(self.stop)
    }

        let back = |p: &Piece| p.points().iter().map(|q| q.0).fold(f64::MIN, f64::max);
        let rearmost = self.pieces.iter().filter(|p| !matches!(p, Piece::Open(_))).max_by(|a, b| back(a).total_cmp(&back(b)));
        matches!(rearmost, Some(Piece::Solid(_)))
    }
}


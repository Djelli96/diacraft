}

impl Art {
    /// Whether the rearmost closed part, whose back the shaft stops at, is solid: an opaque line then overlaps it.
        let mut rearmost: Option<(f64, Paint)> = None;
        for piece in &self.pieces {
            if let Piece::Closed(form, paint) = piece {
                let back = form.back();
                if rearmost.is_none_or(|(farthest, _)| back > farthest) {
                    rearmost = Some((back, *paint));
                }
            }
        }
        rearmost.is_some_and(|(_, paint)| paint == Paint::Solid)
    }
}


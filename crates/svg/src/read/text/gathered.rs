/// What the walk of one `text` element gathers.
#[derive(Default)]
        if text.is_empty() {
            return;
        }
        if self.pieces.is_empty() || self.pending.moves() {
            self.pieces.push(Piece { ask: std::mem::take(&mut self.pending), runs: Vec::new() });
        }
        self.pending = Ask::default();
        if let Some(piece) = self.pieces.last_mut() {
            piece.runs.push(Found { text, style: style.clone() });
        }
    }
}


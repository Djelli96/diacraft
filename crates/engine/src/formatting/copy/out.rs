//! The document a writer of copied text makes, held to a number of bytes.

/// A document as it is made, held to a number of bytes.
pub(super) struct Out {
    pub(super) text: String,
    pub(super) most: usize,
}

impl Out {
    /// Adds `piece`, or gives `None` when the document would be longer than it may be.
    pub(super) fn push(&mut self, piece: &str) -> Option<()> {
        if self.text.len().saturating_add(piece.len()) > self.most {
            return None;
        }
        self.text.push_str(piece);
        Some(())
    }
}

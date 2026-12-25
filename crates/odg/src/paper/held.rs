//! An element of a settings part that something can be put into.

use super::edits::Edits;

/// An element of a part that has an end: where its start tag ends or, for one with no content, the two bytes that end it, and where its end tag starts.
#[derive(Clone, Debug, Default)]
pub(super) struct Held {
    pub(super) name: String,
    pub(super) start_end: usize,
    pub(super) empty: bool,
    pub(super) end: usize,
    pub(super) close: usize,
}

impl Held {
    /// Puts `content` last into the element.
    pub(super) fn put_last(&self, content: String, edits: &mut Edits) {
        if self.empty {
            edits.put((self.start_end.saturating_sub(2), self.start_end), format!(">{content}</{}>", self.name));
        } else {
            edits.put((self.close, self.close), content);
        }
    }

    /// The prefix of the element's name with its colon, or nothing.
    pub(super) fn prefix(&self) -> &str {
        self.name.split_once(':').and_then(|(prefix, _)| self.name.get(..=prefix.len())).unwrap_or_default()
    }
}

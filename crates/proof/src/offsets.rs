//! The characters and the bytes of one text: a finding is counted in characters, craft-proof counts bytes.

/// Where each character of a text starts, and the text's length in bytes.
#[derive(Clone, Debug)]
pub struct Offsets {
    starts: Vec<usize>,
    len: usize,
}

impl Offsets {
    /// The offsets of `text`, in one pass.
    pub fn new(text: &str) -> Offsets {
        Offsets { starts: text.char_indices().map(|(at, _)| at).collect(), len: text.len() }
    }

    /// The count of characters.
    pub fn chars(&self) -> usize {
        self.starts.len()
    }

    /// The byte where the character `index` starts; the text's length for the count of characters and any index past it.
    pub fn byte_of_char(&self, index: usize) -> usize {
        self.starts.get(index).copied().unwrap_or(self.len)
    }

    /// The character that starts at byte `byte`, the count of characters for the text's length, and `None` inside a character or past the end.
    pub fn char_of_byte(&self, byte: usize) -> Option<usize> {
        if byte == self.len {
            return Some(self.starts.len());
        }
        self.starts.binary_search(&byte).ok()
    }
}

/// A line of a word list.
#[derive(Clone, Debug, PartialEq, Eq)]
    Word(String),
    /// A comment, a blank line, or a line that is not a word, as it was.
    Other(String),
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// As designed.
    Full,
    /// Small icon buttons without labels.
    Compact,
    /// One button that opens the group.
    Folded,
}

impl Level {
    /// The next larger size, if there is one.
        match self {
            Level::Full => None,
            Level::Compact => Some(Level::Full),
            Level::Folded => Some(Level::Compact),
        }
    }
}


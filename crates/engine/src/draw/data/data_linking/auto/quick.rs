
/// What the link of Quick Import found.
#[derive(Debug)]
pub(crate) enum Quick {
    /// No shape of the page has a value of the data as its text.
    NoColumn,
    /// The rows were linked by this column, whose heading is given.
    Linked { column: Arc<str>, auto: Auto },
    /// The link was refused, in these words, and the drawing is as it was.
    Refused { column: Arc<str>, words: String },
}

impl Quick {
    /// Whether a shape was linked.
        matches!(self, Quick::Linked { auto, .. } if !auto.linked.is_empty())
    }

    /// The highest `ID` the graphics given by the link took, for a link that was made.
        match self {
            Quick::Linked { auto, .. } => Some(auto.decorated.highest),
            Quick::NoColumn | Quick::Refused { .. } => None,
        }
    }

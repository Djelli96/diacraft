/// An attribute the save wrote, placed in the part made: the page of the part it is on and the ordinal its element has there, and which
/// attribute it is. What the check of the bytes made reads back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
}

impl EditedTag {
    /// The order the check goes in: the tags of one part, then of one page, then of one element come together.
        (self.kind == PartKind::Styles, self.page, self.ordinal)
    }
}


/// What an editor edits: a shape's text, or the text of a box that will be made when the edit ends.
#[derive(Clone, Copy, Debug, PartialEq)]
    Shape { page: u32, id: u32 },
    New { page: u32, new: NewBox },
}

impl Target {
        match self {
            Target::Shape { page, .. } | Target::New { page, .. } => *page,
        }
    }
}

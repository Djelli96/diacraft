
/// A list of the page that holds shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ListAt {
    Page,
    /// The `draw:g` of the file with this ordinal.
    File(u32),
    /// The new group at this place among the new shapes.
    New(usize),
}

/// A shape in a list: an element of the file, by its ordinal, or a new shape, by its place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    File(u32),
    New(usize),
}

fn starved(held: usize) -> WriteError {
    WriteError::Limit { what: "memory for the plan of a page", max: held as u64 }
}


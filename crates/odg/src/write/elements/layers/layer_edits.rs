//! What a save does to the layer sets of the file for the layers that were renamed or removed, and the rows of each page it was decided from.

use std::collections::HashMap;

use super::{PageRows, SetEdit};

/// The edits of the layer sets of one save.
#[derive(Clone, Debug, Default)]
pub(crate) struct LayerEdits {
    /// The edits of the document's layer set, by the element's place among those the reader makes rows of.
    pub set: Vec<SetEdit>,
    /// The edits of the own set of each page of the file that has one, by the page's place in the file.
    pub own: HashMap<usize, Vec<SetEdit>>,
    /// The rows of each page of the model, by the page's place in the model.
    pub rows: HashMap<usize, PageRows>,
}

impl LayerEdits {
    /// Whether the document's set is changed.
    pub(crate) fn set_changes(&self) -> bool {
        SetEdit::any(&self.set)
    }

    /// Whether any layer set is changed.
    pub(crate) fn any(&self) -> bool {
        self.set_changes() || self.own.values().any(|edits| SetEdit::any(edits))
    }
}

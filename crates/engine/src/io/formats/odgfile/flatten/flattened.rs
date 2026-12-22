use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// What the shapes an earlier save flattened are, to be given again: for each by its page's `ID` and its own, the shape of the model it was made from, the
#[derive(Clone, Debug, Default)]
pub(crate) struct Flattened {
    /// The shapes flattened as members of groups, at any depth, by the page's `ID` and the shape's, with what each copy lost: one that is put at another place (a group taken apart, a shape
    /// removed from one) is flattened again, since the file holds it as that copy.
    /// The bits of what the shape's copy lost, if it was flattened.
    pub(crate) fn lost(&self, page: u32, shape: u32) -> Option<Lost> {
        self.entries.get(&(page, shape)).map(|m| m.lost)
    }

    /// What an earlier save said the shape's copy lost, as itself or as a member of a group.
        self.lost(page, shape).or_else(|| self.inside.get(&(page, shape)).copied()).unwrap_or(0)
    }

    /// Whether an earlier save flattened the shape, as itself or as a member of a group.
        self.entries.contains_key(&(page, shape)) || self.inside.contains_key(&(page, shape))
    }

    /// The shapes of the model the copies were made from, which the engine holds beside the model.
    pub(crate) fn sources(&self) -> Vec<Arc<Shape>> {
        self.entries.values().map(|m| Arc::clone(&m.source)).collect()
    }
}


//! What the harnesses of the [`Budget`] (`kani-tests/crates/sheetxml/src/lib/kani_proofs.rs`) read and set of its private fields.

use super::Budget;

impl Budget {
    /// What is held back now.
    pub(crate) fn held_back(&self) -> u64 {
        self.reserved
    }

    /// The most that was held back with a tree in it.
    pub(crate) fn most_held(&self) -> u64 {
        self.most_held
    }

    /// This budget, with the most that was held back set to `bytes` and nothing else changed.
    pub(crate) fn with_most_held(self, bytes: u64) -> Budget {
        Budget { most_held: bytes, ..self }
    }
}

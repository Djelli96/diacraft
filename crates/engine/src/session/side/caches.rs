use crate::calc_index::KeptIndex;
use crate::draw::page_index::KeptPageIndex;
use crate::draw::route_scene::KeptScenes;
/// What a document that is not active keeps besides its state.
pub(super) struct Caches {
}

impl Caches {
    /// Empty caches. The page index holds on the budget that is current, so a session makes them under its own.
        Caches { calc_index: KeptIndex::default(), route_scenes: KeptScenes::default(), page_index: KeptPageIndex::default() }
    }

    /// What the session's hold on the process's ledger counts of them: the readers of the cells and the routing scenes.
        self.calc_index.held_bytes().saturating_add(self.route_scenes.held_bytes())
    }
}


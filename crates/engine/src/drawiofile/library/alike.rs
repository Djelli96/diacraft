//! The sections that alike members of instances hold once: a member's outline is the same allocation in every instance of its master that writes it the same.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Section, ShapeList};

/// The most differing sections that are kept to compare with, for one section of one master shape: instances of a few sizes, not of every size.
const MOST_KINDS: usize = 8;

/// The sections seen, by the master, the master shape and the section's place in its sheet.
#[derive(Debug, Default)]
pub(super) struct Alike {
    seen: HashMap<(u32, u32, usize), Vec<Arc<Section>>>,
}

impl Alike {
    /// Puts, for every member of `list` and of those below it, each section that a member of an instance of `master` holds already, in place of its own.
    pub(super) fn share(&mut self, list: &mut ShapeList, master: u32) {
        self.share_at(list, master, 0);
    }

    fn share_at(&mut self, list: &mut ShapeList, master: u32, depth: usize) {
        if depth >= MAX_SHAPE_DEPTH {
            return;
        }
        for at in 0..list.len() {
            let Some(slot) = list.get_mut(at) else { break };
            let shape = Arc::make_mut(slot);
            let Some(of) = shape.master_shape else { continue };
            let sheet = Arc::make_mut(&mut shape.sheet);
            for (place, section) in sheet.sections.iter_mut().enumerate() {
                let kinds = self.seen.entry((master, of, place)).or_default();
                match kinds.iter().find(|held| **held == *section) {
                    Some(held) => *section = Arc::clone(held),
                    None if kinds.len() < MOST_KINDS => kinds.push(Arc::clone(section)),
                    None => {}
                }
            }
            self.share_at(&mut shape.children, master, depth.saturating_add(1));
        }
    }
}

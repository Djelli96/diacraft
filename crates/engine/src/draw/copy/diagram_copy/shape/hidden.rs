//! Which shapes are not to be seen at all: their cells are written hidden, and a hidden group's hides all in it.

use diacraft_doc::{CellAddr, Member, ShapeRef, SheetRef};

use super::{Mapper, Node};

impl Mapper<'_, '_> {
    /// Whether the shape is not to be seen: its own text and every `Geometry` section are hidden, and every member is hidden too.
    pub(in crate::draw::copy::diagram_copy) fn is_hidden(&self, sheet: &SheetRef) -> bool {
        let SheetRef::Shape(at) = sheet else { return false };
        self.is_hidden_at(at, 0)
    }

    /// Whether the shape at `at` is hidden, its own sections and text and every member at any depth: a group with a shown member is not hidden.
    fn is_hidden_at(&self, at: &ShapeRef, depth: usize) -> bool {
        if let Some(&(hidden, at_depth)) = self.hidden.borrow().get(at)
            && (if hidden { depth <= at_depth } else { depth >= at_depth })
        {
            return hidden;
        }
        let hidden = self.hidden_below(at, depth);
        self.hidden.borrow_mut().insert(at.clone(), (hidden, depth));
        hidden
    }

    /// Whether the shape at `at` is hidden, its own sections and text and every member below it.
    fn hidden_below(&self, at: &ShapeRef, depth: usize) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        if !self.own_hidden(&sheet) || depth >= diacraft_doc::MAX_SHAPE_DEPTH {
            return false;
        }
        let Some(members) = self.reader.resolver().effective_members(at) else { return true };
        members.into_iter().all(|member| {
            let child = match member {
                Member::Local(at) | Member::Omitted(at) => at,
            };
            self.is_hidden_at(&child, depth.saturating_add(1))
        })
    }

    /// Whether the shape's own text and every `Geometry` section say it is hidden, whatever its members say.
    fn own_hidden(&self, sheet: &SheetRef) -> bool {
        if self.n(sheet, "HideText") == 0.0 {
            return false;
        }
        let Some(Ok(keys)) = self.reader.resolver().effective_sections_within(sheet, "Geometry", 1_024) else { return false };
        keys.iter().all(|key| self.reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")) != 0.0)
    }

    /// Whether `node` is a member, at any depth, of a hidden shape: its `visible="0"` is then the outermost hidden shape's alone.
    pub(in crate::draw::copy::diagram_copy) fn has_hidden_ancestor(&self, node: &Node) -> bool {
        let prefixes = |last: usize| {
            (1..=last)
                .filter_map(|k| Some(ShapeRef { owner: node.base.owner, path: node.base.path.get(..k)?.to_vec() }))
                .any(|at| self.is_hidden_at(&at, 0))
        };
        if node.left_out.is_empty() {
            return prefixes(node.base.path.len().saturating_sub(1));
        }
        prefixes(node.base.path.len()) || node.left_out.split_last().is_some_and(|(_, above)| above.iter().any(|at| self.is_hidden_at(at, 0)))
    }
}

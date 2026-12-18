//! The strip's order buttons wait for a shape to move past: with no shape beside the selected ones in the same page or group, no order could change.

use diacraft_engine::doc::{Document, Owner};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the strip's Bring to Front and Send to Back can change anything, and if not why. The command is the ribbon's, and so is its verdict on a drawing and a selection; the
    /// strip adds that another shape stands in the same page or group as one selected.
    pub(crate) fn mini_order_verdict(&self) -> Result<(), String> {
        self.command_enabled("arrange.order")?;
        let (Some(page), Some(doc)) = (self.ui.edit.selection_page(), self.session().document()) else {
            return Err("nothing is selected".to_owned());
        };
        if has_room_to_move(doc, page, self.ui.edit.selection()) {
            Ok(())
        } else {
            Err("no other shape stands beside the shapes selected on this page or in this group".to_owned())
        }
    }
}

/// Whether, for some shape of `selected` on page `page`, a shape that is not selected stands in the same list: the page's top-level shapes, or the members of the group it is in. A deleted
/// member (a marker the file keeps) is no shape.
fn has_room_to_move(doc: &Document, page: u32, selected: &[u32]) -> bool {
    let owner = Owner::Page(page);
    selected.iter().any(|id| {
        let Some(at) = doc.find_shape(owner, *id) else { return false };
        let siblings = match at.parent() {
            Some(parent) => doc.shape(&parent).map(|group| &group.children),
            None => doc.shapes_of(owner),
        };
        siblings.is_some_and(|list| list.iter().any(|shape| !shape.del && !selected.contains(&shape.id)))
    })
}

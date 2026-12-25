//! The part of a VSDX object that goes with it when Convert to Group makes its picture into shapes.
//!
//! The drawing lets go of the object as a save lets go of a deleted one ([`diacraft_vsdx::let_go()`]): the row of the object's page and the part go, and what only the
//! part led to, while a part that another shape shows stays. One Undo gives the drawing back whole, its parts included.

use crate::across::hold::is_vsdx_object;
use diacraft_doc::{Document, Owner, ShapeRef};

/// Where a converted object named its part: the part its `Id` belongs to, and the `Id` of its `Rel`.
pub(super) struct Named {
    source: String,
    id: String,
}

/// What names the part of the object at `at`. `None` for a shape that is no VSDX object, has no `Rel`, or says no part that its `Id` belongs to: neither its page's nor, on the copy of a page, the
/// one of the page it was copied from.
pub(super) fn named(doc: &Document, at: &ShapeRef) -> Option<Named> {
    let shape = doc.shape(at)?;
    if !is_vsdx_object(shape) {
        return None;
    }
    let id = shape.foreign.as_ref()?.rel_id.as_deref()?.to_owned();
    let Owner::Page(page) = at.owner else { return None };
    let source = doc.page(page)?.part_name.as_deref().or(shape.rel_source())?.to_owned();
    Some(Named { source, id })
}

/// Takes out of the drawing what the objects in `gone` named and nothing names now. The shapes of the objects must be gone already.
pub(super) fn let_go(doc: &mut Document, gone: &[Named]) {
    if gone.is_empty() {
        return;
    }
    // An object was shown until now, whatever the drawing was read from.
    for named in gone {
        doc.named_leads.note(&named.source, &named.id);
    }
    if let Some(without) = diacraft_vsdx::let_go(doc) {
        *doc = without;
    }
}

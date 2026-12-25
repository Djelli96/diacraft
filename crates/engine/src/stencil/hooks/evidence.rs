//! **Evidence measured from a reference point**: the drag law of an evidence marker's measuring handle. The line and the measured rows are the
//! builder's (`family_maps_building::evidence`).

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef};

use super::arms::inside;
use super::frame::held_on;
use crate::draw::Reader;

/// The handle that measures: the first one of an evidence marker.
pub(in crate::stencil) const HANDLE: &str = "Row_1";

/// The name of the master a measuring handle holds to.
const REFERENCE: &str = "Reference point";

/// The stencil of the evidence markers, and the markers of it that measure (the rest of the stencil, the Reference point among them, do not).
const STENCIL: &str = "crime-scene-evidence.";
const MEASURING: [&str; 31] = [
    "baseball-bat",
    "blood-pool-large",
    "blood-pool-small",
    "blood-trail",
    "bullet-entrance",
    "bullet-exit",
    "claw-hammer",
    "cleaver",
    "crowbar",
    "generic-evidence",
    "hatchet",
    "ice-pick",
    "large-knife",
    "link-chain",
    "long-knife",
    "men-s-left",
    "men-s-right",
    "men-s-tracks",
    "numchuks",
    "pistol",
    "pistol-clip",
    "revolver",
    "rifle",
    "sawed-off-shotgun",
    "screwdriver",
    "shell-casing",
    "short-knife",
    "shotgun",
    "women-s-left",
    "women-s-right",
    "women-s-tracks",
];

/// Whether the master `id` is an evidence marker with a measuring handle.
pub(super) fn measures(id: &str) -> bool {
    id.strip_prefix(STENCIL).is_some_and(|local| MEASURING.contains(&local))
}

/// The writes of a drag of an evidence marker's measuring handle that ends on a Reference point; `None` for any other drag.
pub(super) fn control_drag_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
    if row != HANDLE || !measures(master) {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    // One reader for the marker and every Reference point, each read where it stands in the page's list: the page is not searched again for any of them.
    let reader = Reader::new(doc);
    let me = SheetRef::Shape(at.clone());
    let handle = |cell: &str| reader.addr_number(&me, &CellAddr::in_row("Control", None, RowKey::name(HANDLE), cell));
    // Where the handle is let go, on the page, through the marker's own turn and flips.
    let (px, py) = reader.to_page(&at, (handle("X") + delta.0, handle("Y") + delta.1));
    if !(px.is_finite() && py.is_finite()) {
        return None;
    }
    // The masters of the drawing that are Reference points, found once: a lookup for each shape would walk the list of masters for each.
    let references: HashSet<u32> =
        doc.masters.iter().filter(|m| m.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(REFERENCE))).map(|m| m.id).collect();
    if references.is_empty() {
        return None;
    }
    let page_shapes = &doc.page(page)?.shapes;
    let (_, target) =
        page_shapes.iter().enumerate().filter(|(_, shape)| shape.id != id && shape.master.is_some_and(|m| references.contains(&m))).find(
            |(index, _)| {
                let Ok(index) = u32::try_from(*index) else { return false };
                inside(&reader.corners(&ShapeRef::top(Owner::Page(page), index)), (px, py))
            },
        )?;
    Some(held_on(page, id, HANDLE, target.id, ("LocPinX", "LocPinY")))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/evidence/tests.rs"]
pub(super) mod tests;

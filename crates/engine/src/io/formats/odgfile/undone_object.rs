//! An embedded object of a VSDX package whose shape an undo brought back after a save took its frame out of the `.odg`.
//!
//! The model writer writes such an object as an object frame with a file of its own, and **a splice does not**: it leaves the object to the frame the file has
//! ([`LeftOut::carried_objects`](super::LeftOut::carried_objects)), so a shape that comes back would be the picture of the object and the object in no file. A file that was written from the drawing
//! holds nothing the drawing lacks, so it is written from the drawing again.

use std::collections::HashSet;

use diacraft_doc::{Document, Rel};

use super::OdgState;
use crate::across::Options;
use crate::across::hold::is_vsdx_object;

/// A relationship as a shape names it: the part it is of, and its `Id`, both in lower case.
type Lead = (String, String);

/// Whether a save of `doc` into the file of `state` would leave an object out of it that a shape shows: the file was written from the drawing, no shape it holds shows the object, and the model
/// writer would write it as a frame. `false` for objects that `choice` or the save that wrote the file leaves out, and for a drawing that is past the limits of a save.
pub(crate) fn needs_a_frame(doc: &Document, state: &OdgState, choice: Options) -> bool {
    let left_out = state.left_out();
    if !left_out.from_model || !left_out.carried_objects || left_out.asked.union(choice).drop_objects {
        return false;
    }
    let new = shown_by_new_shapes_alone(doc, state);
    if new.is_empty() {
        return false;
    }
    let rows = |doc: &Document| doc.vsdx.iter().flat_map(|held| held.rels.iter()).map(lead_of).collect::<HashSet<Lead>>();
    let Ok(Some(ridden)) = diacraft_odg::without_carried_objects(doc) else { return false };
    let rides = rows(&ridden);
    rows(doc).iter().any(|lead| new.contains(lead) && !rides.contains(lead))
}

/// The leads that shapes of the pages name to show an object and that no shape the file holds names. One look at each shape.
fn shown_by_new_shapes_alone(doc: &Document, state: &OdgState) -> HashSet<Lead> {
    let ids: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let aligned = state.index().aligned_to(&ids);
    let index = aligned.as_ref().unwrap_or(state.index());
    let (mut new, mut held): (HashSet<Lead>, HashSet<Lead>) = (HashSet::new(), HashSet::new());
    for (at, page) in doc.pages.iter().enumerate() {
        for (shape, _) in page.shapes.walk().filter(|(shape, _)| is_vsdx_object(shape)) {
            let Some(id) = shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.as_deref()) else { continue };
            let Some(source) = page.part_name.as_deref().or_else(|| shape.rel_source()) else { continue };
            let lead = (source.to_ascii_lowercase(), id.to_ascii_lowercase());
            let named_by = if index.ordinal(at, shape.id).is_some() { &mut held } else { &mut new };
            named_by.insert(lead);
        }
    }
    new.retain(|lead| !held.contains(lead));
    new
}

fn lead_of(row: &Rel) -> Lead {
    (row.source.to_ascii_lowercase(), row.id.to_ascii_lowercase())
}

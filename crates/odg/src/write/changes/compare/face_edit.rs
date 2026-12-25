//! What a save does to the figure that a group of the file draws itself.

use super::{FaceEdit, FaceNow, Pair};
use crate::write::elements::{self, own};
use crate::write::{WriteError, WriteWork};

/// What a save does to the figure the group of `pair` draws itself ([`FaceEdit`]), whose element in the file is `file`: **nothing for a group that no cell of its own, of a group round it or
/// of the page changed** (a save with no edit writes the file's bytes), the element written again (or anew) from the model for one that changed and draws a figure now, and taken out for one that
/// changed and draws none. The group's cells are compared as a save compares a shape's ([`own::shape_change`]), its pose with the rest.
pub(super) fn face_edit(
    pair: &Pair<'_>,
    (file, figure): (Option<u32>, Option<std::sync::Arc<diacraft_doc::Shape>>),
    work: &mut WriteWork,
) -> Result<Option<FaceEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let now = elements::groups::face_of(d, figure.as_deref());
    if file.is_none() && now.is_none() && elements::groups::words_of(d, figure.as_deref()).is_none() {
        return Ok(None);
    }
    let palette = |index: i64| pair.fills.palette(index);
    // The group's own text is no edit of the group's element (`own::shape_change` gives a group none): its words changing, or how they are set, is a change of its face.
    let same = matches!(own::shape_change(b, d, false, &palette, &mut work.cells_compared, &mut work.memory_room), own::ShapeChange::Same)
        && own::words_same(b, d, &mut work.cells_compared);
    if same && !pair.pose_may_differ {
        return Ok(None);
    }
    // Words that no face can hold (a group whose frame is not numbers) are refused, and never dropped.
    if now.is_none() && elements::groups::words_of(d, figure.as_deref()).is_some() {
        return Err(WriteError::Unsupported(elements::groups::WORDS_GROUP_TEXT_NO_FACE));
    }
    Ok(Some(FaceEdit {
        group: pair.doc.ord,
        file,
        now: now.map(|face| {
            let at = pair.places.at(pair.page, d.id);
            FaceNow { group: std::sync::Arc::new(d.clone()), figure, outer: pair.doc.outer, outer_turn: pair.doc.outer_turn, face, at }
        }),
    }))
}

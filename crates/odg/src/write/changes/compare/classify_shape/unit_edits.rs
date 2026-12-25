//! The units that a change of a shape's lengths sets.

use crate::ext::units::{edits, written};
use crate::write::WriteWork;
use crate::write::changes::compare::{Pair, page_unit};
use crate::write::elements::own;

/// **The lengths whose unit the edit changes ride in the data**: an edit of a unit alone writes nothing else of the shape. A group says its own
/// in its entry. A connector whose rows only spell the file's route another way has no unit edit of its route or its frame: a rebuild
/// of the rows is none.
pub(in crate::write::changes::compare) fn unit_edits(
    pair: &Pair<'_>,
    (group, respelled): (bool, bool),
    delta: Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<own::Tier2Delta> {
    if group {
        return delta;
    }
    let page = written::named(page_unit(pair.page));
    let carried = delta.as_ref().map_or(&[][..], |d| d.sections.as_slice());
    let was_now = (&*pair.base.shape.sheet, &*pair.doc.shape.sheet);
    let units = edits::changed(was_now, &page, carried, respelled, &mut work.cells_compared);
    if units.is_empty() {
        return delta;
    }
    let mut out = delta.unwrap_or_default();
    out.units = units;
    Some(out)
}

//! Where the ends of a file's centre-to-centre straight line go that are glued to the whole of shapes: on the line between the centres of the two shapes, or
//! from the centre of one to the other end, where it leaves the outline.

use std::collections::BTreeMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::{Unplaced, WHOLE_SHAPE};
use crate::draw::connectors::{TO_PART_BASE, Which};
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::reroute::is_centre_line;
use crate::draw::route::P;
use crate::draw::scan::Located;
use crate::draw::slant_glue::Outlines;

/// The places for the ends `ends` of the connector at `at` of page `page`, on the page, where it is a file's centre-to-centre straight line with an end glued to the whole of a shape: `None`
/// for any other, for one glued twice to one shape, and where no place is found, and the ends are then placed by the other rules. `glue` is the glue of each of its ends.
pub(super) fn places(
    reader: &Reader<'_>,
    page: u32,
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    at: &ShapeRef,
    ends: &[Unplaced],
    glue: Option<&BTreeMap<u8, (u32, u32)>>,
) -> Option<Vec<(Which, P)>> {
    let sheet = SheetRef::Shape(at.clone());
    if !ends.iter().any(|end| end.part == WHOLE_SHAPE) || !is_centre_line(reader, page, &sheet) {
        return None;
    }
    let middle = |target: u32| {
        let [a, _, c, _] = reader.corners(paths.get(&target)?);
        Some(((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0))
    };
    let mut point = |to: u32, part: u32| {
        let index = part.checked_sub(TO_PART_BASE)?;
        cache.points(reader, to, paths.get(&to)?).iter().find(|p| p.index == index).map(|p| (p.x, p.y))
    };
    let current = |which: Which| reader.parent_to_page(at, (reader.number(&sheet, which.x_cell()), reader.number(&sheet, which.y_cell())));
    let mut out = Vec::new();
    for end in ends {
        if end.part != WHOLE_SHAPE {
            out.push((end.which, point(end.target, end.part)?));
            continue;
        }
        let other = if end.which == Which::Begin { Which::End } else { Which::Begin };
        let toward = match glue.and_then(|glue| glue.get(&u8::from(other == Which::End))) {
            Some(&(to, WHOLE_SHAPE)) if to != end.target => middle(to)?,
            Some(&(to, part)) if part >= TO_PART_BASE => point(to, part)?,
            Some(_) => return None,
            None => current(other),
        };
        let target = paths.get(&end.target)?;
        let place = outlines.edge_of(reader, target).exit(&reader.corners(target), middle(end.target)?, toward)?;
        out.push((end.which, place));
    }
    Some(out)
}

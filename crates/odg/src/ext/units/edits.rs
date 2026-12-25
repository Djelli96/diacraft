//! The lengths whose unit an edit of a shape of the file changes: the data's `units`
//! says them, and the markup of the shape is written as any edit writes it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Section, Sheet};

use super::{Of, Place, Unit, lengths};

/// The cells to name, of the shape whose sheet was `was` and is `now`, on a page whose new lengths are in `page`: each length that has another unit
/// than it had, and each new style length in a unit of its own. The rows of a section of `carried` ride with their units, and of a connector whose
/// rows only spell its route another way (`respelled`), neither the frame cells nor the route's rows are looked at. `steps` counts each cell named; the
/// looks at the cells are counted where the save compares them.
pub(crate) fn changed((was, now): (&Sheet, &Sheet), page: &Unit, carried: &[Arc<Section>], respelled: bool, steps: &mut u64) -> Vec<(Place, Unit)> {
    let mut out = Vec::new();
    // Two sheets that are equal are a shape no edit touched, whose cells need no walk.
    if std::ptr::eq(was, now) || was == now {
        return out;
    }
    for (name, cell) in &now.cells {
        let name = name.as_str();
        let rebuilt = respelled && lengths::stands_alone(Of::Shape, name);
        if rebuilt || !lengths::own_length(Of::Shape, name) || cell.unit.as_deref().is_some_and(|unit| !lengths::is_word(unit)) {
            continue;
        }
        let named = match was.cells.get(name) {
            Some(before) => !lengths::same(&before.unit, &cell.unit),
            None => !lengths::stands_alone(Of::Shape, name) && cell.unit.is_some() && !lengths::same(page, &cell.unit),
        };
        if named {
            out.push((Place::Cell(name.to_owned()), cell.unit.clone()));
        }
    }
    let held: HashMap<(&str, Option<u32>), &Arc<Section>> = was.sections.iter().map(|s| ((s.name.as_str(), s.ix), s)).collect();
    let carried: HashSet<(&str, Option<u32>)> = carried.iter().map(|s| (s.name.as_str(), s.ix)).collect();
    for section in &now.sections {
        let key = (section.name.as_str(), section.ix);
        let before = held.get(&key).copied();
        let rebuilt = respelled && section.name.as_str() == "Geometry";
        if rebuilt || carried.contains(&key) || before.is_some_and(|before| Arc::ptr_eq(before, section) || before == section) {
            continue;
        }
        rows_of(section, before.map(|before| &**before), page, &mut out);
    }
    *steps = steps.saturating_add(out.len() as u64);
    out
}

/// The cells of the rows of `section` to name, which was `before`, row by row.
fn rows_of(section: &Section, before: Option<&Section>, page: &Unit, out: &mut Vec<(Place, Unit)>) {
    let name = section.name.as_str();
    for (at, row) in section.rows.iter().enumerate() {
        let held = before.and_then(|before| before.rows.get(at));
        let number = u32::try_from(at).ok().map(|at| at.saturating_add(1));
        let mut cells: Vec<(&str, &Cell)> = row.cells.iter().map(|(name, cell)| (name.as_str(), cell)).collect();
        cells.sort_unstable_by_key(|(name, _)| *name);
        for (cell_name, cell) in cells {
            if !lengths::row_length(name, row.row_type.as_deref(), cell_name, cell) {
                continue;
            }
            if cell.unit.as_deref().is_some_and(|unit| !lengths::is_word(unit)) {
                continue;
            }
            let named = match held.and_then(|held| held.cells.get(cell_name)) {
                Some(before) => !lengths::same(&before.unit, &cell.unit),
                None => cell.unit.is_some() && !lengths::same(page, &cell.unit),
            };
            if named {
                let place = Place::Row { section: name.to_owned(), ix: section.ix, row: number, cell: cell_name.to_owned() };
                out.push((place, cell.unit.clone()));
            }
        }
    }
}

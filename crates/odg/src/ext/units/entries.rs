//! The `units` of the `group`, `page` and `style` entries of the document file (items 4 to 6): what a save
//! compares a model's sheet with, and how a read puts an entry's list on the sheet it rebuilt.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, CellName, Sheet};

use super::{ATTR, Of, Unit, Units, lengths};
use crate::error::OdgError;
use crate::ext::payload::{MOST_ITEM_BYTES, read_units};
use crate::read::Reader;

/// The list for a page's or a style sheet's entry: the length cells of `model` to which `markup`, the sheet the reader makes of the file alone, gives
/// another unit. Returns it with the markup's sheet in those units, so that the entry's sheet carries no cell for its unit alone.
pub(crate) fn compared<'a>(model: &Sheet, markup: &'a Sheet, of: Of) -> (Units, Cow<'a, Sheet>) {
    let own = |name: &str| markup.cells.get(name).map(|cell| cell.unit.clone());
    let list = lengths::list(model, of, own, |section, at, name| {
        let held = markup.sections.iter().find(|s| s.name == section.name && s.ix == section.ix)?;
        held.rows.get(at)?.cells.get(name).map(|cell| cell.unit.clone())
    });
    if list.is_empty() {
        return (list, Cow::Borrowed(markup));
    }
    let mut said = markup.clone();
    list.apply(&mut said, of);
    // The markup says a page's scales by no attribute of their own, so what `markup` holds of them is only foretold: a scale whose unit differs stays a
    // difference of the whole cell, which the entry's sheet then holds with its value.
    if matches!(of, Of::Page) {
        for name in ["PageScale", "DrawingScale"] {
            if let Some(cell) = markup.cells.get(name) {
                said.cells.insert(CellName::new(name), cell.clone());
            }
        }
    }
    (list, Cow::Owned(said))
}

/// Puts the attribute of `list` on an entry's `attrs` when the list names something and is within what one attribute holds: a unit refuses no save.
/// → whether it did.
pub(crate) fn put_attr(list: &Units, attrs: &mut Vec<(String, String)>) -> bool {
    let text = list.text();
    let said = !text.is_empty() && text.len() <= MOST_ITEM_BYTES;
    if said {
        attrs.push((ATTR.to_owned(), text));
    }
    said
}

/// The list the entry `child` holds.
pub(crate) fn read(r: &mut Reader<'_>, child: &El) -> Result<Units, OdgError> {
    child.attr(ATTR).map_or_else(|| Ok(Units::default()), |value| read_units(r, value))
}

/// The sheet of a page or a style sheet with the units of the entry `child` on it, before the entry's cells and sections are put over it.
pub(crate) fn on_sheet<'a>(r: &mut Reader<'_>, child: &El, sheet: &'a mut Arc<Sheet>, of: Of) -> Result<&'a mut Sheet, OdgError> {
    let list = read(r, child)?;
    let sheet = Arc::make_mut(sheet);
    if !list.is_empty() {
        // The list walks the whole sheet, for each entry that has one: charged by the sheet's size.
        let walked = sheet
            .sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .fold(sheet.sections.len(), |sum, row| sum.saturating_add(row.cells.len()).saturating_add(1));
        r.take_items(sheet.cells.len().saturating_add(walked))?;
    }
    list.apply(sheet, of);
    Ok(sheet)
}

/// `cell` in the unit `unit`: the model's cell as the markup will give it.
pub(crate) fn in_unit(cell: &Cell, unit: Unit) -> Cell {
    Cell { unit, ..cell.clone() }
}

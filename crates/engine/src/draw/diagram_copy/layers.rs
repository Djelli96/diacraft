//! A page's layers as draw.io's layer cells (M-OUT-LAYER): one for each `Layer` row, in order, a first one with no name for the shapes on no layer, and the
//! layer each shape is written on.

#[cfg(test)]
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Shape, SheetRef};
use diacraft_mxfile::write_file::Layer;

use crate::draw::Problem;
use crate::draw::layers::{MemberBudget, read_layers, shape_layers_worked};
use crate::draw::read::Reader;
use crate::drawiofile::Written;
use crate::shown;

/// The row numbers of a page's layer table.
struct TableRows {
    numbers: HashSet<u32>,
    /// The rows of the table looked at, for the test that holds the lookup's cost to a count.
    #[cfg(test)]
    looked: Cell<u64>,
}

impl TableRows {
    fn new(numbers: impl Iterator<Item = u32>) -> TableRows {
        TableRows {
            numbers: numbers.collect(),
            #[cfg(test)]
            looked: Cell::new(0),
        }
    }

    /// Whether no row of the table is among those `list` names: one lookup for each, however many rows the table has.
    fn names_none(&self, list: &[u32]) -> bool {
        !list.iter().any(|ix| {
            #[cfg(test)]
            self.looked.set(self.looked.get().saturating_add(1));
            self.numbers.contains(ix)
        })
    }
}

/// The layers of a page as the file writes them.
pub(super) struct Layers {
    /// The layer cells, in order; empty for a page with no `Layer` row.
    pub cells: Vec<Layer>,
    /// The place in `cells` of each `Layer` row, by its number.
    by_row: HashMap<u32, usize>,
    budget: MemberBudget,
}

impl Layers {
    /// The layers of page `page` whose top-level shapes are `tops`.
    pub(super) fn read(
        doc: &Document,
        reader: &Reader<'_>,
        page: u32,
        tops: &[(SheetRef, &Shape)],
        written: &mut Written,
        page_name: &str,
    ) -> Result<Layers, Problem> {
        let table = read_layers(doc, page)?;
        let mut budget = MemberBudget::default();
        let mut unnamed = false;
        if !table.is_empty() {
            let rows = TableRows::new(table.iter().map(|l| l.ix));
            for (sheet, shape) in tops {
                let list = shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut budget)?;
                if rows.names_none(&list) {
                    unnamed = true;
                    break;
                }
            }
        }
        let mut cells = Vec::new();
        let mut by_row = HashMap::new();
        let id = |n: usize| if n == 0 { "1".to_owned() } else { format!("L{}", n + 1) };
        if unnamed {
            cells.push(Layer { id: id(0), name: String::new(), visible: true, locked: false });
        }
        for layer in &table {
            let at = cells.len();
            by_row.insert(layer.ix, at);
            // The settings the file has no place for, which a new layer does not have.
            let own = !layer.print || layer.active || !layer.snap || !layer.glue || layer.colour.is_some() || layer.transparency != 0.0;
            if own {
                let name = shown(&layer.name, 64);
                written.note("drawio_write_layer_settings", || format!("{page_name}: {name}"));
            }
            cells.push(Layer { id: id(at), name: layer.name.clone(), visible: layer.visible, locked: layer.lock });
        }
        // A page of no `Layer` row has one layer, which the writer makes.
        Ok(Layers { cells, by_row, budget: MemberBudget::default() })
    }

    /// The place of the layer that the shape is written on, and whether it names several.
    pub(super) fn of(&mut self, reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> Result<(usize, bool), Problem> {
        if self.cells.is_empty() {
            return Ok((0, false));
        }
        let list = shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut self.budget)?;
        let mut places: Vec<usize> = list.iter().filter_map(|ix| self.by_row.get(ix).copied()).collect();
        places.sort_unstable();
        let first = places.first().copied().unwrap_or(0);
        Ok((first, places.len() > 1))
    }

    /// The cell id a top-level shape of the layer at `place` has for its parent.
    pub(super) fn parent(&self, place: usize) -> String {
        self.cells.get(place).map_or_else(|| "1".to_owned(), |l| l.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of 4,096 layers and many shapes on the last of them: each membership is one look at the table, not a walk down it.
    #[test]
    fn a_membership_is_looked_up_and_not_searched_down_the_table() {
        let rows = TableRows::new(0..4_096);
        for _ in 0..100 {
            assert!(!rows.names_none(&[4_095]));
        }
        assert!(rows.looked.get() <= 100, "{} rows looked at", rows.looked.get());
        assert!(rows.names_none(&[9_999]) && rows.names_none(&[]));
        assert!(!rows.names_none(&[9_999, 3]), "one row the table has is enough");
    }
}

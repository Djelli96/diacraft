//! The cell a token of `units` names, and its text in the file (the bullet on the unit of a length).

use diacraft_sheetxml::passthrough::canonical_u32;

use crate::ext::names::{escape, unescape};

/// The cell a token names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    /// A cell of the sheet itself.
    Cell(String),
    /// A cell of a row. `row` counts from 1, and `None` is every row of the section.
    Row { section: String, ix: Option<u32>, row: Option<u32>, cell: String },
}

impl Place {
    pub(super) fn text(&self) -> String {
        match self {
            Place::Cell(name) => escape(name),
            Place::Row { section, ix, row, cell } => {
                let ix = ix.map_or_else(|| "_".to_owned(), |ix| ix.to_string());
                let row = row.map_or_else(|| "*".to_owned(), |row| row.to_string());
                format!("{}.{ix}.{row}.{}", escape(section), escape(cell))
            }
        }
    }

    pub(super) fn parse(text: &str) -> Option<Place> {
        let name = |part: &str| unescape(part).filter(|n| !n.is_empty());
        let mut parts = text.split('.');
        match (parts.next(), parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(cell), None, None, None, None) => name(cell).map(Place::Cell),
            (Some(section), Some(ix), Some(row), Some(cell), None) => {
                let ix = if ix == "_" { None } else { Some(canonical_u32(ix)?) };
                let row = if row == "*" { None } else { Some(canonical_u32(row).filter(|row| *row > 0)?) };
                Some(Place::Row { section: name(section)?, ix, row, cell: name(cell)? })
            }
            _ => None,
        }
    }
}

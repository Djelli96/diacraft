use std::collections::HashMap;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, CellName, RowKey, SectionKey, SheetRef, Source};

use crate::read::{Cx, Val};
#[derive(Clone, Debug)]
struct LayerRow {
    name_univ: Option<Arc<str>>,
    rows: HashMap<u32, LayerRow>,
}
impl LayerTable {
    /// The row whose `NameUniv` is `name`.
    fn by_name(&self, name: &str) -> Option<u32> {
        let mut found: Option<u32> = None;
        for (ix, row) in &self.rows {
            if row.name_univ.as_deref() == Some(name) && found.is_none_or(|f| *ix < f) {
                found = Some(*ix);
            }
        }
        found
            let table = masters.entry(id).or_insert_with(|| LayerTable::read(cx, &SheetRef::Master(id)));
            listed
                .collect()
        }
        _ => listed,
    }
}

//! [`Renaming::of`] looks at the drawing before the new name is written, [`Renaming::finish`] makes the changes after.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Row, RowKey, ShapeList, ShapeRef, Sheet, SheetRef, Style};
use diacraft_formula::Qualifier;

use super::change_ids::{self, Move};
use super::link_page_ref::sub_address_edit;
use super::links::{page_in, shape_named};
use super::remap::cells;
use super::{Problem, write_cells};
/// A link of this drawing that names a shape of the renamed shape's page by a name: the cell that holds it, and the shape it reached before the rename.
    reached: u32,
}

/// A rename in progress: what the drawing read the shape by before.
pub(crate) struct Renaming {
    before: Document,
    page: u32,
    moved: Move,
    captured: Option<(Arc<str>, u32)>,
    links: Vec<Link>,
}

impl Renaming {
    /// Looks at `doc` as it is before the shape at `at` of page `page` is named `name`.
    pub(crate) fn of(doc: &Document, page: u32, at: &ShapeRef, name: &str) -> Result<Renaming, Problem> {
        let links = links_naming(doc, page, &asked)?;
        Ok(Renaming { before: doc.clone(), page, moved, captured: captured(doc, at, name), links })
    }

    /// Makes what read the shape by name read it by `ID`, in `doc`, whose shape holds the new name.
    pub(crate) fn finish(self, doc: &mut Document) -> Result<(), Problem> {
        change_ids::follow_by_id(doc, self.page, &self.moved, self.captured)?;
        rewrite_links(doc, self.page, &self.links)?;
        read_names_again(doc, &self.before)
    }
}

/// The links of this drawing that name a shape of page `page` by one of `names`, with the shape each reaches.
fn links_naming(doc: &Document, page: u32, names: &[&str]) -> Result<Vec<Link>, Problem> {
    let mut out = Vec::new();
    let mut reached: HashMap<String, Option<u32>> = HashMap::new();
                let Some((row_name, address, page_name, text)) = local_link(doc, page, row) else { continue };
                if !names.contains(&text) || text.starts_with("Sheet.") {
                    continue;
                }
                if let Some(id) = *reached.entry(text.to_owned()).or_insert_with(|| shape_named(doc, page, text)) {
                    out.push(Link {
                        page_name: page_name.to_owned(),
                        text: text.to_owned(),
                        reached: id,
                    });
                }
            }
            None
        })?;
    }
    Ok(out)
}

/// A link of this drawing that names a shape of page `page`: its row's name, its address, the page's name as written and the text after the slash.
fn local_link<'r>(doc: &Document, page: u32, row: &'r Row) -> Option<(Arc<str>, &'r str, &'r str, &'r str)> {
    let shape = named.shape.filter(|_| named.page == page)?;
    Some((Arc::clone(row.name.as_ref()?), address, named.name, shape))
}

/// Writes `Sheet.<ID>` for the shape into each link that the rename would leave on another shape, or on none.
fn rewrite_links(doc: &mut Document, page: u32, links: &[Link]) -> Result<(), Problem> {
    let mut now: HashMap<&str, Option<u32>> = HashMap::new();
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for link in links {
        let found = *now.entry(link.text.as_str()).or_insert_with(|| shape_named(doc, page, &link.text));
        if found != Some(link.reached) {
            let sub = format!("{}/Sheet.{}", link.page_name, link.reached);
            let addr = CellAddr::in_row("Hyperlink", None, RowKey::name(&link.row), "SubAddress");
            writes.push((link.sheet.clone(), addr, sub_address_edit(doc, &link.address, &sub)));
        }
    }
    if writes.is_empty() { Ok(()) } else { write_cells(doc, writes) }
}

/// Works out again the cells whose formulas read a name (`NAME()`, `MASTERNAME()`), with what reads them.
fn read_names_again(doc: &mut Document, before: &Document) -> Result<(), Problem> {
        if !found.is_empty() {
            pages.push((on, found));
        }
    }
    if pages.is_empty() { Ok(()) } else { super::settle_cells_on_pages(doc, before, pages) }
}


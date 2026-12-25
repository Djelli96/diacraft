//! The phases of the read-back check of tier 2: each page indexed once, and each page's glue rows prepared once.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use crate::ReadReport;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::write::{WriteError, WriteWork};

/// A page read again, indexed by element ordinal and by shape ID.
pub(in crate::write) type PageIndex<'a> = (HashMap<u32, u32>, HashMap<u32, &'a Shape>);

/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
pub(in crate::write) type GlueKey<'a> = (u32, bool, u32, Option<u32>, Option<u32>, &'a str);

/// Indexes a page read again once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included.
///
/// Each page read again is indexed once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included (a search of the page for each shape that carries tier 2 would be a pass over the page for
/// each of them).
pub(in crate::write) fn page_index<'a>(
    doc: &'a Document,
    report: &ReadReport,
    page_at: usize,
    work: &mut WriteWork,
) -> Result<PageIndex<'a>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let shapes = report.index.page(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let held = shapes.ordinal_map().len();
    work.order_steps = work.order_steps.saturating_add(held as u64);
    work.charge_steps(held.saturating_mul(2))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, o)| (*o, *id)).collect();
    let mut by_id: HashMap<u32, &Shape> = HashMap::new();
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        by_id.entry(shape.id).or_insert(&**shape);
        stack.extend(shape.children.iter());
    }
    Ok((ids, by_id))
}

/// Makes the `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
///
/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as: made once for a page that has such a shape.
pub(in crate::write) fn glue_rows<'a>(doc: &'a Document, page_at: usize, work: &mut WriteWork) -> Result<HashSet<GlueKey<'a>>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    work.charge_steps(page.connects.len())?;
    let set = page
        .connects
        .iter()
        .map(|c| {
            (c.from_sheet, c.from_cell.as_deref() == Some("BeginX"), c.to_sheet, c.to_part, c.from_part, c.to_cell.as_deref().unwrap_or_default())
        })
        .collect();
    Ok(set)
}

/// `what` did not read back of the shape `read`, with the name of the first cell or section that its data `carried` says otherwise of: a report that gives the words of the refusal then says where to look.
pub(in crate::write) fn named(what: &str, carried: &Tier2, read: &Shape) -> String {
    let cells = &read.sheet.cells;
    let other = |name: &diacraft_doc::CellName, cell: &diacraft_doc::Cell| cells.get(name).is_none_or(|back| back.value != cell.value);
    let held = |gone: &&Gone| match gone {
        Gone::Cell(name) => cells.contains_key(name.as_str()),
        Gone::Section(key) => read.sheet.sections.iter().any(|section| section.name == key.name && section.ix == key.ix),
        _ => false,
    };
    let name = match what {
        "a cell" => carried.cells.iter().find(|(name, cell)| other(name, cell)).map(|(name, _)| name.as_str().to_owned()),
        "something said to be gone" => carried.gone.iter().find(held).map(Gone::token),
        _ => None,
    };
    name.map_or_else(|| what.to_owned(), |name| format!("{what} ({name})"))
}

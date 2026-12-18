//! What a person's rename of a shape keeps reading it.
//!
//! A formula or a link that read the shape by its name reads it by `Sheet.<ID>` instead, so no value changes. A formula that reads the shape's name (`NAME()`) is worked out again.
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

/// The style sheets every drawing has of its own, which keep their names.
const BUILT_IN_STYLES: [&str; 7] = ["No Style", "Text Only", "None", "Normal", "Guide", "Theme", "Connector"];

/// Whether `style` is one of the style sheets that keep their names: the root, and a sheet called as a built-in one is, in any letter case.
pub fn is_built_in_style(style: &Style) -> bool {
    style.id == 0
        || [style.name.as_deref(), style.name_u.as_deref()]
            .into_iter()
            .flatten()
            .any(|held| BUILT_IN_STYLES.iter().any(|built| built.eq_ignore_ascii_case(held)))
}

/// A link of this drawing that names a shape of the renamed shape's page by a name: the cell that holds it, and the shape it reached before the rename.
struct Link {
    sheet: SheetRef,
    row: Arc<str>,
    address: String,
    /// The page's name as the link writes it.
    page_name: String,
    /// The text after the slash: the shape's name.
    text: String,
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
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let old = shape.name_u.clone().or_else(|| shape.name.clone());
        let stem = change_ids::stem_of(doc, shape);
        let moved = Move { at: at.clone(), was: shape.id, now: shape.id, name: old, stem };
        let asked: Vec<&str> = [shape.name_u.as_deref(), shape.name.as_deref(), Some(name)].into_iter().flatten().collect();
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

/// The shapes of the level of `at`, the shape at `at` among them.
pub(crate) fn level_of<'d>(doc: &'d Document, at: &ShapeRef) -> Option<&'d ShapeList> {
    let (_, parent) = at.path.split_last()?;
    if parent.is_empty() {
        doc.shapes_of(at.owner)
    } else {
        doc.shape(&ShapeRef { owner: at.owner, path: parent.to_vec() }).map(|group| &group.children)
    }
}

/// The whole name `name` and the `ID` of the shape of its level that a formula reads by it now, as a name and an `ID` or as a master's stem and an `ID`, when the shape
/// at `at` is about to take that whole name.
fn captured(doc: &Document, at: &ShapeRef, name: &str) -> Option<(Arc<str>, u32)> {
    let (head, id) = diacraft_calc::name_and_id(name)?;
    let renamed = usize::try_from(*at.path.last()?).ok()?;
    let reads = |(place, shape): (usize, &Arc<diacraft_doc::Shape>)| {
        place != renamed
            && !shape.del
            && shape.id == id
            && match shape.name_u.as_deref().or(shape.name.as_deref()) {
                Some(held) => held == head,
                None => change_ids::stem_of(doc, shape).is_some_and(|stem| &*stem == head),
            }
    };
    level_of(doc, at)?.iter().enumerate().any(reads).then(|| (Arc::from(name), id))
}

/// The links of this drawing that name a shape of page `page` by one of `names`, with the shape each reaches.
fn links_naming(doc: &Document, page: u32, names: &[&str]) -> Result<Vec<Link>, Problem> {
    let mut out = Vec::new();
    let mut reached: HashMap<String, Option<u32>> = HashMap::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        change_ids::walk(doc, on, |path, sheet| {
            let holder = holder_of(on, path);
            let section = sheet.sections.iter().find(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none() && !s.del);
            for row in section.into_iter().flat_map(|s| s.rows.iter()).filter(|row| !row.del) {
                let Some((row_name, address, page_name, text)) = local_link(doc, page, row) else { continue };
                if !names.contains(&text) || text.starts_with("Sheet.") {
                    continue;
                }
                if let Some(id) = *reached.entry(text.to_owned()).or_insert_with(|| shape_named(doc, page, text)) {
                    out.push(Link {
                        sheet: holder.clone(),
                        row: row_name,
                        address: address.to_owned(),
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

/// The sheet a walk of page `page` is at.
fn holder_of(page: u32, path: Option<&[u32]>) -> SheetRef {
    match path {
        None => SheetRef::Page(page),
        Some(path) => SheetRef::Shape(ShapeRef { owner: diacraft_doc::Owner::Page(page), path: path.to_vec() }),
    }
}

/// A link of this drawing that names a shape of page `page`: its row's name, its address, the page's name as written and the text after the slash.
fn local_link<'r>(doc: &Document, page: u32, row: &'r Row) -> Option<(Arc<str>, &'r str, &'r str, &'r str)> {
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(diacraft_doc::Value::text);
    let address = text("Address").unwrap_or_default();
    if !address.trim().is_empty() {
        return None;
    }
    let named = page_in(doc, text("SubAddress")?.trim())?;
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
    let mut pages = Vec::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        let mut found: Vec<(SheetRef, CellAddr)> = Vec::new();
        change_ids::walk(doc, on, |path, sheet| {
            let holder = holder_of(on, path);
            for (addr, cell) in cells(sheet) {
                if let FormulaSlot::Local(formula) = &cell.formula
                    && change_ids::holds(&formula.source, b"name(")
                {
                    found.push((holder.clone(), addr));
                }
            }
            None
        })?;
        if !found.is_empty() {
            pages.push((on, found));
        }
    }
    if pages.is_empty() { Ok(()) } else { super::settle_cells_on_pages(doc, before, pages) }
}

/// Whether a formula of `sheet` reads the style of the universal name `name`, `Styles!<name>!`.
pub(crate) fn reads_style(sheet: &Arc<Sheet>, name: &str) -> bool {
    cells(sheet).into_iter().any(|(_, cell)| {
        let FormulaSlot::Local(formula) = &cell.formula else { return false };
        change_ids::holds(&formula.source, b"styles") && reads_style_named(&formula.source, name)
    })
}

/// Whether a reference of `source` names the style `name` after `Styles`.
fn reads_style_named(source: &str, name: &str) -> bool {
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return false };
    spans.iter().any(|span| {
        matches!(
            span.reference.qualifiers.as_slice(),
            [Qualifier::Path(styles), Qualifier::Path(style), ..]
                if styles.len() == 1
                    && styles.first().is_some_and(|s| s.name.eq_ignore_ascii_case("Styles"))
                    && style.first().is_some_and(|s| &*s.name == name)
        )
    })
}

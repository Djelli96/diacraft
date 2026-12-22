
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

struct Link {
    sheet: SheetRef,
    row: Arc<str>,
    address: String,
    /// The page's name as the link writes it.
    page_name: String,
    /// The text after the slash: the shape's name.
    text: String,
        let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
        for on in owners {
            change_ids::walk(doc, on, |path, sheet| {
                let holder = holder_of(on, path);
                let section = sheet.sections.iter().find(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none() && !s.del);
                for row in section.into_iter().flat_map(|s| s.rows.iter()).filter(|row| !row.del) {
                        sheet: holder.clone(),
                        row: row_name,
                        address: address.to_owned(),
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(diacraft_doc::Value::text);
    let address = text("Address").unwrap_or_default();
    if !address.trim().is_empty() {
        return None;
    }
    let named = page_in(doc, text("SubAddress")?.trim())?;

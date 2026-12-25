//! What the pages did to the layers of the drawing's held set, written into the set of the dressed `styles.xml`: a layer they renamed takes its new
//! name in its element, and one they removed is taken out. The held set is the baseline: a page is compared with its elements. A page without a `Layer` section, or with a
//! layer set among its kept markup, says nothing of it.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, Page, RawNode, SectionKey};

use super::{attr_at, local};
use crate::read::document::layers::PRODUCER_LAYERS;
use crate::write::elements::layers::{NamedRow, PageRows, SetEdit, kept_layer_names, named_rows};
use crate::write::{WriteError, WriteWork};

/// Renames and removes, in `set`, the elements of the layers that the pages renamed or removed. Returns whether it changed the set.
pub(super) fn apply(set: &mut El, doc: &Document, work: &mut WriteWork) -> Result<bool, WriteError> {
    // The elements the reader makes rows of, each with its place among the children.
    let mut elements: Vec<(usize, String)> = Vec::new();
    for (i, node) in set.children.iter().enumerate() {
        work.charge_steps(1)?;
        if let Node::El(el) = node
            && local(&el.name) == "layer"
            && let Some((_, name)) = attr_at(el, "name").and_then(|at| el.attrs.get(at))
            && !PRODUCER_LAYERS.contains(&name.as_str())
        {
            elements.push((i, name.clone()));
        }
    }
    let names: Vec<&str> = elements.iter().map(|(_, name)| name.as_str()).collect();
    let before: Vec<NamedRow<'_>> = (0u32..).zip(&names).map(|(ix, name)| (Some(ix), *name)).collect();
    let key = SectionKey::new("Layer", None);
    let mut rows: Vec<PageRows> = Vec::new();
    let mut pages: Vec<&Page> = Vec::new();
    for page in doc.pages.iter() {
        work.charge_steps(1)?;
        let Some(section) = page.sheet.section(&key).filter(|_| !has_own_set(page)) else { continue };
        rows.push(PageRows::of(&before, &named_rows(Some(section)), work)?);
        pages.push(page);
    }
    // No element is renamed or removed while every row of every page is where it was.
    if !rows.iter().any(PageRows::changed) {
        return Ok(false);
    }
    let kept = kept_layer_names(doc, &pages, work)?;
    let edits = SetEdit::of_set(&names, &rows.iter().collect::<Vec<_>>(), &kept, work)?;
    let mut removed: HashSet<usize> = HashSet::new();
    let mut changed = false;
    for ((child, _), edit) in elements.iter().zip(&edits) {
        match edit {
            SetEdit::Keep => {}
            SetEdit::Rename(new) => {
                if let Some(Node::El(el)) = set.children.get_mut(*child)
                    && let Some(attr) = attr_at(el, "name").and_then(|at| el.attrs.get(at)).map(|(attr, _)| attr.clone())
                {
                    el.set_attr(&attr, new);
                    changed = true;
                }
            }
            SetEdit::Remove => {
                removed.insert(*child);
                changed = true;
            }
        }
    }
    if !removed.is_empty() {
        let mut at = 0usize;
        set.children.retain(|_| {
            let keep = !removed.contains(&at);
            at = at.saturating_add(1);
            keep
        });
    }
    Ok(changed)
}

/// Whether the page holds a layer set of its own among its kept markup: it reads that set and not the drawing's.
fn has_own_set(page: &Page) -> bool {
    page.ext
        .get()
        .is_some_and(|data| data.odf.kept.kept.iter().any(|placed| matches!(&placed.node, RawNode::Element(el) if local(&el.name) == "layer-set")))
}

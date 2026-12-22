
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Passthrough, RawAttrs, RawElement, RawNode};

/// Items an entry costs beside the element it holds: its place in the list and the allocation of its node.
const ENTRY: usize = 2;

/// Items an element round a kept child costs: the element, its name and its place in the one that holds it.
const WRAPPER: usize = 3;

/// What the read found that no field reads, to be put in the model when it is made.
#[derive(Default)]
pub(crate) struct Unread {
    nodes: Passthrough,
    roots: Vec<(Arc<str>, RawAttrs)>,
}

impl Unread {
    /// Puts what was found in the document's ODF data (already charged).
    pub(crate) fn put(self, slot: &mut diacraft_doc::OdfDoc) {
        if !self.nodes.is_empty() {
            slot.kept.kept = self.nodes;
        }
        // The parts' own roots are put first (`keep::apply`), and these come after them.
        slot.roots.extend(self.roots);
    }
}
/// Keeps `el`, a child of the container the `path` of links reaches (the first link is the root of its part), after `place` children the reader read. Charged first.
pub(crate) fn child(r: &mut Reader<'_>, path: &[Link<'_>], place: usize, el: &El) -> Result<(), OdgError> {
    let bytes =
        path.iter().fold(0usize, |sum, l| sum.saturating_add(l.name.len()).saturating_add(l.id.map_or(0, |(k, v)| k.len().saturating_add(v.len()))));
    let items = element_cost(el)
        .saturating_add(ENTRY)
        .saturating_add(path.len().saturating_mul(WRAPPER))
    r.take_items(items)?;
    let mut node = RawNode::Element(raw_element(el));
    for link in path.iter().rev() {
        let attrs = link.id.map_or_else(RawAttrs::new, |(k, v)| RawAttrs::from_pairs([(k, v)]));
        node = RawNode::Element(RawElement { name: Arc::from(link.name), attrs, children: vec![node] });
    }
    r.unread.nodes.push(u32::try_from(place).unwrap_or(u32::MAX), node);
    Ok(())
}

/// Keeps the attributes of `el` (a container), under `key` in the roots, when it has any. Charged first.
pub(crate) fn attrs(r: &mut Reader<'_>, key: &str, el: &El) -> Result<(), OdgError> {
    if el.attrs.is_empty() {
        return Ok(());
    }
    let bytes = el.attrs.iter().fold(key.len(), |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()));
    r.unread.roots.push((Arc::from(key), RawAttrs::from_pairs(el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())))));
    Ok(())
}


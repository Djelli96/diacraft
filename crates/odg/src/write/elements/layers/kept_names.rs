//! The layer names that markup the reader keeps names: an element that is no shape of the model and names a layer keeps that layer's element in its set.
//! A walk of the kept elements of the document, of the master pages kept whole, of `pages` and of their shapes, each element a step.

use std::collections::HashSet;

use diacraft_doc::{Document, Page, RawElement, RawNode, Shape};

use super::{ROW_BYTES, WORDS_HELD};
use crate::write::{WriteError, WriteWork};

/// The values of the `*:layer` attributes of the elements kept for the drawing and for `pages`.
pub(crate) fn kept_layer_names(doc: &Document, pages: &[&Page], work: &mut WriteWork) -> Result<HashSet<String>, WriteError> {
    let mut elements: Vec<&RawElement> = Vec::new();
    let mut shapes: Vec<&Shape> = Vec::new();
    if let Some(data) = doc.ext.get() {
        elements.extend(data.odf.kept.kept.iter().filter_map(|placed| element(&placed.node)));
        elements.extend(data.odf.styles.iter().filter(|style| style.family.starts_with("master:")).map(|style| &*style.element));
    }
    for page in pages {
        elements.extend(page.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(|placed| element(&placed.node)));
        shapes.extend(page.shapes.iter().map(|shape| &**shape));
    }
    while let Some(shape) = shapes.pop() {
        work.charge_steps(1)?;
        shapes.extend(shape.children.iter().map(|child| &**child));
        elements.extend(shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(|placed| element(&placed.node)));
    }
    let mut names = HashSet::new();
    while let Some(el) = elements.pop() {
        work.charge_steps(1)?;
        for (attr, value) in el.attrs.iter() {
            if attr.ends_with(":layer") && !names.contains(value) {
                work.hold(ROW_BYTES.saturating_add(value.len() as u64), WORDS_HELD)?;
                names.insert(value.to_owned());
            }
        }
        elements.extend(el.children.iter().filter_map(element));
    }
    Ok(names)
}

fn element(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

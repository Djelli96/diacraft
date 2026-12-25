//! The picture of the first page that a VSDX or OpenDocument file had when the drawing was read from it, which shows the drawing as it was then.
//!
//! A drawing holds it as a part, so that a visit through a `.diacraft` file with no edit gives it back. Once the drawing was edited it may show what was deleted, and no file takes it along: a VSDX
//! file and an `.odg` get none or a new one, and a `.diacraft` has a picture of its own.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{ContentTypeRow, Document, Format, Part, PartRole, Rel, SharedVec, VsdxHeld};
use diacraft_opc::name::{fold, lenient_decode, resolve};

/// The end of the type of a relationship that leads to such a picture.
const KIND: &str = "/metadata/thumbnail";

/// Whether `doc` holds such a picture.
pub(super) fn is_held(doc: &Document) -> bool {
    doc.parts.iter().any(|part| part.role == PartRole::Thumbnail)
}

/// `doc` without such pictures, the relationships that lead to them and their content types. One that something else of the package leads to as well is more than that, and stays.
pub(super) fn without(doc: &Document) -> Document {
    let elsewhere = led_to_as_something_else(doc);
    let goes = |part: &Part| part.role == PartRole::Thumbnail && !(part.format == Format::Vsdx && elsewhere.contains(&fold(&part.name)));
    let gone: HashSet<String> = doc.parts.iter().filter(|part| part.format == Format::Vsdx && goes(part)).map(|part| fold(&part.name)).collect();
    let mut out = doc.clone();
    out.parts = SharedVec::from_vec(doc.parts.iter().filter(|part| !goes(part)).cloned().collect());
    if let Some(held) = doc.vsdx.as_deref().filter(|_| !gone.is_empty()) {
        let leads_there = |row: &Rel| row.kind.ends_with(KIND) && target(row).is_some_and(|name| gone.contains(&name));
        let types_it = |row: &ContentTypeRow| matches!(row, ContentTypeRow::Override { part, .. } if gone.contains(&fold(&lenient_decode(part))));
        let rels = held.rels.iter().filter(|row| !leads_there(row)).cloned().collect();
        let content_types = held.content_types.iter().filter(|row| !types_it(row)).cloned().collect();
        out.vsdx = Some(Arc::new(VsdxHeld { rels, content_types, ..VsdxHeld::clone(held) }));
    }
    out
}

/// The folded names of the parts that a relationship of another kind leads to.
fn led_to_as_something_else(doc: &Document) -> HashSet<String> {
    let rows = doc.vsdx.iter().flat_map(|held| held.rels.iter()).chain(doc.parts.iter().flat_map(|part| part.rels.iter()));
    rows.filter(|row| !row.kind.ends_with(KIND)).filter_map(target).collect()
}

/// The folded name of the part a relationship leads to.
fn target(row: &Rel) -> Option<String> {
    if row.external { None } else { resolve(&row.source, &row.target).map(|name| fold(&name)) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/old_thumbnail/tests.rs"]
mod tests;

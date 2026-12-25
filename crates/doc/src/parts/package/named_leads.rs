//! Which relationships of the drawing's pages and masters a shape named when the drawing was read: by it a save tells an object that a person deleted from one
//! that another program left in the file.
//!
//! A **lead** is a row of a page or master part to an embedded object, a control or a picture, or to such a thing outside the package ([`is_lead`]). It is named by a shape that holds its `Id`
//! ([`LeadNames`]). The note says nothing of the drawing: two drawings are equal whatever theirs say, and no file, stamp or comparison holds it.

mod lead_names;
mod look;

pub use lead_names::LeadNames;
pub use look::{Care, around_shapes, each_named_id};

use std::collections::HashSet;
use std::sync::Arc;

use super::Rel;
use crate::Document;

/// What a lead of the note takes beside its two texts, and what the name of a part takes: the entry of its table at its emptiest, and the heads of the texts.
const ROW_BYTES: usize = 160;
const PART_BYTES: usize = 80;

/// The kinds of target that go with the last lead to them, by the end of the relationship's type.
pub const LEAD_KINDS: [&str; 4] = ["/image", "/oleObject", "/package", "/activeXControlBinary"];

/// The note of a drawing: the leads that a shape of it named when it was read, and those put into it later. Empty for a drawing whose package has no lead, and an empty note lets nothing go.
#[derive(Clone, Debug, Default)]
pub struct NamedLeads(Option<Arc<Noted>>);

/// What a note holds, in lower case, as a package compares names and `Id`s.
#[derive(Clone, Debug, Default)]
struct Noted {
    /// The leads that a shape named: the part each comes from, and its `Id`.
    rows: HashSet<(String, String)>,
    /// The names of the parts that pages and masters had.
    parts: HashSet<String>,
}

impl NamedLeads {
    /// The note of `doc` as it is now, for the reader that has just made it. One walk of the shapes, and none when the drawing holds no lead. A drawing past the limits of the walk has no note.
    pub fn of(doc: &Document) -> NamedLeads {
        let leads: Vec<&Rel> = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind)).collect();
        if leads.is_empty() {
            return NamedLeads::default();
        }
        let ids: HashSet<String> = leads.iter().map(|row| row.id.to_ascii_lowercase()).collect();
        let Some(names) = LeadNames::of(doc, &ids, Care::Named) else { return NamedLeads::default() };
        let rows = leads.iter().filter(|row| names.surely(&row.source, &row.id)).map(|row| key(&row.source, &row.id)).collect();
        NamedLeads(Some(Arc::new(Noted { rows, parts: names.into_parts() })))
    }

    /// The most bytes that the note of `doc` takes ([`NamedLeads::of`]), for a reader that charges what it holds before it makes it. Nothing for a drawing with no lead.
    pub fn most_bytes(doc: &Document) -> u64 {
        let leads = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind));
        let rows = leads.fold(0usize, |sum, row| sum.saturating_add(ROW_BYTES + row.source.len() + row.id.len()));
        if rows == 0 {
            return 0;
        }
        let parts = doc.pages.iter().map(|page| &page.part_name).chain(doc.masters.iter().map(|master| &master.part_name)).flatten();
        parts.fold(rows, |sum, name| sum.saturating_add(PART_BYTES + name.len())) as u64
    }

    /// Whether nothing was noted.
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// Whether a shape named the lead `id` of the part `source`.
    pub fn holds(&self, source: &str, id: &str) -> bool {
        self.0.as_ref().is_some_and(|noted| noted.rows.contains(&key(source, id)))
    }

    /// Whether `source` was the part of a page or of a master.
    pub fn had_part(&self, source: &str) -> bool {
        self.0.as_ref().is_some_and(|noted| noted.parts.contains(&fold(source)))
    }

    /// Notes the lead `id` of the part `source`, which was put into the drawing with a shape that names it.
    pub fn note(&mut self, source: &str, id: &str) {
        Arc::make_mut(self.0.get_or_insert_with(Arc::default)).rows.insert(key(source, id));
    }
}

/// Two notes are always equal: a note says how a drawing was read, and nothing of the drawing.
impl PartialEq for NamedLeads {
    fn eq(&self, _: &NamedLeads) -> bool {
        true
    }
}

/// Whether a relationship of the type `kind` is a lead.
pub fn is_lead(kind: &str) -> bool {
    LEAD_KINDS.iter().any(|end| kind.ends_with(end))
}

/// A part's name as a package compares names: from the root, in ASCII lower case.
fn fold(name: &str) -> String {
    let folded = name.to_ascii_lowercase();
    if folded.starts_with('/') { folded } else { format!("/{folded}") }
}

/// What tells a lead from the others: its part and its `Id`, as a package compares them.
fn key(source: &str, id: &str) -> (String, String) {
    (fold(source), id.to_ascii_lowercase())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/package/named_leads/tests.rs"]
mod tests;

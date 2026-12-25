//! The relationship ids of one part.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, each_named_id};
use diacraft_doc::{RawAttrs, ShapeList};

use super::carried::Without;
use super::{Lead, Leads, Led, R, kept};
use crate::write::WriteError;
use crate::write::trees::parts::least_free_rid;

/// The most steps the walk for the ids that the shapes of one part name takes.
const MAX_STEPS: u64 = 60_000_000;

/// What was found for a shape, and the part it said its ids belong to: another shape of the same allocation that says another part asks again.
pub(super) struct Asked<T> {
    pub(super) said: Option<String>,
    pub(super) found: T,
}

/// The ids given in one part.
#[derive(Default)]
pub(super) struct Ids {
    /// Where the row of each id given leads, by the id in lower case.
    pub(super) by_id: HashMap<String, (String, String, bool)>,
    /// The id of the first row given to each place.
    pub(super) by_lead: HashMap<(String, String, bool), String>,
    /// The ids, in lower case, that no row made new is given: what a shape of the part names, and what the drawing holds a row under.
    taken: HashSet<String>,
    /// Where each `ForeignData` met in the part leads, by its allocation, and what it is written without.
    pub(super) leads: HashMap<usize, Asked<Answer>>,
    /// Where each relationship id of kept markup met in the part leads, by the allocation of the kept nodes, the place of the node and the id: the shapes that share their kept nodes ask once.
    pub(super) kept_leads: HashMap<(usize, usize, Arc<str>), Asked<Led>>,
    /// The prefixes declared around the shapes being walked (`kept.rs`): the root of the part, its `Shapes`, and each shape and group on the way down, a chain of frames.
    pub(super) bindings: std::rc::Rc<kept::Frame>,
    /// The shapes of the part written without what their relationships lead to, for each reason.
    pub(super) unclear: usize,
    pub(super) not_found: usize,
    n: u32,
}

/// Where a `ForeignData` leads, and what its shape is written without.
type Answer = (Option<Lead>, Option<Without>);

impl Ids {
    /// Keeps [`Ids::fresh`] off every `Id` that a shape of `shapes` names, inside the elements `around` them, and off those of the rows the drawing holds of the parts these ids belong to:
    /// `own`, else what the shape says. So a shape met later keeps its own `Id`, and one that an undo brings back finds its number free.
    pub(super) fn keep_off<'d>(&mut self, (shapes, own): (&'d ShapeList, Option<&'d str>), around: &[&'d RawAttrs], leads: &mut impl Leads) {
        let mut parts: BTreeSet<&str> = own.into_iter().collect();
        let mut room = MAX_STEPS;
        let taken = &mut self.taken;
        // Every `Id`, also that of a picture held whole, which names no lead of the drawing and names a row of the file all the same.
        each_named_id(shapes, around, Care::MayBe, &mut room, &mut |shape, id| {
            taken.insert(id.to_ascii_lowercase());
            parts.extend(own.or(shape.rel_source()));
        });
        for part in parts {
            taken.extend(leads.drawn_ids(part));
        }
    }

    /// Notes what a shape of the part is written without.
    pub(super) fn count(&mut self, without: Option<Without>) {
        match without {
            Some(Without::Unclear) => self.unclear = self.unclear.saturating_add(1),
            Some(Without::NotFound) => self.not_found = self.not_found.saturating_add(1),
            None => {}
        }
    }

    /// The least `rId` that no row of the part has and that is not kept off: the walk goes up the numbers once, however many are asked for.
    pub(super) fn fresh(&mut self) -> Option<String> {
        least_free_rid(&mut self.n, |key| self.by_id.contains_key(key) || self.taken.contains(key), |_| {})
    }
}

/// The id of the row of a part that leads to `lead`: the id the shape names (`own`) when no row of the part has it or the row it names leads to the same place, the row of an earlier shape that leads to
/// the same place, or a new one. Keeping its own id, a shape says in the file what the model says, and the next save has nothing to write for it.
pub(super) fn row_for(ids: &mut Ids, rows: &mut Vec<(String, Lead)>, own: Option<&str>, lead: Lead) -> R<String> {
    let key = lead.key();
    if let Some(own) = own {
        match ids.by_id.get(&own.to_ascii_lowercase()) {
            None => {
                give(ids, rows, own.to_owned(), key, lead);
                return Ok(own.to_owned());
            }
            Some(there) if *there == key => return Ok(own.to_owned()),
            Some(_) => {}
        }
    }
    if let Some(id) = ids.by_lead.get(&key) {
        return Ok(id.clone());
    }
    let id = ids.fresh().ok_or(WriteError::Limit("no relationship id was left for a picture"))?;
    give(ids, rows, id.clone(), key, lead);
    Ok(id)
}

fn give(ids: &mut Ids, rows: &mut Vec<(String, Lead)>, id: String, key: (String, String, bool), lead: Lead) {
    ids.by_id.insert(id.to_ascii_lowercase(), key.clone());
    ids.by_lead.entry(key).or_insert_with(|| id.clone());
    rows.push((id, lead));
}

//! The relationship `Id`s that the shapes of a drawing name, by the part each belongs to.

use std::collections::{HashMap, HashSet};

use super::fold;
use super::look::{Care, each_id_of, each_id_of_no_part, each_named_id};
use crate::Document;
use crate::parts::package::{Ext, Kept};
use crate::parts::shape::ShapeList;
use crate::sheet::raw::RawAttrs;

/// The most steps the walk of a drawing takes: a shape, an attribute and an element of kept markup are one each. A drawing past it is not judged.
const MAX_STEPS: u64 = 60_000_000;

/// The `Id`s that the shapes of a drawing name. An `Id` counts in its own part: the part of the shape's page or master, else the part the shape says ([`Shape::rel_source`](crate::Shape::rel_source)),
/// and a shape that says none names every lead with the `Id`. A picture that was read is held whole, so its `Id` counts in the part of its page and names nothing on a page or master with no part.
#[derive(Debug, Default)]
pub struct LeadNames {
    /// What the shapes of a page or master in the part name, and what markup of the part that is no shape's may name.
    own: HashMap<String, HashSet<String>>,
    /// What shapes name that stand elsewhere and say the part.
    said: HashMap<String, HashSet<String>>,
    /// What shapes name that say no part.
    anywhere: HashSet<String>,
    /// The names of the parts of the pages and the masters there are.
    parts: HashSet<String>,
}

/// A page or a master, as the walk takes it.
struct Item<'d> {
    part: Option<&'d str>,
    shapes: &'d ShapeList,
    /// What the elements of its part keep that no field holds: the root, and the lists in it.
    kept: Vec<&'d Kept>,
}

impl LeadNames {
    /// The `Id`s among `ids`, which are in lower case, that the shapes of `doc` name, taken with `care`. `None` for a drawing past the limits of the walk.
    pub fn of(doc: &Document, ids: &HashSet<String>, care: Care) -> Option<LeadNames> {
        let mut names = LeadNames::default();
        let mut room = MAX_STEPS;
        for page in doc.pages.iter() {
            names.look(&Item { part: page.part_name.as_deref(), shapes: &page.shapes, kept: kept_of(&page.ext) }, ids, care, &mut room)?;
        }
        for master in doc.masters.iter() {
            names.look(&Item { part: master.part_name.as_deref(), shapes: &master.shapes, kept: kept_of(&master.ext) }, ids, care, &mut room)?;
        }
        Some(names)
    }

    /// Whether a shape names, or may name, the lead `id` of the part `source`.
    pub fn has(&self, source: &str, id: &str) -> bool {
        let (source, id) = (fold(source), id.to_ascii_lowercase());
        self.anywhere.contains(&id) || holds(&self.own, &source, &id) || holds(&self.said, &source, &id)
    }

    /// Whether only shapes that stand elsewhere name the lead: there is a page or a master in the part, and what is in the part names it no more.
    pub fn only_said(&self, source: &str, id: &str) -> bool {
        let (source, id) = (fold(source), id.to_ascii_lowercase());
        self.parts.contains(&source) && holds(&self.said, &source, &id) && !holds(&self.own, &source, &id) && !self.anywhere.contains(&id)
    }

    /// [`LeadNames::has`], where a shape that says no part names the leads of the pages and masters there are and no other.
    pub(super) fn surely(&self, source: &str, id: &str) -> bool {
        let (source, id) = (fold(source), id.to_ascii_lowercase());
        holds(&self.own, &source, &id) || holds(&self.said, &source, &id) || (self.anywhere.contains(&id) && self.parts.contains(&source))
    }

    /// Whether a page or a master is in the part `name`.
    pub fn has_part(&self, name: &str) -> bool {
        self.parts.contains(&fold(name))
    }

    pub(super) fn into_parts(self) -> HashSet<String> {
        self.parts
    }

    fn look(&mut self, item: &Item<'_>, ids: &HashSet<String>, care: Care, room: &mut u64) -> Option<()> {
        let own = item.part.map(fold);
        self.parts.extend(own.clone());
        let around: Vec<&RawAttrs> = item.kept.iter().map(|kept| &kept.raw).collect();
        let walk = if own.is_some() { each_named_id } else { each_id_of_no_part };
        let whole = walk(item.shapes, &around, care, room, &mut |shape, id| {
            let id = id.to_ascii_lowercase();
            if !ids.contains(&id) {
                return;
            }
            let said = shape.rel_source().map(fold);
            match (&own, said) {
                (Some(own), said) => {
                    // The part of its page counts. In doubt the shape names the lead of the other too: what something may lead to stays.
                    if let Some(said) = said.filter(|said| care == Care::MayBe && said != own) {
                        self.said.entry(said).or_default().insert(id.clone());
                    }
                    self.own.entry(own.clone()).or_default().insert(id);
                }
                (None, Some(said)) => {
                    self.said.entry(said).or_default().insert(id);
                }
                (None, None) => {
                    self.anywhere.insert(id);
                }
            }
        });
        if !whole {
            return None;
        }
        // Markup of the part that is no shape's names a lead for good: what it names is never noted, and is never let go.
        if care == Care::MayBe
            && let Some(part) = own
        {
            for kept in &item.kept {
                let whole = each_id_of(kept, room, &mut |id| {
                    let id = id.to_ascii_lowercase();
                    if ids.contains(&id) {
                        self.own.entry(part.clone()).or_default().insert(id);
                    }
                });
                if !whole {
                    return None;
                }
            }
        }
        Some(())
    }
}

fn holds(names: &HashMap<String, HashSet<String>>, source: &str, id: &str) -> bool {
    names.get(source).is_some_and(|ids| ids.contains(id))
}

/// What the elements of the part of a page or master keep: the root's first, which the prefixes declared on it are read from.
fn kept_of<T: Default + Clone + PartialEq>(ext: &Ext<T>) -> Vec<&Kept> {
    ext.get().map(|data| data.vsdx.0.iter().map(|(_, kept)| kept).collect()).unwrap_or_default()
}

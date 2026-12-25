//! What the shapes of a copy need of the drawing's package: the relationships that they name, and the held parts that these lead to.
//!
//! A shape that shows an embedded object holds the `Id` of a relationship of its page, and not the object. The clipboard holds both, so a paste on the shape's own page is whole when the drawing has
//! let them go since: the shape was cut and the drawing became what its new file reads as (a Save As). What the drawing holds still is left as it is. The shapes format of the clipboard takes none
//! of this: a paste into another drawing shows the picture.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, around_shapes, each_named_id, is_lead};
use diacraft_doc::{
    Document, ForeignData, Format, MAX_PARTS, MAX_SHAPE_DEPTH, Part, Passthrough, Placed, RawAttrs, RawElement, RawNode, Rel, Shape, ShapeList,
    VsdxHeld,
};
use diacraft_opc::name::{fold, resolve};

use super::Entry;
use crate::draw::Problem;

/// The most steps the walk for the relationships of a page or of a copy takes.
const MAX_STEPS: u64 = 60_000_000;

/// The relationships that the shapes of a copy name, and the parts they lead to.
#[derive(Debug, Default)]
pub(super) struct HeldObjects {
    /// The part the page had when the shapes were copied, which the `Id`s of its shapes belong to.
    page_part: Option<Arc<str>>,
    rows: Vec<Rel>,
    parts: Vec<Arc<Part>>,
}

/// What tells a relationship from the others: its part, folded, and its `Id` in lower case.
type Key = (String, String);

impl HeldObjects {
    /// What the shapes of `entries`, copied from page `page` of `doc`, need. Nothing, and no walk, for a drawing whose package holds no object.
    pub(super) fn of(doc: &Document, page: u32, entries: &[Entry]) -> HeldObjects {
        // The first of an `Id` stands, as the reader takes it.
        let leads: HashMap<Key, &Rel> = doc
            .vsdx
            .iter()
            .flat_map(|held| held.rels.iter().rev())
            .filter(|row| is_lead(&row.kind))
            .map(|row| (key(&row.source, &row.id), row))
            .collect();
        if leads.is_empty() {
            return HeldObjects::default();
        }
        let page_part = doc.page(page).and_then(|page| page.part_name.clone());
        let shapes = ShapeList::from_vec(entries.iter().map(|entry| Arc::clone(&entry.shape)).collect());
        let around = doc.page(page).map(|page| around_shapes(&page.ext)).unwrap_or_default();
        let rows: Vec<Rel> =
            named(&shapes, &around, page_part.as_deref()).iter().filter_map(|key| leads.get(key)).map(|row| Rel::clone(row)).collect();
        let parts = if rows.is_empty() { Vec::new() } else { diacraft_vsdx::held_with(doc, &rows) };
        HeldObjects { page_part, rows, parts }
    }

    /// Gives page `page` of `doc` the relationships that it lacks and that a copy of `entries` names, and `doc` the parts they lead to, and notes them as named. → the entries with other `Id`s, when
    /// an `Id` leads elsewhere by now.
    pub(super) fn put_back(&self, doc: &mut Document, page: u32, entries: &[Entry]) -> Result<Option<Vec<Entry>>, Problem> {
        let Some(held) = doc.vsdx.clone().filter(|_| !self.rows.is_empty()) else { return Ok(None) };
        let own = doc.page(page).and_then(|page| page.part_name.clone());
        let there: HashMap<Key, &Rel> = held.rels.iter().rev().map(|row| (key(&row.source, &row.id), row)).collect();
        let (parts, renamed) = self.lacking(doc);
        let mut taken: Option<HashSet<String>> = None;
        let mut last = 0u32;
        let mut rows: Vec<Rel> = Vec::new();
        let mut ids: HashMap<Key, String> = HashMap::new();
        for held in &self.rows {
            let mut row = Rel { source: own.clone().unwrap_or_else(|| Arc::clone(&held.source)), ..held.clone() };
            row.target = target_from(held, &row.source, &renamed);
            let now = there.get(&key(&row.source, &row.id)).copied();
            let stands = now.is_some_and(|now| now.kind == row.kind && now.external == row.external && leads_to(now) == leads_to(&row));
            if !stands {
                // An `Id` with no relationship among those the drawing holds may be that of a picture: it is the page's shapes that say so.
                let taken = taken.get_or_insert_with(|| ids_in_use(doc, page, &row.source, &there));
                if !taken.insert(row.id.to_ascii_lowercase()) {
                    let id = free_id(taken, &mut last).ok_or_else(|| Problem::failed("no relationship id is left on the page"))?;
                    ids.insert(key(&held.source, &held.id), id.clone());
                    row.id = Arc::from(id);
                }
                rows.push(row.clone());
            }
            doc.named_leads.note(&row.source, &row.id);
        }
        if doc.parts.len().saturating_add(parts.len()) > MAX_PARTS {
            return Err(Problem::failed(format!("a drawing holds at most {MAX_PARTS} parts of its package")));
        }
        for part in parts {
            doc.parts.push(part);
        }
        if !rows.is_empty() {
            let mut more = VsdxHeld::clone(&held);
            more.rels.extend(rows);
            doc.vsdx = Some(Arc::new(more));
        }
        if ids.is_empty() {
            return Ok(None);
        }
        let entry = |entry: &Entry| -> Result<Entry, Problem> {
            let shape = self.with_ids(&entry.shape, &ids, 0)?;
            Ok(Entry { shape, lifted_by: entry.lifted_by, leaves: entry.leaves.clone() })
        };
        entries.iter().map(entry).collect::<Result<Vec<Entry>, Problem>>().map(Some)
    }

    /// The parts of the copy that `doc` lacks, and the new name of each whose own another part of `doc` has by now, by its folded name.
    fn lacking(&self, doc: &Document) -> (Vec<Arc<Part>>, HashMap<String, String>) {
        let there: HashMap<String, &Arc<Part>> =
            doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| (fold(&part.name), part)).collect();
        let lacking: Vec<&Arc<Part>> =
            self.parts.iter().filter(|part| there.get(&fold(&part.name)).is_none_or(|held| held.bytes != part.bytes)).collect();
        let mut names: HashSet<String> = there.keys().cloned().chain(self.parts.iter().map(|part| fold(&part.name))).collect();
        let mut renamed: HashMap<String, String> = HashMap::new();
        for part in lacking.iter().filter(|part| there.contains_key(&fold(&part.name))) {
            // Among as many numbers as there are names, one is free.
            let free = (2..=names.len().saturating_add(2)).map(|n| numbered(&part.name, n)).find(|name| !names.contains(&fold(name)));
            if let Some(name) = free {
                names.insert(fold(&name));
                renamed.insert(fold(&part.name), name);
            }
        }
        let moved = |part: &Part| -> Arc<Part> {
            let name: Arc<str> = renamed.get(&fold(&part.name)).map_or_else(|| Arc::clone(&part.name), |name| Arc::from(name.as_str()));
            let rels =
                part.rels.iter().map(|row| Rel { source: Arc::clone(&name), target: target_from(row, &name, &renamed), ..row.clone() }).collect();
            Arc::new(Part { name, rels: Arc::new(rels), ..part.clone() })
        };
        let parts = lacking.into_iter().map(|part| if renamed.is_empty() { Arc::clone(part) } else { moved(part) }).collect();
        (parts, renamed)
    }

    /// `shape` with the relationship `Id`s that `ids` names changed, and those of its members.
    fn with_ids(&self, shape: &Arc<Shape>, ids: &HashMap<Key, String>, depth: usize) -> Result<Arc<Shape>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut copy = Shape::clone(shape);
        if let Some(source) = self.page_part.as_deref().or(shape.rel_source()) {
            let new = |id: &str| ids.get(&key(source, id)).map(String::as_str);
            if let Some(foreign) = &shape.foreign {
                let mut data = ForeignData::clone(foreign);
                if let Some(id) = data.rel_id.as_deref().and_then(new) {
                    data.rel_id = Some(Arc::from(id));
                }
                data.passthrough = nodes_with_ids(&data.passthrough, &new);
                copy.foreign = Some(Arc::new(data));
            }
            copy.passthrough = nodes_with_ids(&shape.passthrough, &new);
        }
        let members = shape.children.iter().map(|member| self.with_ids(member, ids, depth.saturating_add(1))).collect::<Result<Vec<_>, _>>()?;
        copy.children = ShapeList::from_vec(members);
        Ok(Arc::new(copy))
    }
}

fn key(source: &str, id: &str) -> Key {
    (fold(source), id.to_ascii_lowercase())
}

/// The relationships that the shapes of `list` name, each once, in the order met. `around` is what the elements round them declare, and `own` the part of their page.
fn named(list: &ShapeList, around: &[&RawAttrs], own: Option<&str>) -> Vec<Key> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut room = MAX_STEPS;
    // (A walk that does not come to its end has named no less than it found: what a paste cannot give stays with the picture.)
    each_named_id(list, around, Care::Named, &mut room, &mut |shape, id| {
        if let Some(source) = own.or(shape.rel_source()) {
            let key = key(source, id);
            if seen.insert(key.clone()) {
                found.push(key);
            }
        }
    });
    found
}

/// Where a relationship leads: the folded name of a part, or the address outside.
fn leads_to(row: &Rel) -> Option<String> {
    if row.external { Some(row.target.to_string()) } else { resolve(&row.source, &row.target).map(|name| fold(&name)) }
}

/// The target of `row` as a relationship of the part `source` says it: as it is when nothing of it changed, else the name of the part from the root, the new one when `renamed` has one.
fn target_from(row: &Rel, source: &str, renamed: &HashMap<String, String>) -> Arc<str> {
    let Some(name) = resolve(&row.source, &row.target).filter(|_| !row.external) else { return Arc::clone(&row.target) };
    match renamed.get(&fold(&name)) {
        Some(new) => Arc::from(new.as_str()),
        None if fold(source) == fold(&row.source) => Arc::clone(&row.target),
        None => Arc::from(name),
    }
}

/// The name of a part with the number `n` before its extension.
fn numbered(name: &str, n: usize) -> String {
    let folder = name.rfind('/').map_or(0, |at| at.saturating_add(1));
    match name.rfind('.').filter(|dot| *dot > folder) {
        Some(dot) => format!("{}-{n}{}", name.get(..dot).unwrap_or(name), name.get(dot..).unwrap_or_default()),
        None => format!("{name}-{n}"),
    }
}

/// The `Id`s, in lower case, that the part `source` of page `page` has a relationship with or that a shape of the page names.
fn ids_in_use(doc: &Document, page: u32, source: &str, there: &HashMap<Key, &Rel>) -> HashSet<String> {
    let source = fold(source);
    let mut ids: HashSet<String> = there.keys().filter(|(of, _)| *of == source).map(|(_, id)| id.clone()).collect();
    if let Some(page) = doc.page(page) {
        let mut room = MAX_STEPS;
        each_named_id(&page.shapes, &[], Care::MayBe, &mut room, &mut |_, id| {
            ids.insert(id.to_ascii_lowercase());
        });
    }
    ids
}

/// The first `rId` with a number past `last` that is not among `taken`, which has it from now on. `last` goes up to it, so that the numbers are walked once, however many are asked for.
fn free_id(taken: &mut HashSet<String>, last: &mut u32) -> Option<String> {
    loop {
        *last = last.checked_add(1)?;
        let id = format!("rId{last}");
        if taken.insert(id.to_ascii_lowercase()) {
            return Some(id);
        }
    }
}

/// Kept markup with each relationship `Id` that `new` changes written so.
fn nodes_with_ids<'n>(kept: &Passthrough, new: &impl Fn(&str) -> Option<&'n str>) -> Passthrough {
    let nodes = kept.iter().map(|placed| Placed { after: placed.after, node: node_with_ids(&placed.node, new) });
    Passthrough::from_nodes(nodes.collect())
}

fn node_with_ids<'n>(node: &RawNode, new: &impl Fn(&str) -> Option<&'n str>) -> RawNode {
    let RawNode::Element(element) = node else { return node.clone() };
    let is_an_id = |name: &str| name.split_once(':').is_some_and(|(prefix, _)| prefix != "xmlns");
    let attrs = element.attrs.iter().map(|(name, value)| (name, new(value).filter(|_| is_an_id(name)).unwrap_or(value)));
    RawNode::Element(RawElement {
        name: Arc::clone(&element.name),
        attrs: RawAttrs::from_pairs(attrs),
        children: element.children.iter().map(|child| node_with_ids(child, new)).collect(),
    })
}

//! What a package says twice, taken out before the content check compares (2026-11-21; classes F3 and F4 of
//!
//! The check's lists ([`super::CANON_RULES`]) say what is the same inside one part. Two kinds of row say a thing that other parts say already, and whether a
//! row is implied is not a question the one part can answer: it needs the parts the row is about. So this reads the two packages first, and **takes out of one
//! package's copy of a stream the rows that its own parts imply and the other package lacks**; the comparison then sees the rest. Nothing is added, nothing but rows
//! (and one value, below) is changed, and a row that is not shown to be implied stays and is compared as ever, so a doubt leaves a difference and never hides one.
//! The reading never refuses: a stream or a part that does not parse, is too large for the limits, or does not say what the rule needs is left as it is.
//!
//! # F4: what a content type says, per part (`[Content_Types].xml`)
//!
//! A part's content type is its `Override`, else the `Default` of its extension (ECMA-376 Part 2, 10.1.2.2). Each part both packages hold
//! is looked at on both sides, by the rows that give it its type, and these are no difference (the lookup is [`diacraft_opc::Package::content_type`]'s: a row that does
//! not give the same answer is not read):
//! * **A part that had none and is given one** (an untyped part is not legal OPC: has the writer give it one): the package that has the
//!   type has a row that the other lacks. The row is taken out: an `Override` for the part, or a `Default` for its extension **when no `Default` for that extension
//!   is in the other package and every part (both packages hold) it gives a type to has none in the other**. The type given is not judged.
//! * **A property part typed as the drawing and given its own type** (eight files of one repository): a part that a package relationship of
//!   `extended-properties`, `custom-properties` or `core-properties` reaches, whose `Override` says one of the six types of the drawing's document in the one package and
//!   the type of its kind in the other. The type of the drawing's is set to the other's, so that the two rows are alike. A part no such relationship reaches, a type of
//!   another kind and any other type are a difference.
//! * **An `Override` for a relationships part and the `Default` for `rels`** (a relationships part needs no row of its own from the 4th
//!   edition of ECMA-376 on): the part has the relationships type in both, by an `Override` in the one and the `Default` in the other. The `Override` is taken out,
//!   and the `Default` when the other package has none for `rels` and every part it gives a type to is so typed in the other.
//!
//! What stays a difference: the same part typed by an `Override` in one package and a `Default` in the other (the concern 1: the model does not record the
//! choice), two different types, a row for no part (a part only one package has included), a `Default` that gives a type to no part both hold.
//!
//! # F3: the relationship rows of a page that imply
//!
//! A page's relationships part holds a `master` row to each master its shapes use (a writer rebuilds them from the shapes'
//! `Master`) and a `page` row to its background page, none of them named by an `r:id`. For each relationships part of a page that
//! the two packages hold differently, a row of one package is taken out when **the page's own package implies it** and the other package has **no row of the
//! same type to the same part, and none of the same `Id`**:
//! * a `master` row (the type `.../relationships/master` of the format's own namespace, exactly), internal, to the part of a master that a `Shape` of the page's
//!   part names by its `Master` (shapes inside groups too, found through `Shapes` and `Shape` and no other element), the master's part being the one its row of the
//!   masters index leads to;
//! * a `page` row, internal, to the part of the page named by the `BackPage` of the page's own row of the pages index.
//!
//! The page is a row of the pages index that the document's relationship `pages` reaches, and the index and the masters index are read as the reader reads them
//! (an `ID` as a number, the `r:id` in the relationships namespace, a relationship of the type of the row's kind). A row to a master no shape uses, a row to a part that
//! is not the background page's, a `page` row where the page says no `BackPage` (R6 keeps such a row and does not know why), an external row, another type, another
//! `Id` for a part the other package has a row for: all of them stay, and are compared.
//!
//! # What it costs
//!
//! The content types: one parse of each stream and a pass over the parts and the rows, `O(parts + rows)`. The relationships: only the relationships parts the two
//! packages hold differently, each of at most 1 MiB, are parsed (twice at most: the part and its twin), and a page's part is parsed once, only when one of its rows
//! may be implied. Every parse is counted in the work and bounded by the same limits as the comparison's.

use std::collections::{HashMap, HashSet};

use diacraft_container::Work;
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::{El, Node, XmlLimits, parse_counted, to_bytes};
use diacraft_opc::Package;
use diacraft_opc::name::{fold, is_rels_part, lenient_decode, rels_source, resolve};

use crate::ns::{Scope, ScopeExt};
use crate::passthrough::read_u32;
use crate::props::{CT_APP, CT_CORE, CT_CUSTOM};
use crate::report::Variant;

const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines
const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const PK: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/";
/// The largest relationships part this reads: a page's holds a handful of rows, and one larger is compared as it is.
const MAX_RELS_BYTES: usize = 1 << 20;

/// What was taken out of one package's copy of what the check compares: bytes in place of a stream's or a part's own.
#[derive(Default)]
pub(super) struct Adjusted {
    /// `[Content_Types].xml`, when rows were taken out of it or a value set.
    pub content_types: Option<Vec<u8>>,
    /// Parts by their folded names, whose bytes are these in place of the package's own.
    pub parts: HashMap<String, Vec<u8>>,
}

/// What is taken out of each package's copy before `a` and `b` are compared. Never refuses: what it cannot read it leaves as it is.

// ----------------------------------------------------------------------------------------------------------- F3: the rows of a page's relationships

/// A relationship row: its place among the children of the root, and what it says. `target` is the part it leads to, folded, for an internal one.
struct RelRow {
    child: usize,
    id: String,
    ty: String,
    target: Option<String>,
}

pub(super) fn adjust(a: &Package, b: &Package, limits: &XmlLimits, work: &mut Work) -> (Adjusted, Adjusted) {
    let mut out = (Adjusted::default(), Adjusted::default());
    content_types(a, b, limits, work, &mut out);
    relationships(a, b, limits, work, &mut out.0);
    relationships(b, a, limits, work, &mut out.1);
    out
}

fn count(work: &mut Work, steps: usize) {
    work.canon_steps = work.canon_steps.saturating_add(u64::try_from(steps).unwrap_or(u64::MAX));
}

// ------------------------------------------------------------------------------------------------------------------- F4: the content types

    parts: u32,
    explained: u32,
}

fn content_types(a: &Package, b: &Package, limits: &XmlLimits, work: &mut Work, out: &mut (Adjusted, Adjusted)) {
/// The rows of a relationships part whose source is `source`, in order: the rows that have an `Id`, a `Type` and a `Target`.
fn rel_rows(root: &El, source: &str) -> Vec<RelRow> {
    let mut rows = Vec::new();
    for (child, node) in root.children.iter().enumerate() {
        let Node::El(row) = node else { continue };
        if !row.is("Relationship") {
            continue;
        }
        let (Some(id), Some(ty), Some(target)) = (row.attr("Id"), row.attr("Type"), row.attr("Target")) else { continue };
        let external = row.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External"));
        let target = if external { None } else { resolve(source, target).map(|t| fold(&t)) };
        rows.push(RelRow { child, id: id.to_owned(), ty: ty.to_owned(), target });
    }
    rows
struct Index {
    /// A page's part (folded) to the `ID` of its background page.
    back_of: HashMap<String, Option<u32>>,
    /// A page's `ID` to its part (folded), the first of an `ID`.
    page_part: HashMap<u32, String>,
    /// A master's `ID` to its part (folded), the first of an `ID`.
    master_part: HashMap<u32, String>,
}

impl Index {
    fn read(package: &Package, limits: &XmlLimits, work: &mut Work) -> Option<Index> {
}

/// The masters the shapes of a page part use, by `ID`: the `Master` of each `Shape` found through `Shapes` and `Shape`, as the reader finds shapes.
fn masters_used(bytes: &[u8], limits: &XmlLimits, work: &mut Work) -> Option<HashSet<u32>> {
    let tree = parse_counted(bytes, limits, work).ok()?;
    let scope = Scope::empty().enter(&tree);
    let mut used = HashSet::new();
    for child in tree.elements() {
        let sc = scope.enter(child);
        if sc.is(child, "Shapes") {
            shapes_used(child, &sc, &mut used, work, 0);
        }
    }
    Some(used)
}

fn shapes_used(shapes: &El, scope: &Scope, used: &mut HashSet<u32>, work: &mut Work, depth: usize) {
    // A tree the parser gave is never deeper than its ceiling: this is the same bound for the recursion, not a limit a file can reach.
    if depth > XML_DEPTH_CEILING {
        return;
    }
    for shape in shapes.elements() {
        count(work, 1);
        let sc = scope.enter(shape);
        if !sc.is(shape, "Shape") {
            continue;
        }
        if let Some(id) = shape.attr("Master").and_then(|v| read_u32(v).0) {
            used.insert(id);
        }
        for inner in shape.elements() {
            let isc = sc.enter(inner);
            if isc.is(inner, "Shapes") {
                shapes_used(inner, &isc, used, work, depth + 1);
            }
        }
    }
}

/// Takes out of `out` the rows of each page's relationships part in `x` that `x` implies and `y` has no row for.
fn relationships(x: &Package, y: &Package, limits: &XmlLimits, work: &mut Work, out: &mut Adjusted) {
    let (master_ty, page_ty) = (format!("{VIS}master"), format!("{VIS}page"));
    // Read when a row may be implied, once.
    let mut index: Option<Option<Index>> = None;
    for name in x.parts() {
        if !is_rels_part(name) {
            continue;
        }
        let Some(source) = rels_source(name).filter(|s| s != "/") else { continue };
        let (Some(mine), theirs) = (x.part(name), y.part(name)) else { continue };
        // The same bytes are the same rows; a page that the other package does not hold is a part it lacks.
        if theirs == Some(mine) || mine.len() > MAX_RELS_BYTES || x.part(&source).is_none() || y.part(&source).is_none() {
            continue;
        }
        count(work, 1);
        let Ok(root) = parse_counted(mine, limits, work) else { continue };
        if !root.is("Relationships") {
            continue;
        }
        let mine_rows = rel_rows(&root, &source);
        let their_rows = match theirs {
            None => Vec::new(),
            Some(t) if t.len() > MAX_RELS_BYTES => continue,
            Some(t) => match parse_counted(t, limits, work) {
                Ok(r) if r.is("Relationships") => rel_rows(&r, &source),
                _ => continue,
            },
        };
        let ids: HashSet<&str> = their_rows.iter().map(|r| r.id.as_str()).collect();
        let same: HashSet<(&str, &str)> = their_rows.iter().filter_map(|r| Some((r.ty.as_str(), r.target.as_deref()?))).collect();
        // The rows the other package has nothing like.
        let candidates: Vec<&RelRow> = mine_rows
            .iter()
            .filter(|r| (r.ty == master_ty || r.ty == page_ty) && !ids.contains(r.id.as_str()))
            .filter(|r| r.target.as_deref().is_some_and(|t| !same.contains(&(r.ty.as_str(), t))))
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let Some(index) = index.get_or_insert_with(|| Index::read(x, limits, work)).as_ref() else { continue };
        let key = fold(&source);
        let Some(&back) = index.back_of.get(&key) else { continue };
        let back_part = back.and_then(|id| index.page_part.get(&id));
        let used = if candidates.iter().any(|r| r.ty == master_ty) {
            let Some(ids) = x.part(&source).and_then(|bytes| masters_used(bytes, limits, work)) else { continue };
            ids.iter().filter_map(|id| index.master_part.get(id)).cloned().collect::<HashSet<String>>()
        } else {
            HashSet::new()
        };
        let implied: HashSet<usize> = candidates
            .iter()
            .filter(|r| {
                let target = r.target.as_deref();
                if r.ty == master_ty { target.is_some_and(|t| used.contains(t)) } else { target.is_some() && target == back_part.map(String::as_str) }
            })
            .map(|r| r.child)
            .collect();
        if implied.is_empty() {
            continue;
        }
        let mut root = root;
        let mut at = 0usize;
        root.children.retain(|_| {
            at += 1;
            !implied.contains(&(at - 1))
        });
        if let Ok(bytes) = to_bytes(&root, &[], &[], false) {
            out.parts.insert(fold(name), bytes);
        }
    }
}

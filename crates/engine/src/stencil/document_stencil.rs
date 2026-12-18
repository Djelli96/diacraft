//! The Document Stencil: the drawing's own masters read as a stencil, and which shapes use them.
//!
//! The stencil lists every master of the drawing that is not hidden, in the drawing's order. A hidden master that a cell names as a fill pattern, a line pattern or a line end
//! is listed too. Its id is [`ID`]: no built-in or bundled stencil takes it, and a stencil file is `file-n`.
//!
//! The listing is made from the document it is given, so it follows every drop, undo and master command at once. A master is in use when a shape of a page or of
//! another master is its instance, or when a `USE` names it in a cell of a shape, a style, a page, another master or the document's own sheet (a pattern, a line end, a colour set, a data
//! graphic, in any letter case and inside any formula); [`Uses`] counts the users in one walk of the drawing, bounded by [`MAX_SCANNED_SHAPES`]. The same walk notes the stems a formula reads a shape by
//! (`Disc.7!`, which finds the instance of `ID` 7 that has no name of its own, of the master whose `NameU` is `Disc`), for a rename that must leave a `NameU`
//! as it is.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Shape, ShapeList, Sheet};
use diacraft_formula::Qualifier;
use diacraft_vsdx::{MasterNames, sheet_use_names};
use serde_json::{Value, json};

use super::{MAX_LISTED_MASTERS, MasterEntry, ModelCost, OpenedStencil};
use crate::draw::data_graphic::{self, definition};
use crate::draw::may_name_by_id;

/// The id of the Document Stencil in `stencil.list` and in every command that takes a stencil.
pub(crate) const ID: &str = "document";

/// The Document Stencil's title.
pub(crate) const TITLE: &str = "Document Stencil";

/// The most shapes of pages and masters one walk looks at. A drawing past it is counted no further, and a delete says so.
pub(crate) const MAX_SCANNED_SHAPES: usize = 4_000_000;

/// The most stems a walk keeps that formulas read a shape by. Past it the walk says every stem may be read.
const MAX_READ_STEMS: usize = 65_536;

/// The `PatternFlags` that make a master a line pattern, a line end or a fill pattern.
const PATTERN_FLAGS: [u32; 6] = [1, 65, 2, 1026, 4100, 20484];

/// The drawing's masters as a stencil, made now. Nothing is kept: the stencil holds the document and the entries of its masters, and goes when the caller is done.
pub(crate) fn opened(doc: &Document) -> OpenedStencil {
    OpenedStencil::new(ID.to_owned(), TITLE.to_owned(), None, 0, ModelCost::default(), doc.clone())
}

/// Whether the master `entry` stands for is a pattern or a line end by its `PatternFlags`.
fn is_pattern(doc: &Document, entry: &MasterEntry) -> bool {
    doc.masters.get(entry.position).and_then(|m| m.pattern_flags).is_some_and(|flags| PATTERN_FLAGS.contains(&flags))
}

/// What `stencil.list {document: true}` adds: `{id, name, builtin, document, editable, masters, masters_total}`, the masters as a stencil file's are listed. Hidden masters are left out unless
/// a cell names them as a pattern or a line end.
pub(crate) fn listing(doc: &Document) -> Value {
    let stencil = opened(doc);
    let entries = stencil.entries();
    // The walk of the drawing is made only when a hidden master could be listed for it.
    let uses = entries.iter().any(|e| e.hidden && is_pattern(doc, e)).then(|| Uses::scan(doc));
    let shown = |e: &&MasterEntry| !e.hidden || uses.as_ref().is_some_and(|u| is_pattern(doc, e) && u.of(e.id).is_some());
    let listed: Vec<&MasterEntry> = entries.iter().filter(shown).collect();
    let masters: Vec<Value> = listed.iter().take(MAX_LISTED_MASTERS).map(|e| e.to_json()).collect();
    json!({ "id": ID, "name": TITLE, "builtin": false, "document": true, "editable": true, "masters": masters, "masters_total": listed.len() })
}

/// How much one master is used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Use {
    /// The shapes of pages and masters that are instances of it or name it by `USE`, in any cell. A shape counts once.
    pub shapes: usize,
    /// The styles that name it by `USE`.
    pub styles: usize,
    /// The pages whose own cells name it by `USE`: a page's custom colour set.
    pub pages: usize,
    /// The masters, other than itself, whose own cells name it by `USE`.
    pub masters: usize,
    /// The document's own sheet, when its cells name it by `USE`: 1 or 0.
    pub document: usize,
    /// The shapes that carry a data graphic it defines.
    pub graphics: usize,
    /// Whether a `USE` finds it by its universal name, which a new `NameU` would lose.
    pub by_universal_name: bool,
    /// Whether a `USE` finds it by its `Name` alone, which a new `Name` would lose.
    pub by_name: bool,
}

impl Use {
    /// Whether anything uses the master.
    fn is_used(&self) -> bool {
        self.shapes > 0 || self.styles > 0 || self.pages > 0 || self.masters > 0 || self.document > 0 || self.graphics > 0
    }
}

/// Who names a master.
#[derive(Clone, Copy)]
enum Namer {
    Shape,
    Style,
    Page,
    Master,
    Document,
}

/// How the cells of one sheet call a master by `USE`.
#[derive(Clone, Copy, Default)]
struct Called {
    /// By its universal name.
    universal: bool,
    /// By its `Name`, which is not its universal name.
    by_name: bool,
}

/// What one walk of a drawing knows: the names a `USE` can call a master by, and which masters are data graphic definitions.
struct Walk<'d> {
    known: MasterNames<'d>,
    definitions: HashSet<u32>,
    walked: usize,
    /// The stems (`<stem>` of `<stem>.<digits>!`) that formulas read a shape by, and whether there were more than [`MAX_READ_STEMS`].
    stems: HashSet<String>,
    stems_full: bool,
}

impl<'d> Walk<'d> {
    fn of(doc: &'d Document) -> Walk<'d> {
        let definitions = doc.masters.iter().filter(|m| definition::is_definition(m)).map(|m| m.id).collect();
        Walk { known: MasterNames::of(doc.masters.iter()), definitions, walked: 0, stems: HashSet::new(), stems_full: false }
    }

    /// Notes the stems the formulas of `sheet` read a shape by: a qualifier whose name ends in a point and digits (`Disc.7`), as the calculation reads a qualifier.
    fn note_stems(&mut self, sheet: &Sheet) {
        let mut read = |cells: &diacraft_doc::Cells| {
            for (_, cell) in cells {
                let FormulaSlot::Local(formula) = &cell.formula else { continue };
                if may_name_by_id(&formula.source) {
                    self.stems_full |= !add_stems(&formula.source, &mut self.stems);
                }
            }
        };
        read(&sheet.cells);
        for section in &sheet.sections {
            read(&section.cells);
            for row in &section.rows {
                read(&row.cells);
            }
        }
    }

    /// The masters the cells of `sheet` name by `USE`, each once with how the name calls it: not `own`, the master the sheet is part of.
    fn named_by(&mut self, sheet: &Sheet, own: Option<u32>) -> BTreeMap<u32, Called> {
        self.note_stems(sheet);
        let mut called = BTreeSet::new();
        sheet_use_names(sheet, &mut called);
        let mut found: BTreeMap<u32, Called> = BTreeMap::new();
        for name in &called {
            let Some(master) = self.known.find(name).filter(|m| Some(m.id) != own) else { continue };
            let universal = master.name_u.as_deref().is_some_and(|u| u == name.as_str() || u.to_lowercase() == name.to_lowercase());
            let by_name = !universal && master.name.as_deref().is_some_and(|local| local.to_lowercase() == name.to_lowercase());
            let held = found.entry(master.id).or_default();
            held.universal |= universal;
            held.by_name |= by_name;
        }
        found
    }
}

/// Who uses each master of a drawing, from one walk.
#[derive(Debug, Default)]
pub(crate) struct Uses {
    by_master: HashMap<u32, Use>,
    /// Whether the walk stopped at [`MAX_SCANNED_SHAPES`]: the counts are then short.
    cut: bool,
    /// The stems formulas read a shape by (`Disc.7!`), and whether there were too many to keep.
    stems: HashSet<String>,
    stems_full: bool,
}

impl Uses {
    /// Walks every page, every master and every style of `doc`, counting the users of each master: the instances of it, and every `USE` that names it, in a cell of a shape, a style, a
    /// page or another master, however it is written (in any letter case, by its name or its `UniqueID`, as the whole formula or inside a longer one).
    pub(crate) fn scan(doc: &Document) -> Uses {
        let mut uses = Uses::default();
        let mut walk = Walk::of(doc);
        for page in doc.pages.iter() {
            uses.count(walk.named_by(&page.sheet, None), Namer::Page, &walk);
            if !uses.walk_list(&page.shapes, None, &mut walk) {
                return uses.stopped();
            }
        }
        for master in doc.masters.iter() {
            uses.count(walk.named_by(&master.sheet, Some(master.id)), Namer::Master, &walk);
            if !uses.walk_list(&master.shapes, Some(master.id), &mut walk) {
                return uses.stopped();
            }
        }
        for style in doc.styles.iter() {
            uses.count(walk.named_by(&style.sheet, None), Namer::Style, &walk);
        }
        uses.count(walk.named_by(&doc.sheet, None), Namer::Document, &walk);
        uses.add_graphics(doc, &walk);
        uses.stems = walk.stems;
        uses.stems_full = walk.stems_full;
        uses
    }

    fn stopped(mut self) -> Uses {
        self.cut = true;
        self
    }

    /// Adds one use of each master in `named`, of the kind `by` says. A shape that names a data graphic's definition is a data graphic of it, not a shape.
    fn count(&mut self, named: BTreeMap<u32, Called>, by: Namer, walk: &Walk<'_>) {
        for (id, called) in named {
            let entry = self.by_master.entry(id).or_default();
            entry.by_universal_name |= called.universal;
            entry.by_name |= called.by_name;
            let slot = match by {
                Namer::Shape if walk.definitions.contains(&id) => &mut entry.graphics,
                Namer::Shape => &mut entry.shapes,
                Namer::Style => &mut entry.styles,
                Namer::Page => &mut entry.pages,
                Namer::Master => &mut entry.masters,
                Namer::Document => &mut entry.document,
            };
            *slot = slot.saturating_add(1);
        }
    }

    /// Counts the shapes of `list` and below, iteratively and no deeper than a shape may be. `own` is the master the shapes are part of, which they do not use. → whether the walk ended before the cap.
    fn walk_list(&mut self, list: &ShapeList, own: Option<u32>, walk: &mut Walk<'_>) -> bool {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(list, 0)];
        while let Some(frame) = stack.last_mut() {
            let (list, at) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            if shape.del {
                continue;
            }
            walk.walked = walk.walked.saturating_add(1);
            if walk.walked > MAX_SCANNED_SHAPES {
                return false;
            }
            let mut named = walk.named_by(&shape.sheet, own);
            if let Some(id) = shape.master.filter(|id| Some(*id) != own) {
                named.entry(id).or_default();
            }
            self.count(named, Namer::Shape, walk);
            if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0));
            }
        }
        true
    }

    /// Makes a master a data graphic's definition used by one graphic at least when the graphic's own rule finds it, which can name a definition where the walk found another master of the name.
    fn add_graphics(&mut self, doc: &Document, walk: &Walk<'_>) {
        if walk.definitions.is_empty() {
            return;
        }
        let on_pages = top_shapes(doc.pages.iter().map(|p| &p.shapes));
        let in_masters = top_shapes(doc.masters.iter().map(|m| &m.shapes));
        for id in data_graphic::definition_masters(doc, &on_pages).into_iter().chain(data_graphic::definition_masters(doc, &in_masters)) {
            let entry = self.by_master.entry(id).or_default();
            entry.graphics = entry.graphics.max(1);
        }
    }

    /// The use of master `id`, or `None` when nothing uses it.
    pub(crate) fn of(&self, id: u32) -> Option<Use> {
        self.by_master.get(&id).copied().filter(Use::is_used)
    }

    /// Whether the walk stopped before the end of the drawing.
    pub(crate) fn is_cut(&self) -> bool {
        self.cut
    }

    /// Whether a formula may read an instance of `master` that has no name of its own by `<stem>.<ID>`: the stem of its `NameU`, else of its `Name`, is one a formula reads a shape
    /// by, or the walk kept too few to say. A new `NameU` would stop the formula reading the instance.
    pub(crate) fn is_read_by_stem(&self, master: &Master) -> bool {
        self.stems_full || diacraft_calc::master_stem(master).is_some_and(|stem| self.stems.contains(&*stem))
    }

    /// Whether a `USE` finds the master `id` by its universal name, whatever else uses it: a new `NameU` would stop it finding the master.
    pub(crate) fn is_named_by_universal_name(&self, id: u32) -> bool {
        self.by_master.get(&id).is_some_and(|u| u.by_universal_name)
    }

    /// Whether a `USE` finds the master `id` by its `Name` and not by its `NameU`: a new `Name` would stop it finding the master.
    pub(crate) fn is_found_by_name_alone(&self, id: u32) -> bool {
        self.by_master.get(&id).is_some_and(|u| u.by_name)
    }
}

/// Adds to `stems` the stem of each qualifier of the formula `source` that ends in a point and digits, as the calculation reads a qualifier (`diacraft_calc::shape_name_of`). → `false` when the
/// set is past [`MAX_READ_STEMS`] and a stem was left out.
fn add_stems(source: &str, stems: &mut HashSet<String>) -> bool {
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return true };
    for span in spans {
        let [Qualifier::Path(segments)] = span.reference.qualifiers.as_slice() else { continue };
        let Some(whole) = diacraft_calc::shape_name_of(segments) else { continue };
        let Some((stem, _)) = diacraft_calc::name_and_id(&whole) else { continue };
        if stems.len() >= MAX_READ_STEMS && !stems.contains(stem) {
            return false;
        }
        stems.insert(stem.to_owned());
    }
    true
}

/// The shapes of `lists` that are not deleted, without those inside them.
fn top_shapes<'a>(lists: impl Iterator<Item = &'a ShapeList>) -> Vec<Arc<Shape>> {
    lists.flat_map(|list| list.iter().filter(|s| !s.del).cloned()).collect()
}

#[cfg(test)]
mod tests;

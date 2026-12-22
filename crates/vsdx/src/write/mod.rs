//! Saving: a document to a package.
//!
//! [`write`] takes the document and, for a document that was read from a file, the bytes of that file ([`OriginalBytes`]), and gives the bytes
//! of the package. **A save into a file does not rewrite the whole document from the model**:
//!
//! * **A part no edit touched is the original's, byte for byte**: every unknown part, the themes, the pictures, a VBA project, the
//!   embedded objects, the solutions of other writers, and every page and master the edit did not reach. They are taken from the original
//!   bytes and are not read into the model.
//! * **A part an edit touched is the original's tree, patched at the edited nodes** (`patch.rs`): the model as it was read and the
//!   model as it is are compared, and only what differs is written; unknown elements and attributes, comments, namespace declarations and the
//!   order of all of it stay where they were, and a cell nobody wrote keeps the text it had (`1.50` stays `1.50`).
//! * **Theme parts are added, rewritten and taken out** when the model's themes differ from the baseline's (`themes.rs`): a theme the
//!   model gained is a new part with a relationship from the document part and an `Override`, one whose bytes changed is rewritten in its own
//!   part, one it lost goes with its relationship, and every other theme part is the original's, byte for byte.
//! * **The content types and every relationships part are regenerated** (`parts.rs`) from the original's rows: every
//!   `Default` and `Override`, including those for no part, and every relationship with its `Id`, `Type`, `Target` and `TargetMode`, are carried
//!   A row is added for a part the edit added and taken out for one it removed. A relationships part no edit touched is not rewritten.
//!   **The content types stream is the file's own bytes when no row changes** (a save that adds no part, takes none out and gives none a
//!   type changes nothing in it), and when one does it is the file's tree, laid out as the file laid it out (`TypesTree`).
//!
//! **A new drawing is written the same way**, from [`skeleton`]: the package of a drawing with no page, which the save then brings to the
//! document, so adding the first page of a new drawing and the tenth page of a file read are one code path.
//!
//! **Background pages come first in the pages index**: the writers that make the index from the model, a drawing never saved and a model written
//! from the model alone, list every background page before every foreground page, as all 70 files of the corpus that hold both kinds do, with each page's `ID`, name, `BackPage` and content
//! unchanged and the pages of each kind in the order the model has ([`diacraft_doc::Document::pages_background_first`]). **A save into a file keeps the order the file has**, whatever it is: the
//! splice changes only what an edit changed, and a page the model moved to another place is written to that place.
//!
//! **A model that holds anything of a VSDX package is written from the model alone** (`held.rs` is its plan and `model.rs` its trees and package): a document that was read from a package
//! ([`diacraft_doc::Document::vsdx`]), one that holds a part of its own, or one with unknown elements of its document, has no file to splice into when it comes from a `.diacraft` file, and its parts, rows, names and
//! slots are the model's. `write_with(doc, None, options)` writes all of it, and [`WriteOptions::content_unchanged`] says whether the bookkeeping of the file is kept or written as an edited save writes it. A save into a
//! file (`original` given) also writes a change to the document properties and to the unknown elements of the document, which it refused before.
//!
//! **The order of the entries is a defined order**, so that one model saved twice is the same bytes, in one process or in two: the
//! content types stream first and the package relationships second, then the parts the source package had, in the order of its
//! central directory, then the parts the save made, in the order the writer makes them, then the relationships parts it made, by the place of the part
//! each belongs to. The lists of what a save did ([`Written::rewritten`], [`Written::added`], [`Written::removed`]) are in the same orders. Nothing in
//! the writer takes its order from a hash map.
//!
//! **An object frame of an `.odg` that is carried back is written as an embedding** (`objects.rs`): by all three writers (a drawing never saved, one written from the model alone, and a save into a file), through the rows
//! `page_rows.rs` makes for the shapes of a page part that a save makes new. The object part, its relationship part with the picture and a relationship of the type `oleObject` from the page are made, and the carrier leaves out what went natively.
//!
//! **A save is checked before it is returned.** The bytes are read again with this crate's own reader; a package that does not read is an
//! error and the caller never sees it, so the file it was going to replace is not replaced by a damaged one. The document that reading gives is
//! returned too: it is what the file holds, and the baseline for the next save.
//!
//! **What a save does beyond the model** (all of it in the report as assumed about the reference app unless a spec settles it): `Application` of
//! `docProps/app.xml` is `DiaCraft`; the thumbnail is removed when there are edits; `modified` is set when there are
//! edits and a time is given; the page names in `app.xml` follow the pages; `RecalcDocument` is added on request. A
//! property part that is not usable XML is kept as it was, and the save says so (the reader opens such a file, so the save must not refuse it). A
//! property part is found by the package relationships and by its content type, so that an extended properties part under another properties
//! relationship is the one that is named (`Plan::property_part`).
//!
//! **The six types**. A Save As to another type ([`WriteOptions::variant`]) rewrites the document
//! part's `Override` and keeps every other part. A VBA project (the project, its signature parts, their relationships and types) is bytes in every
//! macro type; a type that cannot hold one is refused unless the caller chose to leave it out ([`WriteOptions::drop_macros`]), and then the
//! warning names what was left out. A stencil written as a drawing or a template gets an empty page part for each page row that had none; a drawing
//! or template written as a stencil keeps its pages and is told so. A copy made from a template is a new document ([`WriteOptions::new_copy`]):
//! its `modified` is the save's, and its `created` is the drawing's own, or the save's when it has none.
//!
//! **What it refuses**, as an error that writes nothing: a change to something the model keeps and this does not write yet
//! ([`WriteError::Unsupported`]), an original that is not the file the model was read from ([`WriteError::Mismatch`]), saving a package with a
//! VBA project to a type that cannot hold one unless the caller chose to drop it, a character XML cannot hold, and a package the
//! container cannot hold (4 GiB, 65,535 parts).

mod build;
mod comments;
mod data_sets;
mod date_formulas;
mod diacraft;
mod held;
mod model;
mod object_parts;
mod objects;
mod page_rows;
mod par;
mod parts;
mod patch;
mod props;
mod root;
mod settings;
mod shape_data_sets;
mod skeleton;
mod solution_rows;
pub use skeleton::new_windows_part;
mod themes;
mod types;
mod validation;

use std::collections::{BTreeSet, HashMap};
use std::fmt;

use diacraft_doc::{Connects, Document, Ext, Format, Master, Page, Shape, ShapeList};
use diacraft_opc::dates::is_w3cdtf;
use diacraft_opc::{Package, PackageWriter};

use self::build::{master_attrs, page_attrs, rest_of};
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use self::model::{picture_by_bytes, typed_place};
#[cfg(kani)]
pub(crate) use self::objects::{is_compound, sextet, too_large as object_too_large};
use self::par::{Rewrite, patch_together};
pub(crate) use self::parts::relative_target;
use self::parts::{CT_RELS, NS_TYPES, OD, PK, RelRow, RelsTree, Tree, VIS, folder_of, rel_type, rels_name};
use self::types::TypesTree;
use crate::holds::is_macro_type;
use crate::limits::Limits;
use crate::ns::Scope;
use crate::props::{CT_APP, CT_CORE, CT_CUSTOM};
use crate::read::Known;
use crate::report::{Kind, Variant};
use crate::unheld::part_label;
use crate::{ReadReport, VsdxError};

const CT_PAGE: &str = "application/vnd.ms-visio.page+xml"; // brand-ok: a content type the format defines
const CT_PAGES: &str = "application/vnd.ms-visio.pages+xml"; // brand-ok: a content type the format defines
const CT_MASTER: &str = "application/vnd.ms-visio.master+xml"; // brand-ok: a content type the format defines
const CT_MASTERS: &str = "application/vnd.ms-visio.masters+xml"; // brand-ok: a content type the format defines
const CT_OCTET: &str = "application/octet-stream";
const VBA_PROJECT: &str = "http://schemas.microsoft.com/office/2006/relationships/vbaProject"; // brand-ok: a URI the format defines
/// The most part names a warning about dropped macros lists; the count says the rest.
const MACRO_NAMES_SHOWN: usize = 6;
const REMOVABLE_TARGETS: [&str; 4] = ["/image", "/oleObject", "/package", "/activeXControlBinary"];
    /// The variant to write: `None` keeps the original's, and a new drawing is a `.vsdx`.
    /// **The content of the drawing is as it was when it was read** (the content stamp of the native format, design section 4.4): a save from the model alone has no file to
    /// **A Save As**: the file is given the save's time as `modified` even when nothing was edited (the owner's ruling of 2026-12-08), and every other part is as an
    /// The parts of the macro project that were left out at the caller's choice ([`WriteOptions::drop_macros`]): names, with the slash. Empty
    /// The container refused: a name, a type, a size.
    /// An edit to something the model keeps and the writer does not write yet. Nothing was written.
type R<T> = Result<T, WriteError>;
pub(super) fn read_back_failed(e: VsdxError) -> WriteError {
/// Writes `doc` as a package, with default options. See the [module documentation](self).
/// [`write`] with options, and the report of what was done. One thread: see [`write_with_threads`].
    let plain = crate::plain_languages::plain_languages(doc, None);
    let strung = crate::string_units::string_units(doc);
        let kept = crate::page_names::keep_page_names(to_write, None);
        if let Some(words) = kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::page_names::KeptNames::words) {
fn run(doc: &Document, bytes: &[u8], baseline: Option<&Document>, options: &WriteOptions, new_file: bool, threads: usize) -> R<Written> {
    let kept = crate::page_names::keep_page_names(doc, Some(base));
    let plain = crate::plain_languages::plain_languages(doc, Some(base));
    let doc = plain.as_ref().map_or(doc, |p| p);
    // **The text of a `User` or `Field` row that DiaCraft made says `STR`** (`string_units.rs`): a cell the file holds with no unit stays so, whoever wrote the file (owner,
    // 2026-12-07), so another program's cells are the same after every save. A drawing never saved was given the unit by `write_new`.
    let strung = (!new_file).then(|| crate::string_units::string_units_in_file(doc, base)).flatten();
    if let Some(words) = kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::page_names::KeptNames::words) {
// ------------------------------------------------------------------------------------------------------------------------ the plan

enum Body {
struct MacroProject {
    rows: Vec<(String, String)>,
    parts: Vec<String>,
    /// The folded names of `parts`, so that a part is added once in constant time.
    seen: std::collections::HashSet<String>,
}

impl MacroProject {
    fn is_empty(&self) -> bool {
    fn add(&mut self, part: String) {
/// A walk up the numbers of the names `{dir}{stem}{n}{ext}`, kept between the calls of [`Plan::next_name`] so that a part made after another does
/// not start from the first number again.
struct NameWalk {
    dir: String,
    stem: &'static str,
    ext: &'static str,
    n: u32,
}

impl NameWalk {
    fn new(dir: &str, stem: &'static str, ext: &'static str) -> NameWalk {
        NameWalk { dir: dir.to_owned(), stem, ext, n: 0 }
    }
}

struct Plan<'a> {
    pkg: Package,
    base: &'a Document,
    doc: &'a Document,
    opts: &'a WriteOptions,
    order: Vec<String>,
    present: HashMap<String, usize>,
    /// Names given to parts that are not written yet, so that a second new part does not take the same name.
    reserved: std::collections::HashSet<String>,
    rels: HashMap<String, RelsTree>,
    types: TypesTree,
    root_rels: Vec<RelRow>,
    document_part: String,
    document_rels: Vec<RelRow>,
    /// The solutions index this save made, when the file had none: a second solution of the save goes into it.
    solutions_made: Option<String>,
    pages_index: Option<String>,
    masters_index: Option<String>,
    base_page_parts: Vec<Option<String>>,
    page_part: HashMap<u32, String>,
    removed_pages: Vec<u32>,
    removed_masters: Vec<u32>,
    warnings: Vec<String>,
    rewritten: Vec<String>,
    added: Vec<String>,
    removed: Vec<String>,
    edited: bool,
    macros_dropped: Vec<String>,
    /// What the file carries of the other format's data.
    carried_report: Carried,
    /// The parts of the other format this save wrote as embeddings (`Written::natively`).
    natively_parts: Vec<std::sync::Arc<str>>,
    /// The parts of a data list that was not read, left out of the file (`data_sets/unread.rs`).
    unread_left: Vec<String>,
    /// This save wrote the model's DiaCraft data into the file (or took it out): the baseline it returns is then the model's.
    diacraft_written: bool,
    /// The parts of DiaCraft's own that this save wrote from bytes of the model, by name: the check of the file made shares them with the model.
    carried_blobs: Vec<(String, std::sync::Arc<[u8]>)>,
    keep: std::collections::HashSet<String>,
    /// What the rows of the page parts this save makes are found from (`page_rows.rs`).
    new_rows: page_rows::SpliceRows,
}

fn rows_of(rels: &diacraft_opc::Rels) -> Vec<RelRow> {
    fn alive(&self, name: &str) -> bool {
    fn bytes_of(&self, name: &str) -> Option<&[u8]> {
    fn spelt(&self, key: &str, name: &str) -> String {
    fn set_part(&mut self, name: &str, bytes: Vec<u8>, content_type: Option<&str>) {
                self.added.push(name.clone());
            } else if !self.added.iter().any(|n| fold(n) == key) {
    fn set_shared_part(&mut self, name: &str, bytes: std::sync::Arc<[u8]>, content_type: Option<&str>) {
    fn remove_part(&mut self, name: &str) {
        self.added.retain(|n| fold(n) != key);
    fn remove_parts(&mut self, names: &[String]) {
        self.added.retain(|n| !gone.contains(&fold(n)));
    fn rels_mut(&mut self, source: &str) -> R<&mut RelsTree> {
    fn next_name(&self, walk: &mut NameWalk) -> Option<String> {
    fn fresh_names(&self, dir: &str, stem: &'static str, ext: &'static str, count: usize) -> Vec<String> {
    fn stencil_notes(&mut self) {
        let with_shapes = self.doc.pages.iter().filter(|p| !p.shapes.is_empty()).count();
        if with_shapes > 0 {
            let (page, stays) = if with_shapes == 1 { ("page", "stays") } else { ("pages", "stay") };
            self.warnings.push(format!(
                "saved as a stencil: the {with_shapes} {page} with shapes {stays} in the file, but a stencil offers its masters to other drawings, not its pages"
            ));
        }
        if self.doc.masters.is_empty() {
            self.warnings.push("the stencil has no masters, so it offers no shapes to other drawings".to_owned());
        }
        let bytes = self.bytes_of(&index).ok_or(WriteError::Mismatch("the pages part is not in the file"))?;
        let held_bytes = bytes.len() as u64;
        let mut tree = Tree::parse(&index, bytes)?;
        let _room = build::PartRoom::enter(build::tally(&tree.root.children).0, held_bytes);
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Pages") {
            return Err(WriteError::Mismatch("the pages part has another root"));
        }
    fn document_part(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let styles = base.styles != doc.styles;
        let colors = base.colors != doc.colors;
        let fonts = base.fonts != doc.fonts;
        let sheet = base.sheet != doc.sheet;
        let words = !unknown && base.snap_words() != doc.snap_words();
        if !(styles || colors || fonts || sheet || words || unknown) {
            return Ok(());
        }
        let name = self.document_part.clone();
        let bytes = self.bytes_of(&name).ok_or(WriteError::Mismatch("the document part is not in the file"))?;
        let held_bytes = bytes.len() as u64;
        let mut tree = Tree::parse(&name, bytes)?;
        let _room = build::PartRoom::enter(build::tally(&tree.root.children).0, held_bytes);
        // When only the words changed, the file's bytes are kept but for the text of the words (`settings::patch_bytes`).
        let original = (words && !(styles || colors || fonts || sheet)).then(|| bytes.to_vec());
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "VisioDocument") {
            return Err(WriteError::Mismatch("the document part has another root"));
        }
        let find = |root: &El, local: &str| root.children.iter().position(|n| matches!(n, Node::El(e) if sc.enter(e).is(e, local)));
        // The table that comes after: where a new one goes.
        let insert_before = |root: &El, locals: &[&str]| {
            root.children.iter().position(|n| matches!(n, Node::El(e) if locals.iter().any(|l| sc.enter(e).is(e, l)))).unwrap_or(root.children.len())
        };
        let replace = |root: &mut El, local: &str, later: &[&str], mut made: El| {
            build::with_prefix(&mut made, &prefix);
            match find(root, local) {
                    let at = insert_before(root, later);
                    root.children.insert(at, Node::El(made));
                }
            }
        };
        if words && let settings::Patched::Left(why) = settings::patch_words(&mut tree.root, &sc, &prefix, &doc.snap_words())? {
            self.warnings.push(why.to_owned());
            self.words_left = true;
            // Nothing else changed: the part is as it was.
            if !(styles || colors || fonts || sheet) {
                return Ok(());
            }
        }
        if unknown {
            replace_unknown(&mut tree.root, &sc, doc)?;
        }

        if colors {
            replace(&mut tree.root, "Colors", &["FaceNames", "StyleSheets", "DocumentSheet"], build::colors_el_ext(&doc.colors, &doc.ext)?);
        }
        if fonts {
            replace(&mut tree.root, "FaceNames", &["StyleSheets", "DocumentSheet"], build::fonts_el_ext(&doc.fonts, &doc.ext)?);
        }
        if styles {
            match find(&tree.root, "StyleSheets") {
                    build::with_prefix(&mut el, &prefix);
                    let at = insert_before(&tree.root, &["DocumentSheet"]);
                    tree.root.children.insert(at, Node::El(el));
                }
            }
        }
        if sheet {
            patch::patch_sheet_only(&mut tree.root, &sc, "DocumentSheet", &[], &base.sheet, &doc.sheet)?;
    fn masters(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let b: Vec<&Master> = base.masters.iter().map(|m| &**m).collect();
        let n: Vec<&Master> = doc.masters.iter().map(|m| &**m).collect();
        let (matched, used) = patch::match_items(&b, &n, &|m: &Master| Some(m.id));
        // The content of each master part that is there.
        let mut index_changed = b.len() != n.len();
        let mut jobs: Vec<Rewrite<'a>> = Vec::new();
        let mut refused: Option<WriteError> = None;
        for (j, m) in n.iter().enumerate() {
            let Some(i) = matched.get(j).copied().flatten() else {
                index_changed = true;
                continue;
            };
            let Some(old) = b.get(i) else { continue };
            index_changed |= !master_row_same(old, m);
            if old.shapes == m.shapes && old.connects == m.connects {
                continue;
                Some(part) => jobs.push(Rewrite {
                    part,
                    root: "MasterContents",
                    shapes: (&old.shapes, &m.shapes),
                    connects: (&old.connects, &m.connects),
                    rels_made: false,
                }),
                None if old.rel_id.is_none() => index_changed = true,
                None => {
                    refused = Some(WriteError::Unsupported("an edit to a master whose part is not in the file"));
                    break;
                }
            }
        }
        self.rewrite_all(jobs)?;
        if let Some(refusal) = refused {
            return Err(refusal);
        }
        for (i, was_used) in used.iter().enumerate() {
            if !was_used {
                index_changed = true;
                if let Some(old) = b.get(i) {
                    self.removed_masters.push(old.id);
                }
            }
        }
        if !index_changed {
            return Ok(());
        }
        self.edited = true;
            None if n.is_empty() => return Ok(()),
        let new_parts: Vec<&Master> = n
            .iter()
            .enumerate()
            .filter(|(j, _)| matched.get(*j).copied().flatten().and_then(|i| b.get(i)).is_none_or(|old| old.rel_id.is_none()))
        let gone: Vec<(Option<String>, Option<String>)> = used
            .iter()
            .enumerate()
            .filter(|(_, was_used)| !**was_used)
            .filter_map(|(i, _)| b.get(i).map(|old| (old.rel_id.as_deref().map(str::to_owned), self.base_master_parts.get(i).cloned().flatten())))
            .collect();
        self.remove_items(&index, &gone)?;
        let bytes = self.bytes_of(&index).ok_or(WriteError::Mismatch("the masters part is not in the file"))?;
        let held_bytes = bytes.len() as u64;
        let mut tree = Tree::parse(&index, bytes)?;
        let _room = build::PartRoom::enter(build::tally(&tree.root.children).0, held_bytes);
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Masters") {
            return Err(WriteError::Mismatch("the masters part has another root"));
        }
        let mut names = NameWalk::new(folder_of(&index), "master", ".xml");
        let mut ids = self.rels_mut(&index)?.id_walk();
                let rels = self.rels.get_mut(&fold(&index))?;
                rels.add(&id, &rel_type(VIS, "master"), &relative_target(&index, &part));
            patch::patch_masters(&mut tree.root, &sc, &b, &n, &mut alloc)?;
    fn create_index(&mut self, folder: &str, stem: &'static str, root: &str, content_type: &str) -> R<String> {
    fn remove_items(&mut self, index: &str, items: &[(Option<String>, Option<String>)]) -> R<()> {
    fn targets_elsewhere(&mut self, except: &str) -> R<std::collections::HashSet<String>> {
    fn all_targets(&mut self) -> R<std::collections::HashSet<String>> {
    fn pages(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let b: Vec<&Page> = base.pages.iter().map(|p| &**p).collect();
        let n: Vec<&Page> = doc.pages.iter().map(|p| &**p).collect();
        let (matched, used) = patch::match_items(&b, &n, &|p: &Page| Some(p.id));
        let mut index_changed = b.len() != n.len() || pages_moved(&matched);
        // Pages whose part is rewritten, with the masters their shapes used before and use now.
        let mut touched: Vec<(String, Vec<u32>, Vec<u32>, Background)> = Vec::new();
        // The parts to patch are found first and patched together (on threads when there are some): a refusal found on the way is held until the patches before it are made, since the first error of
        // the pages in their order is the one that is given.
        // **A picture new to a page part the file has gets a row of the part and a part** (`page_rows`): the shapes each patched page part is given, with those rows named.
        let mut dressed: Vec<Option<ShapeList>> = Vec::with_capacity(n.len());
        for (j, p) in n.iter().enumerate() {
            let found = matched.get(j).copied().flatten().and_then(|i| Some((b.get(i)?, self.base_page_parts.get(i).cloned().flatten()?)));
        let mut jobs: Vec<Rewrite<'_>> = Vec::new();
        let mut refused: Option<WriteError> = None;
        for (j, p) in n.iter().enumerate() {
            let Some(i) = matched.get(j).copied().flatten() else {
                index_changed = true;
                continue;
            };
            let Some(old) = b.get(i) else { continue };
            index_changed |= !page_row_same(old, p);
                self.page_part.insert(p.id, part.clone());
            }
            let content = old.shapes != p.shapes || old.connects != p.connects;
            let background = old.back_page != p.back_page;
            if !content && !background {
                continue;
            match part {
                Some(part) => {
                    if self.shared_part(&part) {
                        refused = Some(WriteError::Unsupported("an edit to a page whose part another page shares"));
                        break;
                    }
                    if content {
                        let given = dressed.get(j).and_then(Option::as_ref);
                        jobs.push(Rewrite {
                            part: part.clone(),
                            root: "PageContents",
                            shapes: (&old.shapes, given.unwrap_or(&p.shapes)),
                            connects: (&old.connects, &p.connects),
                            rels_made: given.is_some(),
                        });
                    }
                    let back = background.then_some((old.back_page, p.back_page));
                    let now = masters_used(&p.shapes);
                        let named = crate::use_calls::named_by_page(doc, p);
                }
                None if old.rel_id.is_none() => index_changed = true,
                None => {
                    refused = Some(WriteError::Unsupported("an edit to a page whose part is not in the file"));
                    break;
                }
            }
        }
        self.rewrite_all(jobs)?;
        if let Some(refusal) = refused {
            return Err(refusal);
        }
        for (i, was_used) in used.iter().enumerate() {
            if !was_used {
                index_changed = true;
                if let Some(old) = b.get(i) {
                    self.removed_pages.push(old.id);
                }
            }
        }
        if index_changed {
            self.edited = true;
            self.pages_index_edit(&b, &n, &used)?;

        let bytes = self.bytes_of(&index).ok_or(WriteError::Mismatch("the pages part is not in the file"))?;
        let held_bytes = bytes.len() as u64;
        let mut tree = Tree::parse(&index, bytes)?;
        let _room = build::PartRoom::enter(build::tally(&tree.root.children).0, held_bytes);
        let sc = Scope::empty().enter(&tree.root);
        if !sc.is(&tree.root, "Pages") {
            return Err(WriteError::Mismatch("the pages part has another root"));
        }
                // **A part that holds no drawing window** (it held no settings) is given the model's, the window of a new drawing's part that `window.settings.set` put in
                // So that the file holds the window the model holds; but not one that names a page or a master taken out: its flags go into a window of their own.
    /// is the error, as it is when each is made as it is met. The trees of the parts in flight are held to [`REWRITE_WINDOW`], each charged [`Rewrite::charge`] before it is made.
    fn properties(&mut self) -> R<()> {
        let custom = if self.new_file { None } else { props::custom_to_write(&base.props, doc)? };
        let time = self.opts.now.and_then(props::format_time);
        // **The part holds the VSDX custom properties, and only they are compared** (the vector): the user-defined fields of an `.odg` ride in DiaCraft's part, which compares
            props::model_custom(&list, false, self.opts.recalc_document)?
        crate::props::property_part(&names, rel, content_type, |part| self.pkg.content_type(part)).map(str::to_owned)
    fn finish(mut self, limits: &Limits) -> R<Written> {
        let names: Vec<String> = self.order.iter().filter(|n| self.alive(n)).cloned().collect();
            let ours: std::collections::HashSet<String> = self.added.iter().map(|n| fold(n)).collect();
            let told: Vec<&String> = untyped.iter().filter(|n| !ours.contains(&fold(n))).collect();
        let mut writer = PackageWriter::new(&types_bytes).map_err(WriteError::Package)?;
        let out = writer.finish().map_err(WriteError::Package)?;

            crate::read::read_back(&out, limits, &known).map_err(read_back_failed)?;
// ------------------------------------------------------------------------------------------------------------------------ helpers
fn masters_used(list: &ShapeList) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let mut stack: Vec<&ShapeList> = vec![list];
    while let Some(shapes) = stack.pop() {
        for shape in shapes.iter() {
            let shape: &Shape = shape;
            if let Some(id) = shape.master {
                out.insert(id);
            }
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    out
fn pages_moved(matched: &[Option<usize>]) -> bool {
#[allow(dead_code)]
const _: &str = NS_TYPES;

#[cfg(test)]
mod page_order_words {
    use super::pages_moved;
}

#[cfg(test)]
mod read_back_words {
        let inflate =
            read_back_failed(VsdxError::Package(diacraft_opc::OpcError::OutOfMemory { what: "/visio/embeddings/oleObject3.bin".to_owned() }));
}

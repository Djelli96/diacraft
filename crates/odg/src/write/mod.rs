//! Saving a drawing as an `.odg`: **a save that changes only what an edit touched**, spliced into the original package (the design's "The writer that changes only what an edit touched").
//!
//! [`write_with`] takes the model as it is and the package it was read from ([`OriginalPackage`]: the file's bytes and the [`ShapeIndex`] that maps
//! each shape to its element) and gives the bytes of the package saved. **Nothing is written again from a model.**
//!
//! **With no original** (`write_with(doc, None, ..)`) the drawing is written from the model alone, by [`model`]: a package is made for it (`crate::base`) with the
//! model's `meta.xml`, `settings.xml`, manifest, package entries and containers' markup in it, and the splice below is run on that package with every page and shape of the model
//! new. Everything below that says what a save writes or refuses for a new shape is what the model writer writes and refuses, until its own tasks close those.
//!
//! 1. **The baseline.** The model the original bytes give is read again (`read`) while the caller's model is still alive, so the save is first
//!    charged what the two together hold: the read that made the caller's model left its cost on the index ([`crate::ReadCost`]), a save whose
//!    estimate (the model twice, and what a read holds beside one) is past [`Limits::max_write_memory`] is refused as [`WriteError::Limit`]
//!    before the read, and the read is held to the room that leaves (a file near the reader's caps read in 2.0 GB and aborted the
//!    process at the second read, 2.93 GB, before this). **The estimate goes by sizes the archive states as well as the reader's per-item
//!    figures** (a file of 250 shapes with 1 MB of text in an attribute each was 189 MB, passed an estimate of items, and aborted the
//!    process in the edit, which holds the part and the package several times over): the file, its biggest part, the shapes the index holds, and
//!    the edit's own buffers are added to the read's (`Beside`). **An index no read made** (no cost, other pages than the model's, fewer shapes
//!    than it) is refused before a byte is read. And **every large buffer of a save is made by `try_reserve`**: the part inflated, the splice's
//!    output, the part deflated, the package put together, the lists of a scan and of a plan; memory that is not had is an error
//!    (`write_limit` or `out_of_memory`) and never an abort. The model as it is is compared with the one read ([`compare`]): page
//!    by page, shape by shape, matched by the element each came from, so that a second save, whose model keeps the `ID`s of the first, still
//!    finds each shape's element. What differs is a change of a family the table owns ([`own`]) or one the writer does not yet write, which
//!    refuses the save as [`WriteError::Unsupported`], with nothing written: a change is never dropped.
//! 2. **An unedited save** (the model is the baseline) copies every entry as it is: every part is byte for byte the file's, and so is the file when
//!    the archive is one a copy keeps whole. `meta.xml`, the thumbnail and every other part are the file's, except that a Save As writes `dc:date`
//!    ([`WriteOptions::save_as`]) and that **the first save of a new
//!    drawing** ([`WriteOptions::first_save`]) gives a package that has no thumbnail the one it is passed, with its manifest row ([`first`]).
//! 3. **An edited save** scans only the parts a change reaches (`content.xml`, and `styles.xml` for a master page's shapes), finds each changed
//!    element ([`scan`]), makes the edits in the bytes ([`frame`], [`plan`], [`splice`]: one sweep, each byte copied once, counted) and writes
//!    those parts under their own headers; it writes DiaCraft's `meta:generator` and the thumbnail the caller passes ([`meta`]), takes out the
//!    object entries and manifest rows that go with a deleted frame ([`objects`], [`manifest`]), adds the rows a manifest lacked, and copies every
//!    other entry as it is ([`archive`]). `office:version` is never written, so a file's own is kept.
//! 4. **The new index.** The file's elements are numbered anew by the reader's rule; the index of the save maps the model's `ID`s to them, and the
//!    engine keeps it with the file.
//! 5. **The check.** The bytes are checked before they are returned, by a scan of the tags of `content.xml` and `styles.xml` and not by a third
//!    read, which would be a third model beside the caller's: the package must open, the parts must scan, each page must hold the shape elements
//!    the new index says and the index's ordinals must be those elements, each once; **and the start tags the save wrote attributes on are read
//!    back**: each names no attribute twice, by namespace and local name, and each attribute written is there and is read by the
//!    reader's own parser for it (`read::readback`). A package that does not check is an error and the caller never sees it.
//! 6. **No part made names an attribute twice** (found by the hostile-file sweeps). The scan of tags sees no attribute and the read-back of the tags written on skips the
//!    `xmlns` declarations, so a start tag that declared a prefix twice went out as a file the reader refuses, and the save said it had saved it. Each XML part the save changes or adds
//!    ([`archive`]), and a flat document made ([`flat`]), is looked through for a start tag that names an attribute, a declaration included, twice ([`unique`]): a refusal in words that
//!    name the part and no file made. The writers declare a prefix of their own on a tag once ([`splice::Splicer::declare`]), so the check is the backstop and not the way they are right.
//!
//! **The kind of package** ([`media`]): a template (`.otg`) is saved as a template, with every rule above, and a drawing as a drawing.
//! [`WriteOptions::variant`] asks for a kind, which is always stated: the other kind changes the media type in the two places a package states it,
//! `mimetype` and the manifest's root row, and in nothing else, and the package's own kind writes `mimetype` as R2 asks when it is not (an
//! unedited model included: the save is then the file with those statements written, and [`Written::edited`] is false); a package that cannot state
//! the other kind is refused before the file is read ([`WriteError::MediaType`]).
//!
//! **What it writes** besides a move, a resize, a turn, a delete and a reorder: a restyle ([`styles`], [`stylemap`]: a shared automatic style is
//! cloned, one shape names is edited, a common style or none gets a new one, orphans go; a line end is a marker of DiaCraft's own in `office:styles`
//! ([`markers`])), a retext ([`text`], [`runs`]: the paragraphs that differ, by their characters and the cells of their rows, written as runs of automatic text
//! styles, a paragraph added or taken out, a new list item beside one with its row; the others keep their bytes), an edit of an
//! outline ([`geometry`], [`outline`]: `draw:points`, `svg:d`, a custom shape's `draw:enhanced-path` and `draw:modifiers`), a resized page ([`pages`]: the
//! layout, or a copy of the master page and the layout when other pages share them), and new shapes and connectors ([`shapes`]: tier 1 only), **put in the model's
//! order in the same save as a reorder, and with `draw:z-index` on a page that carries it** ([`plan`]); a new picture is a frame that names a new entry under
//! `Pictures/`, which the save adds to the package with a row of the manifest ([`picture`]: the type told by the bytes, the same bytes one entry, a name of the writer's own, the
//! caps of the package checked before a byte is copied).
//!
//! **The pages of the drawing** ([`structure`]): a page the model adds is written as a new `draw:page` with its new shapes, naming a master page that has its size (or a
//! copy of one, [`pages`]); a page it takes away is taken out with its shapes, the styles and package files only they named, and its document-file entry; a page it puts in
//! another place is moved whole with the edits made inside it; a page it renames has its `draw:name` written. The model's pages are matched with the file's by `ID` (the
//! index records each entry's), so the index of a save is in the model's order, each page at the place its element has.
//! **What it refuses**, as an error that writes nothing: a change the writer does not yet write (a style cell with no attribute of its own, a line end it has no
//! art for, a retext that holds what it cannot write whole (a link, a change mark or index mark, a format that cuts a field, a list row no list item beside it has), an outline of tier 2, a new shape that is not tier 1, a flip, a glue made between shapes of the file), an
//! original that is not the file the model came from, a cap passed, and an original that cannot be read again. **What it says**, as notes: a signature
//! that no longer matches, a shear dropped, a route kept as the file has it, and what a new shape held that a new element of this writer cannot hold
//! (attributes and elements of the file's own, `Data1` to `Data3`, foreign data: [`SaveNote::NewShapeUnwritten`]), and a field of a rewritten paragraph whose
//! characters changed ([`SaveNote::FieldWritten`]), but for a field the model holds as a field whose characters a refresh changed, whose element is
//! written again around the new characters.
//!
//! **Every loop is counted in the units it walks and charged before it runs** ([`WriteWork`]; [`crate::Limits`]'s `max_write_*`): bytes scanned and
//! copied, elements walked, edits made, attributes written, shapes and cells compared. A cap passed is [`WriteError::Limit`] and the caller's file
//! is untouched: the writer returns bytes, and writes no file.

mod alt;
mod archive;
mod attrs;
mod backgrounds;
mod budget;
mod comments;
mod compare;
mod convert;
mod count;
mod dash;
mod emit;
mod extrude;
mod first;
mod flat;
mod flip;
mod frame;
pub(crate) mod fx;
mod geometry;
mod glue;
pub(crate) mod groups;
pub use groups::group_frame_reads_back;
mod held;
pub(crate) mod kept;
mod layers;
pub(crate) mod lengths;
mod manifest;
mod marker_art;
mod markers;
mod media;
mod member_places;
mod meta;
mod mirrors;
mod model;
mod named;
pub(crate) mod newstyles;
mod objects;
mod outline;
pub(crate) mod own;
mod pages;
mod parts;
mod picture;
mod plan;
pub(crate) mod poly;
mod regroup;
pub(crate) mod route;
pub(crate) mod runs;
mod scan;
mod scene_turn;
pub(crate) mod shadow;
mod shapes;
mod splice;
mod structure;
pub(crate) use self::backgrounds::{Entries, Paper};
pub use self::geometry::matches_flipped_outline;

/// Whether `shape` holds the element of a callout, a dimension line or a 3-D scene among its held values: a copy writes such a shape as its own element again (the bullet
/// on objects written again), so a save is no longer refused for one that the file does not hold.
pub fn holds_object_element(shape: &diacraft_doc::Shape) -> bool {
    shapes::holds_object_element(shape)
    extrude::remakes(shape, shown, before)
        crate::extrusion::made_names().any(|(ns, l)| l == local && prefix == if ns == crate::read::names::Ns::Dr3d { "dr3d" } else { "draw" })
pub(crate) use self::model::style_group_of_cells;
pub use self::model::{model_refusal, without_carried_objects};
pub(crate) use self::scan::is_legacy;
/// The cells of a shape's own style that the writer writes natively: what the reader takes as a group's look from the figure the group draws itself.
pub(crate) use self::shapes::native_style_as;
pub use self::shapes::rows_are_listed_glue;
pub(crate) use self::structure::Structure;
pub use self::structure::file_order;
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use self::{
    comments::counts_after,
    kept::{Need, declared_by, need_of},
    layers::{NewLayer, deciding},
    model::{Left, bounded, chosen_flags, head_total, node_total},
    runs::model::field_text_ok,
    shapes::{glue_id, past_frame_point, type_agrees},
};
pub use tiles::{PatternTile, TileRepeat};
mod stylemap;
pub(crate) use self::stylemap::is_colour;
mod styles;
mod text;
mod tiles;
mod transform;
mod unique;
mod zero;

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use diacraft_container::{ContainerError, Work};
use diacraft_doc::Document;

use self::archive::Changes;
use self::compare::{Diff, PageDiff};
use self::count::Counted;
use self::frame::Editor;
use self::manifest::Manifest;
use self::media::Retype;
pub(crate) use self::meta::GENERATOR;
use self::objects::PartRefs;
use self::parts::{Made, Source};
use self::scan::{Ask, Fam, HrefAt, PartKind, scan_part, scan_part_asking};
use self::splice::Splicer;
use crate::index::{Fingerprint, ITEM_BYTES, OriginalPackage, PageShapes, PageSource, ReadCost, ShapeIndex};
use crate::read::names::Ns;
use crate::read::units::LenUnit;
use crate::{Form, LimitKind, OdgError, ReadWork, Variant, read};
pub(crate) const PAGE_CELL_NAMES: [&str; 7] = stylemap::PAGE_CELLS;

    /// ([`first`]), and a package that has one keeps it. Only the caller knows that a drawing has not been saved before, so it says so; it is false for a
    /// DiaCraft's document file carries is left out when this says so, by the model writer and by a save into a file (the engine says so for a file a model save made with it). Used.
    pub drop_macros: bool,
    /// Likewise for embedded objects: an `.odg` save keeps them. Used.
    /// **The content of the drawing is as it was when it was read** (the content stamp of the native format, design section 4.4): a save from the model alone has no file to
    /// master's; and whose text is the words the group shows (its own, or its master's). The writer writes them as one more member of the group, its face ([`groups::Face`]), so that other programs
    /// Outlines of new shapes were written as rectangles because a file that held them all as paths could not be read back: a reader keeps at most [`Limits::max_items`] items, and each point of a
    /// A new shape's line is drawn with a master as its pattern (`LinePattern` 254, '): the file holds a solid line in the line's colour for programs other than
    /// has held to a size), in the order the page holds them. `glued` are the connectors glued to the group itself (the first [`MOST_GLUED_NAMED`], in the order of their
    /// The drawing holds data of the VSDX format that an `.odg` has no place for, and the file carries it (the design's 5.1, 5.3 and 5.6): on the shapes' own styles, in DiaCraft's document
    /// The caller chose to leave out the macro project of the other format ([`WriteOptions::drop_macros`]): the number of its parts that were left out of the file.
    MacroProjectLeftOut { parts: usize },
}
pub const MOST_GLUED_NAMED: usize = 8;
                "{shapes} {} written as {} for programs other than DiaCraft, which keeps its own outlines: the file could not be read back with every outline as a path",
    /// ([`WriteOptions::variant`]) of a model that did not change is no edit, and the package it gives is the original's but for the two
    /// The package cannot state the media type that was asked for ([`WriteOptions::variant`]): its manifest has no root entry to put it in, or a
                let shown = |text: &str| crate::error::shown(text).escape_debug().to_string();
/// The words a refusal over one of the save's limits starts with, also when a check of the bytes made says it ([`WriteError::SelfCheck`]): [`budget`] looks for them.
    /// of the paragraphs of the two texts and of its plan are charged against it, before they are made ([`text::text_edit`]).
    /// reader against these and not against the model's rows ([`layers`]).
    /// The model writer asks the splice to leave `meta.xml`'s generator as the package it made holds it, because the content is as it was read (`WriteOptions::content_unchanged`,
    /// design 4.4): an edited save writes DiaCraft's generator otherwise. Set and cleared by the model writer; false for every save into a file.
    pub(crate) stamps: named::Wanted,
    /// The shapes whose polyline outlines are past what a read of the file takes ([`budget::over_budget`]), by page place and `ID`.
    /// The reads of a file a save made for the positions of its group members ([`member_places`]), started.
impl Default for WriteWork {
            stamps: named::Wanted::new(),
/// A connector's `svg:d` moved down the page by `by` hundredths of a millimetre, as a save that changes the page's height moves the path of a connector no edit touched
/// (`route::shifted`): `None` for a path the writer cannot place, which a save keeps as it is and says so. **Public for the `odg_write` fuzz target only**, which
    route::shifted(path, by)
}

/// Saves `doc`, read from `original`, with `options`. See the [module documentation](self).
    let _tiles = tiles::in_force(&options.pattern_tiles);
    let ordered = structure::file_order(doc);
    // It starts with what the first took of the caps (CodeRabbit s3-05 #10), so that the two passes share one save's.
/// [`write_within_a_read`], made again while the file it made numbers a shape that something names otherwise than the model does ([`named`]). The reader numbers the shapes of a page
    for pass in 1..=named::MOST_PASSES {
        let last = pass == named::MOST_PASSES;
        let found = named::misread(&made.bytes, doc, &made.index, (&options.limits, share), work, last)?;
        let more: named::Wanted = found.wrong.difference(&work.stamps).copied().collect();
/// What the read of the first file, for the formatting of its words, is held to: `share` bytes of memory for all it holds, the XML it parses among them (CodeRabbit s3-05 #13).
/// [`splice_into`] with the polyline outlines a read of the file cannot take written as rectangles ([`budget`]). A drawing whose outlines surely fit is written once; when that write is
    let shapes = budget::polylines(doc);
    if budget::surely_fits(doc, &shapes, &options.limits) {
            Err(e) if budget::past_what_a_save_may_take(&e) => {
    shapes: &[budget::Polyline],
    let all = budget::past(shapes, 0);
    let over = match budget::items_of_a_read(&rectangles.bytes, limits, &mut trial) {
        Some(items) => budget::past(shapes, budget::room(limits, items)),
    let held = budget::beside(options, rectangles.bytes.len(), trial.model_shapes);
    match splice_into(doc, original, &held, work) {
        Err(e) if budget::past_what_a_save_may_take(&e) => {
        return flat::write(doc, original, options, work);
    }
    // The package is opened first: its directory states the size of every part, which is what a save holds beside the models.
    let mut opened = crate::package::open(original.bytes, limits, &mut work.package).map_err(WriteError::Original)?;
    // What a save that asked for a kind writes of it, and a package that cannot state another kind is refused here, before a byte of the file is read again.
    let retype = media::wanted(&opened, options.variant)?;
    // The caller's model as it is now, against the model the read made: what it has grown by since is memory the save holds beside it (
    // review L2: 2 GB of text put into cells after the read was not charged by a gate that went by the read's cost alone).
    let beside = Beside::of(original.bytes, &opened, original.index, grown);
    let mut diff = compare::compare(doc, &baseline, original.index, &report.index, limits, work)?;
    // The master pages and layouts of the pages, and those of the background pages.
    diff.pages_plan = pages::plan(&mut Source::Package(&mut opened), &diff, doc, (original.index, &report.masters.0), limits, work)?;
    let own_flags: HashMap<usize, &[layers::NewLayer]> =
        declared = layers::native_with(&report.native, &diff.new_layers, &diff.layer_flags, own, &own_flags, work)?;
    diff.docfile = crate::ext::docfile::plan(doc, &baseline, native, (&elements, &diff.pages_plan.back.entries), old_file.as_deref(), limits, work)?;
    // The style sheets the file lacks: each is an empty common style of `styles.xml` (`newstyles.rs`), and the document file carries its sheet.
    diff.styles = newstyles::plan(doc, &baseline, &work.file_styles, &mut work.cells_compared, work.model_path).map_err(WriteError::Unsupported)?;
        let names = newstyles::names_by_id(doc, &baseline, &work.file_styles, &diff.styles.new);
        diff.styles.names = names;
    }
            (Some(thumbnail), retype) => first::copy_with_thumbnail(&mut opened, thumbnail, retype, limits, work)?,
            (None, Some(retype)) => media::retyped_copy(&mut opened, retype, limits, work)?,
            (None, None) => (archive::copy_all(&opened, limits, work)?, Vec::new()),
            Some(date) => dated(&bytes, date, report.office_version.as_deref(), limits, work)?.unwrap_or(bytes),
            None => bytes,
        };
        notes.extend(copies);
        return Ok(Written { bytes, index: original.index.clone(), notes, edited: false, work: work.clone() });
    cost.items = cost.items.saturating_add(grown / ITEM_BYTES);
/// longer names**: before, an entry of that name was taken for the one named, so the document file named the VBA project's bytes in an entry that held the object's, and the project went into the next
/// name, held twice. A save that **takes the document file out** takes out every carried entry, which nothing names. A save that **leaves the document file as the file has it** adds only an entry the
/// package lacks, as before: the file's document file names what its entries hold.
            let markers::Def::Fx(fx::Fx::Tile(tile)) = def else { continue };
            let name = tiles::picture_name(tile.hash);
            let Some(bytes) = tiles::picture(tile.hash) else {
            // A manifest that lists the picture already (a damaged package: a row for a file it lacks) gets no second row, as a first thumbnail does (CodeRabbit s3-05 #6).
struct Beside {
    /// The original's bytes, which the caller holds, and the same again for the package made, which is at most that and the edit.
    file: u64,
    part: u64,
    /// Shape elements the index holds, over all pages.
    shapes: u64,
    /// What the caller's model has grown by since the read that made it (cells, shapes and text), counted from the model itself.
    grown: u64,
}

impl Beside {
    fn of(bytes: &[u8], opened: &Opened<'_>, index: &ShapeIndex, grown: u64) -> Beside {
    fn flat(bytes: &[u8], index: &ShapeIndex, grown: u64) -> Beside {
    /// read of the review's input was dropped the resident size was the same to the kibibyte, and the edit's buffers, each one its own mapping,
    /// came on top: a peak of 2.71 GB resident and 2.98 GB mapped, where the larger of the two would have said 2.52).
    fn holds(&self, cost: &ReadCost) -> u64 {
    if doc.pages.len() > structure::most_pages(limits) {
        return Err(structure::too_many(limits));
struct EditedTag {
    kind: PartKind,
    page: usize,
    ordinal: u32,
    ns: Ns,
    local: &'static str,
    fn key(&self) -> (bool, usize, u32) {
    styles: Vec<styles::Written>,
    markers: std::collections::BTreeSet<markers::Def>,
    /// In `styles.xml`, the markers among them that this save put there (the others the file held): the check of the bytes made looks at the form of these.
    markers_written: std::collections::BTreeSet<markers::Def>,
    markers_removed: std::collections::BTreeSet<markers::Def>,
    marker_refs: std::collections::BTreeSet<markers::Def>,
    /// What the save writes of the package's kind, when a kind was asked for ([`media::wanted`]).
/// An edited save: see the module documentation.
fn edited(opened: &mut Opened<'_>, original: &OriginalPackage<'_>, saving: Saving<'_>, work: &mut WriteWork) -> Result<Written, WriteError> {
    let mut notes: Vec<SaveNote> = copies;
    let mut changes = Changes { retype, ..Changes::default() };
    // The pages of the file that changed, by part: a page the save adds has no element in the file, and is the splice of `content.xml`'s own (`structure::apply`).
    let by_part = |kind: PartKind| -> Vec<&PageDiff> {
        diff.pages
    let mut outs: Vec<(PartKind, PartOut)> = Vec::new();
    let mut taken: Vec<(Fam, String)> = Vec::new();
    // The pages whose size was edited, and the pages the model added: which master page and layout each goes into (the layout is in `styles.xml`, the page in `content.xml`).
    let pages_plan = &diff.pages_plan;
    let plans = &pages_plan.plans;
    let mut needs: std::collections::BTreeSet<markers::Def> = std::collections::BTreeSet::new();
    // The markers of DiaCraft's name that a style of `content.xml` named before the save and none names after it: `styles.xml` is asked to take them out.
    let mut orphans: std::collections::BTreeSet<markers::Def> = std::collections::BTreeSet::new();
    // The new pictures of the save, named once over both parts (`picture.rs`); a save that makes none never builds the book.
    let wants_pictures = diff.pages.iter().any(|p| p.new.iter().any(|n| shapes::is_new_picture(&n.shape)));
    let mut book = if wants_pictures { Some(picture::PictureBook::of(opened, limits, work)?) } else { None };
    // Every name either XML part already uses is reserved before any picture is named, whichever part the save changes (the review).
        // (A page the model adds is a page of the structure: `any` holds for it.)
        let structural = kind == PartKind::Content && diff.structure.any();
                || !needs.is_empty()
                || !orphans.is_empty()
                || !diff.styles.new.is_empty()
                || !diff.styles.gone.is_empty()
                || !diff.new_layers.is_empty()
                || !diff.layer_flags.is_empty());
        if kind == PartKind::Styles && !needs.is_empty() && opened.archive.position(name).is_none() {
        if kind == PartKind::Styles && !(diff.styles.new.is_empty() && diff.styles.gone.is_empty()) && opened.archive.position(name).is_none() {
        if kind == PartKind::Styles && !diff.new_layers.is_empty() && opened.archive.position(name).is_none() {
            structure: &diff.structure,
            added: &added,
            doc,
            taken: &taken,
            markers: &needs,
            orphans: &orphans,
            styles: &diff.styles,
            layers: &diff.new_layers,
            layer_flags: &diff.layer_flags,
        };
        let (part, out) =
            splice_part(&mut Source::Package(opened), name, kind, &pages, original.index, &ctx, book.as_mut(), limits, work, &mut notes)?;
        taken.extend(out.styles.iter().map(|s| (s.family, s.name.clone())));
        if kind == PartKind::Content {
            needs.clone_from(&out.markers);
            orphans = orphaned_markers(&part, &out.marker_refs, limits, work)?;
        }
        changes.replace.insert(name.to_owned(), part);
        outs.push((kind, out));
    }
    let doomed = doomed_entries(opened, diff, &outs, limits, work)?;
    changes.remove.clone_from(&doomed.entries);
    let mut rows_gone = doomed.rows.clone();
    // The entries of the new pictures and their rows come first among the new ones (the order: the pictures, then the thumbnail).
    let new_pictures = book.map(picture::PictureBook::finish).unwrap_or_default();
    let mut rows_new: Vec<(String, String)> = picture::put_in(&new_pictures, &mut changes);
    // The pictures of the tiles the styles name: each one the package lacks, with its row (`tiles.rs`).
    put_tile_pictures(opened, &outs, &mut changes, &mut rows_new, work)?;
    match &diff.docfile {
        Some(crate::ext::docfile::Change::Write(bytes)) => {
            if opened.archive.position(crate::ext::docfile::PATH).is_some() {
                changes.replace.insert(crate::ext::docfile::PATH.to_owned(), bytes.clone());
            } else {
                changes.add.push((crate::ext::docfile::PATH.to_owned(), bytes.clone(), Method::Deflated));
                rows_new.push((crate::ext::docfile::PATH.to_owned(), crate::ext::docfile::MEDIA_TYPE.to_owned()));
            }
        }
        Some(crate::ext::docfile::Change::Remove) => {
            changes.remove.insert(crate::ext::docfile::PATH.to_owned());
            rows_gone.insert(crate::ext::docfile::PATH.to_owned());
    let carried = std::mem::take(&mut work.carried);
    let docfile_written = matches!(&diff.docfile, Some(crate::ext::docfile::Change::Write(_)));
    carry_entries(opened, &carried, docfile_written, &mut changes, &mut rows_new, &mut rows_gone, work)?;
    // lost; with the folder's row every entry came through.
    if (docfile_written || !carried.is_empty()) && opened.manifest.entry(folder).is_none() && !rows_new.iter().any(|(name, _)| name == folder) {
        rows_new.push((folder.to_owned(), crate::ext::items::FOLDER_MEDIA_TYPE.to_owned()));
    }
    let docfile_removed = matches!(&diff.docfile, Some(crate::ext::docfile::Change::Remove));
    if docfile_removed && carried.is_empty() && opened.manifest.entry(folder).is_some() {
        let left = opened.archive.entries().iter().any(|e| e.name.starts_with(folder) && e.name != folder && !changes.remove.contains(&e.name));
        if !left {
            rows_gone.insert(folder.to_owned());
        }
    }
    if diff.metadata {
        if doc.parts.iter().any(|part| part.format == diacraft_doc::Format::Odf && part.name.trim_start_matches('/') == "meta.xml") {
        let metadata = model::meta::write(doc, false, limits, work)?;
        if opened.archive.position("meta.xml").is_some() {
            changes.replace.insert("meta.xml".to_owned(), metadata);
        } else {
            changes.add.push(("meta.xml".to_owned(), metadata, Method::Deflated));
            if opened.manifest.entry("meta.xml").is_none() {
                rows_new.push(("meta.xml".to_owned(), "text/xml".to_owned()));
            }
        }
    }
    package_changes(opened, options, version, &rows_gone, rows_new, &mut changes, &mut notes, work)?;
    if opened.signed {
        notes.push(SaveNote::SignatureStale);
    }
    let bytes = archive::assemble(opened, &changes, limits, work)?;
    picture::check_made(&bytes, &new_pictures, limits, work)?;
    if let Some(retype) = retype {
        media::check_made(&bytes, retype, limits, work)?;
    }
    let mut index = new_index(original.index, &outs, cost, (doc, diff), (fingerprint_of_made(&bytes, limits, work)?, &work.sides));
    drop(changes);
    let bytes = if let Some(stamped) = member_places::stamp(&bytes, false, doc, &index, &outs, limits, work)? {
        index = index.with_fingerprint(fingerprint_of_made(&stamped, limits, work)?);
        stamped
    } else {
        bytes
    };
    check_pages(&bytes, false, pages_plan, limits, work)?;

    let mut tags: Vec<EditedTag> = Vec::new();
    let held: usize = outs.iter().map(|(_, out)| out.edited.len()).sum();
    tags.try_reserve_exact(held).map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: held as u64 })?;
    for (_, out) in outs.iter_mut() {
    self_check(&bytes, false, &index, &tags, limits, work)?;
    check_made_styles(&bytes, false, &outs, limits, work)?;
    check_made_texts(&bytes, false, &outs, limits, work)?;
    check_read_back(&bytes, &outs, limits, work)?;
    check_tier2(&bytes, &outs, limits, work)?;
    check_glue(&bytes, &outs, limits, work)?;
    check_made_kids(&bytes, false, &outs, limits, work)?;
    check_made_markers(&bytes, false, &outs, limits, work)?;
    newstyles::check(&bytes, doc, &newstyles::Expect { plan: Some(&diff.styles), links: newstyles::links_written(diff) }, &index, limits, work)?;
    // First among the writer's notes: a caller shows the first of them, and there is one note for each rectangle.
    if work.outline_rectangles > 0 {
        notes.insert(0, SaveNote::OutlinesOverBudget { shapes: work.outline_rectangles });
    }
    Ok(Written { bytes, index, notes, edited: true, work: work.clone() })
}

        if let (Some(start), Some(part)) = (compare::end_named(c.from_cell.as_deref()), c.to_part) {
pub(crate) type PagedZero = (usize, u32, Vec<zero::Expect>);
    applied: Vec<(usize, PageShapes)>,
    /// Which elements are gone, by the page's place in the part's scan.
    gone: HashMap<u32, Vec<bool>>,
    /// The ordinal each element of a page has after the save, by the page's place in the part's scan.
    new_ords: HashMap<usize, Vec<u32>>,
    texts: Vec<PagedParas>,
    inserted: Vec<PagedStyles>,
    zero: Vec<PagedZero>,
    read_back: Vec<ReadBack>,
    kid_edits: Vec<PagedAttrs>,
    tier2: Vec<(usize, u32, Arc<crate::ext::payload::Tier2>)>,
    new_tags: Vec<EditedTag>,
    glued: Vec<GluedBack>,
    fn record(&mut self, editor: &mut Editor<'_, '_>, kind: PartKind, diff: &PageDiff, at: (usize, usize), original: bool, done: plan::Applied) {
        let (scan_at, now_at) = at;
        // What was written on the new shapes is read back as what was written on the others is: their paragraphs and their geometry elements.
        for (ordinal, paras) in done.new_texts {
        for (ordinal, attrs) in done.new_kids {
        for (ordinal, carried) in done.new_tier2 {
            self.tier2.push((diff.page_at, ordinal, carried));
        }
}

    plans: &'c pages::PagesPlan,
    /// What the model did to the pages of the drawing, and the pages it added, which the splice of `content.xml` writes.
    structure: &'c structure::Structure,
    markers: &'c std::collections::BTreeSet<markers::Def>,
    orphans: &'c std::collections::BTreeSet<markers::Def>,
    styles: &'c newstyles::Plan,
    /// The layers the save adds to the document's layer set of `styles.xml`.
    layers: &'c [layers::NewLayer],
    /// The layers of that set whose flags the model changed, with their new flags.
    layer_flags: &'c [layers::NewLayer],
}

            Some(scan::AutoStyles {
#[allow(clippy::too_many_arguments)]
fn splice_part(
    source: &mut Source<'_, '_>,
    name: &str,
    kind: PartKind,
    pages: &[&PageDiff],
    held: &ShapeIndex,
    part_ctx: &PartCtx<'_>,
    pictures: Option<&mut picture::PictureBook>,
) -> Result<(Vec<u8>, PartOut), WriteError> {
    let part = source.part(name, work)?.ok_or(WriteError::Mismatch("the part a change reaches is not in the package"))?;
    // The styles of the part are looked at when a shape is restyled, and when a shape is taken out: its styles may be left with no one to name them.
    // A retext of a custom shape writes into its style too (`draw:auto-grow-height`), so the styles are looked at for one.
        // A flipped picture's mirror is in its own style.
        let mirrored = |s: &compare::ShapeDiff| s.flip.as_ref().is_some_and(|f| f.changed() || f.now != (false, false));
    // **A connector of the file glued to a shape is numbered by the shape's style** (`diacraft:glue="own"` says the shape's glue ids start at its own points): the styles of the
    // part are looked at for it, and none is written.
    // **The names the file's shapes held for their automatic styles**: the model writer writes a style under the name its shape held while the shape's style is as it
    // was, so no style the save makes anew takes such a name.
    // **The names the file's paragraphs and runs held for their automatic styles**: the model writer writes a style under the name its paragraph held while the row it
    // rests on is as it was, so no new style of this save may take such a name.
        others.extend(text::model::held_names(part_ctx.doc, work)?);
    }
    // The names of the common styles of the other part (`styles.xml`, when this is `content.xml`), which no new automatic style takes: a reader that
    // looks a name up among the common styles as well would find two styles of it. The part's own common styles (a flat drawing's, a master page's in `styles.xml`) are
    // avoided by the scan of its own bytes (`styles::count_refs`: a name some attribute holds, whatever it names).
                // What a shape glued to anew holds says how its points are named (`flip::Editor::placed_glue`).
    // The styles of `styles.xml` are looked at for the markers they name when a marker may be taken out.
    // (Only the splice of `styles.xml` is given any: `content.xml` is spliced first, and what it orphans is known when it has been.)
    let looks_for_orphans = !part_ctx.orphans.is_empty();
    // A page that moves, is renamed or is added is looked at by its name, its master page and its place: the styles are asked for as for the names of a page.
    // The pages whose own layer set has flags to write: its layers are noted.
    // The pages whose annotation children a save takes out: those whose comments it rewrites.
    // A save that writes a page's comments asks for the prefixes the pages' holder binds to the namespaces an annotation is in.
    // A save that puts a new callout, dimension line or 3-D scene writes the markup it kept against the bindings of the element that holds the pages.
    let scan = scan_part_asking(bytes, kind, &ask, limits, work)?;
    let flat = source.is_flat();
    let child_at =
        |which: &[crate::flat::Child]| which.iter().filter_map(|c| children.get(c.rank()).and_then(Option::as_ref)).min_by_key(|c| c.start).cloned();
    let anchor = if flat {
        child_at(&[crate::flat::Child::MasterStyles, crate::flat::Child::Body])
    } else {
        body.as_ref().map(|b| scan::RootChild { start: b.start, scope: b.scope, qname: b.qname.clone(), declares: b.declares })
    };
    let auto = auto_styles_at(auto, anchor, puts_styles)?;
    let office = if flat {
        children.get(crate::flat::Child::Body.rank()).and_then(Option::as_ref).and_then(|c| c.qname.split_once(':')).map(|(p, _)| p.to_owned())
        child_at(&[crate::flat::Child::Styles, crate::flat::Child::AutomaticStyles, crate::flat::Child::MasterStyles, crate::flat::Child::Body])
            .map(|c| c.start)
    } else {
        None
    };
    let book = if wants_book { Some(styles::StyleBook::build(bytes, defs, auto, (&others, &common_names), limits, work)?) } else { None };
        scopes,
        work,
        limits,
        notes,
        height: 0.0,
        unit: LenUnit::Cm,
        book,
        kids,
        max_id,
        legacy: scan::is_legacy(version.as_deref()),
        markers: std::collections::BTreeSet::new(),
        texts: text::TextStyles::new(faces),
        fonts,
        fonts_at,
        flat,
        office,
        commons: common_names.iter().cloned().collect(),
        rich: None,
        part_names: None,
        picture_names: None,
        onto_targets: std::collections::HashSet::new(),
    };
    let mut out = PageOutputs::default();
    // Where each element of the part is after the save: by the place it has in the scan (the pages a save adds have places after those, in the order the diff has them).
    let ord_map = if content { structure::ordinals(part_ctx.structure, scan_pages.len())? } else { Vec::new() };
    for diff in pages {
        let (PageSource::Page(scan_at) | PageSource::MasterPage(scan_at)) = diff.source;
        let page = scan_pages.get(scan_at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
        let held_page = diff.held_at.and_then(|h| held.page(h)).ok_or(WriteError::Mismatch("the index does not hold the pages of the drawing"))?;
        let done = plan::apply_page(&mut editor, page, diff, held_page)?;
        let now_at = if kind == PartKind::Content { ord_map.get(scan_at).copied().unwrap_or(scan_at) } else { scan_at };
        out.record(&mut editor, kind, diff, (scan_at, now_at), true, done);
    if structural {
        structure::apply(&mut editor, &mut out, &scan_pages, drawing_scope, part_ctx, &ord_map)?;
    }
    // The master pages of the background pages, with the shapes each new one holds.
    if kind == PartKind::Styles {
        let wrote = editor.write_backgrounds(&part_ctx.plans.back, &scan_pages, &layouts, master_styles.as_ref())?;
                out.tier2.push((page_at, ordinal, carried));
            }
            out.applied.push((page_at, done.shapes));
        }
        for &at in &part_ctx.plans.back.gone {
            let page = scan_pages.get(at).ok_or(WriteError::Mismatch("a master page taken out is not in the part"))?;
            out.gone.insert(u32::try_from(at).unwrap_or(u32::MAX), all);
        }
    }
    let PageOutputs { applied, gone, new_ords, texts, inserted, zero: zeros, read_back, kid_edits, tier2, new_tags, glued } = out;
    let (mut masters_inserted, mut masters_removed) = (Vec::new(), Vec::new());
    match kind {
            for (at, name) in &part_ctx.plans.back.pages {
                let page = scan_pages.get(*at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
                editor.set_master(page, name)?;
            }
            for plan in &part_ctx.plans.plans {
                if let (Some(split), Some(at)) = (&plan.split, plan.scan_page) {
                    let page = scan_pages.get(at).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
                    editor.set_master(page, &split.master)?;
                }
            }
        }
        PartKind::Styles => (masters_inserted, masters_removed) = editor.write_pages(part_ctx.plans, &scan_pages, &layouts)?,
    }
    let mut wrote_markers = std::collections::BTreeSet::new();
    let mut written_markers = std::collections::BTreeSet::new();
    let mut removed_markers = std::collections::BTreeSet::new();
    if kind == PartKind::Styles {
        let mut wanted = part_ctx.markers.clone();
        let gone: std::collections::BTreeSet<markers::Def> =
            part_ctx.orphans.iter().filter(|k| !marker_refs.contains(k) && !wanted.contains(k)).copied().collect();
        (written_markers, removed_markers) = editor.put_markers(common.as_ref(), &held_markers, &wanted, &gone)?;
        wrote_markers = wanted;
        editor.remove_common_styles(&common_styles, &part_ctx.styles.gone)?;
        editor.put_common_styles(common.as_ref(), &part_ctx.styles.new)?;
        editor.flush_common_styles(common.as_ref());
        // The layers the model added, declared where another program reads them, and the new flags of those the set declares.
        editor.reflag_layers(&doc_layers, part_ctx.layer_flags)?;
        editor.put_layers(master_styles.as_ref(), layer_set.as_ref(), part_ctx.layers)?;
    }
    editor.remove_orphans()?;
    // The paragraph styles the shapes of the file named for their text that the text writer has not made.
    if editor.work.model_path && (content || !part_ctx.plans.back.masters.is_empty()) {
    let Editor { mut splicer, book, markers: named, texts: text_styles, .. } = editor;
    let mut edited = place_written(&written, &scan_pages, &new_ords, kind)?;
    // The pages of the part made are not in the places the part had them: each attribute is placed on the page it is on now.
    if content {
        for tag in edited.iter_mut() {
            tag.page = ord_map.get(tag.page).copied().unwrap_or(tag.page);
    let markers = if kind == PartKind::Styles { wrote_markers } else { named };
    Ok((
        part,
        PartOut {
            applied,
            hrefs,
            gone,
            edited,
            styles,
            masters_inserted,
            masters_removed,
            texts,
            inserted,
            zero: zeros,
            kid_edits,
            markers,
            markers_written: written_markers,
            markers_removed: removed_markers,
            marker_refs: if kind == PartKind::Content { marker_refs } else { std::collections::BTreeSet::new() },
    before: &std::collections::BTreeSet<markers::Def>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<std::collections::BTreeSet<markers::Def>, WriteError> {
    scan_pages: &[scan::ScanPage],
) -> Result<objects::Doomed, WriteError> {
    if diff.pages.iter().all(|p| p.deleted.is_empty()) && diff.structure.deleted.is_empty() {
        return Ok(objects::Doomed::default());
    Ok(objects::doomed(&refs, &names))
            match meta::with_date(&part, date, limits, work)? {
            changes.add.push(("meta.xml".to_owned(), meta::new_meta(version, Some(date)).into_bytes(), Method::Deflated));
            let held = std::mem::take(&mut made.manifest_bytes);
            let manifest = manifest::Manifest::scan(&held, limits, work)?;
    archive::assemble(&made, &changes, limits, work).map(Some)
#[allow(clippy::too_many_arguments)]
fn package_changes(
    row_removals: &HashSet<String>,
    new_rows: Vec<(String, String)>,
    changes: &mut Changes,
    notes: &mut Vec<SaveNote>,
    let mut rows: Vec<(String, String)> = new_rows;
        Some(retype) => media::state_mimetype(opened, retype.variant, changes),
    // Each of the three sets is of counted names, so that the comparisons a look makes are counted and a look that walks the set is seen (Ruling
    // Finding L9).
    let compared_before = count::compared();
    work.manifest_compares = work.manifest_compares.saturating_add(count::compared().saturating_sub(compared_before));
    // The root row's media type is written when the kind changes (or the row says nothing); a kind that is the package's own leaves the row as it is.
    let root_media = changes.retype.filter(|r| r.root).map(|r| r.variant.media_type());
    let edited_manifest = manifest.edit(row_removals, &rows, limits, work)?;
/// Checks the bytes just made against the new index (the module documentation, step 5), by a scan of the tags of the two parts and not by a
    let mut scanned: Vec<(PartKind, Option<scan::Scan>)> = Vec::new();
    scopes: &mut scan::Scopes,
            if !crate::read::readback::reads(ns, local, &text) {
fn check_pages(bytes: &[u8], flat: bool, pages: &pages::PagesPlan, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
        let wanted: Vec<(Ns, &'static str)> = plan.ops.iter().filter(|o| o.val != stylemap::Val::Remove).map(|o| (o.ns, o.local)).collect();
/// Reads back the attributes written on the geometry elements of custom shapes: each is on its element, once, and read by the reader.
fn check_made_kids(bytes: &[u8], flat: bool, outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
                .find_map(|k| if let scan::Kid::Geometry { open, scope, .. } = k { Some((*open, *scope)) } else { None });
fn check_made_markers(bytes: &[u8], flat: bool, outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    markers::check(&part, &out.markers, &out.markers_written, &out.markers_removed, limits, work)
fn check_made_texts(bytes: &[u8], flat: bool, outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
        text::check_paragraphs(&part, *kind, (&out.texts, &out.inserted, &out.zero), limits, work)?;
fn check_made_styles(bytes: &[u8], flat: bool, outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
/// Reads back, **through the reader**, the paragraphs of the shapes whose text had a paragraph put in, taken out or made a list's (the review:
/// a paragraph written where the reader does not look is lost without a word, and the scan of the part sees it as written): the file made is read again, and each
/// shape has the number of paragraphs the model has, and each paragraph the save wrote reads as the text the model has. The read is of the whole package, so that
/// a package past [`MOST_READ_BACK`] bytes is left to the checks of the scan of the part ([`text::check_paragraphs`], which sees a paragraph that is no list item's
    // Each page read again is indexed once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included (the security review: a
    // search of the page for each shape that carries tier 2 was a pass over the page for each of them, counted and not held to a cap).
    type PageIndex<'a> = (HashMap<u32, u32>, HashMap<u32, &'a diacraft_doc::Shape>);
    let mut pages: HashMap<usize, PageIndex<'_>> = HashMap::new();
    // The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as: made once for a page that has such a shape.
    type GlueKey<'a> = (u32, bool, u32, Option<u32>, Option<u32>, &'a str);
    let mut glue_sets: HashMap<usize, std::collections::HashSet<GlueKey<'_>>> = HashMap::new();
                let shapes = report.index.page(*page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
                let page = doc.pages.get(*page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
                let mut by_id: HashMap<u32, &diacraft_doc::Shape> = HashMap::new();
                let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
                while let Some(shape) = stack.pop() {
                pages.insert(*page_at, (ids, by_id));
                    let page = doc.pages.get(*page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
                            (
                                c.from_sheet,
                                c.from_cell.as_deref() == Some("BeginX"),
                                c.to_sheet,
                                c.to_part,
                                c.from_part,
                                c.to_cell.as_deref().unwrap_or_default(),
                            )
                        })
                        .collect();
                    glue_sets.insert(*page_at, set);
    made: &[styles::Written],
mod tests {
    use std::sync::Arc;

    use super::*;

    fn made_styles(n: usize) -> (String, Vec<styles::Written>) {
        let made =
            (1..=n).map(|k| styles::Written { name: format!("gr{k}"), family: Fam::Graphic, attrs: vec![(Ns::Draw, "fill")], prop: 0 }).collect();
        let check = |zero: Vec<zero::Expect>| {
        let exact = |index: usize, items: &[(usize, &str)]| zero::Expect::Exact {
            index,
            items: items.iter().map(|(at, s)| (*at, (*s).to_owned())).collect(),
        };
        let edges = |index: usize, start: &[&str], end: &[&str]| zero::Expect::Edges {
        // The paragraphs: the one written reads back, and is counted; another text is refused.
        assert!(check_made_texts(&bytes, false, &texts(vec![(0, "hello".to_owned())]), &limits, &mut work).is_ok());
            why(check_made_texts(&bytes, false, &texts(vec![(0, "bye".to_owned())]), &limits, &mut WriteWork::default()))
                .contains("as the text the model has")
        );
        assert!(
            why(check_made_texts(&bytes, false, &texts(vec![(3, "x".to_owned())]), &limits, &mut WriteWork::default())).contains("not in the part")
        );
        // The geometry element: the attributes written are on it; one that is not is refused.
        assert!(check_made_kids(&bytes, false, &kids(vec![(Ns::Svg, "viewBox"), (Ns::Draw, "enhanced-path")]), &limits, &mut work).is_ok());
        assert_eq!(work.checked_outlines, 1, "the geometry element was read back");
        assert!(
            why(check_made_kids(&bytes, false, &kids(vec![(Ns::Draw, "modifiers")]), &limits, &mut WriteWork::default())).contains("not on its tag")
        );
        // The page edits: the attribute written into the layout is on it; one that is not is refused, and what was taken out is not asked for.
        let plan = |ops: Vec<stylemap::Op>| pages::PagesPlan {
            plans: vec![pages::PagePlan { scan_page: Some(0), made_page: 0, master: "M0".to_owned(), layout: "L0".to_owned(), split: None, ops }],
            ..Default::default()
        };
        let op = |local: &'static str, val: stylemap::Val| stylemap::Op { prop: 3, ns: Ns::Fo, local, val };
        let width = plan(vec![op("page-width", stylemap::Val::Text("1cm".to_owned()))]);
        assert!(check_pages(&bytes_for_pages(&styles, &content), false, &width, &limits, &mut WriteWork::default()).is_ok());
        let height = plan(vec![op("page-height", stylemap::Val::Text("2cm".to_owned()))]);
        assert!(why(check_pages(&bytes_for_pages(&styles, &content), false, &height, &limits, &mut WriteWork::default())).contains("not on its tag"));
        let removed = plan(vec![op("page-height", stylemap::Val::Remove)]);
        assert!(check_pages(&bytes_for_pages(&styles, &content), false, &removed, &limits, &mut WriteWork::default()).is_ok());
        // A master page that should be gone and is not.
        let unnamed = pages::PagesPlan { unnamed_masters: vec![(0, "M0".to_owned())], ..width.clone() };
        assert!(
            why(check_pages(&bytes_for_pages(&styles, &content), false, &unnamed, &limits, &mut WriteWork::default()))
                .contains("no page names is still there")
        );
        // A page the save added (no test made these two refusals fire): it is in the part made, names the master page it was written with, and that master
        // page is in `styles.xml`.
        let added =
            |made: usize, master: &str| pages::PagesPlan { new_masters: HashMap::from([(0, (made, master.to_owned()))]), ..Default::default() };
        let mut work = WriteWork::default();
        assert!(check_pages(&bytes_for_pages(&styles, &content), false, &added(0, "M0"), &limits, &mut work).is_ok());
            why(check_pages(&bytes_for_pages(&styles, &content), false, &added(0, "M9"), &limits, &mut WriteWork::default()))
            why(check_pages(&bytes_for_pages(&styles, &content), false, &added(7, "M0"), &limits, &mut WriteWork::default()))
            why(check_pages(&bytes_for_pages(&styles, &ghost), false, &added(0, "Ghost"), &limits, &mut WriteWork::default()))
        // A cap one under the steps of that save (the scan's and the page's) refuses at the step the pages added are counted in.
        let mut tight = WriteWork { step_cap: work.steps_used() - 1, ..WriteWork::default() };
        let refused = check_pages(&bytes_for_pages(&styles, &content), false, &added(0, "M0"), &limits, &mut tight);
        // Security finding (MEDIUM): each plan walked every master page and every layout, uncharged. The steps are two for each plan, and the same
            let plans = pages::PagesPlan {
                plans: (0..50)
                    .map(|i| pages::PagePlan {
        let plans = pages::PagesPlan {
            plans: (0..50)
                .map(|i| pages::PagePlan {
        // Security finding (MEDIUM): 100,000 master pages and 50,000 copies; a count of the copies for each page is 5 * 10^9 steps, a search is
        let started = std::time::Instant::now();
        let total: usize = (0..100_000).map(|k| moved(k, &inserted)).sum();
        assert!(total > 0 && started.elapsed() < std::time::Duration::from_secs(2), "{:?}", started.elapsed());
        // Security finding (MEDIUM): a walk of every definition for each style made was quadratic in them and charged no step. Chained sizes of
        made.push(styles::Written { name: "gr9".to_owned(), family: Fam::Graphic, attrs: Vec::new(), prop: 0 });
        let check = |part: &str, faces: &[(String, String)], work: &mut WriteWork| {
            check_styles(part.as_bytes(), &[], faces, PartKind::Content, &limits, work)
        };
    /// The read-back through the reader, each check by itself (parked 2): the number of paragraphs the shape reads as is the
        let check = |paragraphs: usize, written: Vec<(usize, String)>| {
            check_read_back(&bytes, &outs(paragraphs, written), &limits, &mut WriteWork::default())
        };
        let written = Written {
            bytes: vec![0; 5],
            index: ShapeIndex::default(),
            notes: vec![SaveNote::SignatureStale],
            edited: true,
            work: WriteWork::default(),
        };
        let shown = format!("{written:?}");
        assert!(
            shown.contains("Written") && shown.contains("bytes: 5") && shown.contains("SignatureStale") && shown.contains("edited: true"),
            "{shown}"
        );
        package_bound(body, styles_part, scan::SVG_URI)
        let parts =
            [("mimetype", "application/vnd.oasis.opendocument.graphics", Method::Stored), ("content.xml", content.as_str(), Method::Deflated)];
        // The injected faults of `attrs::fault`: the same save is made without one, and with each it is refused by the check of the bytes made, in
        let save = |fault: attrs::fault::Fault| {
            attrs::fault::INJECTED.set(fault);
            let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
            attrs::fault::INJECTED.set(attrs::fault::Fault::Off);
            saved
        };
        assert!(save(attrs::fault::Fault::Off).is_ok_and(|w| w.edited), "the move is saved when nothing is wrong");
        let unreadable = save(attrs::fault::Fault::Unreadable);
        assert!(why(unreadable.map(|_| ())).contains("the reader does not read what the save wrote as"), "a value the reader refuses");
        let repeated = save(attrs::fault::Fault::Repeated);
        let save = |fault: attrs::fault::Fault| {
            attrs::fault::INJECTED.set(fault);
            let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
            attrs::fault::INJECTED.set(attrs::fault::Fault::Off);
            saved
        };
        let made = save(attrs::fault::Fault::Off).unwrap_or_else(|e| panic!("the move was refused: {e}"));
        let twice = why(save(attrs::fault::Fault::DeclaredTwice).map(|_| ()));
        let save = |fault: attrs::fault::Fault| {
            attrs::fault::INJECTED.set(fault);
            let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
            attrs::fault::INJECTED.set(attrs::fault::Fault::Off);
            saved
        };
        let made = save(attrs::fault::Fault::Off).unwrap_or_else(|e| panic!("the move was refused: {e}"));
        let twice = why(save(attrs::fault::Fault::DeclaredTwice).map(|_| ()));
        model::REFUSE_NEXT_FORMATS.set(true);
        assert!(!model::REFUSE_NEXT_FORMATS.get() && !stamped(&first), "one pass and no stamp");
            model::REFUSE_NEXT_FORMATS.set(true);
            let saved = write_with(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), &WriteOptions::default());
            assert!(saved.is_ok() && model::REFUSE_NEXT_FORMATS.replace(false), "one pass, and no read for the formatting");
            model::REFUSE_NEXT_FORMATS.set(refuse);
            let saved = retype(options, &mut WriteWork::default()).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert!(!model::REFUSE_NEXT_FORMATS.get(), "{case}: the first pass was read for its formatting");
        let shape = |at: usize| scan::ScanShape {
            kids: (0, 0),
            kind: scan::Kind::Rect,
            scan::ScanPage { close_start: 90, end: 100, shapes: vec![shape(10), shape(30), shape(50)], ..Default::default() },
            scan::ScanPage { close_start: 190, end: 200, shapes: vec![shape(110), shape(130)], ..Default::default() },
        let root =
            r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0""#;
        let content = format!(
            "<office:document-content {root}><office:body><office:drawing><draw:page/></office:drawing></office:body></office:document-content>"
        );
            let Ok(mut scan) = scan_part(part.as_bytes(), PartKind::Content, &limits, &mut WriteWork::default()) else {
                panic!("the part did not scan")
            };
        let Ok(mut scan) = scan_part(declared.as_bytes(), PartKind::Content, &limits, &mut WriteWork::default()) else {
            panic!("the part did not scan")
        };
    /// The decodes of the tier 2 that styles carry share one budget over the save, the items a read of the drawing has (the security review).
        let four = markers::Key { number: 4, band: 0 };
        let art = markers::art(four, &mut 0).unwrap_or_else(|e| panic!("{e}"));
        let marker = markers::element(four, &art, "draw", "svg", "");
            out.markers = numbers.iter().map(|n| markers::Def::Marker(markers::Key { number: *n, band: 0 })).collect();
}

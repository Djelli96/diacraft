//! DiaCraft's document-level file (design decisions 6 and 7; the proposal): the one file in the package, listed in the
//! manifest and in no other slot, that holds what is on no single shape: the document's own cells, the page cells the file's markup cannot say, the
//! masters with their bodies, the themes, the colour table, the Snap & Glue words of `DocumentSettings` and DiaCraft's own data (the Snap & Glue switches, the stencil
//! list).
//!
//! **Where it is.** `DiaCraft/document.xml`, media type `application/vnd.diacraft.document+xml`. A LibreOffice save drops it with its manifest row
//! So a reader that finds none, or one that is stale or does not read, reads the drawing from its native markup and says nothing is
//! wrong (tier 3 is).
//!
//! **What is in it.** One root, `diacraft:document` with `version="2"` ([`VERSION`]), and children, each in DiaCraft's namespace: `data` (the element of DiaCraft's own data
//! the model keeps, as it was), `windows` (the windows part the model holds the window settings in, the grid, the rulers, the guides and the connection points,
//! whole, as a VSDX file's `windows.xml` holds them; a drawing whose settings were never set holds none, and opens as a new drawing shows), `words` (the four Snap & Glue words of `DocumentSettings`, as attributes `glue`, `snap`, `extensions` and
//! `dynamic-grid`, each present when the document has the word), `docsheet` and `page` (**only what differs from what the reader rebuilds**: cells and whole sections, and the names of what the
//! model lacks), `blob` (a picture a shape of a master shows: its number and its bytes as base64, once however many shapes show it), `master` (every master, with its body, in the
//! vocabulary of the whole-model codec: `body.rs`), `theme` (a part name and the bytes, base64) and `colors`. A child this build does not know,
//! or any other text of the file, is kept as it is on a save.
//!
//! **Versions.** The version is [`VERSION`]. A file of another version has the names this build knows read, with one note (`diacraft_version`), and an unedited save gives it
//! back byte for byte; a save that writes it again says the version it wrote and keeps the children this build does not know.
//!
//! **Pages are found by name.** A `page` holds the page's `draw:name` and is put on the page of that name: a page a user renamed in another program loses
//! what the file says of it (and is read from its markup), and no page is given what another's file entry says.
//!
//! **A save writes no file the reader would refuse** (the report, concern 5). The file made is held to the parser's limits (the depth, the nodes of a tree and the widest
//! attribute, which a test compares with the parser at each boundary), to the bytes of a part of the package (64 MiB, and the container's cap when a caller lowers it), and **it is read as the
//! reader reads it before it is written** ([`ReadCheck`]): the reader's own functions charge its bytes, read its entries for groups and read the rest over the pages and style sheets the
//! markup gives after the save, with the masters read, charged and let go one at a time, within the items the rest of the file leaves the reader (its items for a drawing less what
//! the read of the file as it is cost without the document file, `ReadWork::docfile_items`, and the manifest row that lists a first document file). So it is refused, in words and with nothing written, where the reader would refuse it and for the
//! reason it would give: its items, its shapes and cells, its pictures' bytes, and more masters (65,536), themes (256) or colours (4,096) than a drawing holds, the last three said before a tree is made.

use std::sync::Arc;

use diacraft_container::XmlLimits;
use diacraft_container::xml::{El, Node};
use diacraft_doc::cells_of;
use diacraft_doc::{ColorEntry, Document, Page, Shape, SharedVec, Sheet, SnapWords, Style, Theme};
use diacraft_sheetxml::passthrough::canonical_u32;
use diacraft_sheetxml::sheet_delta;
use diacraft_sort::SharedSort as _;

use super::body::{self, Sc};
use super::names::{self, Gone};
use crate::delmarkers::{Marker, Markers};
use crate::error::{LimitKind, OdgError};
use crate::index::{PageShapes, ShapeIndex};
use crate::package::Package;
use crate::read::Reader;
use crate::write::{Structure, WriteError, WriteWork};

/// The file's place in the package.
pub(crate) const PATH: &str = "DiaCraft/document.xml";
/// The media type the manifest gives it.
pub(crate) const MEDIA_TYPE: &str = "application/vnd.diacraft.document+xml";

/// The version of the document file this build writes and reads (its root's `version`): 2, the vocabulary of the whole-model codec for the masters and the sheets of the
/// entries. It is no tier 2's `version` (`names::VERSION`, which stays 1): that is the version of the attributes on a shape's style.
pub(crate) const VERSION: &str = "2";

const MOST_GONE_TOKENS: usize = 4 * (diacraft_doc::MAX_SECTIONS_PER_SHEET + 16);

/// The children of the root this build writes.
const KNOWN: [&str; 12] = ["data", "windows", "words", "docsheet", "page", "group", "style", "blob", "master", "theme", "colors", super::items::ITEM];

    copy_of: std::collections::HashMap<String, String>,
    backgrounds: std::collections::HashSet<String>,
/// How many of the page cells, from the first, are the page's size: `PageWidth` and `PageHeight`.
const LAYOUT_SIZE_CELLS: usize = 2;

// ------------------------------------------------------------------------------------------------------------------ writing

/// The words of the refusal of a save that would hold more memory than it may for the trees of the document file.
const WORDS_MEMORY: &str = "bytes of memory a save holds (the trees of DiaCraft's document file, counted from the models before they are made)";

struct Gate<'w> {
    work: Option<&'w mut WriteWork>,
    taken: u64,
    /// The comparison of two models ([`Gate::comparing`]) takes the sections of a sheet in the order of their names, which no sheet's meaning depends on.
    by_name: bool,
    /// For a flat drawing, the turned or flipped groups of the page whose face says their text block: their block cells are the markup's and no data.
    face_said: std::collections::HashSet<u32>,
    /// The entries are made for the check of a flat drawing ([`flat_group_data`]): a frame or pose cell that holds a formula is then no data, since a flat drawing keeps none.
    flat_check: bool,
    /// The groups the save puts an `ID` on in their entries, by the page's `ID` and the group's (`WriteWork::stamped_groups`): an entry is made for each, with `nth` where its name is not its own.
    stamped: std::collections::HashSet<(u32, u32)>,
    /// The deleted-member markers taken out of the drawing whose entries are made, and those of the file read again, for the entries made of it ([`Gate::of_base`]).
    markers: Arc<Markers>,
    base_markers: Arc<Markers>,
    /// The pictures the markers show, which go in the file's list of pictures before the masters'.
    blobs: MemBlobs,
}

impl<'w> Gate<'w> {
    fn new(work: &'w mut WriteWork) -> Gate<'w> {
    fn empty() -> Gate<'static> {
    fn of_base<T>(&mut self, run: impl FnOnce(&mut Self) -> T) -> T {
    /// A gate that holds nothing and compares nothing: what a test writes a tree with (a comparison is [`Gate::comparing`]).
    #[cfg(test)]
    fn none() -> Gate<'static> {
        Gate::empty()
    }

    fn comparing() -> Gate<'static> {
    fn take(&mut self, bytes: u64) -> Result<(), WriteError> {
    fn drop_macros(&self) -> bool {
    fn model_path(&self) -> bool {
    fn built(&self) -> Option<Arc<super::items::Built>> {
    fn carried(&mut self, blobs: Vec<super::items::Blob>, built: &super::items::Built) {
    fn made(&mut self) {
    fn release(self) {
fn delta_el(name: &str, mut attrs: Vec<(String, String)>, model: &Sheet, native: &Sheet, gate: &mut Gate<'_>) -> Result<Option<El>, WriteError> {
/// The cells that make a group's frame and pose: the reader rebuilds them from the box of the members and the markup holds them in its members' places, so a
/// group's entry never carries them **as cells**. A turned or flipped group's turn rides in the entry's `turn` attribute with its kept frame, never as a cell of its sheet: it is the turn on
/// the page, and the cells say the turn in the group round it.
const GROUP_FRAME: [&str; 9] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// The words of the refusal of a document file past [`MOST_BYTES`], said before the trees that would make it are all made.
const WORDS_MORE_THAN_THE_FILE_HOLDS: &str = "a document file of more than 64 MiB";

/// The words of the refusal of a flat drawing's save that would hold a marker of a page.
const WORDS_FLAT_MARKER: &str = "a deleted-member marker of a page, which a flat drawing has no place for (save it as a package, .odg)";

/// The words of the refusal of the data of a group that has no name of its own on its page.
const WORDS_UNKEYED_ENTRY: &str = "a group with no name that is unique among the page's groups is given data of its own or a link to a master (its entry in DiaCraft's document file is found by its name, and another program can change the order of unnamed groups: name the group, or put the data on a shape beside it)";

/// The words of the refusal of a save past the step cap in the check of the entries of unnamed groups.
const WORDS_STEPS: &str = "more steps than a save may take, in the entries for the groups of the drawing";

/// The most the document file may be, inflated, for a save to rewrite it: a file past it is not read again and written by the writer, which builds the file's
/// tree beside the model's (the memory a save holds is the gate's, and this is the file's own).
pub(crate) const MOST_BYTES: usize = 64 << 20;

/// The most items the reader charges for the manifest row of the document file (two attributes and a place in a list; it was 26 when merged): a figure above it, so that
/// a save that adds the first document file to a package errs towards refusing. A package that has one already has the row, and its cost is in what the read of it cost.
const MANIFEST_ROW_ITEMS: u64 = 64;

    fn reads(&self, root: &mut El, len: usize, limits: &crate::Limits) -> Result<(), WriteError> {
        apply_to(&mut r, &mut scratch, Some(root), None, false).map_err(refused)?;
        Ok(())
    }
}

/// A page as the file's native markup alone gives it: what the reader built before it put the document file over it.
#[derive(Clone, Debug, Default)]
pub(crate) struct NativePage {
    pub id: u32,
    pub name_u: Option<Arc<str>>,
    pub sheet: Arc<Sheet>,
}

/// A style sheet as the file's native markup alone gives it: the name the file holds it by (the reader's `NameU`) and its sheet, with the
/// links its parent gives it and the cells its properties give, and none of what the document file puts over it.
#[derive(Clone, Debug, Default)]
pub(crate) struct NativeStyle {
    pub name_u: Option<Arc<str>>,
    pub sheet: Arc<Sheet>,
}

                // A page on a master page of its background page takes the margins and the orientation of that master page's layout from the markup, not its own (Q33B (b)): its own then ride in
        // A style sheet the model has that the file lacks is written as an empty common style (`write/newstyles.rs`): the file's markup alone gives it its links, and
        // the document file carries the rest of the sheet.
        let mut styles = self.styles.clone();
        // A style sheet of the file that the model no longer has is taken out of the file by the save (`write/newstyles.rs`): the markup after the save does not hold it.
        styles.truncate(doc.styles.len());
        // The names the new ones are written under (the model writer's, which are the name of the `NameU` where that is free and another where it is not) and the links the markup gives them: a style
        // whose links the markup can say (one style before it) has them as they are, and any other has the parent of its first link, the true ones riding in the entry.
        let from = styles.len();
        let mut taken: std::collections::HashSet<String> = styles.iter().filter_map(|s| s.name_u.as_deref().map(str::to_owned)).collect();
        // (The probes were charged by the plan, which made the same names.)
        let names = crate::write::newstyles::model_names(doc, from, &mut taken, &mut 0);
        // (A model whose `ID`s cannot be mapped is refused by the plan of the styles, which asks for the same map.)
        let places = crate::write::newstyles::places_of(doc).unwrap_or_default();
            let sheet = Sheet { links: crate::write::newstyles::markup_links(doc, at, &places), ..Sheet::default() };
/// Which groups of a page DiaCraft's document file carries data for ([`groups_needing_a_key`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct GroupKeys {
    /// The `ID`s of the groups that [`group_entries_of`] makes an entry for, or the item of their VSDX data: **a group with data of its own** (a cell or a section the file's markup does not give
    /// a group, on the model path), a link to a master, or an `ID` that another shape names.
    pub ids: std::collections::HashSet<u32>,
    /// The steps the walk took.
    pub steps: u64,
    /// The walk was asked for more steps than the room it was given, and stopped: `ids` is then not all of them.
    pub over: bool,
/// What a save does about the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// The file's new bytes (the file is new, or its content changed).
    Write(Vec<u8>),
    /// The model holds nothing the file carried, and nothing else is in it: the file and its row go.
    Remove,
}

/// The entries one page's groups are looked up in: by the group's name and the `nth` its entry has (`None` for an entry keyed by its name alone).
pub(crate) type PageGroups = std::collections::HashMap<(String, Option<u32>), GroupEntry>;

/// The pages' own `marker` children, taken before the walk of the root's children (which borrows them for the masters).
type PageMarkers = std::collections::HashMap<usize, Vec<(u32, Arc<Shape>)>>;

/// What an element of the document file holds of a sheet: its cells, its sections whole, and what is gone.
type Held = (diacraft_doc::Cells, Vec<Arc<diacraft_doc::Section>>, Vec<Gone>);

/// The limits the document file is parsed at, in the reader and in the writer's look at the file it replaces: the caller's, with the depth the codec needs. A master of the
/// codec holds its shapes nested to the model's cap and a kept element as deep as the codec writes one beside them (at most 407 elements, the design's NP6), which the
/// container's default of 200 refuses: the file is read at the container's ceiling, the deepest it reads at all, and never below what the caller allows.
pub(crate) fn parse_limits(limits: &crate::Limits) -> XmlLimits {
    let mut xml = limits.container.xml.clone();
    xml.max_depth = xml.max_depth.max(diacraft_container::limits::XML_DEPTH_CEILING);
    xml
}

/// The most themes a document file holds: the number the VSDX reader keeps (`vsdx::MAX_THEMES`) and the engine adds no more than. A file of more is refused where the
/// theme past the most stands, before it is read (a count of its own: until a later change only the file's size held them).
pub(crate) const MAX_THEMES: usize = 256;

/// The most tokens of a `gone` list of a page or the document that are read: four for each attribute a sheet may hold sections' worth of (the figure; tier 3 widened
/// a style's own cap for the fingerprints, not this one).
/// The marks of the `page` entries of the document file's tree `root` that are keyed by `master`.
pub(crate) fn master_marks(r: &mut Reader<'_>, root: &El) -> Result<MasterMarks, OdgError> {
    let mut marks = MasterMarks::default();
    let sc = Sc::empty().enter(root);
    for child in root.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "page") {
            continue;
        }
        let Some(master) = child.attr("master") else { continue };
        let copy_of = child.attr("copy-of");
        r.take_items(1)?;
        r.take_bytes(master.len().saturating_add(copy_of.map_or(0, str::len)))?;
        match copy_of {
            Some(of) => {
                marks.copy_of.insert(master.to_owned(), of.to_owned());
            }
            None => {
                marks.backgrounds.insert(master.to_owned());
            }
        }
    }
    Ok(marks)
}

fn el(name: &str, attrs: Vec<(String, String)>, children: Vec<Node>) -> El {
    El { name: format!("{}:{name}", body::P), attrs, children }
}

// ------------------------------------------------------------------------------------------------------------------ reading

/// Parses the document file of `package`, if it has one, **before the pages are read** (a group's data is applied when the group is built, so the file is
/// read ahead of the pages and kept for the apply that follows). The file's size is charged here, once, as a backstop under the charge of each string. A file that
/// is not there, is not XML or is not a document of this namespace gives `None`, and is no error: the drawing is read from its markup (a warning says so when the
/// file is there).
pub(crate) fn parse(r: &mut Reader<'_>, package: &Package) -> Result<Option<El>, OdgError> {
    counted(r, |r| parse_part(r, package))
}

/// Runs `read`, and counts what it charged the reader as what DiaCraft's document file cost it ([`crate::report::ReadWork::docfile_items`]): the writer asks for it, to know what
/// the rest of the file leaves of the reader's items for a document file it is about to write.
fn counted<T>(r: &mut Reader<'_>, read: impl FnOnce(&mut Reader<'_>) -> T) -> T {
    let before = r.report.work.items;
    let out = read(r);
    r.report.work.docfile_items = r.report.work.docfile_items.saturating_add(r.report.work.items.saturating_sub(before));
    out
}

fn parse_part(r: &mut Reader<'_>, package: &Package) -> Result<Option<El>, OdgError> {
    let Some(bytes) = package.part(PATH) else { return Ok(None) };
    // A backstop under the charge of each string: whatever a branch of the reader forgets to charge, the file is not past what its own size says, and the
    // budget it takes is no less than the bytes the file has.
    r.take_model_bytes(bytes.len())?;
    let mut limits = parse_limits(r.limits);
    limits.max_nodes = limits.max_nodes.min(r.limits.max_read_xml_nodes);
    let mut work = diacraft_container::Work::default();
    let parsed = diacraft_container::xml::parse_counted(bytes, &limits, &mut work);
    r.report.work.package.xml_events = r.report.work.package.xml_events.saturating_add(work.xml_events);
    let Ok(root) = parsed else {
        r.warn("diacraft_file_unreadable", || "DiaCraft's document file is not XML, and is left unread".to_owned());
        return Ok(None);
    };
    let sc = Sc::empty().enter(&root);
    if !sc.is(&root, "document") {
        r.warn("diacraft_file_unreadable", || "DiaCraft's document file is not a document of DiaCraft's namespace, and is left unread".to_owned());
        return Ok(None);
    }
    if root.attr("version") != Some(VERSION) {
        r.warn_once("diacraft_version", || {
            "DiaCraft's document file is of a version this build does not read: the names it knows are read".to_owned()
        });
    }
    Ok(Some(root))
}

    pub item: Option<super::items::GroupItem>,
    pub frame: Option<crate::write::groups::KeptFrame>,
/// The `group` entries of the file, by the page they are for and then by the group (Spec question 1, ruled): a page is found by
/// writer saw unique on the page: it binds to a group only while exactly one group of the page has that name** ([`Binding`]; the review's reader side).
    pages: std::collections::HashMap<(String, u32), PageGroups>,
    /// How many entries of the pages read no group of the page took (a group renamed or taken away by another program): fix round.
    left_over: usize,
}

/// Reads the `group` entries of the file's root into [`Groups`], each charged as it is read: the entry's elements and attributes, the bytes of its two names, and what
/// its sheet holds (`delta_of`).
pub(crate) fn read_groups(r: &mut Reader<'_>, root: &El) -> Result<Groups, OdgError> {
    counted(r, |r| read_group_entries(r, root))
}

/// The frame a `group` element keeps: its `box` and `frame`, and its `turn` when it has one. A pair that does not read keeps none, with `diacraft_group_frame_unread`; a `turn` that does
/// not read, or one beside no frame, keeps neither the turn nor the frame, with `diacraft_group_turn_unread` (item 5).
fn kept_frame_of(r: &mut Reader<'_>, child: &El) -> Option<crate::write::groups::KeptFrame> {
    use crate::write::groups::{ATTR_FRAME, ATTR_MEMBERS_BOX, ATTR_TURN};
    kept_frame_from(r, (child.attr(ATTR_MEMBERS_BOX), child.attr(ATTR_FRAME), child.attr(ATTR_TURN)))
}

/// The frame the three attributes say, of a group's entry or of a flat drawing's group style: see [`kept_frame_of`].
pub(crate) fn kept_frame_from(
    r: &mut Reader<'_>,
    (members, said, turn): (Option<&str>, Option<&str>, Option<&str>),
) -> Option<crate::write::groups::KeptFrame> {
    use crate::write::groups::KeptFrame;
    if members.is_none() && said.is_none() && turn.is_none() {
        return None;
    }
    let frame = members.zip(said).and_then(|(members, said)| KeptFrame::parse(members, said, turn));
    if frame.is_none() {
        if turn.is_some() {
            r.warn_once("diacraft_group_turn_unread", || {
                "DiaCraft's document file holds the turn of a group that cannot be read: the group is read as the box of its members".to_owned()
            });
        } else {
            r.warn_once("diacraft_group_frame_unread", || {
                "DiaCraft's document file holds the frame of a group that cannot be read: the group is read as the box of its members".to_owned()
            });
        }
    }
    frame
}

fn read_group_entries(r: &mut Reader<'_>, root: &El) -> Result<Groups, OdgError> {
    let mut groups = Groups::default();
    let sc = Sc::empty().enter(root);
            sides: child.attr(crate::write::groups::ATTR_SIDES).and_then(crate::write::groups::parse_sides),
        if !csc.is(child, super::items::ITEM) || child.attr("of") != Some("group") {
        let Some(item) = super::items::read_group_item(r, child)? else { continue };
    Ok(groups)
}

/// The `marker` children of an entry (R28 item 4), in their order. The file's pictures are read (and charged) once, for the first entry that has a marker.
fn read_markers(r: &mut Reader<'_>, root: &El, entry: &El, sc: &Sc) -> Result<Vec<(u32, Arc<Shape>)>, OdgError> {
    let mut out = Vec::new();
    for child in entry.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "marker") {
            continue;
        }
        let pictures = pictures_of(r, root)?;
        if let Some(found) = body::read_marker(r, child, &csc, &pictures)? {
            out.push(found);
        }
    }
    Ok(out)
}

/// The pictures the document file lists, read once for the reader.
fn pictures_of(r: &mut Reader<'_>, root: &El) -> Result<Arc<body::Pictures>, OdgError> {
    if let Some(pictures) = &r.docfile_pictures {
        return Ok(Arc::clone(pictures));
    }
    let pictures = Arc::new(body::read_pictures(r, root, &Sc::empty().enter(root))?);
    r.docfile_pictures = Some(Arc::clone(&pictures));
    Ok(pictures)
}

/// Reads the markers of every `page` entry of the file, by the place of the entry among the root's children.
fn read_page_markers(r: &mut Reader<'_>, root: &El) -> Result<PageMarkers, OdgError> {
    let sc = Sc::empty().enter(root);
    let mut out = PageMarkers::new();
    for (at, node) in root.children.iter().enumerate() {
        let Node::El(child) = node else { continue };
        let csc = sc.enter(child);
        if csc.is(child, "page") {
            let markers = read_markers(r, root, child, &csc)?;
            if !markers.is_empty() {
                out.insert(at, markers);
            }
        }
    }
    Ok(out)
}

/// Puts the markers of a page's entry back among the shapes of its top level (R28 item 4): charged for the list it walks.
fn put_page_markers(r: &mut Reader<'_>, page: &mut Page, markers: Vec<(u32, Arc<Shape>)>) -> Result<(), OdgError> {
    let markers: Vec<(u32, Arc<Shape>)> = markers.into_iter().filter(|(_, marker)| crate::delmarkers::fits(marker, 0)).collect();
    if markers.is_empty() {
        return Ok(());
    }
    r.take_items(page.shapes.len())?;
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    crate::delmarkers::put_back(&mut shapes, markers);
    if shapes.len() > diacraft_doc::MAX_SHAPES_PER_PAGE {
        return Err(OdgError::TooComplex { what: "shapes in a page", max: diacraft_doc::MAX_SHAPES_PER_PAGE as u64 });
    }
    page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
    Ok(())
}

pub(crate) fn apply(r: &mut Reader<'_>, doc: &mut Document, root: Option<&mut El>, package: Option<&Package>) -> Result<Native, OdgError> {
    counted(r, |r| apply_to(r, doc, root, package, true))
}

/// What a `style` entry says of the style sheet's identity besides its cells: the `NameU` (`name-u`), the shown name of the root (`display`) and the links the markup does not give (a style whose
/// three links name different style sheets: `line-style`, `fill-style` and `text-style`, `-` for none, else the number of the style). Each string is charged before it is kept.
fn put_style_identity(r: &mut Reader<'_>, style: &mut diacraft_doc::Style, child: &El) -> Result<(), OdgError> {
    if let Some(name_u) = child.attr("name-u") {
        r.take_bytes(name_u.len())?;
        style.name_u = Some(Arc::from(name_u));
    }
    if let Some(shown) = child.attr("display") {
        r.take_bytes(shown.len())?;
        style.name = Some(Arc::from(shown));
    }
    let link = |key: &str, now: Option<u32>| match child.attr(key) {
        Some("-") => None,
        Some(text) => diacraft_sheetxml::passthrough::canonical_u32(text).or(now),
        None => now,
    };
    let links = style.sheet.links;
    let wanted =
        diacraft_doc::Links { line: link("line-style", links.line), fill: link("fill-style", links.fill), text: link("text-style", links.text) };
    if wanted != links {
        Arc::make_mut(&mut style.sheet).links = wanted;
    }
    Ok(())
}

/// A `page` entry of DiaCraft's document file, put on the page it is for: a page by its name (`nth` of that name), a background page by its master page (item 4). The page a
/// `back` names is noted in `backs`, to be put on the page once every page has its `ID`.
fn page_entry(
    r: &mut Reader<'_>,
    doc: &mut Document,
    child: &El,
    csc: &Sc,
    page_at: &mut Option<std::collections::HashMap<String, Vec<usize>>>,
    (native, backs): (&mut Native, &mut Vec<(usize, usize)>),
    markers: Vec<(u32, Arc<Shape>)>,
) -> Result<(), OdgError> {
    let name = child.attr("name").unwrap_or_default();
    // The pages by their names, indexed once (the places of the pages of one name, in order), so that an entry for each of many pages is no search of them
    // all for each entry: the index is charged for what it holds, before it is made. An entry is for the `nth` page of its name (the first when it
    // says no more), which is how two pages of one name are told apart.
    if page_at.is_none() {
        r.take_items(doc.pages.len())?;
    }
    let index = page_at.get_or_insert_with(|| {
        let mut by_name: std::collections::HashMap<String, Vec<usize>> = std::collections::HashMap::new();
        for (at, p) in doc.pages.iter().enumerate() {
            by_name.entry(p.name.to_string()).or_default().push(at);
        }
        by_name
    });
    let nth = child.attr("nth").and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1);
    // A background page's entry is keyed by its master page (a copy's says nothing but that it is one).
    let master = child.attr("master");
    if child.attr("copy-of").is_some() {
        return Ok(());
    }
    let at = match master {
        Some(master) => r.master_pages.get(master).copied(),
        None => index.get(name).and_then(|places| places.get((nth as usize).saturating_sub(1))).copied(),
    };
    if let (Some(at), Some(back)) = (at, child.attr("back")) {
        r.take_items(1)?;
        r.take_bytes(back.len())?;
        if let Some(&t) = r.master_pages.get(back) {
            backs.push((at, t));
            if let Some(entry) = native.masters.get_mut(&at) {
                entry.1 = Some(back.to_owned());
            }
        }
    }
    // A page on a master page of its background page may have margins and an orientation of its own, which that master page's layout does not say (Q33B (b)).
    let own_paper = at.and_then(|at| doc.pages.get(at)).is_some_and(|p| !p.background && p.back_page.is_some());
    let (cells, sections, gone) = delta_keeping(r, child, csc, if own_paper { LAYOUT_SIZE_CELLS } else { crate::write::PAGE_CELL_NAMES.len() })?;
    match at {
        Some(at) => {
            if let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) {
                if let Some(id) = child.attr("id").and_then(diacraft_sheetxml::passthrough::canonical_u32) {
                    page.id = id;
                }
                if let Some(name_u) = child.attr("name-u") {
                    r.take_bytes(name_u.len())?;
                    page.name_u = Some(Arc::from(name_u));
                }
                let sheet = Arc::make_mut(&mut page.sheet);
                charge_overlay(r, sheet, &sections, &gone)?;
                super::payload::overlay(sheet, cells, sections, &gone)?;
                put_page_markers(r, page, markers)?;
            }
        }
        None => {
            r.warn("diacraft_page_unknown", || "DiaCraft's document file holds data for a page the drawing no longer has by that name".to_owned())
        }
    }
    Ok(())
}

/// [`apply`], and `keep` says whether the masters it reads are put in the document: a writer that only asks what the reader would charge for a file does not keep them (they are read, charged, and let go
/// one at a time), so that what it holds beside the model it saves is one master, and not a second copy of all of them.
fn apply_to(r: &mut Reader<'_>, doc: &mut Document, root: Option<&mut El>, package: Option<&Package>, keep: bool) -> Result<Native, OdgError> {
    // The `ID`s of the style sheets, before anything is read over them: from here on every number of the model is an `ID`, and what the markup alone gives (`native`) holds them.
    // `keep` is false for the document the writer reads a file over, which holds the `ID`s already.
    // The style sheets an entry put an earlier ODF version's forms back on: a second entry for one is let be.
    let mut older_done: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut style_at: Option<std::collections::HashMap<String, usize>> = match root.as_deref() {
        Some(root) => styleids::restore(r, doc, root, keep)?,
        None => None,
    };
    let mut native = Native {
    };
    // The background pages' own background pages, which a master page does not name: put on them once every page has its `ID`.
    let mut backs: Vec<(usize, usize)> = Vec::new();
    let Some(root) = root else { return Ok(native) };
    let sc = Sc::empty().enter(root);
    // The pictures first, whatever their place among the children: a master names the one it shows by its number.
    let pictures = pictures_of(r, root)?;
    let mut page_markers = read_page_markers(r, root)?;
    let mut page_at: Option<std::collections::HashMap<String, Vec<usize>>> = None;
    let mut masters = doc.masters.len();
    // The children are visited by `iter_mut`: a master is given the declaration of the namespace in place, when it is reached (`body::read_master`).
        } else if csc.is(child, "windows") {
            // The window settings: the windows part, whole, charged as `data` is before it is copied, and held where the model keeps it.
        } else if csc.is(child, "words") {
            // The Snap & Glue words of `DocumentSettings` (the flags no item of LibreOffice holds): each is text, charged by its bytes before it is copied, and put
            // where the model keeps them (`Document::set_snap_words`). A word a later element names again replaces the earlier one.
            let mut words = doc.snap_words();
            for (name, slot) in [
                ("glue", &mut words.glue),
                ("snap", &mut words.snap),
                ("extensions", &mut words.extensions),
                ("dynamic-grid", &mut words.dynamic_grid),
            ] {
        } else if csc.is(child, "docsheet") {
            let (cells, sections, gone) = delta_of(r, child, &csc)?;
            super::payload::overlay(sheet, cells, sections, &gone)?;
        } else if csc.is(child, "page") {
            page_entry(r, doc, child, &csc, &mut page_at, (&mut native, &mut backs), page_markers.remove(&place).unwrap_or_default())?;
        } else if csc.is(child, "style") {
            // A style sheet's entry: what the sheet holds that the file's common style of that name does not say, put over the sheet the reader
            // built from it. The styles are indexed by their names once, charged for what the index holds, before it is made; an entry names its style by the name the
            // file holds it by (the reader's `NameU`), and gives the `NameU` back when it is another. The root is none of them (it is the default styles').
            if style_at.is_none() {
                r.take_items(doc.styles.len())?;
            }
            let index = style_at.get_or_insert_with(|| {
                let mut by_name: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
                for (at, s) in doc.styles.iter().enumerate().skip(1) {
                by_name
            });
            // The root is keyed by its place (`root="1"`, the model writer carries its sheet), any other style by the name the file holds it by.
            let at = if child.attr("root").is_some() { Some(0) } else { child.attr("name").and_then(|name| index.get(name)).copied() };
            let (cells, sections, gone) = delta_of(r, child, &csc)?;
            match at.and_then(|at| doc.styles.get_mut(at)).map(Arc::make_mut) {
                Some(style) => {
                    put_style_identity(r, style, child)?;
                    put_older(r, style, child, &csc, at.unwrap_or_default(), &mut older_done)?;
                    super::payload::overlay(sheet, cells, sections, &gone)?;
        } else if csc.is(child, "master") {
            if masters >= diacraft_doc::MAX_MASTERS {
            if let Some(master) = body::read_master(r, child, &pictures)? {
                masters += 1;
                if keep {
                    doc.masters.push(master);
                }
            }
        } else if csc.is(child, "theme") {
    if doc.themes.len() >= MAX_THEMES {
        return Err(OdgError::TooComplex { what: "themes", max: MAX_THEMES as u64 });
    }
    let encoded = child.text();
    r.take_model_bytes(encoded.len())?;
    match body::base64_decoded(&encoded) {
        Some(bytes) => {
            let part = child.attr("part").unwrap_or_default();
            r.take_bytes(part.len())?;
            doc.themes.push(Arc::new(Theme { part: Arc::from(part), bytes: Arc::from(bytes), ..Theme::default() }));
        }
        None => r.warn("diacraft_file_unreadable", || "a theme in DiaCraft's document file is not base64, and is left out".to_owned()),
    }
        } else if csc.is(child, "colors") {
        }
    }
    renumber_back_pages(r, doc, &native)?;
    for (at, back) in backs {
    // The items of the pages' and the styles' VSDX data: judged against the pages and styles the entries above made. The document's and its parts' are read after its properties are.
    let _ = (package, keep);
    super::items::read_early(r, doc, root)?;
    Ok(native)
}

/// The copies of master pages, by name.
fn sorted_copies(copies: &[(String, String)]) -> Vec<(String, String)> {
    let mut sorted = copies.to_vec();
    sorted.sort();
    sorted
}

/// A page names its background page by that page's `ID` (`BackPage`), which the reader numbered from the places the pages have; an entry of the file may give a page another
/// `ID` (a page taken away before it, a page put in another place), and the page that names it is then to name it by the `ID` it has now.
fn renumber_back_pages(r: &mut Reader<'_>, doc: &mut Document, native: &Native) -> Result<(), OdgError> {
    if !doc.pages.iter().zip(native.pages.iter()).any(|(p, n)| p.id != n.id) {
        return Ok(());
    }
    r.take_items(doc.pages.len().saturating_mul(2))?;
    let now: std::collections::HashMap<u32, u32> = native.pages.iter().zip(doc.pages.iter()).map(|(n, p)| (n.id, p.id)).collect();
    for at in 0..doc.pages.len() {
        let Some(back) = doc.pages.get(at).and_then(|p| p.back_page) else { continue };
        let Some(&id) = now.get(&back) else { continue };
        if id != back
            && let Some(page) = doc.pages.get_mut(at)
        {
            Arc::make_mut(page).back_page = Some(id);
        }
    }
    Ok(())
}

/// Charges an overlay by the work it walks, before it walks it: the sections that are gone are taken out in one pass over the
/// sheet's sections, and the sections that are put are found by an index of the sheet's keys made in another, so each pass is one item for each section the sheet
/// holds. What an entry puts is charged as it is read, and a page that many entries name is walked once for each: without this charge a file inside every cap
/// made work in the square of what it counted.
pub(crate) fn charge_overlay(r: &mut Reader<'_>, sheet: &Sheet, sections: &[Arc<diacraft_doc::Section>], gone: &[Gone]) -> Result<(), OdgError> {
    let passes = usize::from(gone.iter().any(|g| matches!(g, Gone::Section(_)))) + usize::from(!sections.is_empty());
    r.take_items(sheet.sections.len().saturating_mul(passes))
}

/// The cells, sections and removals an element holds: its `sheet` child and its `gone` attribute. **A page cell is none of them**:
/// `PageWidth` and the rest of the page's layout are what the file's markup says (a save writes them into the layout, from the model), so an entry of the document
/// file that names one, or says it gone, is ignored: read, it made the model say a size the layout did not, and an untouched save was an edit that dropped the file.
/// The one exception is the entry of a page that names a background page ([`page_entry`]).
fn delta_of(r: &mut Reader<'_>, el: &El, sc: &Sc) -> Result<Held, OdgError> {
    delta_keeping(r, el, sc, crate::write::PAGE_CELL_NAMES.len())
}

/// [`delta_of`] with the first `ignored` of the page cells taken for the markup's, and the others for the entry's.
fn delta_keeping(r: &mut Reader<'_>, el: &El, sc: &Sc, ignored: usize) -> Result<Held, OdgError> {
    let markup: &[&str] = crate::write::PAGE_CELL_NAMES.get(..ignored).unwrap_or(&crate::write::PAGE_CELL_NAMES);
    let mut sheet = Sheet::default();
    for child in el.elements() {
        let csc = sc.enter(child);
        // A sheet the codec finds damaged is left out with a word, and the entry holds what its attributes say.
        if csc.is(child, "sheet")
            && let Some(read) = body::read_sheet(r, child)?
        {
            sheet = read;
        }
    }
    let tokens = el.attr("gone").unwrap_or_default();
    r.take_items(tokens.split_ascii_whitespace().count().min(MOST_GONE_TOKENS))?;
    let gone = tokens
        .split_ascii_whitespace()
        .take(MOST_GONE_TOKENS)
        .filter_map(Gone::parse)
        .filter(|g| !matches!(g, Gone::Cell(name) if markup.contains(&name.as_str())))
        .collect();
    let mut cells = sheet.cells;
    for &name in markup {
        cells.remove(name);
    }
    Ok((cells, sheet.sections, gone))
}

/// The `marker` elements of `markers` (R28 item 3), in order: each says how many member shapes come before the marker and holds it whole, as the codec writes a shape. The steps and the memory of
/// the trees are taken before they are made; a walk past the room gives none, and the caller's check refuses the save.
fn marker_els(markers: &[Marker], steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<Node>, WriteError> {
    if markers.is_empty() {
        return Ok(Vec::new());
    }
    let figures = crate::figures::of_shapes(markers.iter().map(|m| &m.shape));
    if !steps.take(figures.steps.max(markers.len() as u64)) {
        return Ok(Vec::new());
    }
    gate.take(body::tree_bytes(&figures, 0))?;
    let mut out = Vec::new();
    out.try_reserve_exact(markers.len()).map_err(|_| WriteError::Unsupported(WORDS_MEMORY))?;
    for marker in markers {
        let shape = body::shape_node(&marker.shape, &mut gate.blobs)?;
        out.push(Node::El(el("marker", vec![("at".to_owned(), marker.at.to_string())], vec![Node::El(shape)])));
    }
    Ok(out)
}

fn children(doc: &Document, native: &Native, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<El>, WriteError> {
    // The counts the reader refuses a file for (`apply`), said before a tree of the file is made: a model of more masters or colours than a drawing holds is no file.
    // The window settings: the windows part the model holds them in, whole, as `data` holds DiaCraft's own data. No item of `settings.xml` is read for
    // them yet (leaves `GridIsVisible` to a later task), so this file is their place in an `.odg`.
    out.extend(words_el(&doc.snap_words()));
    // The pictures of the markers are listed with the masters', from a list of this file alone.
    // The VSDX data an `.odg` has no place for, as items, and the entries of its bytes.
        None => super::items::build(doc, gate.drop_macros())?,
    // The masters: their pictures first, as a list of the file's own, and then each master as the codec's element. The trees of all of them are held at once, so the
    // memory of all of them is held before the first is made.
    let mut pictures = std::mem::take(&mut gate.blobs);
    let mut masters: Vec<El> = Vec::new();
    // What the trees made will be as bytes is counted as each is made, and the loop stops at the cap of the file: a file past it is refused, so the trees of the masters
    // after the one that took it past are never made (a model of 12 masters of 100 MB each made 12 trees before the file was refused).
        let tree = body::master_el(master, &mut pictures)?;
    // The pictures are base64 text in the file, once each: their size is known before the text is made.
            (Some(work), Some(data)) if model_path && !root => super::odf14::cached(work, at, &data.odf),
        if model_path && crate::write::runs::holds_zero_size(&style.sheet) {
fn older_els(older: &super::odf14::Older) -> Vec<El> {
/// The style's ODF data in the form of the earlier version it was read in, where its entry (`child`) says it: once for the style at `at` (a second entry for it is let be, with a
/// word). `done` holds the places of the styles put back so far.
fn put_older(
    r: &mut Reader<'_>,
    style: &mut diacraft_doc::Style,
    child: &El,
    sc: &Sc,
    at: usize,
    done: &mut std::collections::HashSet<usize>,
) -> Result<(), OdgError> {
    let index = read_older(r, child, sc)?;
    if index.is_empty() || style.ext.get().is_none() {
        return Ok(());
    }
    if done.insert(at) {
        super::odf14::restore(&mut style.ext.make_mut().odf, &index, |n| r.take_items(n))
    } else {
        r.warn_once("diacraft_older_twice", || {
            "DiaCraft's document file holds two entries of an earlier ODF version's forms for one style; the first is read".to_owned()
        });
        Ok(())
    }
}

/// The `older` children of a style's entry, read: see [`older_els`]. **Each takes an item before it is read and its strings their bytes, and at most `odf14::MOST_RECORDS` are read** (a writer
/// writes no more; the rest are left with a word). The index keeps only a property ODF 1.4 refuses and the first record of a key. A child of none of the three forms is no part of it.
fn read_older(r: &mut Reader<'_>, entry: &El, sc: &Sc) -> Result<super::odf14::Index, OdgError> {
    let mut index = super::odf14::Index::default();
    let mut records = 0usize;
    for child in entry.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "older") {
            continue;
        }
        if records >= super::odf14::MOST_RECORDS {
            r.warn_once("diacraft_older_too_many", || {
                "a style's entry in DiaCraft's document file holds more records of an earlier ODF version's forms than DiaCraft writes; the rest are left out".to_owned()
            });
            break;
        }
        records += 1;
        r.take_items(1)?;
        for value in child.attrs.iter().map(|(_, v)| v) {
            r.take_bytes(value.len())?;
        }
        let text = |name: &str| child.attr(name).map(str::to_owned);
        if let (Some(key), Some(value)) = (text("key"), text("value")) {
            index.dropped(key, value);
        } else if let Some(named) = text("named") {
            index.named(named);
        } else if let (Some(list), Some(level), Some(width)) = (text("list"), text("level"), text("width")) {
            index.label(list, level, width);
        }
    }
    Ok(index)
}

/// The entries for the document's own sheet and for the pages: what differs from the native markup, which is small (a few cells and sections), so that two
/// models are compared by the elements they make and no tree of the masters is built to find out that nothing changed.
fn small(doc: &Document, native: &Native, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<El>, WriteError> {
    let mut out: Vec<El> = Vec::new();
    if let Some(e) = delta_el("docsheet", Vec::new(), &doc.sheet, &native.sheet, gate)? {
        out.push(e);
    }
    let mut seen: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    // The number a page has among the pages of its name for the entries of its groups is the reader's ([`page_nths`]); the `nth` of a page entry below counts in document order.
    let group_nths = page_nths(doc);
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(n) = native.pages.get(at) else { return Err(WriteError::Unsupported("a page the file does not hold")) };
        // A background page is found by its master page, a page by its name.
        let master = page.background.then(|| native.masters.get(&at)).flatten();
        let mut attrs: Vec<(String, String)> = match master {
            Some((name, _)) => vec![("master".to_owned(), name.clone())],
            None => vec![("name".to_owned(), page.name.to_string())],
        };
        // A page whose name an earlier page has is told apart by its number among the pages of the name.
        let nth = {
            let count = seen.entry(&*page.name).or_insert(0);
            *count = count.saturating_add(1);
            *count
        };
        if nth > 1 && master.is_none() {
            attrs.push(("nth".to_owned(), nth.to_string()));
        }
        // A background page with no shapes is known as one by its entry alone; its own background page rides in it.
        let mut entry = master.is_some() && page.shapes.is_empty();
        if let Some((_, Some(back))) = master {
            attrs.push(("back".to_owned(), back.clone()));
            entry = true;
        }
        if page.id != n.id {
            attrs.push(("id".to_owned(), page.id.to_string()));
            entry = true;
        }
        if page.name_u != n.name_u {
            if let Some(v) = &page.name_u {
                attrs.push(("name-u".to_owned(), v.to_string()));
            }
            entry = true;
        }
        let markers = Arc::clone(&gate.markers);
        let held = markers.of(page.id, None);
        let delta = delta_el("page", attrs, &page.sheet, &n.sheet, gate)?;
        if let Some(mut e) = delta
            && (entry || !held.is_empty() || e.children.iter().any(|c| matches!(c, Node::El(_))) || e.attr("gone").is_some())
        {
            // The markers of the page's top level (R28 item 2).
            e.children.extend(marker_els(held, steps, gate)?);
            out.push(e);
        }
        out.extend(group_entries(page, group_nths.get(at).copied().unwrap_or(1), steps, gate)?);
    }
    for (copy, of) in &native.copies {
        out.push(el("page", vec![("master".to_owned(), copy.clone()), ("copy-of".to_owned(), of.clone())], Vec::new()));
    }
    Ok(out)
}

/// Whether `rows` are the four side-middle rows the reader gives every shape it reads, by the formulas of each row's place.
fn standard_four(rows: &[Arc<diacraft_doc::Row>]) -> bool {
    const PLACES: [(Option<&str>, Option<&str>); 4] =
        [(Some("Width*0.5"), Some("Height")), (None, Some("Height*0.5")), (Some("Width*0.5"), None), (Some("Width"), Some("Height*0.5"))];
    rows.len() == PLACES.len()
        && rows.iter().zip(PLACES).enumerate().all(|(at, (row, (x, y)))| {
            row.ix.is_none_or(|ix| usize::try_from(ix).is_ok_and(|ix| ix == at))
                && row.cells.get("X").is_some_and(|c| c.formula.text() == x)
                && row.cells.get("Y").is_some_and(|c| c.formula.text() == y)
        })
}

/// Whether a `Connection` section is the four side-middle rows the reader gives every shape it reads, by the formulas of each row's
/// place: the rows a group read from a file holds, which are no data. (A group that holds none, as a group a person makes and a VSDX file's group do, says so in its
/// entry: [`group_native`].)
fn is_standard_connection(section: &diacraft_doc::Section) -> bool {
    standard_four(&section.rows)
}

/// Whether every row of `rows` is one a `draw:glue-point` of the markup made and that is unchanged since: the element held beside the row (`HeldGroup::Glue`) has the row's stamp
/// (the row whole, [`diacraft_doc::stamp_row`]), so that the model writer writes the element back as it was read and the reader reads the same row again with the same element held.
pub(crate) fn held_glue_rows(rows: &[Arc<diacraft_doc::Row>]) -> bool {
    !rows.is_empty()
        && rows.iter().all(|row| {
            row.ext
                .get()
                .and_then(|e| e.odf.held.as_ref())
                .is_some_and(|h| h.group == diacraft_doc::HeldGroup::Glue && h.stamp == Some(diacraft_doc::stamp_row(row)))
        })
}

/// Whether a `Connection` section is what the markup alone gives a group **on the model path**: the four side-middle rows, then the rows of the group's own
/// `draw:glue-point` elements that are unchanged since they were read ([`held_glue_rows`]). The model writer writes those elements with the group and the reader reads the same
/// rows again with the same elements held, so the group's entry would carry them twice; and an entry of a group with no key of its own is refused (it would be found by a place another
/// program can change), so a group read from a file, with glue points of its own, that stands among the members of a group a save does not rename, was refused.
fn is_rebuilt_connection(section: &diacraft_doc::Section) -> bool {
    let (standard, held) = section.rows.split_at(section.rows.len().min(4));
    standard_four(standard) && held_glue_rows(held)
}

/// What a group's sheet holds that the reader would not rebuild: its cells but the frame and the pose (**a frame or pose cell that holds a formula is one the reader would not rebuild**), and its
/// sections but the standard `Connection` rows. The sheet the reader rebuilds, for the comparison that makes the entry.
///
/// **The reader gives every group the standard `Connection` rows** (groups included), and a `draw:g` has no style to say that it has none, as
/// another shape's tier 2 does: so for a group that holds no `Connection` section and is `keyed` (its name is its own on the page) the sheet the reader
/// rebuilds holds one, and the entry says it is gone (`s.Connection._`). Without it, a group of a VSDX drawing, or one a person made, was read back with four connection
/// points it did not have, and the check after the save named them. **A group with no key of its own is not given an entry for that alone**: its entry would be found by
/// a place another program can change, and is written only when the file holds it already, so a save would be refused for connection points the drawing shows nowhere
/// (the engine names every group it writes anew, `Group_<ID>`, so a group a person makes has a key).
fn group_native(sheet: &Sheet, keyed: bool, model_path: bool) -> Sheet {
    let mut native = Sheet::default();
    for name in GROUP_FRAME {
        // A frame or pose cell that holds a formula is not copied: it differs from the rebuild, so it rides in the entry, formula and value.
        if let Some(cell) = sheet.cells.get(name).filter(|cell| !crate::write::groups::rides_as_frame_formula(name, cell)) {
            native.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
        }
    }
    let mut connection = false;
    for section in &sheet.sections {
        if section.name.as_str() == "Connection" {
            connection = true;
            if is_standard_connection(section) || (model_path && is_rebuilt_connection(section)) {
                native.sections.push(Arc::clone(section));
            }
        }
    }
    // The section the reader would give the group, which only its key stands for here: the comparison finds it gone from the group's sheet.
    if !connection && keyed {
        native.sections.push(Arc::new(diacraft_doc::Section::new("Connection", None)));
    }
    native
}

/// [`group_native`] of a group `shape` of the model path, with the cells of the group's own automatic style (the model writer writes a style for a group the file read with one, and
/// the reader reads the same cells back from it, so they are the markup's and need no entry).
fn group_native_of(shape: &diacraft_doc::Shape, keyed: bool, model_path: bool) -> Sheet {
    let mut native = group_native(&shape.sheet, keyed, model_path);
    // **On the model path** a group with no key of its own has no entry to carry its title and description (an entry is found by the group's name): the model writer writes them as `svg:title` and
    // `svg:desc` from the rows, and the reader makes the rows again, so they are the markup's (the gate's GATEBAE6-GROUP-ALTTEXT: read them as rows of the group,
    // which made every unnamed group that had one a group given data). **Not on a save into a file**: the splice leaves a group's elements as they are, so a title changed there would be left out
    // of the file and not refused (the entry's refusal says it in words).
    if model_path
        && !keyed
        && let Some(section) = alt_text_section(&shape.sheet)
    {
        native.sections.push(section);
    }
    if model_path {
        for name in crate::write::groups::style_cells(shape) {
            if let Some(cell) = shape.sheet.cells.get(name) {
                native.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
            }
        }
    }
    // **A turn or a flip of 0 that an instance holds over its master is the group's data**: the reader makes none for a group, whose frame is the box of
    // its members, and without the cell the group takes its master's turn or flip.
    for name in ["Angle", "FlipX", "FlipY"] {
        if native.cells.get(name).is_some_and(|cell| super::native::zero_rides(shape, cell)) {
            native.cells.remove(name);
        }
    }
    native
}

/// The `User` section of `sheet` when it holds nothing but the group's title and description, each as the row the files hold (`alt_text::standard_text`) and with a text, in the order the
/// reader makes them: the section `svg:title` and `svg:desc` give, which is no data of the group.
fn alt_text_section(sheet: &Sheet) -> Option<Arc<diacraft_doc::Section>> {
    use diacraft_doc::alt_text::{DESCRIPTION_ROW, SECTION, TITLE_ROW, standard_row, standard_text};
    let section = sheet.sections.iter().find(|s| s.name.as_str() == SECTION)?;
    let text_of = |name: &str| section.rows.iter().find(|r| r.name.as_deref() == Some(name)).and_then(|r| standard_text(r)).filter(|t| !t.is_empty());
    let mut said = diacraft_doc::Section::new(SECTION, None);
    said.rows = [TITLE_ROW, DESCRIPTION_ROW].into_iter().filter_map(|name| text_of(name).map(|t| Arc::new(standard_row(name, t)))).collect();
    (!said.rows.is_empty() && **section == said).then(|| Arc::clone(section))
}

/// Charges what the walks of `sheet` cost, before they are made: each cell, each section, each row of a section (all of them before any is walked) and each cell of each
/// row (a row at a time, so that the count stops at the cap). `false` when the room is not enough.
fn charge_sheet(steps: &mut Steps, sheet: &Sheet) -> bool {
    if !steps.take(1_u64.saturating_add(sheet.cells.len() as u64).saturating_add(sheet.sections.len() as u64)) {
        return false;
    }
    for section in &sheet.sections {
        if !steps.take(1_u64.saturating_add(section.cells.len() as u64).saturating_add(section.rows.len() as u64)) {
            return false;
        }
        for row in section.rows.iter() {
            if !steps.take(row.cells.len() as u64) {
                return false;
            }
        }
    }
    true
}

/// Puts into `named` each `ID` of `groups` that `text` names as `Sheet.<ID>` (in any case): a scan of the bytes, with no copy of the text, and at most ten digits of a
/// number.
fn collect_named(text: &str, groups: &std::collections::HashSet<u32>, named: &mut std::collections::HashSet<u32>) {
    let bytes = text.as_bytes();
    let mut at: usize = 0;
    while let Some(window) = bytes.get(at..at.saturating_add(6)) {
        if window.eq_ignore_ascii_case(b"sheet.") {
            let digits = bytes.get(at + 6..).unwrap_or_default().iter().take(10).take_while(|b| b.is_ascii_digit()).count();
            if let Some(id) = text.get(at + 6..at + 6 + digits).and_then(|d| d.parse::<u32>().ok())
                && groups.contains(&id)
            {
                named.insert(id);
            }
            at += 6;
        } else {
            at += 1;
        }
    }
}

/// The `ID`s of the groups of a page that something names: a `Connect` row, or a formula of any cell of any shape (`Sheet.<ID>`). A group that is named keeps its `ID` in
/// the file (an id is written when another shape names the shape); one that is not takes the number the reader gives it. **Only the `ID`s of groups
/// are kept**, so the set is no bigger than the page's groups whatever the formulas name; every shape, cell, row and `Connect` row is a step, each formula adds a step for
/// each 64 bytes of its text (the scan of it), all charged before the work.
fn named_ids(page: &diacraft_doc::Page, steps: &mut Steps) -> std::collections::HashSet<u32> {
    let mut groups: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut named: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if !steps.take(1) {
            return named;
        }
        if !shape.children.is_empty() {
            groups.insert(shape.id);
            stack.extend(shape.children.iter());
        }
    }
    for c in page.connects.iter() {
        if !steps.take(1) {
            return named;
        }
        if groups.contains(&c.to_sheet) {
            named.insert(c.to_sheet);
        }
    }
    let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if !charge_sheet(steps, &shape.sheet) {
            return named;
        }
        let sections = shape.sheet.sections.iter();
        let cells = shape.sheet.cells.values().chain(sections.flat_map(|s| s.cells.values().chain(s.rows.iter().flat_map(|r| r.cells.values()))));
        for cell in cells {
            if let Some(text) = cell.formula.text() {
                if !steps.take((text.len() / 64) as u64) {
                    return named;
                }
                collect_named(text, &groups, &mut named);
            }
        }
        stack.extend(shape.children.iter());
    }
    named
}

/// How many groups of the page have each name (the empty one is a group with none), in one walk of the page, each group a step.
fn group_name_counts<'a>(page: &'a diacraft_doc::Page, steps: &mut Steps) -> std::collections::HashMap<&'a str, u32> {
    let mut counts: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if !steps.take(1) {
            break;
        }
        if shape.children.is_empty() {
            continue;
        }
        let count = counts.entry(shape.name_u.as_deref().unwrap_or_default()).or_insert(0);
        *count = count.saturating_add(1);
        stack.extend(shape.children.iter());
    }
    counts
}

/// The glue ids of `all` (the side ids the caller gave the groups, by the `ID` of the page and of the group) that the document file can keep: those of a group that is **named, with a name no other
/// group of its page has**, which is the group a `group` entry is keyed by ([`group_entries_of`]). A group whose entry would be found by its place cannot say its sides (a new entry with no key is
/// refused), so its connectors are numbered by the fixed map as every shape's are. Each group of a page that has sides is a step, counted in the save's.
pub(crate) fn keyed_sides(
    doc: &Document,
    all: &crate::write::GroupSides,
    work: &mut crate::write::WriteWork,
) -> Result<crate::write::GroupSides, WriteError> {
    if all.is_empty() {
        return Ok(Arc::clone(all));
    }
    let mut steps = Steps::new(work.step_cap.saturating_sub(work.steps_used()));
    let with_sides: std::collections::HashSet<u32> = all.keys().map(|(page, _)| *page).collect();
    let mut kept: std::collections::HashMap<(u32, u32), [u32; 4]> = std::collections::HashMap::new();
    for page in doc.pages.iter().filter(|p| with_sides.contains(&p.id)) {
        let totals = group_name_counts(page, &mut steps);
        let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().collect();
        while let Some(shape) = stack.pop() {
            if !steps.take(1) {
                break;
            }
            if shape.children.is_empty() {
                continue;
            }
            let name = shape.name_u.as_deref().unwrap_or_default();
            if let Some(sides) = all.get(&(page.id, shape.id)).filter(|_| !name.is_empty() && totals.get(name) == Some(&1)) {
                kept.insert((page.id, shape.id), *sides);
            }
            stack.extend(shape.children.iter());
        }
    }
    let over = steps.over();
    charge(work, &steps)?;
    if over {
        return Err(WriteError::Unsupported(WORDS_STEPS));
    }
    Ok(Arc::new(kept))
}

/// Whether the glue ids the save gives the groups differ from the ones the file's entries say, by the index the caller holds ([`crate::PageShapes::sides`]): the document file is written again then,
/// whatever else of it is the same, so that its entries say what the connectors are numbered by.
fn sides_differ(doc: &Document, elements: &Elements<'_>, work: &crate::write::WriteWork) -> bool {
    let at_of: std::collections::HashMap<u32, usize> = doc.pages.iter().enumerate().map(|(at, page)| (page.id, at)).collect();
    let mut counted: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for ((page, group), ids) in work.sides.iter() {
        let Some(&at) = at_of.get(page) else { continue };
        if elements.page(at).and_then(|(_, held, _)| held.sides(*group)) != Some(*ids) {
            return true;
        }
        *counted.entry(at).or_insert(0) += 1;
    }
    (0..doc.pages.len()).any(|at| elements.page(at).is_some_and(|(_, held, _)| held.sides_count() != counted.get(&at).copied().unwrap_or(0)))
}

/// The `group` entries of one page of `doc`, in the pre-order of the page: a group is found by the page's name (and `nth`, its number among the pages of that name,
/// when it is not the first) and its own `draw:name`. An entry is made **only for a group that holds data of its own, whose `ID` is named by another shape, or that has a
/// link to a master**; the rest are rebuilt by the reader from the markup alone (Spec question 1).
///
/// **The key of an entry is the group's name, which is unique among the page's groups** (review: an entry found by the place of a
/// group among those of its name went to another group when another program reordered, added or took away groups). A group with a name that no other group of the page
/// has is keyed by it and the entry has no `nth`; **a group with no name, or one that another group has, has no key of its own**: its entry has `nth` always (its place
/// among the groups of the name, the old key, which is the marker too), is made only when it holds data, a link to a master or a frame to keep (an `ID` alone is not kept for it), and is
/// written by [`tree`] only when the file holds it already, so that a save never makes an entry that another program can bind to another group (and left out when its data is
/// what the file's markup gives the group, which the reader builds again with no entry: [`from_markup`]). **An entry that holds nothing but what keeps the group's frame is made as the save needs it**
/// ([`holds_a_frame_alone`]; the owner's Q36 (a)): the reader checks a frame and a formula against the group it finds, so an entry bound to another group is told stale.
///
/// **Where to change the rule** if an entry should be made for every group: the test for `named` below. **Cost**: every shape of a page that holds a group is a step; a
/// group's own sheet is charged by its cells, sections, rows and the cells of its rows, twice (the frame is taken out of it, and what is left is compared), before either
/// is walked; all in `steps`, which stops at the save's step cap.
fn group_entries(page: &diacraft_doc::Page, nth: u32, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<El>, WriteError> {
    Ok(group_entries_of(page, nth, steps, gate)?.into_iter().map(|(_, entry)| entry).collect())
}

/// [`group_entries`], each with the `ID` of the group it is for: the item of the group's VSDX data and then its `group` entry, either or both.
fn group_entries_of(page: &diacraft_doc::Page, nth: u32, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<(u32, El)>, WriteError> {
    // A group is a shape with members: nested only inside another, so a page whose top level has none holds none.
    if page.shapes.iter().all(|s| s.children.is_empty()) {
        return Ok(Vec::new());
    }
    let named = named_ids(page, steps);
    let totals = group_name_counts(page, steps);
    // The groups whose frame is not the box of their members, which an entry keeps for a group whose name is its own, by the group: one walk of the page, charged.
    let mut walked = 0u64;
    let off: std::collections::HashMap<*const diacraft_doc::Shape, crate::write::groups::KeptFrame> =
        crate::write::groups::frames_off_box(page, &mut walked, steps.left()).into_iter().map(|f| (std::ptr::from_ref(f.shape), f.frame)).collect();
    if !steps.take(walked) {
        return Ok(Vec::new());
    }
    let mut out: Vec<(u32, El)> = Vec::new();
    let mut by_name: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    // The shapes still to look at, the last first, so that the pre-order of the file is the order of the groups.
    let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().rev().collect();
        let mut attrs: Vec<(String, String)> = vec![("page".to_owned(), page.name.to_string())];
        if nth > 1 {
            attrs.push(("page-nth".to_owned(), nth.to_string()));
        }
        attrs.push(("name".to_owned(), name.to_owned()));
        let keyed = !name.is_empty() && totals.get(name) == Some(&1);
        let forced = gate.stamped.contains(&(page.id, shape.id));
        if named.contains(&shape.id) || linked || forced {
        // The frame of a group whose frame is not the box of its members, or that is turned or flipped on the page (with `turn`): kept for every such group (the owner's
        // Q36 (a)), in the entry its name finds, or for a group whose name is not its own in an entry keyed by its place (`nth`).
        let frame = off.get(&Arc::as_ptr(shape)).copied();
        let sides = if keyed { gate.work.as_deref().and_then(|work| work.sides.get(&(page.id, shape.id)).copied()) } else { None };
        if let Some(sides) = sides {
            attrs.push((crate::write::groups::ATTR_SIDES.to_owned(), crate::write::groups::sides_text(sides)));
        }
        // The VSDX data of the group, keyed as its entry is and stamped by its members' names. The item is paired with the group's `ID`, as the group's entry is.
        if let Some(shell) = super::shell::shape_shell(shape, &diacraft_doc::ShapeType::Group) {
            let keys: Vec<(String, String)> =
                attrs.iter().filter(|(k, _)| matches!(k.as_str(), "page" | "page-nth" | "name" | "nth")).cloned().collect();
            let members = shape.children.iter().map(|c| c.name_u.as_deref().map(str::to_owned));
            out.push((shape.id, super::items::group_item(keys, &shell, members)?));
            crate::write::groups::block_said_into(&shape.sheet, &mut native);
        let held = markers.of(page.id, Some(shape.id));
        // A group with no key of its own keeps an `ID` that a shape names no longer (it would be found by its place): its entry is for data and a link to a master.
        let wanted = if keyed {
            data.is_some() || named.contains(&shape.id) || linked || frame.is_some() || forced || sides.is_some() || !held.is_empty()
            let mut entry = data.unwrap_or_else(|| el("group", Vec::new(), Vec::new()));
        stack.extend(shape.children.iter().rev());
    }
    Ok(out)
}

}

/// The groups of `page` that DiaCraft's document file carries data for, and so need a key of their own, a name no other group of the page has. **The
/// rule is the one [`group_entries_of`] makes an entry by** (the test of its `wanted`, for a group that is named): the engine names a new group only when it needs one, so that a group that
/// holds no data (a `draw:g` the file had with no name, which only its members fill, and that holds the four connection points the reader gives every shape) stays as the file had it. **A
/// group that holds no connection points is data**: the reader gives it the four, and its entry says it has none (a group of a VSDX drawing, a group made in DiaCraft). Every shape, cell,
/// row and formula of the page is a step, charged before the work, within `room`.
pub fn groups_needing_a_key(page: &diacraft_doc::Page, room: u64) -> GroupKeys {
    // As the writer sees the page: with no marker, each of which a group's entry holds.
    let split = crate::delmarkers::take_page(page);
    let (page, markers) = match &split {
        Some((page, markers)) => (page, Some(markers)),
        None => (page, None),
    };
    let mut steps = Steps::new(room);
    let mut ids: std::collections::HashSet<u32> = std::collections::HashSet::new();
    // A page whose top level holds no group holds none.
    if !page.shapes.iter().all(|s| s.children.is_empty()) {
        let named = named_ids(page, &mut steps);
        // A group whose frame is not the box of its members has its frame kept in its entry once it is named.
        let mut walked = 0u64;
        let off: std::collections::HashSet<*const diacraft_doc::Shape> =
            crate::write::groups::frames_off_box(page, &mut walked, steps.left()).into_iter().map(|f| std::ptr::from_ref(f.shape)).collect();
        let _ = steps.take(walked); // An overrun stops the walk below at its first step, and `over` says so.
        let mut stack: Vec<&Arc<diacraft_doc::Shape>> = page.shapes.iter().rev().collect();
        while let Some(shape) = stack.pop() {
            if !steps.take(1) {
                break;
            }
            if shape.children.is_empty() {
                continue;
            }
            stack.extend(shape.children.iter().rev());
            if !charge_sheet(&mut steps, &shape.sheet) {
                break;
            }
            let linked = shape.master.is_some() || shape.master_shape.is_some();
            let carried = super::shell::shape_shell(shape, &diacraft_doc::ShapeType::Group).is_some();
            // As the group will be keyed once it is named: a group with no `Connection` section is given the standard one by the reader, and its entry says it has none.
            let data = !sheet_delta(&shape.sheet, &group_native_of(shape, true, true)).is_empty();
            let framed = off.contains(&Arc::as_ptr(shape));
            let marked = markers.is_some_and(|m| !m.of(page.id, Some(shape.id)).is_empty());
            if linked || carried || data || framed || marked || named.contains(&shape.id) {
                ids.insert(shape.id);
            }
        }
    }
    GroupKeys { ids, steps: steps.used(), over: steps.over() }
}

/// Whether an element this build made for a group is the group's `group` entry, and not the item of its VSDX data, which [`group_entries_of`] makes beside it.
pub(crate) fn is_group_entry(entry: &El) -> bool {
    entry.name.ends_with(":group")
}

/// Whether two lists of nodes (the children of two elements of an entry) say the same, **a number of a cell's value (`V`) being the same when it differs by rounding alone**
/// ([`rounds_to`]). The entry of a group holds the cached values that the box of its members makes (the four side-middle `Connection` rows, `Width*0.5` and its kin), and a
/// move writes the members again: the file read again has a box a few units in the last place from the one the session kept, so the entry of the model is never the entry of
/// the file read again to the bit, and that difference is no data a person gave the group. **`derived`** is for the entry that is left out of the file when the
/// markup gives it: the cached value of a cell that holds a formula, the same formula in both, is not judged at all, since the reader makes it again from the markup it reads (a
/// resize of the group changes it by more than rounding, and the file read again holds the new box's); a cell with no formula, a place the markup gives, is still judged by
/// rounding. **Nothing else is judged by rounding**: a name, a formula, a unit, a text, a number of another attribute and the shape of the tree must be equal. The walk is
/// iterative, takes a step for each node looked at, and gives `false` when the room runs out (the caller's own check then says it in words).
fn same_nodes(a: &[Node], b: &[Node], derived: bool, steps: &mut Steps) -> bool {
    let mut pairs: Vec<(&[Node], &[Node])> = vec![(a, b)];
    while let Some((a, b)) = pairs.pop() {
        if a.len() != b.len() {
            return false;
        }
        for (x, y) in a.iter().zip(b) {
            if !steps.take(1) {
                return false;
            }
            match (x, y) {
                (Node::El(x), Node::El(y)) => {
                    if x.name != y.name || !same_attrs(x, y, derived) {
                        return false;
                    }
                    pairs.push((&x.children, &y.children));
                }
                (x, y) if x == y => {}
                _ => return false,
            }
        }
    }
    true
}

/// Whether the attributes of two elements of one name are the same: each equal, but the `V` of a `Cell`, which is the same number within the rounding of a save.
fn same_attrs(x: &El, y: &El, derived: bool) -> bool {
    let cell = x.name.rsplit(':').next() == Some("Cell");
    // A cell of a formula, when the cached values are not judged: the formula is the cell, and the value follows the cells it names.
    let follows = derived && cell && x.attr("F").is_some() && x.attr("F") == y.attr("F");
    x.attrs.len() == y.attrs.len()
        && x.attrs.iter().zip(&y.attrs).all(|((ka, va), (kb, vb))| ka == kb && (va == vb || (cell && ka == "V" && (follows || rounds_to(va, vb)))))
}

/// Whether the two texts are numbers, finite, that a save holds to be one length: within [`crate::write::lengths::same`] (a trillionth of an inch, and of the size of the
/// number), the rounding of the lengths it writes.
fn rounds_to(a: &str, b: &str) -> bool {
    matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(p), Ok(q)) if p.is_finite() && q.is_finite() && crate::write::lengths::same(p, q))
}

/// Whether the file holds `entry` already: an entry of the same attributes whose children are the same, up to rounding ([`same_nodes`]).
fn holds(held: &[&El], entry: &El, steps: &mut Steps) -> bool {
    held.iter().any(|h| h.attrs == entry.attrs && (h.children == entry.children || same_nodes(&h.children, &entry.children, false, steps)))
}

/// Whether the entries `small` made for the model and for the baseline are the same: each exactly, but the entry of a group, which is the same when its numbers differ by
/// rounding alone ([`same_nodes`]).
fn same_entries(now: Option<Vec<El>>, was: Option<Vec<El>>, steps: &mut Steps) -> bool {
    match (now, was) {
        (None, None) => true,
        (Some(now), Some(was)) => {
            now.len() == was.len()
                && now.iter().zip(&was).all(|(a, b)| {
                    a == b
                        || (is_group_entry(a)
                            && a.name == b.name
                            && crate::write::groups::same_entry_attrs(&a.attrs, &b.attrs)
                            && same_nodes(&a.children, &b.children, false, steps))
                })
        }
        _ => false,
    }
}

/// The number of each page of `doc` among the pages of its name, as the entries of its groups say it (`page-nth`, [`small`]): in the order the reader takes the pages, which is the
/// background pages first, each kind in the order the model has it. A page and a background page of one name are told apart by it, and the groups of each reach the page they were written for.
fn page_nths(doc: &Document) -> Vec<u32> {
    let mut seen: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    let mut numbers: Vec<u32> = vec![1; doc.pages.len()];
    for background in [true, false] {
        for (at, page) in doc.pages.iter().enumerate().filter(|(_, page)| page.background == background) {
            let count = seen.entry(&*page.name).or_insert(0);
            *count = count.saturating_add(1);
            if let Some(slot) = numbers.get_mut(at) {
                *slot = *count;
            }
        }
    }
    numbers
}

    fn page(&self, at: usize) -> Option<(usize, &'a PageShapes, &'a PageShapes)> {
/// The entries with no key of their own (`nth`) that `doc` makes for groups whose data is **what the file's markup gives them**: the drawing as it was read
/// (`base`) has the group on the page that is the model's, in the same element of the page ([`Elements`]), the entry `base` makes for it carries what this one does (its attributes but the key, `page`, `page-nth`,
/// `name` and `nth`, and its children), and no entry of the file as it is (`old`) has the group's name, so none gave it data on the read. Such data is no data of DiaCraft's: the
/// graphic style of a group's `draw:style-name` and the glue points of its own `draw:glue-point`s, which are no frame and no standard `Connection` row ([`group_native`]). The reader
/// builds it again from the markup, so the group needs no entry, and [`tree`] leaves its entry out where it would refuse a new entry with no key: a save that rewrites the file for
/// something else (a window setting turned) is no refusal. A group whose data was changed in DiaCraft is none of these, and its entry is refused as before.
///
/// **Only `group` entries are looked at**: the item of a group's VSDX data, paired with the group's `ID` as its entry is, holds what no markup
/// says, and is never one of these, so a save never leaves it out.
fn from_markup(
    doc: &Document,
    base: &Document,
    elements: &Elements<'_>,
    old: Option<&El>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<El>, WriteError> {
    const KEY: [&str; 4] = ["page", "page-nth", "name", "nth"];
    // The `group` entries of a page's groups: the items beside them are left alone.
    let entries_of = |page: &diacraft_doc::Page, nth: u32, steps: &mut Steps, gate: &mut Gate<'_>| -> Result<Vec<(u32, El)>, WriteError> {
        let mut entries = group_entries_of(page, nth, steps, gate)?;
        entries.retain(|(_, entry)| is_group_entry(entry));
        Ok(entries)
    };
    let mut out: Vec<El> = Vec::new();
    // A drawing with no group has no entry to look at.
    if doc.pages.iter().all(|page| page.shapes.iter().all(|s| s.children.is_empty())) {
        return Ok(out);
    }
    let sc = Sc::empty();
    // The names the file's own entries are for: a group of such a name may have had its data from the file.
    let taken: std::collections::HashSet<&str> = old.map_or_else(Default::default, |o| {
        let sc = sc.enter(o);
        o.elements().filter(|e| sc.enter(e).is(e, "group")).filter_map(|e| e.attr("name")).collect()
    });
    let data = |e: &El| -> Vec<(String, String)> { e.attrs.iter().filter(|(k, _)| !KEY.contains(&k.as_str())).cloned().collect() };
    let (nths, base_nths) = (page_nths(doc), page_nths(base));
    for (at, page) in doc.pages.iter().enumerate() {
        if !steps.take(1) {
            return Ok(out);
        }
        let Some((place, held, fresh)) = elements.page(at) else { continue };
        let Some(base_page) = base.pages.get(place) else { continue };
        let made = entries_of(page, nths.get(at).copied().unwrap_or(1), steps, gate)?;
        if made.iter().all(|(_, entry)| entry.attr("nth").is_none()) {
            continue;
        }
        let read = gate.of_base(|gate| entries_of(base_page, base_nths.get(place).copied().unwrap_or(1), steps, gate))?;
        for (id, entry) in made {
            if entry.attr("nth").is_none() || entry.attr("name").is_some_and(|name| taken.contains(name)) {
                continue;
            }
            if !steps.take(1 + read.len() as u64) {
                return Ok(out);
            }
            // A group the model added has no element in the file, and is no group of it.
            let Some(element) = held.ordinal(id) else { continue };
            let carried = data(&entry);
            if read.iter().any(|(was, r)| {
                fresh.ordinal(*was) == Some(element)
                    && data(r) == carried
                    && (r.children == entry.children || same_nodes(&r.children, &entry.children, true, steps))
            }) {
                out.push(entry);
            }
        }
    }
    Ok(out)
}

/// The entries with no key (`nth`) that `doc` makes for groups of the file whose place among the groups of their name this save moves: the file as it is (`old`) holds, under the place the
/// group had, an entry that says what this one does but for its key, its number and what keeps its frame. Such an entry **follows its group** (the owner's ruling (a), 2026-12-08;  the bullet on names):
/// the same save writes the markup its `nth` counts. Data given anew to a group with no key of its own is still refused ([`tree`]).
fn following(
    doc: &Document,
    base: &Document,
    elements: &Elements<'_>,
    old: Option<&El>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<El>, WriteError> {
    let mut out: Vec<El> = Vec::new();
    let Some(old) = old else { return Ok(out) };
    let sc = Sc::empty();
    let sc = sc.enter(old);
    let number = |e: &El, name: &str| e.attr(name).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1);
    // The file's entries with no key, by the page, the group's name and its number among the groups of that name.
    let mut held: std::collections::HashMap<(&str, u32, &str, u32), &El> = std::collections::HashMap::new();
    for entry in old.elements().filter(|e| sc.enter(e).is(e, "group") && e.attr("nth").is_some()) {
        if !steps.take(1) {
            return Ok(out);
        }
        let key = (entry.attr("page").unwrap_or_default(), number(entry, "page-nth"), entry.attr("name").unwrap_or_default(), number(entry, "nth"));
        held.insert(key, entry);
    }
    if held.is_empty() {
        return Ok(out);
    }
    let (nths, base_nths) = (page_nths(doc), page_nths(base));
    for (at, page) in doc.pages.iter().enumerate() {
        if !steps.take(1) {
            return Ok(out);
        }
        let Some((place, shapes, fresh)) = elements.page(at) else { continue };
        let Some(base_page) = base.pages.get(place) else { continue };
        let mut made = group_entries_of(page, nths.get(at).copied().unwrap_or(1), steps, gate)?;
        made.retain(|(_, entry)| is_group_entry(entry) && entry.attr("nth").is_some());
        if made.is_empty() {
            continue;
        }
        // The number of each group of the page of the file among the groups of its name, by its element: the pre-order of the file, members of groups included.
        let mut was: std::collections::HashMap<u32, (&str, u32)> = std::collections::HashMap::new();
        let mut counts: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        let mut stack: Vec<&Arc<diacraft_doc::Shape>> = base_page.shapes.iter().rev().collect();
        while let Some(shape) = stack.pop() {
            if !steps.take(1) {
                return Ok(out);
            }
            if shape.children.is_empty() {
                continue;
            }
            let name = shape.name_u.as_deref().unwrap_or_default();
            let count = counts.entry(name).or_insert(0);
            *count = count.saturating_add(1);
            if let Some(element) = fresh.ordinal(shape.id) {
                was.insert(element, (name, *count));
            }
            stack.extend(shape.children.iter().rev());
        }
        let key_page = (&*base_page.name, base_nths.get(place).copied().unwrap_or(1));
        for (id, entry) in made {
            let Some(&(name, before)) = shapes.ordinal(id).and_then(|element| was.get(&element)) else { continue };
            let Some(file) = held.get(&(key_page.0, key_page.1, name, before)) else { continue };
            if same_but_key(file, &entry, steps) {
                out.push(entry);
            }
        }
    }
    Ok(out)
}

/// Whether the two group entries say the same but for the key (`page`, `page-nth`, `name`, `nth`), the group's number and what keeps its frame (`id`, `box`, `frame`, `turn` and the cells of
/// its frame): what [`holds_a_frame_alone`] lets a save write anew is no data of the group's.
fn same_but_key(file: &El, entry: &El, steps: &mut Steps) -> bool {
    let attrs = |e: &El| -> Vec<(String, String)> {
        e.attrs
            .iter()
            .filter(|(key, _)| {
                !matches!(key.as_str(), "page" | "page-nth" | "name" | "nth" | "id")
                    && ![crate::write::groups::ATTR_MEMBERS_BOX, crate::write::groups::ATTR_FRAME, crate::write::groups::ATTR_TURN]
                        .contains(&key.as_str())
            })
            .cloned()
            .collect()
    };
    // The children with the frame cells of a sheet left out, and a sheet that then holds nothing too.
    let data = |e: &El| -> Vec<Node> {
        e.children
            .iter()
            .filter_map(|node| match node {
                Node::El(child) if child.name.ends_with(":sheet") => {
                    let mut child = child.clone();
                    child.children.retain(|n| {
                        !matches!(n, Node::El(cell) if cell.name.ends_with(":Cell") && cell.attr("N").is_some_and(|name| GROUP_FRAME.contains(&name)))
                    });
                    (!child.children.is_empty()).then_some(Node::El(child))
                }
                other => Some(other.clone()),
            })
            .collect()
    };
    let (a, b) = (data(file), data(entry));
    attrs(file) == attrs(entry) && (a == b || same_nodes(&a, &b, false, steps))
}

/// Whether the entry of a group says something a flat drawing cannot keep: a cell or a section the group holds beyond what the reader makes of its markup, or one it lacks that
/// the markup gives. **The standard `Connection` section gone is not one**: the reader gives every `draw:g` the four standard rows, and a group made in DiaCraft holds none, so
/// the entry of every such group says the section is gone and the flat file reads back with the four, as it always has; that is a difference of what a new group starts with, and no data a person gave.
/// The attributes of the entry (`id`, the links to a master) are no data here: an `ID` is written as the group's `draw:id` when another shape names it, and a master link is the document's, whose
/// change a flat save refuses in its own words.
fn flat_cannot_keep(entry: &El) -> bool {
    let connection = names::Gone::Section(diacraft_doc::SectionKey::new("Connection", None));
    !entry.children.is_empty()
        || entry.attr("gone").is_some_and(|tokens| tokens.split(' ').filter_map(names::Gone::parse).any(|gone| gone != connection))
}

/// The first group of `doc` whose entry holds data that the markup does not give it, which a flat drawing cannot keep: `None` when every group holds what its markup gives it
/// (what the reader builds again from the file, as [`from_markup`] finds for a package) and no more. **The same entries a package writes** are made for the model and for the baseline, the entry of
/// a group of the model is the baseline's when it holds what the baseline's does (the same attributes and the same sheet, its numbers up to rounding and a cell of a formula by its formula: a
/// group moved or resized is the group the file has), and the group is looked for by the element it is in the file ([`Elements`]: the `ID` of a group of the model is not the one the file
/// read again gives it once a shape was put elsewhere), so that a group the baseline lacks (a new one) holds data when its entry does. A walk that is
/// asked for more steps than it has stops, and the caller's check says so in words.
fn flat_group_data(
    doc: &Document,
    base: &Document,
    elements: &Elements<'_>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
    figures: &crate::write::GroupFigures,
) -> Result<Option<El>, WriteError> {
    // The key, and the frame a package's entry keeps, which is no data here: a flat drawing keeps no frame, and its save says so in its note.
    const KEY: [&str; 8] = [
        "page",
        "page-nth",
        "name",
        "nth",
        crate::write::groups::ATTR_MEMBERS_BOX,
        crate::write::groups::ATTR_FRAME,
        crate::write::groups::ATTR_TURN,
        crate::write::groups::ATTR_SIDES,
    ];
    let data = |e: &El| -> Vec<(String, String)> { e.attrs.iter().filter(|(k, _)| !KEY.contains(&k.as_str())).cloned().collect() };
    let (nths, base_nths) = (page_nths(doc), page_nths(base));
    gate.flat_check = true;
    for (at, page) in doc.pages.iter().enumerate() {
        if !steps.take(1) {
            return Ok(None);
        }
        let mut walked = 0u64;
        gate.face_said = crate::write::groups::said_by_faces(page, figures, &mut walked, steps.left());
        if !steps.take(walked) {
            return Ok(None);
        }
        let mut made = group_entries_of(page, nths.get(at).copied().unwrap_or(1), steps, gate)?;
        gate.face_said.clear();
        made.retain(|(_, entry)| is_group_entry(entry) && flat_cannot_keep(entry));
        if made.is_empty() {
            continue;
        }
        // The page of the file that this page is, with the two indexes' entries for it; a page the file lacks has no group of it.
        let pair = elements.page(at);
        let mut read = match pair.and_then(|(place, ..)| base.pages.get(place).map(|p| (p, base_nths.get(place).copied().unwrap_or(1)))) {
            Some((base_page, base_nth)) => gate.of_base(|gate| group_entries_of(base_page, base_nth, steps, gate))?,
            None => Vec::new(),
        };
        read.retain(|(_, entry)| is_group_entry(entry));
        // The baseline's entries by the element of their group, made once (a step each), so that each entry of the model is looked for among the few that share its element and the work
        // follows the number of groups and not its square.
        if !steps.take(read.len() as u64) {
            return Ok(None);
        }
        let mut by_element: std::collections::HashMap<u32, Vec<&El>> = std::collections::HashMap::new();
        if let Some((_, _, fresh)) = pair {
            for (was, r) in &read {
                if let Some(element) = fresh.ordinal(*was) {
                    by_element.entry(element).or_default().push(r);
                }
            }
        }
        for (id, entry) in made {
            let same_element =
                pair.and_then(|(_, held, _)| held.ordinal(id)).and_then(|element| by_element.get(&element)).map_or(&[][..], Vec::as_slice);
            if !steps.take(1 + same_element.len() as u64) {
                return Ok(None);
            }
            let carried = data(&entry);
            let markup = same_element
                .iter()
                .any(|r| data(r) == carried && (r.children == entry.children || same_nodes(&r.children, &entry.children, true, steps)));
            if !markup {
                return Ok(Some(entry));
            }
        }
    }
    Ok(None)
}

/// Refuses in words the save of a flat drawing in which a group holds data of its own that the markup does not give it, and that a flat file has no place for: a package keeps a
/// group's data in the document file's `group` entries, and a flat drawing has no document file (DiaCraft's own data is one element, and no more). The save wrote none of it and
/// said no edit was made, so the change was lost without a word. The cost is counted in the save's steps, and only a drawing with a group pays it ([`flat_group_data`]).
pub(crate) fn refuse_flat_group_data(doc: &Document, base: &Document, elements: &Elements<'_>, work: &mut WriteWork) -> Result<(), WriteError> {
    // A marker at a page's top level rides in the page's entry, which a flat drawing has none of (R28 item 7): one that the file does not hold is refused. (A group's markers are in its entry,
    // looked at below, and those of a shape written as one element are in its own style.)
    for (at, page) in doc.pages.iter().enumerate() {
        let was = elements.page(at).and_then(|(place, ..)| base.pages.get(place)).map_or(&[][..], |p| work.base_del_markers.of(p.id, None));
        if work.del_markers.of(page.id, None) != was {
            return Err(WriteError::Unsupported(WORDS_FLAT_MARKER));
        }
    }
    // A drawing with no group has no entry to look at.
    if doc.pages.iter().all(|page| page.shapes.iter().all(|s| s.children.is_empty())) {
        return Ok(());
    }
    let mut steps = Steps::new(work.step_cap.saturating_sub(work.steps_used()));
    // The entries are compared as two models are, which holds no memory of the save's room (`Gate::comparing`).
    let figures = std::sync::Arc::clone(&work.figures);
    let mut gate = Gate { markers: Arc::clone(&work.del_markers), base_markers: Arc::clone(&work.base_del_markers), ..Gate::comparing() };
    let found = flat_group_data(doc, base, elements, &mut steps, &mut gate, &figures);
    charge(work, &steps)?;
    match found? {
        None => Ok(()),
        Some(entry) => {
            let number = |attr: &str| entry.attr(attr).and_then(canonical_u32).unwrap_or(1);
            Err(WriteError::FlatGroup {
                page: entry.attr("page").unwrap_or_default().to_owned(),
                page_nth: number("page-nth"),
                name: entry.attr("name").unwrap_or_default().to_owned(),
                nth: number("nth"),
            })
        }
    }
}

/// The tree of the file for `doc`: `old` with the children this build writes taken out and the ones for `doc` put in, so that what `old` holds that this
/// build does not know is kept where it was. `None` when there is nothing to write and nothing was kept. `markup` holds the entries with no key whose data the file's markup gives
/// ([`from_markup`]).
fn tree(
    old: Option<&El>,
    doc: &Document,
    native: &Native,
    (markup, moved): (&[El], &[El]),
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Option<El>, WriteError> {
    let all = children(doc, native, steps, gate)?;
    let sc = Sc::empty();
    // An entry with no key of its own (`nth` says so: [`group_entries`]) is written only when the file holds it already: a new one would be found by the place of its group. One whose
    // data the markup gives and that the file does not hold is left out: the reader builds that data again with no entry. The item of a group's VSDX data
    // is no `group` entry, and is written whenever it is made.
    // One the file holds for the group under another place follows it (`moved`, [`following`]).
    let mut held: Vec<&El> = old.map_or_else(Vec::new, |o| {
        let sc = sc.enter(o);
        o.elements().filter(|e| sc.enter(e).is(e, "group") && e.attr("nth").is_some()).collect()
    });
    held.extend(moved);
    let mut wanted: Vec<El> = Vec::new();
    for entry in all {
        if entry.attr("nth").is_some() && entry.attr("page").is_some() && is_group_entry(&entry) {
            if !steps.take(1 + held.len() as u64 + markup.len() as u64) {
                return Err(WriteError::Unsupported(WORDS_STEPS));
            }
            // An entry the file holds is the entry of the model when its numbers differ by rounding alone (a group moved since).
            //
            // **An entry that holds nothing but what keeps a group's frame is new or changed as the save makes it** (the owner's Q36 (a)): the group is found by its place, and the reader checks the
            // frame against the group it finds there before it is put on it.
            if !holds_a_frame_alone(&entry) && !holds(&held, &entry, steps) {
                if markup.iter().any(|m| m.attrs == entry.attrs && m.children == entry.children) {
                    continue;
                }
                // The refusal names the group, so that a person can find it and name it.
                let number = |attr: &str| entry.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1);
                return Err(WriteError::Group {
                    page: entry.attr("page").unwrap_or_default().to_owned(),
                    page_nth: number("page-nth"),
                    nth: number("nth"),
                    why: WORDS_UNKEYED_ENTRY,
                });
            }
        }
        wanted.push(entry);
    }
    let mut root = match old {
        // The root says the version of what is written: the masters and the sheets of the entries below it are this build's, whatever number the file had (a file of another
        // version keeps the children this build does not know, as the file had them, under the number of the version that holds them now).
        Some(old) => {
            let mut root = old.clone();
            for (k, v) in &mut root.attrs {
                if k == "version" {
                    VERSION.clone_into(v);
                }
            }
            root
        }
        None => El {
            name: format!("{}:document", body::P),
            attrs: vec![(format!("xmlns:{}", body::P), names::URN.to_owned()), ("version".to_owned(), VERSION.to_owned())],
            children: Vec::new(),
        },
    };
    let sc = sc.enter(&root);
    let first_known = root.children.iter().position(|n| matches!(n, Node::El(e) if is_known(&sc, e)));
    root.children.retain(|n| !matches!(n, Node::El(e) if is_known(&sc, e)));
    let at = first_known.unwrap_or(root.children.len()).min(root.children.len());
    let tail = root.children.split_off(at);
    root.children.extend(wanted.into_iter().map(Node::El));
    root.children.extend(tail);
    let holds = root.children.iter().any(|n| matches!(n, Node::El(_)));
    Ok(holds.then_some(root))
}

/// Whether a group's entry holds nothing but what keeps its frame (the owner's Q36 (a)) or its number: its `box`, `frame` and `turn`, its `id`, and a sheet of formulas of its
/// frame and pose cells. A group with no key of its own may be given such an entry, keyed by its place (`nth`): the reader puts a frame or a formula over the group it finds there only where it agrees
/// with the box of its members, and an `ID` that a formula names is the group's by its place among those of its name, as every shape's number is by its place in the file.
fn holds_a_frame_alone(entry: &El) -> bool {
    let frame_cells = |sheet: &El| {
        sheet.name.ends_with(":sheet")
            && sheet.children.iter().all(|node| {
                matches!(node, Node::El(cell) if cell.name.ends_with(":Cell") && cell.attr("N").is_some_and(|name| GROUP_FRAME.contains(&name)))
            })
    };
    let said = |key: &str| {
        matches!(key, "page" | "page-nth" | "name" | "nth" | "id")
            || [crate::write::groups::ATTR_MEMBERS_BOX, crate::write::groups::ATTR_FRAME, crate::write::groups::ATTR_TURN].contains(&key)
    };
    // Its deleted-member markers are no data another program could bind to another group's members: a marker is never a reason to refuse a save (item 5).
    let marker = |node: &Node| matches!(node, Node::El(e) if e.name.ends_with(":marker"));
    (entry.attr(crate::write::groups::ATTR_FRAME).is_some() || entry.attr("id").is_some() || !entry.children.is_empty())
        && entry.attrs.iter().all(|(key, _)| said(key))
        && entry.children.iter().filter(|node| !marker(node)).all(|node| matches!(node, Node::El(sheet) if frame_cells(sheet)))
}

fn is_known(sc: &Sc, e: &El) -> bool {
    let csc = sc.enter(e);
    KNOWN.iter().any(|k| csc.is(e, k))
}

/// Whether the model holds what the baseline held of everything the file carries. **No tree is built to find out**: the masters, themes, colours and data are
/// compared as models (a value comparison that costs no allocation), the entries for the sheets and the pages as the small elements they are.
fn same(
    doc: &Document,
    base: &Document,
    native: &Native,
    after: &Native,
    drop_macros: bool,
    (markers, base_markers): (&Arc<Markers>, &Arc<Markers>),
    steps: &mut Steps,
) -> bool {
    let themes = |d: &Document| -> Vec<(Arc<str>, Arc<[u8]>)> { d.themes.iter().map(|t| (Arc::clone(&t.part), Arc::clone(&t.bytes))).collect() };
    doc.masters == base.masters
        && doc.colors == base.colors
        && doc.diacraft == base.diacraft
        && windows_of(doc) == windows_of(base)
        && doc.snap_words() == base.snap_words()
        && crate::write::newstyles::styles_same(doc, base)
        && themes(doc) == themes(base)
        && super::items::same(doc, base, drop_macros)
        && same_entries(
            small(doc, after, steps, &mut Gate { markers: Arc::clone(markers), ..Gate::comparing() }).ok(),
            small(base, native, steps, &mut Gate { markers: Arc::clone(base_markers), ..Gate::comparing() }).ok(),
            steps,
        )
}

/// Whether a style sheet of `doc` holds ODF data in a form of an earlier version that 1.4 refuses (`odf14`, the forms the save worked out before it wrote anything) or a font size of 0: the model
/// writer writes it in 1.4's form, and carries the source's.
fn holds_older(doc: &Document, work: &crate::write::WriteWork) -> bool {
    work.odf14.iter().any(Option::is_some) || doc.styles.iter().any(|s| crate::write::runs::holds_zero_size(&s.sheet))
}

/// The windows part a model holds, which the file carries whole.
fn windows_of(doc: &Document) -> Option<&diacraft_doc::RawElement> {
    doc.vsdx.as_ref().and_then(|held| held.windows.as_deref())
}

/// Adds what a walk of the model took to the save's steps, and refuses the save when the walk asked for more than the cap had left (it stopped there).
fn charge(work: &mut crate::write::WriteWork, steps: &Steps) -> Result<(), crate::write::WriteError> {
    work.cells_compared = work.cells_compared.saturating_add(steps.used());
    if steps.over() {
        // One step past the cap, so that the save's own check says it in its own words.
        work.cells_compared = work.cells_compared.saturating_add(1);
    }
    work.check_steps()
}

/// The change a save makes to the file, or `None` when the model holds what the baseline held. `old` is the file as the package has it, `base` the model
/// the package reads as, `elements` which page and which shape of it each of the model's is, and `native` what its native markup alone gives. **The cost is counted**: the bytes of the file read, and of the file made, are
/// charged to `work` (the save's own caps), and a file past [`MOST_BYTES`] is refused before it is parsed.
pub(crate) fn plan(
    doc: &Document,
    base: &Document,
    native: &Native,
    (elements, masters): (&Elements<'_>, &crate::write::Entries),
    old: Option<&[u8]>,
    limits: &crate::Limits,
    work: &mut crate::write::WriteWork,
) -> Result<Option<Change>, crate::write::WriteError> {
    let after = native.after(doc, elements.st, masters);
    let mut steps = Steps::new(work.step_cap.saturating_sub(work.steps_used()));
    // A style of an earlier ODF version's form is written in 1.4's on the model path, and its source's form rides here, whatever else the document file holds.
    let unchanged = same(doc, base, native, &after, work.drop_macros, (&work.del_markers, &work.base_del_markers), &mut steps)
        && !(work.model_path && holds_older(doc, work))
        // A group the save puts an `ID` on is written in its entry, whether or not the entries of the model and the baseline's are the same.
        && work.stamped_groups.is_empty()
        // Groups whose rows are numbered by their sides say them in their entries, so that the connectors of the file are read as they were written.
        && !sides_differ(doc, elements, work);
    charge(work, &steps)?;
    if unchanged {
        return Ok(None);
    }
    let words = WriteError::Unsupported;
    if old.is_some_and(|b| b.len() > MOST_BYTES) {
        return Err(words("a document file of more than 64 MiB (it is not written again)"));
    }
    if let Some(bytes) = old {
        work.charge_copy(bytes.len(), limits)?;
    }
    let old_tree = old.and_then(|bytes| {
        let mut scan = diacraft_container::Work::default();
        let parsed = diacraft_container::xml::parse_counted(bytes, &parse_limits(limits), &mut scan).ok()?;
        Sc::empty().enter(&parsed).is(&parsed, "document").then_some(parsed)
    });
    let mut steps = Steps::new(work.step_cap.saturating_sub(work.steps_used()));
    // What a read of the file has left of its items for the document file: the reader's, less what the rest of the file costs it (what the read of the file as it is cost, less what its
    // document file cost). The file made is read, as the reader reads it, within that.
    let mut rest = work.baseline_read.items.saturating_sub(work.baseline_read.docfile_items);
    // A package that has no document file gains the manifest row that lists it, which the reader keeps in the model and charges.
    if old.is_none() {
        rest = rest.saturating_add(MANIFEST_ROW_ITEMS);
    }
    // The walk that maps the links to the style sheets when one is not at its place (`styleids.rs`): a visit for each page and each shape, which a document of the markup
    // alone (the check's) has not got to charge.
    let moved = doc.styles.iter().enumerate().any(|(at, s)| u32::try_from(at).ok() != Some(s.id));
    let walk = if moved { (doc.pages.len() as u64).saturating_add(work.model_shapes) } else { 0 };
    let check = ReadCheck { doc, after: &after, room: (limits.max_items as u64).saturating_sub(rest), walk };
    // The trees are made, and written, while the save holds the memory they take; it is given back when the bytes are made.
    let stamped = work.stamped_groups.clone();
    let mut gate = Gate::new(work);
    gate.stamped = stamped;
    // The entries with no key whose data is the markup's own, which the file leaves out, are found first.
    let made = from_markup(doc, base, elements, old_tree.as_ref(), &mut steps, &mut gate)
        .and_then(|markup| Ok((markup, following(doc, base, elements, old_tree.as_ref(), &mut steps, &mut gate)?)))
        .and_then(|(markup, moved)| tree(old_tree.as_ref(), doc, &after, (&markup, &moved), &mut steps, &mut gate))
        .and_then(|now| now.map(|root| written(root, limits, &check)).transpose());
    gate.release();
    charge(work, &steps)?;
    match made? {
        None => Ok(old.is_some().then_some(Change::Remove)),
        Some((bytes, nodes)) => {
            work.docfile_items = nodes;
            work.charge_copy(bytes.len(), limits)?;
            Ok(Some(Change::Write(bytes)))
        }
    }
}

/// The file for the tree `root`: its bytes, and the items of the tree. **A file the reader would refuse is refused in words and never written**: no value past what the
/// parser holds in an attribute, no more nodes than the reader's trees may have, no deeper than the reader parses the file, no more bytes than a part of the package may be, and no
/// more items than the reader has left to read it with ([`ReadCheck`]).
fn written(mut root: El, limits: &crate::Limits, check: &ReadCheck<'_>) -> Result<(Vec<u8>, u64), WriteError> {
    let words = WriteError::Unsupported;
    let (widest, nodes, depth) = measure(&root);
    if widest > limits.container.xml.max_attr_bytes {
        return Err(words("a document file with a name or a value too long for an attribute of the file"));
    }
    if nodes > limits.max_read_xml_nodes.min(limits.container.xml.max_nodes) {
        return Err(words("a document file with more elements than the reader holds"));
    }
    if depth > parse_limits(limits).max_depth.min(diacraft_container::limits::XML_DEPTH_CEILING) {
        return Err(words("a document file nested deeper than the reader parses it"));
    }
    let bytes = diacraft_container::xml::to_bytes(&root, &[], &[], true).map_err(|_| words("a document file with a character XML cannot hold"))?;
    if bytes.len() > MOST_BYTES {
        return Err(words(WORDS_MORE_THAN_THE_FILE_HOLDS));
    }
    // The package the reader reads holds no part of more bytes than the container's cap, which a caller may lower.
    if bytes.len() as u64 > limits.container.max_part_bytes {
        return Err(WriteError::Limit {
            what: "bytes in DiaCraft's document file (the most a part of the package may be)",
            max: limits.container.max_part_bytes,
        });
    }
    check.reads(&mut root, bytes.len(), limits)?;
    Ok((bytes, nodes as u64))
}

/// What the reader says to the file a save is about to write, asked before it is written (the report, concern 5: a model of masters that passed the writer's
/// node check was a file the reader refused for its items, so a save could write what DiaCraft could not open again).
struct ReadCheck<'a> {
    doc: &'a Document,
    after: &'a Native,
    /// The items a read of the file has left for the document file.
    room: u64,
    /// The items the reader charges for the walk of the pages' shapes that maps their links to the style sheets, which the document of the markup alone does not hold the shapes of.
    walk: u64,
}

/// The longest attribute name or value, in bytes, the number of items (elements, attributes and text nodes) of a tree, and its depth (the root is 1), walked with a stack of
/// its own.
fn measure(root: &El) -> (usize, usize, usize) {
    let (mut widest, mut nodes, mut deepest) = (0usize, 0usize, 0usize);
    let mut stack: Vec<(&El, usize)> = vec![(root, 1)];
    while let Some((e, depth)) = stack.pop() {
        deepest = deepest.max(depth);
        nodes = nodes.saturating_add(1).saturating_add(e.attrs.len());
        for (k, v) in &e.attrs {
            widest = widest.max(k.len()).max(v.len());
        }
        for n in &e.children {
            match n {
                Node::El(child) => stack.push((child, depth.saturating_add(1))),
                _ => nodes = nodes.saturating_add(1),
            }
        }
    }
    (widest, nodes, deepest)
}

mod styleids;
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use styleids::map_links;

#[cfg(test)]
mod codec_tests;

#[cfg(test)]
mod tests {
    use super::*;
    fn groups_of(page: &Page, nth: u32, steps: &mut Steps) -> Vec<El> {
    fn sheet_with(cells: &[(&str, &str)]) -> Arc<Sheet> {
    fn native_page(id: u32, sheet: Arc<Sheet>) -> NativePage {
    fn document(id: u32, name_u: Option<&str>, sheet: Arc<Sheet>) -> Document {
        let other =
            Native { sheet: sheet_with(&[("A", "1")]), pages: vec![native_page(4, sheet_with(&[]))], styles: Vec::new(), ..Native::default() };
        assert_eq!(one, other);
    }
        assert_eq!(
            entries.iter().filter(|e| e.attr("root").is_some()).count(),
            1,
            "the root's sheet differs from the package's here, and is carried"
        );
    /// A document that holds one master called `name`, against one that holds nothing: a save has a file to write.
    fn with_master(name: &str) -> Document {
    fn planned(doc: &Document, old: Option<&[u8]>, limits: &crate::Limits) -> Result<Option<Change>, crate::write::WriteError> {
    fn refused_for(r: &Result<Option<Change>, crate::write::WriteError>, words: &str) -> bool {
    fn four_rows(name: &str) -> diacraft_doc::Section {
        a.sections.len() == b.sections.len()
            && a.sections.iter().zip(b.sections.iter()).all(|(x, y)| x.rows.len() == y.rows.len() && x.name == y.name)
    }
    /// A page of groups, one for each of `names` (a group of id 10, 20, ... holding a shape of the next id), each with the cell `Cost` when `cost` says so.
    fn page_of_groups(names: &[Option<&str>], cost: Option<&str>) -> Page {
    /// The review: an entry is keyed by the name of its group when no other group of the page has it (no `nth`); one whose group has no name, an empty
        assert_eq!(
            nested,
            [pair("A", None), pair("B", Some("1")), pair("B", Some("2"))],
            "the inner group has the name of the second: neither is keyed"
        );
    }

        assert!(
            matches!(tree_of(Some(&held), &changed), Err(WriteError::Group { why: WORDS_UNKEYED_ENTRY, .. })),
            "an entry that changed is a new one"
        );
    /// The merge: the item of a group's VSDX data is paired with the group's `ID`, as the group's entry is, and comes
        let written =
            tree(None, &doc, &native, (&with_item, &[]), &mut Steps::new(u64::MAX), &mut Gate::none()).unwrap().expect("a file for the item");
        Arc::make_mut(&mut reader.sheet)
            .cells
            .insert(CellName::new("Cost"), Cell::with_formula("Sheet.10!X+Sheet.20!X", Some(Value::from_text("1"))));
    /// The survivors of the mutation run of the fix round: the check of the entries with no key costs a step and one more for each entry the file holds already, for each
    /// `Connect` row is a step, charged before it is looked at (the look at the groups whose frame an entry keeps has none for them since the owner's Q36 (a): a glued group keeps its frame).
}

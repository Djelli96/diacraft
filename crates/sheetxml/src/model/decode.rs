//! Decoding: the trees of the vocabulary (`vocab.rs`) back to the model, within a [`Budget`].
//!
//! **Charged before it is stored.** Every element costs one item and each attribute one; a text, a name or a kept string costs its bytes; a
//! formula costs [`FORMULA_NODE_BYTES`] a node of its parse, which is limited to what is left; a picture costs the size its record states, before it is
//! fetched; each shape counts against the model's shape cap and its depth against the depth cap before anything is built for it. A cap of the model is
//! checked where the thing it counts is made, so that a model past one is never built, and the finished document is checked once more
//! ([`Document::check_limits`]), as the readers of both formats do.
//!
//! **Unknown content** (the design's 1.4). An attribute or an element that the vocabulary does not have, or that is in another namespace, is what a newer
//! build wrote. It is kept on the object it sat in, in that object's `native` slot (`ext.native`), as the attributes as written and the elements as kept
//! elements, each with the namespace declarations its names use, and each node with the number of known child elements that came before it: so that
//! it is written back, at the same place, by the same codec ([`Encoder::native_end`](super::encode::Encoder)). A record that has no slot (a colour
//! entry, a part, a relationship, a content-type row, a custom property, a definition, a held value) keeps its unknown content in the native slot of the
//! nearest object that has one, under the record's kind and key (NP7). Content that has no place at all (an attribute of a text marker, a long field of a
//! name this build does not know) is counted, and one note, [`DecodeNote::Unknown`], says how many.
//!
//! **Not recursive but for shapes.** A kept element is copied with a stack of its own (`kept.rs`), and so is an unknown one. The shape tree recurses one
//! small frame a level, to the model's cap of 200, and the depth is checked before the frame is made.

use std::borrow::{Borrow, Cow};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

    Cell, CellExtra, CellName, Cells, ColorEntry, Connect, Connects, DocProps, Document, Ext, FaceName, ForeignData, FormulaSlot, INHERIT_MARKER,
    Kept, Links, MAX_CELLS_PER_CONTAINER, MAX_COLOR_ENTRIES, MAX_MASTERS, MAX_NAME_BYTES, MAX_PAGES, MAX_PARTS, MAX_ROWS_PER_SECTION,
    MAX_SECTIONS_PER_SHEET, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, MAX_STYLES, Master, Media, NO_FORMULA_MARKER, Page, Part, Passthrough, RawAttrs,
    RawElement, RawNode, Row, Rows, Section, SectionName, Shape, ShapeList, ShapeType, Sheet, Style, Text, TextPart, Theme, Value, VsdxHeld,
};
use diacraft_sort::SharedSort as _;

use super::cost::{
    ATTR_BYTES, ATTR_PAIR_BYTES, PLACED_BYTES, RAW_NODE_BYTES, TEXT_PART_BYTES, UNKNOWN_ATTR_BYTES, UNKNOWN_COMMENT_BYTES, UNKNOWN_ELEMENT_BYTES,
    UNKNOWN_PI_BYTES, UNKNOWN_TEXT_BYTES, cells_bytes, element_bytes, order_bytes, push_bytes, text_bytes, tree_text_bytes, vec_bytes,
};
use super::encode::MAX_KEPT_DEPTH;
use super::escape::{ATTR_WRITTEN_MAX, attr_written_len, base64_string, comment_writable, pi_writable};
use super::kept::Rest;
use super::share::{Def, Defs, Made, SHARE_ENTRY_BYTES, SHARED_REF_BYTES, Share, Sharing, Unit};
use super::stamp::{Stamp, stamp_of_bytes};
use super::unitfp::fingerprint;
use super::vocab::{at, el};
use super::{
    BlobId, BlobRecord, BlobSource, Budget, CodecError, DecodeNote, FORMAT_PART_ITEMS, FORMULA_NODE_BYTES, OPEN_ELEMENT_ITEMS, OPEN_PART_BYTES,
    PREFIX, PartLists, PartSource, URN,
};
use crate::ns::{MAX_PREFIXES_PER_ELEMENT, Scope, Vocabulary, frame_bytes};
use crate::orders::Orders;
use crate::price::ORDER_ENTRY_BYTES;

macro_rules! fragment {
    ($(#[$doc:meta])* $name:ident, $method:ident, $ret:ty) => {
        $(#[$doc])*
        pub fn $name(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<$ret, CodecError> {
            let mut dec = Dec::new(budget, notes, blobs);
            let sc = fragment_scope(&mut dec, el)?;
            let out = dec.$method(el, &sc)?;
            finish(dec)?;
            Ok(out)
        }
    };
}

fragment!(
    /// A style, from the element [`encode_style`](super::encode_style) made, within `budget`.
    decode_style,
    style,
    Style
);
fragment!(
    /// A sheet, from the element [`encode_sheet`](super::encode_sheet) made, within `budget`.
    decode_sheet,
    sheet,
    Sheet
);


/// The children of which an element holds at most one, by local name: a second is not read (see [`Dec::children`]).
const ONCE: [&str; 19] = [
    el::PROPS,
    el::SHEET,
    el::SOLUTION,
    el::SHAPE_DATA_SETS,
    el::VSDX_HELD,
    el::EXT,
    el::FOREIGN,
    el::TEXT,
    el::PICTURE,
    el::MANIFEST,
    el::PROPS_REST,
    el::EXTRA,
    el::SETTINGS,
    el::META,
    el::DRAWING_PAGE_STYLE,
    el::MASTER_PAGE_ATTRS,
    el::LAYOUT_PROPS,
    el::UNITS,
    el::UNMAPPED,
];


pub(super) type NextChild<'k> = dyn FnMut(&mut Dec<'_>) -> Result<Option<Cow<'k, El>>, CodecError> + 'k;

/// What reads the fields an `s` child of an element holds, for a part read as a stream: the child, and the scope inside it.
pub(super) type LongField<'a> = dyn FnMut(&mut Dec<'_>, &El, &Scope<Ours>) -> Result<(), CodecError> + 'a;
pub(super) struct ChildLoop {
    known: u32,
    seen: [bool; ONCE.len()],
}

impl ChildLoop {
    pub(super) fn new() -> ChildLoop {
        ChildLoop { known: 0, seen: [false; ONCE.len()] }
    }
}
    notes: usize,
    blobs: u64,
    keyed: (usize, usize),
}

pub(crate) struct Dec<'b> {
    pub(super) budget: &'b mut Budget,
    pub(super) records: Option<Arc<HashMap<u32, BlobRecord>>>,
    pub(super) kept_blobs: BTreeMap<u32, (String, Arc<[u8]>)>,
    unknown: u64,
    /// (NP7). The owner (the document, a shape, a row) takes them into its native slot when it is done.
    pub(super) keyed: KeyedList,
    /// The sheets and sections read so far, so that an equal one is the copy of the first ([`super::share`]).
    share: Share,
pub(super) struct KeyedList {
    /// The kept elements, named by kind and key (NP7).
    pub(super) entries: Vec<RawElement>,
    pub(super) fn mark(&self) -> (usize, usize) {
    pub(super) fn rollback(&mut self, mark: (usize, usize)) {
    pub(super) fn first(&mut self, kind: &str, key: &str) -> bool {
        let h = super::stamp::Digest::new("keyed").text(kind).text(key).finish().0;
/// A unit of a sheet that the decoder can read: a sheet or a section.
pub(super) trait DecodeUnit: Sized {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Self, CodecError>;
}

impl DecodeUnit for Sheet {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Sheet, CodecError> {
        dec.sheet(e, sc)
    }
}

impl DecodeUnit for Section {
    fn decode(dec: &mut Dec<'_>, e: &El, sc: &Scope<Ours>) -> Result<Section, CodecError> {
        dec.section(e, sc)
    }
}

    }
}

pub(super) fn limit(what: &'static str, max: usize) -> CodecError {
    CodecError::Limit { what, max: u64::try_from(max).unwrap_or(u64::MAX) }
}

pub(super) fn set_native<T: Default + Clone + PartialEq>(slot: &mut Ext<T>, native: Kept) {
    pub(super) fn part(&self) -> &'static str {
        self.part
    }

    fn begin_part(&mut self, part: &'static str) {
    pub(super) fn saw_unknown(&mut self) {
        self.unknown = self.unknown.saturating_add(1);
    }

    pub(super) fn bad(&self, why: &'static str) -> CodecError {
    pub(super) fn push_kept(&mut self, list: &mut Passthrough, after: u32, node: RawNode) -> Result<(), CodecError> {
    pub(super) fn push_attr(&mut self, raw: &mut RawAttrs, name: &str, value: &str) -> Result<(), CodecError> {
    pub(super) fn charge_children(&mut self, n: usize) -> Result<(), CodecError> {
    /// prefixes than [`MAX_PREFIXES_PER_ELEMENT`] is refused before anything is made of them: a frame is a table of the prefixes,
    /// and a part of millions of them was 337 bytes each of memory that no charge had paid for.
    pub(super) fn enter(&mut self, sc: &Scope<Ours>, e: &El) -> Result<Scope<Ours>, CodecError> {
    pub(super) fn unknown_el(&mut self, e: &El) -> Result<(), CodecError> {
    fn flush_pending(&mut self) {
    pub(super) fn fields<F>(&mut self, e: &El, sc: &Scope<Ours>, mut apply: F) -> Result<(), CodecError>
    pub(super) fn element_text(&mut self, e: &El) -> Result<String, CodecError> {
    pub(super) fn u32(&self, text: &str) -> Result<u32, CodecError> {
    pub(super) fn flag(&self, text: &str) -> Result<bool, CodecError> {
    pub(super) fn arc(text: &str) -> Arc<str> {
    pub(super) fn native_attrs(&mut self, sc: &Scope<Ours>) -> Result<RawAttrs, CodecError> {
    pub(super) fn children<F>(&mut self, e: &El, sc: &Scope<Ours>, mut native: Option<&mut Passthrough>, mut each: F) -> Result<(), CodecError>
    /// [`MAX_KEPT_DEPTH`] levels deep, and every element and string is charged before it is stored.
    pub(super) fn unknown_element(&mut self, root: &El, sc: &Scope<Ours>) -> Result<RawElement, CodecError> {
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut open = |this: &mut Self, e: &'_ El| -> Result<(String, RawAttrs), CodecError> {
            let attrs = u64::try_from(e.attrs.len()).unwrap_or(u64::MAX);
            this.budget.charge_items(1u64.saturating_add(attrs))?;
            this.budget.charge_bytes(UNKNOWN_ELEMENT_BYTES.saturating_add(attrs.saturating_mul(UNKNOWN_ATTR_BYTES + ATTR_BYTES)))?;
            this.budget.charge_text(e.name.len())?;
            this.charge_children(e.children.len())?;
                this.budget.charge_text(k.len().saturating_add(v.len()))?;
                this.push_attr(&mut attrs, k, v)?;
            }
            Ok((e.name.clone(), attrs))
        };
        let (name, attrs) = open(self, root)?;
        let mut stack: Vec<Frame<'_>> = vec![Frame { name, attrs, children: Vec::new(), text: String::new(), rest: root.children.iter() }];
        let mut done = loop {
                    let (name, attrs) = open(self, c)?;
                        None => break raw,
                    }
                }
            }
        };
        // The declarations its names use that it does not make itself: the prefixes in the order of their names, and the default namespace for a name with
        // no prefix.
        for prefix in &used {
        self.hold_named_by_element(&done)?;
    pub(super) fn blob(&mut self, id: u32) -> Result<Option<Arc<[u8]>>, CodecError> {
    pub(super) fn lost_picture(&mut self, id: u32) -> Result<(), CodecError> {
    pub(super) fn lost_part(&mut self, name: &str) -> Result<(), CodecError> {
    fn document(&mut self, root: &El, sc: &Scope<Ours>) -> Result<Document, CodecError> {
        let mut props = DocProps::default();
        let mut colors: Vec<ColorEntry> = Vec::new();
        let mut fonts: Vec<FaceName> = Vec::new();
        let mut sheet: Option<Arc<Sheet>> = None;
        let mut styles: Vec<Arc<Style>> = Vec::new();
        let mut themes: Vec<Arc<Theme>> = Vec::new();
        let mut diacraft = None;
        let mut comments = diacraft_doc::Comments::new();
        let mut validation = diacraft_doc::Validation::new();
        let mut saw_validation = false;
        let mut shape_data_sets = diacraft_doc::ShapeDataSets::default();
        let mut data_sets: Option<diacraft_doc::data_sets::DataSets> = None;
        let mut parts: Vec<Arc<Part>> = Vec::new();
        let mut vsdx: Option<Arc<VsdxHeld>> = None;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(root, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::PROPS => props = d.props(child, csc)?,
                el::COLOR => {
                    if colors.len() >= MAX_COLOR_ENTRIES {
                    colors.push(d.color(child, csc)?);
                }
                el::FONT => fonts.push(d.font(child, csc)?),
                    if sheet.is_some() {
                        d.unknown_el(child)?;
                    } else if local == el::SHEET {
                        sheet = d.shared::<Sheet>(child, csc)?;
                    } else {
                        sheet = d.same::<Sheet>(child, csc)?;
                    }
                }
                el::STYLE => {
                    if styles.len() >= MAX_STYLES {
                        return Err(limit("styles", MAX_STYLES));
                    }
                    styles.push(Arc::new(d.style(child, csc)?));
                }
                el::THEME => {
                    if let Some(t) = d.theme(child, csc)? {
                        themes.push(Arc::new(t));
                    }
                }
                el::SOLUTION => diacraft = d.solution(child, csc)?.map(Arc::new),
                el::SHAPE_DATA_SETS => {
                    if let Some(raw) = d.solution(child, csc)? {
                        shape_data_sets = shape_data_sets_of(&raw)?;
                el::COMMENT_LIST if !comments.is_empty() => d.unknown_el(child)?,
                el::COMMENT_LIST => comments = d.comment_list(child, csc)?,
                // A document holds one validation: the first, and a second is not read and is counted.
                el::VALIDATION if saw_validation => d.unknown_el(child)?,
                // One list of data sets, as one validation.
                el::DATA_RECORDSETS if data_sets.is_some() => d.unknown_el(child)?,
                el::DATA_RECORDSETS => data_sets = Some(d.data_sets(child, csc)?),
                el::VALIDATION => {
                    saw_validation = true;
                    validation = d.validation(child, csc)?;
                }
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, odf| d.odf_doc(o, osc, odf))?,
                el::PART => {
                    if parts.len() >= MAX_PARTS {
                        return Err(limit("parts", MAX_PARTS));
                    }
                    if let Some(p) = d.package_part(child, csc)? {
                        parts.push(Arc::new(p));
                    }
                }
                el::VSDX_HELD => vsdx = Some(Arc::new(d.vsdx_held(child, csc)?)),
                    let known: &[&str] =
                        if local == el::BLOB { &[at::ID, at::PATH, at::MEDIA_TYPE, at::SIZE, at::STAMP] } else { &[at::ID, at::PART] };
                    d.fields(child, csc, |_, n, _| Ok(known.contains(&n)))?;
                    d.children(child, csc, None, |_, _, _, _| Ok(false))?;
                }
                el::KEPT => {
                    d.rest_child(&mut rest, child, csc)?;
                }
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        set_native(&mut ext, native);
        Ok(Document {
            version,
            title,
            props: Arc::new(props),
            styles: styles.into_iter().collect(),
            themes: themes.into_iter().collect(),
            colors: Arc::new(colors),
            fonts: Arc::new(fonts),
            sheet: sheet.unwrap_or_else(|| self.share.default_sheet()),
            passthrough: rest.kept,
            diacraft,
            ext,
            parts: parts.into_iter().collect(),
            vsdx,
            comments,
            validation: Arc::new(validation),
            shape_data_sets: Arc::new(shape_data_sets),
            data_sets: Arc::new(data_sets.unwrap_or_default()),
    /// it gives none: the elements of a tree, or the children a stream of the part reads as they come ([`PartSource::page_bytes`]), each let go before the next is asked for.
    pub(super) fn read_page(&mut self, tree: &El, id: u32) -> Result<Page, CodecError> {
    pub(super) fn read_page_bytes(&mut self, bytes: &[u8], id: u32) -> Result<Page, CodecError> {
    pub(super) fn read_master(&mut self, tree: &El, id: u32) -> Result<Master, CodecError> {
    pub(super) fn read_master_bytes(&mut self, bytes: &[u8], id: u32) -> Result<Master, CodecError> {
    fn section(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Section, CodecError> {
    /// A unit (a sheet or a section) as a shared copy ([`super::share`]): a unit that is the same as one read before (its key is known **and its stream is the
    /// same**, byte for byte: the key only finds the candidate) is not decoded again, and costs what it cost the items (the comparison is as long as the unit and
    /// that is what the items stand for), a reference in bytes, and its unknown content; the first of a stream is decoded as it always was and kept for the next, at the
    /// A unit read as a copy that an equal one read before shares ([`super::share`]).
    /// unknown child elements, as one kept element named by the record's `kind` and `key` (NP7), for the nearest owner to take into its native slot. A record
    /// with nothing unknown keeps nothing. `sc` is the scope inside the record.
    pub(super) fn record_unknowns(&mut self, e: &El, sc: &Scope<Ours>, kind: &str, key: &str) -> Result<(), CodecError> {
/// What a shape's attributes hold, gathered as they are read.
struct ShapeFields {
    id: u32,
    name: Option<Arc<str>>,
    name_u: Option<Arc<str>>,
    kind: ShapeType,
    master: Option<u32>,
    master_shape: Option<u32>,
    del: bool,
    data1: Option<Arc<str>>,
    data2: Option<Arc<str>>,
    data3: Option<Arc<str>>,
}

impl ShapeFields {
    fn apply(&mut self, d: &mut Dec<'_>, name: &str, value: &str) -> Result<bool, CodecError> {
// ---------------------------------------------------------------------------------------------------------------------- the public functions

/// The scope of a fragment's root: the root is the codec's own, under whatever prefix (or none) it was written, and declares what it declares.
fn fragment_scope(dec: &mut Dec<'_>, root: &El) -> Result<Scope<Ours>, CodecError> {
    let declaration = match root.name.split_once(':') {
        Some((prefix, _)) => format!("xmlns:{prefix}"),
        None => "xmlns".to_owned(),
    };
    let above = El { name: "x".to_owned(), attrs: vec![(declaration, URN.to_owned())], children: Vec::new() };
    dec.enter(&Scope::<Ours>::empty().enter(&above), root)
}

/// What the frame of `e` costs, when it declares a namespace or a prefix: the frame, each prefix, and the bytes of the names (kept in the frame and in the table
/// of open frames) and of the namespaces. `None` for an element that declares nothing, which makes no frame. An element that declares more prefixes than
/// [`MAX_PREFIXES_PER_ELEMENT`] is refused, as the count is made and before any table is.
fn frame_charge(e: &El) -> Result<Option<u64>, CodecError> {
    let (mut any, mut prefixes, mut bytes) = (false, 0usize, 0u64);
    for (k, v) in &e.attrs {
        if k == "xmlns" {
            any = true;
            bytes = bytes.saturating_add(u64::try_from(v.len()).unwrap_or(u64::MAX));
        } else if let Some(prefix) = k.strip_prefix("xmlns:") {
            any = true;
            prefixes = prefixes.saturating_add(1);
            if prefixes > MAX_PREFIXES_PER_ELEMENT {
                return Err(limit("namespace prefixes declared by one element", MAX_PREFIXES_PER_ELEMENT));
            }
            bytes = bytes.saturating_add(u64::try_from(prefix.len().saturating_mul(2).saturating_add(v.len())).unwrap_or(u64::MAX));
        }
    }
    Ok(any.then(|| frame_bytes(prefixes, bytes)))
}

/// The scope inside `e`, for a part read with no budget: the cap on what one element declares holds, and nothing is charged.
fn enter_checked(sc: &Scope<Ours>, e: &El) -> Result<Scope<Ours>, CodecError> {
    frame_charge(e)?;
    Ok(sc.enter(e))
}

/// The scope inside the root of a part, which declares the namespace itself, and whether the root is the element `local`.
fn part_scope(dec: &mut Dec<'_>, root: &El, local: &'static str, part: &'static str) -> Result<Scope<Ours>, CodecError> {
    let sc = dec.enter(&Scope::<Ours>::empty(), root)?;
    if !sc.is(root, local) {
        return Err(CodecError::malformed(part, "the root element is not the one this part holds"));
    }
    Ok(sc)
}

pub(super) fn stream_limits() -> PullLimits {
/// damage. A caller that wants the XML reader's own class words reads the part itself ([`PartSource::page`]).
pub(super) fn xml_error(part: &str, e: &XmlError) -> CodecError {
fn finish(mut dec: Dec<'_>) -> Result<(), CodecError> {
    dec.flush_pending();
    if dec.unknown > 0 {
        dec.budget.charge_items(1)?;
        dec.notes.push(DecodeNote::Unknown { count: dec.unknown });
    }
    Ok(())
}

/// What the document part lists: the part of each page and each master, and each blob. Read without a budget: the lists are capped (a page list at the
/// model's pages, a master list at its masters, the blobs at a package's entries), so what is made is bounded by the part's own cap.
pub fn part_lists(document: &El) -> Result<PartLists, CodecError> {
    let sc = enter_checked(&Scope::<Ours>::empty(), document)?;
    if !sc.is(document, el::DOCUMENT) {
        return Err(CodecError::malformed("document", "the root element is not the one this part holds"));
    }
    let mut pages: Vec<(u32, String)> = Vec::new();
    let mut masters: Vec<(u32, String)> = Vec::new();
    let mut blobs: Vec<BlobRecord> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for child in document.elements() {
        let csc = enter_checked(&sc, child)?;
        if !csc.is_ours(child) {
            continue;
    }
    let local = child.local();
    if local != el::PAGE_REF && local != el::MASTER_REF && local != el::BLOB {
            continue;
    }
    let mut id = 0u32;
    let mut part = String::new();
    let (mut path, mut media_type, mut size, mut stamp) = (String::new(), String::new(), 0u64, None);
    let bad = |why: &'static str| CodecError::malformed("document", why);
    let mut fields = |k: &str, v: &str| -> Result<(), CodecError> {
        match k {
            at::ID => id = v.parse().map_err(|_| bad("a number that is not a number"))?,
            at::PART => part = v.to_owned(),
            at::PATH => path = v.to_owned(),
            at::MEDIA_TYPE => media_type = v.to_owned(),
            at::SIZE => size = v.parse().map_err(|_| bad("a number that is not a number"))?,
            at::STAMP => stamp = Some(Stamp::parse(v).ok_or_else(|| bad("a stamp that is not 16 lowercase hex digits"))?),
            _ => {}
        }
        Ok(())
    };
    for (k, v) in &child.attrs {
        if k == "xmlns" || k.starts_with("xmlns:") {
            continue;
        }
        match k.strip_suffix(at::B64_SUFFIX) {
            Some(base) => fields(base, &base64_string(v).ok_or_else(|| bad("base64 text that is not base64 of text"))?)?,
            None => fields(k, v)?,
        }
    }
    for long in child.elements() {
        let lsc = enter_checked(&csc, long)?;
        if !long.is(el::LONG) || !lsc.is_ours(long) {
            continue;
        }
        let name = long.attr(at::N_LONG).unwrap_or("");
        let b64 = long.attr(at::B64).is_some_and(|f| f == "1" || f == "true");
        let text: String =
            long.children.iter().filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None }).collect();
        let text = if b64 { base64_string(&text).ok_or_else(|| bad("base64 text that is not base64 of text"))? } else { text };
        fields(name, &text)?;
    }
    match local {
        l if l == el::PAGE_REF => {
                if pages.len() >= MAX_PAGES {
                return Err(limit("pages", MAX_PAGES));
            }
                pages.push((id, part));
        }
        l if l == el::MASTER_REF => {
                if masters.len() >= MAX_MASTERS {
                return Err(limit("masters", MAX_MASTERS));
            }
                masters.push((id, part));
        }
        _ => {
                if blobs.len() >= diacraft_container::limits::MAX_PARTS {
                return Err(limit("blobs", diacraft_container::limits::MAX_PARTS));
            }
            if !seen.insert(id) {
                return Err(bad("a blob number used twice"));
            }
            let Some(stamp) = stamp else { return Err(bad("a blob with no stamp")) };
                blobs.push(BlobRecord { id: BlobId(id), path, media_type, size, stamp });
            }
        }
    }
    blobs.shared_sort_by_key(|r| r.id);
    Ok(PartLists { pages, masters, blobs })
}
/// later read of one part ([`decode_master_part`], [`decode_page_part`]).
#[derive(Clone, Debug)]
pub struct PartContext {
    records: Arc<HashMap<u32, BlobRecord>>,
}

/// The document part alone: the document with **no pages and no masters**, for a reader that reads those parts one at a time when they are asked for. What
/// it charges and notes is what [`decode_from`] does of the document part, and the room of its tree is given back when it ends, since no part is read while
/// the tree is held.
pub fn decode_document_part(
    document: &El,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let held_back = dec.budget.reserve_tree(super::save::items_and_depth(document).0)?;
    dec.begin_part("document");
    let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
    let doc = dec.document(document, &sc)?;
    dec.budget.release_tree(held_back);
    finish(dec)?;
    Ok(doc)
}

/// One master part of a package from its bytes, read as [`decode_from`] reads it (a stream of the children of its root), with nothing shared with any
/// other part: the master whose `ID` the list gives as `id`.
pub fn decode_master_part(
    bytes: &[u8],
    id: u32,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Master, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let master = dec.read_master_bytes(bytes, id)?;
    finish(dec)?;
    Ok(master)
}

/// [`decode_master_part`], for a page part.
pub fn decode_page_part(
    bytes: &[u8],
    id: u32,
    context: &PartContext,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Page, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.records = Some(Arc::clone(&context.records));
    let page = dec.read_page_bytes(bytes, id)?;
    finish(dec)?;
    Ok(page)
}

/// The parts of a document that a caller already holds, as references: what [`decode`] and [`check_decodes`] give [`decode_from`].
struct Slices<'a> {
    pages: &'a [&'a El],
    masters: &'a [&'a El],
/// A document from its parts: the document part, the pages' parts and the masters' parts, in the order `part_lists` names them, with the blobs from `blobs`.
/// A lost blob is a note and not a refusal; anything else the vocabulary does not allow, and anything past `budget`, is an error and builds nothing that
/// is kept.
pub fn decode(
    document: &El,
    pages: &[&El],
    masters: &[&El],
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    decode_from(document, &mut Slices { pages, masters }, blobs, budget, notes)
}

/// [`decode`], with the parts asked for one at a time from `parts` ([`PartSource`]): each part's tree is let go before the next is asked for, so a decode holds the
/// document part, one part and the model it is making, and not every part's tree.
pub fn decode_from<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<Document, CodecError> {
    decode_parts(document, parts, blobs, budget, notes, true)
}

/// A decode that keeps nothing of the pages and masters it reads: each is read, charged to `budget`, and let go before the next, so that what it holds at the
/// most is the document and one part. What it says is what [`decode`] would say of the same parts and the same budget: the save's pre-flight, which refuses a
/// model that an open would refuse (`crate::model::preflight`).
pub fn check_decodes(
    document: &El,
    pages: &[&El],
    masters: &[&El],
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    check_decodes_from(document, &mut Slices { pages, masters }, blobs, budget, notes)
}

/// [`check_decodes`], with the parts asked for one at a time from `parts`.
pub fn check_decodes_from<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
) -> Result<(), CodecError> {
    decode_parts(document, parts, blobs, budget, notes, false).map(drop)
}

/// How a decode shares what it reads: it keeps the copy of each unit when it makes the document (an open), and the cost of each and nothing more when it only
/// checks (the save's check).
fn sharing_for(keep: bool) -> Sharing {
    if keep { Sharing::Keep } else { Sharing::Count }
}

fn decode_parts<S: PartSource>(
    document: &El,
    parts: &mut S,
    blobs: &dyn BlobSource,
    budget: &mut Budget,
    notes: &mut Vec<DecodeNote>,
    keep: bool,
) -> Result<Document, CodecError> {
    let lists = part_lists(document)?;
    if let Some((pages, masters)) = parts.counts()
        && (lists.pages.len() != pages || lists.masters.len() != masters)
    {
        return Err(CodecError::malformed("document", "the lists name other parts than were given"));
    }
    let mut dec = Dec::new(budget, notes, blobs).sharing(sharing_for(keep));
    dec.records = Some(PartContext::new(&lists).records);
    // The document part's tree is held by the caller for as long as the pages are read: what it has beyond what is free is held back from the model's pool.
    let held_back = dec.budget.reserve_tree(super::save::items_and_depth(document).0)?;
    dec.begin_part("document");
    let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
    let mut doc = dec.document(document, &sc)?;
    let mut page_list: Vec<Arc<Page>> = Vec::with_capacity(if keep { lists.pages.len() } else { 0 });
    for (index, (id, name)) in lists.pages.iter().enumerate() {
        // The tree is let go before the next part is asked for: a decode holds one part's tree at a time.
        let page = match parts.page_bytes(index, name)? {
            // A source that holds the part as bytes is read as a stream of the children of its root, one child's tree at a time.
            Some(bytes) => dec.read_page_bytes(bytes.as_ref(), *id)?,
            None => {
                let tree = parts.page(index, name)?;
                dec.read_page(tree.borrow(), *id)?
            }
        };
        if keep {
            page_list.push(Arc::new(page));
        }
    }
    let mut master_list: Vec<Arc<Master>> = Vec::with_capacity(if keep { lists.masters.len() } else { 0 });
    for (index, (id, name)) in lists.masters.iter().enumerate() {
        let master = match parts.master_bytes(index, name)? {
            Some(bytes) => dec.read_master_bytes(bytes.as_ref(), *id)?,
            None => {
                let tree = parts.master(index, name)?;
                dec.read_master(tree.borrow(), *id)?
            }
        };
        if keep {
            master_list.push(Arc::new(master));
        }
    }
    dec.budget.release_tree(held_back);
    let have: HashSet<u32> = doc.parts.iter().filter_map(|p| p.kept_blob()).collect();
    let held = dec.kept_blob_parts(|number| have.contains(&number));
    finish(dec)?;
    if keep {
        doc.pages = page_list.into_iter().collect();
        doc.masters = master_list.into_iter().collect();
        for part in held {
            doc.parts.push(Arc::new(part));
        }
        doc.check_limits()?;
    }
    Ok(doc)
}

/// A decode that keeps nothing, run a part at a time as the parts are made: the save's check ([`super::save_parts`]). It spends the budget by the steps
/// [`decode_from`] does, in the same order (the document part first, then each page, then each master), and keeps no unit of what it reads ([`Sharing::Count`]).
pub(super) struct Check<'b> {
    dec: Dec<'b>,
    lists: PartLists,
    /// What the document part's tree takes of the model's pool beyond what is free, held back for as long as the pages and masters are read ([`Budget::reserve_tree`]), as an
    pub(super) fn begin(
        let held_back = dec.budget.reserve_tree(super::save::items_and_depth(document).0)?;
    pub(super) fn lists(&self) -> &PartLists {
    pub(super) fn page(&mut self, tree: &El, id: u32) -> Result<(), CodecError> {
    pub(super) fn master(&mut self, tree: &El, id: u32) -> Result<(), CodecError> {
    pub(super) fn page_bytes(&mut self, bytes: &[u8], id: u32) -> Result<(), CodecError> {
    pub(super) fn master_bytes(&mut self, bytes: &[u8], id: u32) -> Result<(), CodecError> {
    pub(super) fn finish(self) -> Result<(), CodecError> {
/// A held value, from the element [`encode_held`](super::encode_held) made, within `budget`. What the value's record kept unknown has no owner here to be
/// kept in, so it is counted as unknown.
pub fn decode_held(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<diacraft_doc::Held, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.begin_part("held");
    let sc = fragment_scope(&mut dec, el)?;
    let out = dec.held(el, &sc, &mut super::ext::Ordinals::default())?;
    let lost = u64::try_from(dec.keyed.entries.len()).unwrap_or(u64::MAX);
    dec.unknown = dec.unknown.saturating_add(lost);
    finish(dec)?;
    Ok(out)
}

/// A shape and what is under it, from the element [`encode_shape`](super::encode_shape) made, within `budget`. The depth is counted from this shape as the
/// first level.
pub fn decode_shape(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Shape, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    dec.begin_part("shape");
    let sc = fragment_scope(&mut dec, el)?;
    let out = dec.shape(el, &sc, 1)?;
    finish(dec)?;
    Ok(out)
}

/// Where a data set's rows came from, from an element made by [`encode_data_source`](super::encode_data_source), within `budget`.
pub fn decode_data_source(el: &El, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<diacraft_doc::data_sets::Source, CodecError> {
    let blobs = super::MemBlobs::default();
    let mut dec = Dec::new(budget, notes, &blobs);
    dec.begin_part("data-source");
    let sc = fragment_scope(&mut dec, el)?;
    if !sc.is(el, super::vocab::el::DATA_SOURCE) {
        return Err(dec.bad("an element that is not a data source"));
    }
    let out = dec.data_source(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

/// A page, from a part's tree made by [`encode_page`](super::encode_page), within `budget`.
pub fn decode_page(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Page, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    let sc = part_scope(&mut dec, el, super::vocab::el::PAGE, "page")?;
    let out = dec.page(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

/// A master, from a part's tree made by [`encode_master`](super::encode_master), within `budget`.
pub fn decode_master(el: &El, blobs: &dyn BlobSource, budget: &mut Budget, notes: &mut Vec<DecodeNote>) -> Result<Master, CodecError> {
    let mut dec = Dec::new(budget, notes, blobs);
    let sc = part_scope(&mut dec, el, super::vocab::el::MASTER, "master")?;
    let out = dec.master(el, &sc)?;
    finish(dec)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MemBlobs;

    const HUGE: u64 = u64::MAX / 4;
        let long =
            |text: &str| El { name: "d:s".to_owned(), attrs: vec![("n".to_owned(), "x".to_owned())], children: vec![Node::Text(text.to_owned())] };
        let e =
            El { name: "d:shape".to_owned(), attrs: Vec::new(), children: vec![Node::El(long("ab")), Node::El(long("cd")), Node::El(long("ef"))] };
    fn page_of_kinds(kinds: usize, shapes: usize) -> El {
    fn read_with(share: Share, tree: &El) -> (Page, u64, u64) {
    fn document_of(page_ids: &[u32], master_ids: &[u32]) -> El {
    fn part(kind: &str, id: u32, inner: &str) -> El {
        assert_eq!(
            check.page(&part("page", 9, ""), 1).err(),
            Some(CodecError::malformed("page", "a page part whose ID is not the one the list gives"))
        );
    #[test]
}

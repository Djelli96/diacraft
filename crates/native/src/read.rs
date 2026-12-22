//! Reading a `.diacraft` package into the model (the public spec's sections 2, 3.16 and 6; the plan's).
//!
//! **Every byte is hostile, and one budget covers the open** (6.2): the file's length is checked before anything is read, the entries and their sizes by the archive's
//! directory before anything is inflated, the sizes the blob records state before a blob is fetched, the items of every part before it is decoded, and the model it builds
//! by the codec's [`Budget`], each pool of which is sized from [`Limits::max_memory`] ([`pools`]). **A part at a time**: the manifest, the document part, each page part
//! and each master part is inflated, decoded and let go before the next is asked for ([`PartSource`]); **a page or a master part is given to the codec as its bytes and read as a stream of
//! the children of its root**, so that what is held at once is the document part's tree and the bytes of the part in hand and one child's tree: a page of any
//! number of shapes is read, and what bounds a child is the codec's (4 million items, of which what is beyond a tree's 2 million is held back from the model's pool).
//! **Never an abort**: a size that does not fit is refused in words, and memory that runs out is the container's `out_of_memory`.
//!
//! **What is refused, and what is only lost.** A file is damaged (2.10) when its ZIP structure breaks the rules, its `mimetype` or manifest is not as the format says,
//! an entry is unlisted, listed twice or missing, the document part or a part its lists name is missing or breaks the vocabulary, or a limit is passed. **Damage confined
//! to blobs does not refuse the file**: a blob entry that is missing, whose checksum fails, or whose size or stamp is not what its record states is a lost blob, and the
//! picture it showed is a picture that could not be loaded, with one note in words that counts them and names none. Nothing of a blob is ever parsed or opened: the bytes
//! of a macro project or an embedded package are inflated once, to their own size, and held as bytes.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use diacraft_container::ContainerError;
use diacraft_container::Work;
use diacraft_container::xml::{El, XmlLimits, parse_counted};
use diacraft_container::zip::Archive;
use diacraft_doc::{Document, Format, Part, PartRole, RawAttrs};
use diacraft_sheetxml::model::{
    BlobId, BlobSource, Budget, CodecError, DecodeNote, PartLists, PartSource, Stamp, decode_from, part_lists, stamp_of_bytes,
};

use crate::decoded::{BlobRecord, Decoded, EntryRecord, ExtraRecord, PartRecord, blobs_named_bytes, items_of};
use crate::error::NativeError;
use crate::kind::{FORMAT, Kind, Sniffed, sniff_bytes};
use crate::limits::{Limits, Pools, pools};
use crate::manifest::{self, Manifest, Row};
use crate::names::{DOCUMENT, MANIFEST, MIMETYPE, NativeJudge, PREVIEW, STATE, role};
use crate::state::{self, State, highest_ids};

mod lazy;
pub use lazy::{CACHED_BYTES, CACHED_MASTERS, CacheUse, LazyPackage, Visit};

/// What an `Arc<[u8]>` takes besides its bytes: its two counts, and a margin for the allocator's rounding.
const ARC_HEADER_BYTES: usize = 64;

/// What a derived connection record costs the model: the record, and the two names it holds.
const DERIVED_CONNECT_BYTES: u64 = std::mem::size_of::<diacraft_doc::Connect>() as u64 + 2 * 48;
struct Plan<'m> {
    manifest: &'m Manifest,
    /// The index of `document.xml`.
    document: usize,
    /// The index of `state.xml`, when there is one.
    state: Option<usize>,
    /// The index of `preview.png`, when there is one.
    preview: Option<usize>,
    extras: Vec<(usize, usize)>,
    unused_blobs: u64,
    fn of(manifest: &'m Manifest, package: &Package<'_>, budget: &mut Budget) -> Result<Plan<'m>, NativeError> {
        let mut rows: HashMap<&str, usize> = HashMap::with_capacity(manifest.rows.len());
        // Every entry of the package is listed.
        let (mut document, mut state, mut preview) = (None, None, None);
        let (mut pages, mut masters) = (HashSet::new(), HashSet::new());
        let mut extras: Vec<(usize, usize)> = Vec::new();
        let mut blob_rows = Vec::new();
        for (place, row) in manifest.rows.iter().enumerate() {
            // The entries that are the package's own have their roles, whatever else a row says of them.
                    continue;
                role::DOCUMENT => {
                    if row.path != DOCUMENT || document.replace(at).is_some() {
                        return Err(NativeError::damaged("manifest_row"));
                    }
                }
                role::STATE => {
                    if row.path != STATE || state.replace(at).is_some() {
                        return Err(NativeError::damaged("manifest_row"));
                    }
                }
                role::PREVIEW => {
                    if row.path != PREVIEW || preview.replace(at).is_some() {
                        return Err(NativeError::damaged("manifest_row"));
                    }
                }
                role::PAGE => {
                    pages.insert(row.path.as_str());
                }
                role::MASTER => {
                    masters.insert(row.path.as_str());
                }
                role::BLOB => blob_rows.push((place, at)),
                _ => extras.push((place, at)),
            }
        }
        let document = document.ok_or_else(|| NativeError::damaged("document_missing"))?;
        Ok(Plan {
            manifest,
            document,
            state,
            preview,
            rows,
            pages,
            masters,
            extras,
            blob_rows,
    fn check_lists(&self, lists: &PartLists) -> Result<(), NativeError> {
    fn records(&mut self, lists: &PartLists, package: &Package<'_>, pools: &Pools) -> Result<HashMap<u32, Record>, NativeError> {
    fn read_extras(&self, package: &mut Package<'_>, budget: &mut Budget) -> Result<(Vec<Extra<'m>>, u64), NativeError> {

/// What a read lost or did not understand, for the note a person is shown. Each is a count, and **none names anything from the file** (2.10, 5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadNote {
    /// Pictures whose bytes are lost: the shapes show none.
    PictureLost {
        /// How many (one for each blob).
        count: u64,
    },
    /// Themes whose bytes are lost: each is left out.
    ThemeLost {
        /// How many.
        count: u64,
    },
    /// Parts of the drawing held as bytes whose bytes are lost: each is left out.
    PartLost {
        /// How many.
        count: u64,
    },
    /// Elements and attributes of a newer version that the model had no place to keep: not read, and not written again.
    Unknown {
        /// How many.
        count: u64,
    },
    /// Entries of the package that no record names and that were left out, since the file's minor version is not a newer one.
    UnusedBlob {
        /// How many.
        count: u64,
    },
}

/// What a read made besides the model: the kind and version of the file, its state, what a write can copy from, what was lost, and what the read cost.
#[derive(Clone, Debug)]
pub struct Opened {
    /// The kind the file's `mimetype` and manifest agree on.
    pub kind: Kind,
    /// The version the manifest states, `major.minor`: the major is 1, and the minor may be higher than [`FORMAT`]'s.
    pub format: (u32, u32),
    /// The ledger and the content stamp (2.7), with every mark raised to the highest shape `id` of its page.
    pub state: State,
    /// What a write copies from: give it back to [`write`](crate::write) with the bytes it was made from.
    pub decoded: Decoded,
    /// What was lost or left out, each counted once and naming nothing.
    pub notes: Vec<ReadNote>,
    /// How many parts of a role this version does not know are kept as bytes in the model (5.2).
    pub kept_parts: usize,
    /// What the read cost, in the container's units.
    pub work: Work,
    /// How many blobs threads inflated before the decode asked for them: none at one thread. Nothing else of the read depends on it.
    pub blobs_ahead: usize,
}

struct Package<'a> {
    archive: Archive<'a>,
    work: Work,
    xml: XmlLimits,
    part_cap: u64,
    parsed_items: u64,
    items_cap: u64,
    index: HashMap<String, usize>,
    failure: Option<NativeError>,
    /// The stamp of the bytes of the document part as they were inflated, taken when it was read (a write compares it with the part it would make, beside the checksum).
    document_stamp: Option<Stamp>,
    fn fail(&mut self, e: NativeError, part: &str) -> CodecError {
    fn tree(&mut self, name: &str) -> Result<El, NativeError> {
    fn tree_of(&mut self, name: &str, stamped: bool) -> Result<El, NativeError> {
    fn bytes(&mut self, name: &str) -> Result<Vec<u8>, NativeError> {
    fn inflate_arc(&mut self, index: usize) -> Result<Arc<[u8]>, ContainerError> {
/// What the document part says of a blob and where its entry is: `None` for an entry that is missing, or is no blob of the manifest's.
#[derive(Clone, Copy)]
struct Record {
    entry: Option<usize>,
    size: u64,
}

struct Blobs<'c, 'a> {
    package: &'c RefCell<Package<'a>>,
    records: Arc<HashMap<u32, Record>>,
    loaded: RefCell<HashMap<u32, Arc<[u8]>>>,
    ahead: usize,
    fn new(package: &'c RefCell<Package<'a>>, records: Arc<HashMap<u32, Record>>) -> Blobs<'c, 'a> {
    fn prefetch(&self, threads: usize) -> usize {
impl fmt::Display for ReadNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (count, one, many) = match self {
            ReadNote::PictureLost { count } => (*count, "picture could not be loaded", "pictures could not be loaded"),
            ReadNote::ThemeLost { count } => {
                (*count, "theme was left out because its bytes are lost", "themes were left out because their bytes are lost")
            }
            ReadNote::PartLost { count } => {
                (*count, "part of the file was left out because its bytes are lost", "parts of the file were left out because their bytes are lost")
            }
            ReadNote::Unknown { count } => (
                *count,
                "item that a newer DiaCraft added was not read and is not kept",
                "items that a newer DiaCraft added were not read and are not kept",
            ),
            ReadNote::UnusedBlob { count } => {
                (*count, "entry that nothing in the file uses was left out", "entries that nothing in the file uses were left out")
            }
        };
        if count == 1 { write!(f, "1 {one}") } else { write!(f, "{count} {many}") }
    }
}


/// Whether the allocation of an `Arc<[u8]>` of `len` bytes can be had, **asked of the allocator before the allocation that cannot say no is made**. Stable Rust has no way to make
/// such an `Arc` that can fail (`Arc::try_new_zeroed_slice` is not stable, and its result becomes bytes only through `unsafe`, which this workspace forbids), and an `Arc` made from a
/// `Vec` copies it, which holds the bytes twice (M1). So a `Vec` of the size is reserved with `try_reserve_exact`, which answers `Err` where the address space or the memory is short,
/// and is let go at once; the `Arc` is made right after it, of the same size. Another thread could take the room between the two (the allocation then aborts, as it always did): a
/// window of a few instructions, where the whole read was exposed before.
fn room_for(len: usize) -> Result<(), ContainerError> {
    let out_of_memory = || ContainerError::OutOfMemory { what: "a part of the package".to_owned() };
    let wanted = len.checked_add(ARC_HEADER_BYTES).ok_or_else(out_of_memory)?;
    let mut probe: Vec<u8> = Vec::new();
    probe.try_reserve_exact(wanted).map_err(|_| out_of_memory())?;
    // The block is made and not used: `black_box` keeps the compiler from taking the pair of allocation and release out, as it may for an unused one, which would answer
    // `Ok` for room that was never asked for.
    std::hint::black_box(&probe);
    Ok(())
}

struct Parts<'c, 'a> {
    package: &'c RefCell<Package<'a>>,
    pages: Vec<Option<Vec<u32>>>,
    masters: Vec<Option<Vec<u32>>>,
    /// The bytes of the part in hand, let go when the next is asked for.
    held: Vec<u8>,
/// The entry record of `index` in the archive: its name, checksum and size as the archive states them (and the read verified).
fn entry_record(archive: &Archive<'_>, index: usize) -> Option<EntryRecord> {
    archive.entries().get(index).map(|e| EntryRecord { name: e.name.clone(), crc: e.crc, size: e.size })
}

/// Reads a `.diacraft` package from `bytes` within `limits`: the model, and what the read learned of the file (the kind and version, the state, what was lost, and what a
/// write copies from). A file that is no `.diacraft` file is [`NativeError::NotNative`]; a major version this build does not know is refused in words that name it;
/// damage and the limits are refused in words (see the module's documentation).
pub fn read(bytes: &[u8], limits: &Limits) -> Result<(Document, Opened), NativeError> {
    let manifest = read_manifest(&mut package, sniffed_kind, &mut budget, limits)?;
    let mut plan = Plan::of(&manifest, &package, &mut budget)?;
    // The document part is charged by the decode, element by element, as every part is: only the manifest and the state are no part of the model.
    let document_tree = package.tree_of(DOCUMENT, true)?;
    let document_stamp = package.document_stamp;
    let lists = part_lists(&document_tree)?;
    plan.check_lists(&lists)?;
    let records = plan.records(&lists, &package, &pools)?;
    let package = RefCell::new(package);
    let mut blobs = Blobs::new(&package, Arc::new(records));
    let opened = Opened {
        kind: manifest.kind,
        format: manifest.format,
        state,
        decoded: remembered,
        notes: read_notes(&notes, plan.unused_blobs, lost_extras),
        kept_parts,
        work: package.work,
        blobs_ahead: blobs.ahead,
    };
    Ok((doc, opened))
    let file_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if file_len > limits.max_file_bytes {
        return Err(NativeError::TooLarge("the file is larger than a DiaCraft file may be"));
    }
    let sniffed_kind = match sniff_bytes(bytes) {
        Sniffed::Kind(kind) => kind,
        Sniffed::UnknownKind => return Err(NativeError::damaged("kind_unknown")),
        Sniffed::No => return Err(NativeError::NotNative),
    };
    let pools = pools(limits, bytes)?;
    let mut work = Work::default();
    let mut judge = NativeJudge::new(&limits.container, pools.part_bytes);
    let archive = Archive::read_with(bytes, &limits.container, &mut judge, &mut work)?;
    let index: HashMap<String, usize> = archive.entries().iter().enumerate().map(|(i, e)| (e.name.clone(), i)).collect();
    let xml = manifest::xml_limits(&limits.container, pools.tree_items);
    let mut package = Package {
        archive,
        work,
        xml,
        part_cap: pools.part_bytes,
        parsed_items: 0,
        items_cap: pools.items,
        index,
        failure: None,
        document_stamp: None,
    };
    let mut budget = pools.budget(&limits.container);
    let threads = if cfg!(target_arch = "wasm32") { 1 } else { diacraft_container::spare::threads_beside(limits.threads, limits.max_memory) };
    if threads > 1 {
        blobs.ahead = blobs.prefetch(threads);
    }
    let mut parts = Parts { package: &package, pages: Vec::new(), masters: Vec::new(), held: Vec::new() };
    let mut notes: Vec<DecodeNote> = Vec::new();
    let decoded = decode_from(&document_tree, &mut parts, &blobs, &mut budget, &mut notes);
    drop(document_tree);
    // A part or a blob the sources could not give is the reason the codec gives for refusing: it is the refusal.
    let failure = package.borrow_mut().failure.take();
    let mut doc = match (decoded, failure) {
        (_, Some(failure)) => return Err(failure),
        (Err(e), None) => return Err(e.into()),
        (Ok(doc), None) => doc,
    };
    // **A blob that is lost, of any kind, is let go here.** A blob whose size or stamp is not its record's is dropped by the codec, which notes it by its number when it is a picture
    // and by its name when it is a theme or a part (`PictureLost`, `ThemeLost`, `PartLost`), so the notes cannot tell which of the blobs fetched is the lost one. The bytes tell: every
    // place in the codec that keeps a blob keeps the allocation the source gave it, so a blob the model holds is held by the model and the source both, and one that only the source
    // holds is one the codec threw away. It is freed before the parts of unknown roles are read, and a later save has nothing of it to copy (`Decoded.blobs`, below).
    blobs.loaded.borrow_mut().retain(|_, bytes| Arc::strong_count(bytes) > 1);
    let mut package = package.borrow_mut();
    let (extras, lost_extras) = plan.read_extras(&mut package, &mut budget)?;
    let kept_parts = extras.len();
    let mut kept: Vec<ExtraRecord> = Vec::with_capacity(extras.len());
    for extra in extras {
        // The role word and the other attributes of the row stay with the part, so that a save writes the row as it was (5.2).
        let row = std::iter::once(("role", extra.row.role.as_str())).chain(extra.row.extra.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let part = Part {
            format: Format::Native,
            name: Arc::from(extra.row.path.as_str()),
            media_type: Arc::from(extra.row.media_type.as_deref().unwrap_or("")),
            role: PartRole::Other,
            manifest: RawAttrs::from_pairs(row),
            rels: Arc::new(Vec::new()),
            bytes: Arc::clone(&extra.bytes),
        };
        doc.parts.push(Arc::new(part));
        kept.push(ExtraRecord { entry: extra.entry, bytes: extra.bytes });
    }
    doc.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
    // **The connections the glue formulas make**: a save left the derived records out and kept the formulas, so the
    // open works them out again, as a VSDX open does. Charged before they are kept, and before the pages are remembered, so that an unedited page is the part it was read from.
    let derived = diacraft_doc::formula_glue::derived_by_page(&doc);
    for (_, records) in &derived {
        let n = u64::try_from(records.len()).unwrap_or(u64::MAX);
        budget.charge_items(n)?;
        budget.charge_bytes(n.saturating_mul(DERIVED_CONNECT_BYTES))?;
    }
    diacraft_doc::formula_glue::put_derived(&mut doc, derived);
    let highest = highest_ids(&doc);
    let page_ids: HashSet<u32> = doc.pages.iter().map(|p| p.id).collect();
    let state = match plan.state {
        Some(index) => {
            let name = package.archive.entries().get(index).map(|e| e.name.clone()).ok_or_else(|| NativeError::damaged("state_malformed"))?;
            let tree = package.tree(&name)?;
            budget.charge_items(items_of(&tree))?;
            state::parse(&tree, &page_ids, &highest)?
        }
        // No state part is an empty state: and a mark is never below the highest shape `id` of its page.
        None => State { ledger: state::Ledger(highest.iter().filter(|(_, m)| **m > 0).map(|(p, m)| (*p, *m)).collect()), content_stamp: None },
    };
    // What a write copies from.
    let mut remembered = Decoded {
        document: entry_record(&package.archive, plan.document),
        document_stamp,
        preview: plan.preview.and_then(|i| entry_record(&package.archive, i)),
        extras: kept,
        ..Decoded::default()
    };
    for (k, (page, (id, name))) in doc.pages.iter().zip(&lists.pages).enumerate() {
        let entry = package.index.get(name).and_then(|i| entry_record(&package.archive, *i)).ok_or_else(|| NativeError::damaged("part_missing"))?;
        remembered.pages.push(PartRecord { id: *id, entry, object: Arc::clone(page), blobs: parts.pages.get(k).cloned().flatten() });
    }
    for (k, (master, (id, name))) in doc.masters.iter().zip(&lists.masters).enumerate() {
        let entry = package.index.get(name).and_then(|i| entry_record(&package.archive, *i)).ok_or_else(|| NativeError::damaged("part_missing"))?;
        remembered.masters.push(PartRecord { id: *id, entry, object: Arc::clone(master), blobs: parts.masters.get(k).cloned().flatten() });
    }
    // The blobs the model holds, as they were read: a lost blob is not among them (it was let go above).
    for rec in &lists.blobs {
        let held = blobs.loaded.borrow().get(&rec.id.0).cloned();
        let entry = blobs.records.get(&rec.id.0).and_then(|r| r.entry).and_then(|i| entry_record(&package.archive, i));
        if let (Some(bytes), Some(entry)) = (held, entry) {
            remembered.blobs.insert(rec.id.0, BlobRecord { entry, bytes });
        }
    }
}

/// The manifest: found, inflated, parsed and charged to the budget; its kind is the `mimetype`'s; and the `mimetype` entry is the first, stored, with no extra field.
fn read_manifest(package: &mut Package<'_>, kind: Kind, budget: &mut Budget, limits: &Limits) -> Result<Manifest, NativeError> {
    // The media type: the first entry, stored and with no extra field, and what it holds is the kind's own media type (2.3).
    let first = package.index.get(MIMETYPE).copied().ok_or_else(|| NativeError::damaged("mimetype_bad"))?;
    let plain = package.archive.entries().get(first).is_some_and(|e| e.local_offset == 0 && e.is_plain_stored());
    if !plain {
        return Err(NativeError::damaged("mimetype_bad"));
    }
    let media = package.archive.inflate(first, &mut package.work)?;
    if media != kind.media_type().as_bytes() {
        return Err(NativeError::damaged("mimetype_bad"));
    }
    if !package.index.contains_key(MANIFEST) {
        return Err(NativeError::damaged("manifest_missing"));
    }
    let tree = package.tree(MANIFEST)?;
    budget.charge_items(items_of(&tree))?;
    let manifest = manifest::parse(&tree, limits.container.max_parts, budget)?;
    if manifest.kind != kind {
        return Err(NativeError::damaged("kind_mismatch"));
    }
    Ok(manifest)
}

/// An entry of a role this version does not know, read: its row (the manifest's own), its entry and its bytes, in the one allocation the model holds them in.
struct Extra<'m> {
    row: &'m Row,
    entry: EntryRecord,
    bytes: Arc<[u8]>,
}
}

/// The notes of a read: what the codec counted, each kind once and in a fixed order, and the entries left out. A part lost is a part of the codec's and a blob of a newer minor
/// that failed its checksum.
fn read_notes(notes: &[DecodeNote], unused: u64, lost_extras: u64) -> Vec<ReadNote> {
    let (mut pictures, mut themes, mut parts, mut unknown) = (HashSet::new(), 0u64, lost_extras, 0u64);
    for note in notes {
        match note {
            DecodeNote::PictureLost { blob } => {
                pictures.insert(blob.0);
            }
            DecodeNote::ThemeLost { .. } => themes = themes.saturating_add(1),
            DecodeNote::PartLost { .. } => parts = parts.saturating_add(1),
            DecodeNote::Unknown { count } => unknown = unknown.saturating_add(*count),
        }
    }
    let mut out = Vec::new();
    let lost = u64::try_from(pictures.len()).unwrap_or(u64::MAX);
    if lost > 0 {
        out.push(ReadNote::PictureLost { count: lost });
    }
    if themes > 0 {
        out.push(ReadNote::ThemeLost { count: themes });
    }
    if parts > 0 {
        out.push(ReadNote::PartLost { count: parts });
    }
    if unknown > 0 {
        out.push(ReadNote::Unknown { count: unknown });
    }
    if unused > 0 {
        out.push(ReadNote::UnusedBlob { count: unused });
    }
    out
}

//! Writing a model as a `.diacraft` package (the public spec's sections 2 and 6.3; the plan's).
//!
//! **No file is written that an open refuses** (6.3): the codec's save checks every part and the package as an open would ([`save_parts`]), and this adds what the
//! package holds beside the codec's parts: the entries of parts of unknown roles, the preview, the manifest and the state. A refusal is in words and names what is large.
//!
//! **One fixed order, one fixed level, and the same bytes for the same model** (2.9): the entries are written in the order `mimetype`, `manifest.xml`, `document.xml`,
//! the pages in page order, the masters in master order, the blobs by number, `state.xml`, `preview.png`, and the parts of unknown roles in the order they were read; every
//! entry is dated 1980-01-01, deflated at [`DEFLATE_LEVEL`] when it is deflated, and written as XML in the canonical form; no hash-map order reaches the output.
//!
//! **What is copied as it is.** Given the bytes and the [`Decoded`] of the last read or write, a part whose model object is still the very allocation that was decoded,
//! and every blob of which still maps to the very allocation it was, is copied entry for entry, compressed bytes and all, and not written again: a save that changed
//! nothing writes the file it read, and a save that changed a page rewrites that page's part and no other. A part is copied **only** when it can be said to mean what it
//! meant: blobs are numbered by first use, so a part that names a blob by number is copied only when that number is still that blob (Review Focus 1).
//!
//! **Threads** ([`write_threads`]). With more than one, the entries are deflated on workers while the next part is made, and written in the order they were given, so **the package is
//! the same bytes at any number of threads**; the codec makes the parts of its first pass together and holds the ones that fit for the second ([`SaveThreads`]). Each entry in flight is
//! charged to the same meter as before, before it is made (the bytes it holds besides those of its deflated copy), and one that the meter cannot afford beside the ones in flight waits until
//! they are written, and is made as a single thread makes it when none is.
//!
//! **Memory.** What this crate makes itself is charged to [`Limits::max_memory`] before it is made: the serialized bytes of a part and the deflated copy of it, the package
//! as it grows, and the directory of the archive. The model and the codec's trees are the codec's (`save_parts_bytes`, which makes a page and a master a child at a time and hands over their bytes, and the engine's count of what a session holds).

use std::borrow::Cow;
use diacraft_container::zip::{Archive, ArchiveWriter, Entry, Method, Pack, Packed, pack};
use diacraft_container::{ContainerError, Work};
use diacraft_doc::{Document, Format, Part, PartRole, SharedVec};
use diacraft_sheetxml::model::{
    BlobId, BlobSink, BlobSource, CodecError, PartLists, PartRole as SavedRole, SaveThreads, SavedOwned, Stamp, save_parts_owned, stamp_of_bytes,
};
use crate::kind::{DEFLATE_LEVEL, Kind};
/// The most bytes of `written-by`: free text for people.
const WRITTEN_BY_MAX: usize = 256;

/// What a write is asked to make beyond the model.
#[derive(Clone, Debug)]
pub struct WriteOptions {
    /// The kind of file: the `mimetype` entry and the manifest's `kind` (1.2).
    pub kind: Kind,
    /// Who wrote the file (`DiaCraft 0.2.0`): free text for people, cut to 256 bytes and with anything XML forbids replaced.
    pub written_by: String,
    /// The preview picture, a PNG of the first page at most 256 pixels on its longer side (2.8), or `None`. A write whose model is unchanged since the file it is
    /// given as [`Previous`] copies the preview that file had.
    pub preview: Option<Vec<u8>>,
    /// What the write is held to: the entries, the file's length, and the memory.
    pub limits: Limits,
}

/// The method an entry is wanted in to be copied: the one the writer would pick for it, or any (a part of an unknown role is stored as it was, 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    Stored,
    Deflated,
    Any,
}

    fn verified(&self, record: &EntryRecord) -> Option<usize> {
    fn copyable(&self, record: &EntryRecord, wanted: Wanted) -> Option<usize> {
    fn method_of(&self, record: &EntryRecord) -> Option<Method> {
    state: Vec<u8>,
    prior: Option<Prior<'p>>,
    lists: Option<PartLists>,
    /// For each page and master, in order: the entry of the previous package to copy it from, or `None` to write it.
    page_copy: Vec<Option<usize>>,
    master_copy: Vec<Option<usize>>,
    pages_done: usize,
    masters_done: usize,
    page_blobs: Vec<Option<Vec<u32>>>,
    master_blobs: Vec<Option<Vec<u32>>>,
                Input::Lent(bytes) => Data::Owned(bytes.to_vec()),
                Input::Owned(bytes) => Data::Owned(bytes),
                Input::Shared(bytes) => Data::Shared(bytes),
                    Ok(p) if p.method() == Method::Deflated => Data::Owned(Vec::new()),
            _ => self.writer.add_at_level(name, bytes, DEFLATE_LEVEL)?,
    fn written(&mut self, len: u64, ahead: bool) -> Result<(), NativeError> {
        self.page_copy = pages;
        self.master_copy = masters;
    /// copy; and when another tool zipped it (its headers are not this writer's, so nothing of that package is copied, B1) its bytes are **read and written again**, stored, so that a
        let at = self.pages_done;
        self.pages_done += 1;
        let copy = self.page_copy.get(at).copied().flatten();
        let blobs = match copy {
            Some(index) => {
                self.copy(index, false)?;
                self.prior_blobs(at, true)
                blobs
            }
        };
        self.page_blobs.push(blobs);
        let at = self.masters_done;
        self.masters_done += 1;
        let copy = self.master_copy.get(at).copied().flatten();
        let blobs = match copy {
            Some(index) => {
                self.copy(index, false)?;
                self.prior_blobs(at, false)
            }
            None => {
                let blobs = blobs_named_bytes(&bytes);
                self.add_entry(name, Input::Owned(bytes), Pack::Level(DEFLATE_LEVEL), false)?;
                blobs
            }
        };
        self.master_blobs.push(blobs);
        Ok(())
    }

    /// The blobs the part copied for the page (or master) at `at` names, as they were remembered.
    fn prior_blobs(&self, at: usize, page: bool) -> Option<Vec<u32>> {
        let prior = self.prior.as_ref()?;
        let object =
            if page { self.doc.pages.get(at).map(|p| Arc::as_ptr(p).addr()) } else { self.doc.masters.get(at).map(|m| Arc::as_ptr(m).addr()) }?;
        if page {
            prior.pages.get(&object).and_then(|j| prior.decoded.pages.get(*j)).and_then(|r| r.blobs.clone())
        } else {
            prior.masters.get(&object).and_then(|j| prior.decoded.masters.get(*j)).and_then(|r| r.blobs.clone())
impl Default for WriteOptions {
    fn default() -> WriteOptions {
        WriteOptions { kind: Kind::Drawing, written_by: String::new(), preview: None, limits: Limits::default() }
    }
}

/// The bytes of an entry that is on its way to be written: a part the codec made and handed over, bytes the model holds (shared, never copied), or a few of this crate's own.
enum Data {
    Owned(Vec<u8>),
    Shared(Arc<[u8]>),
}

impl Data {
    fn bytes(&self) -> &[u8] {
        match self {
            Data::Owned(bytes) => bytes,
            Data::Shared(bytes) => bytes,
        }
    }
}
enum Input<'d> {
    Lent(&'d [u8]),
    Owned(Vec<u8>),
    Shared(Arc<[u8]>),
}

impl Input<'_> {
    fn bytes(&self) -> &[u8] {
    Packed { name: String, data: Data, how: Pack, packed: Result<Packed, ContainerError>, charged: u64 },
    Copy { index: usize, name: String, charged: u64 },
}

struct SharedTable(Rc<RefCell<Numbering>>);
struct Meter {
    left: u64,
}

impl Meter {
    fn take(&mut self, n: u64) -> Result<(), NativeError> {
    fn give(&mut self, n: u64) {
        self.left = self.left.saturating_add(n);
    }
}

fn big(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
/// The package a write copies from: its bytes and directory, and the names of its entries.
struct Prior<'p> {
    bytes: &'p [u8],
    archive: Archive<'p>,
    index: HashMap<String, usize>,
    decoded: &'p Decoded,
    /// The decoded page parts by the address of the model object, and the masters.
    pages: HashMap<usize, usize>,
    masters: HashMap<usize, usize>,
    /// The parts of unknown roles it remembers, by name.
    extras: HashMap<&'p str, &'p ExtraRecord>,
}

    }
}

/// The text of `written-by`: cut to 256 bytes, with each character XML forbids replaced.
fn written_by(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let c = if diacraft_container::xml::xml_char(c) && c != '\r' && c != '\n' && c != '\t' { c } else { '\u{FFFD}' };
        if out.len() + c.len_utf8() > WRITTEN_BY_MAX {
            break;
        }
        out.push(c);
    }
    out
/// Writes `doc` as a `.diacraft` package. See the [module](self) for what is written, in what order, and what is copied from `previous`.
/// the drawing lacks. A drawing that holds parts of a newer version's roles (parts of [`Format::Native`]) writes each at its own path with its manifest row (5.2).
/// [`write`] **on up to `threads` threads**: the entries are deflated on workers while the next part is made, and written in the order they were given; the codec makes the
    if let Some(preview) = &options.preview {
    let working: Cow<'_, Document> = if natives.is_empty() {
    let mut emitter = Emitter {
        writer: ArchiveWriter::new().tight(),
        pipe,
        meter,
        options,
        doc: &working,
        table: table.clone(),
        natives,
        state: state_bytes,
        prior,
        lists: None,
        page_copy: Vec::new(),
        master_copy: Vec::new(),
        pages_done: 0,
        masters_done: 0,
        page_blobs: Vec::new(),
        master_blobs: Vec::new(),
        preview: Preview::None,
        kept_preview: Vec::new(),
        work,
    };
    let mut sink = table;
    // What the codec may hold of parts beside the one in hand is taken from the meter for as long as it holds it.
    let keep = if pipe.is_some() { keep_of(emitter.meter.left) } else { 0 };
    let keep = if keep > 0 && emitter.meter.take(keep).is_ok() { keep } else { 0 };
    let saved = save_parts_owned(&working, &mut sink, &limits.container, SaveThreads { threads, keep }, &mut |part| emitter.emit(part));
    let (copied, lists, page_blobs, master_blobs) =
        (emitter.copied, emitter.lists.clone(), std::mem::take(&mut emitter.page_blobs), std::mem::take(&mut emitter.master_blobs));
    let decoded = remember(&bytes, &working, &sink.0.borrow(), made, limits)?;
}

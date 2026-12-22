//! Equal sheets and sections are one allocation (the design's 2.3: "shared pointers are not part of the value").
//!
//! A drawing of a thousand rectangles of one size holds a thousand sheets that differ in two cells and a thousand sections of path rows that do not differ at all, and
//! the model has always been able to share them (a section is behind an `Arc` in its sheet, a sheet in its shape, and a write makes its own copy of what it changes). The
//! `.odg` reader shares what it builds; this decoder built a copy for every shape: 18.7 KB for a rectangle where the reader's own peak is 5.7 KB. So a decode **keeps one
//! copy of each sheet and each section it reads, and gives every later equal one that copy**.
//!
//! **What "equal" is.** A unit is a `sheet` or a `Section` element, and what it decodes to is a function of the text of its subtree and of what the names in it mean where
//! it stands (the namespace each prefix is bound to). The **stream** of a unit is that function's input, written out: every name, attribute, text and node of the subtree,
//! in order, with a length before each string and a mark where each element ends, and then the binding, in the scope the unit is in, of every prefix its names use. Two
//! units are one if and only if their streams are the same bytes. **No hash is the proof of that.** The key of a unit is a 128-bit hash of its stream (two SipHash 1-3
//! with random keys made for each decode), and it only **finds the candidates**: a unit that has the key of a unit read before is compared with it, byte for byte, and
//! is the same unit when the bytes are the same and a different one when they are not (a file that makes two units collide, which on a target whose hasher keys are not
//! secret it can, gets two units and not one). A key holds at most [`BUCKET_MAX`] different units, so that a file made of collisions costs a few comparisons for a unit
//! and not as many as there are units. **A unit that is the same as one read before is not decoded again.** It costs the budget what decoding it cost the items (the
//! time the parse took, and the comparison that proved it the same, which is as long as the unit and no longer, whatever is skipped), a reference
//! ([`SHARED_REF_BYTES`]) in bytes, and the count of unknown content it had (so that the note of what was lost says what it said), and its place in the model is the copy.
//!
//! **What is charged once.** The first unit of a stream is decoded and charged as it always was, and its entry in the table costs [`SHARE_ENTRY_BYTES`] and the bytes of
//! its stream (which the entry holds, for the comparison of the units that follow it, up to [`SHEET_STREAM_BYTES`] for the sheets and [`SECTION_STREAM_BYTES`] for the
//! sections and the sheets together: a unit past them is not entered, and every unit equal to it is decoded as it is). A later equal unit is a reference. **What an edit
//! unshares is charged by the edit** (the engine's `Session::edit_if`), and not by the open: the model a decode builds is what it holds.
//!
//! **Two modes.** An open ([`Sharing::Keep`]) keeps the copy in the table, and a hit is that `Arc`. The save's check ([`Sharing::Count`], `check_decodes`) makes the
//! same charges and keeps nothing of the units but their streams and what they cost, so that what a save holds beside its drawing is the drawing's one part and no copy of
//! what the open will keep, and a hit is a placeholder that nothing reads. The two spend the budget by the same steps, which is what makes a save that passes a package an
//! open takes. [`Sharing::Off`] shares nothing (the memory tests of the prices measure the units one by one).
//!
//! **Where the table's entries are**. The table is let go when the decode ends, and **what it leaves in the memory the model was built in is paid for by every edit
//! after the open**: an edit works over the whole page, and the edits after a `.diacraft` open cost 1.3 to 1.5 times those after a `.vsdx` open of the same drawing, with the same
//! instructions and twice the misses of the translation of addresses (the profile is in `crates/engine/tests/it/native_speed.rs`); a decode that entered nothing in its table, or
//! shared nothing, did not have that cost. A key that held a `Vec` of its units and a unit that held a `Box` of its stream were two small allocations for each unit between the
//! model's own, all let go together at the end. **No unit is an allocation of its own now.** A [`Table`] is a map from a key to the head of its list, the units in one array that
//! grows by doubling (each with the place of the next unit under its key), and the streams in chunks that a stream is made in place in (the first as long as the first stream, each
//! next twice as long as the last, to a mebibyte), so that what the table leaves is a few large holes. **What the table's own memory costs the model** is charged before it is made:
//! [`SHARE_ENTRY_BYTES`] for each entry, which holds the most the array and the map take for one (both at the size after a doubling), its stream, and the room of a chunk beyond the
//! stream that makes the chunk.

use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasher, DefaultHasher, Hasher, RandomState};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::stamp::Stamp;
use diacraft_doc::{Section, Sheet};

use super::decode::Ours;
use crate::ns::Scope;

/// What a reference to a unit that is shared costs the model, in bytes: the pointer in the list that holds it, and the room of the list.
pub const SHARED_REF_BYTES: u64 = 16;

/// What the entry of a unit in the table costs the model, in bytes, beside the bytes of its stream: the most it takes of the two arrays that hold it, each just after a doubling. Its
/// slot is 40 bytes and the array of slots at most twice as long as it is full, so 80; the map of keys holds a bucket of 32 bytes and a byte of control for it, and is at least seven
/// sixteenths full when it has just doubled, so 76: 156, and 160 with room for the part of a doubling that is not yet used.
pub const SHARE_ENTRY_BYTES: u64 = 160;

/// The most bytes of streams the entries of sheets and sections hold between them, once a sheet is entered: the sheets stop at [`SHEET_STREAM_BYTES`] and the sections,
/// which are what repeats, have the rest. 64 MiB, a tenth of the model.
pub const SECTION_STREAM_BYTES: u64 = 64 << 20;

/// The most bytes of streams the entries hold when a sheet is entered: 32 MiB. A sheet is what differs from shape to shape, and the sections it holds are what repeat.
pub const SHEET_STREAM_BYTES: u64 = 32 << 20;
const OPEN: u8 = 1;
const ATTR: u8 = 2;
const CLOSE: u8 = 3;
const TEXT: u8 = 4;
const CDATA: u8 = 5;
const COMMENT: u8 = 6;
const PI_TARGET: u8 = 7;
const PI_DATA: u8 = 8;
const PREFIX: u8 = 9;
const BOUND: u8 = 10;
const UNBOUND: u8 = 11;


/// What a decode does with the units it has read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// Shares nothing.
    Off,
    /// Keeps the copy of each unit, and gives it to every equal one (an open).
    Keep,
    /// Keeps the stream and the cost of each unit and nothing of the unit (the save's check).
    Count,
}

/// What a decode knows of a unit it has read beside its stream: what reading it cost the items, what unknown content it counted and, when the decode keeps units, its copy.
pub(super) struct Made<T> {
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) value: Option<Arc<T>>,
}

/// A unit as a test gives it to a table: [`Made`] and its stream as a box. A decode gives the table the unit and has it make the stream in place ([`Share::enter_walked`]).
#[cfg(test)]
pub(super) struct Entry<T> {
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) value: Option<Arc<T>>,
    /// The stream of the unit: what a later unit is compared with to be proved the same. The table keeps it in its own chunks, and not as an allocation of its own.
    pub(super) stream: Box<[u8]>,
}

/// An entry as the table keeps it: the cost, the copy, the place of the stream in the table's chunks and the place of the next unit under the same key.
pub(super) struct Slot<T> {
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) value: Option<Arc<T>>,
    /// The next unit under the key (the one entered before this one), or [`NO_UNIT`].
    next: u32,
    chunk: u32,
    start: u32,
    len: u32,
}

/// The units of one kind a decode has read: **no unit is an allocation of its own** (found that a table of a box and a `Vec` for each unit spread the model it
/// was beside between small allocations, which a walk of the model, and every edit after the read, paid for). The head of the list of the units under a key is in a map, the units
pub(super) struct Table<T> {
/// The bytes `len` from `start` of the chunk `chunk` of `chunks`, or `None` when the chunk is not there or does not hold them all ([`Table::stream_of`]).
pub(crate) fn stream_in(chunks: &[Vec<u8>], chunk: u32, start: u32, len: u32) -> Option<&[u8]> {
pub(crate) fn chunk_for(last: Option<(usize, usize)>, len: usize) -> Option<usize> {
impl<T> Table<T> {
    fn new() -> Table<T> {
    /// for the moment it is made in (a box made and let go for each unit was a hole in the memory the model is being built in). `false`, and nothing entered, when the key has no room, the
    /// room for the stream cannot be had, or `fill` did not make `len` bytes.
    pub(super) fn put_with(&mut self, key: u128, len: usize, made: Made<T>, fill: impl FnOnce(&mut Vec<u8>)) -> bool {

    /// [`Table::put_with`] with the stream given as a box.
    #[cfg(test)]
    pub(super) fn put(&mut self, key: u128, entry: Entry<T>) -> bool {

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
    #[cfg(test)]
    pub(super) fn chunk_count(&self) -> usize {
    #[cfg(test)]
    pub(super) fn chunk_bytes(&self) -> (usize, usize) {
    #[cfg(test)]
    pub(super) fn values_kept(&self) -> usize {
        self.slots.iter().filter(|e| e.value.is_some()).count()
    }
}
/// ([`super::vocab::el::SAME`]). A name holds the copy when the decode keeps units and nothing when it only checks.
#[derive(Default)]
pub(super) struct Defs {

/// A named unit of either kind.
pub(super) enum AnyDef {
    Sheet(Def<Sheet>),
    Section(Def<Section>),
}

/// A named unit: its copy (when the decode keeps units), what reading it cost the items and what unknown content it counted, which each `same` that names it costs
/// again, as a unit that an equal one is the same as ([`Entry`]), and its fingerprint ([`super::unitfp`]), which a `same` inside another unit is.
pub(super) struct Def<T> {
    pub(super) value: Option<Arc<T>>,
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) fp: Stamp,
}

impl AnyDef {
    fn fp(&self) -> Stamp {
impl Defs {
    pub(super) fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    /// How many names are given.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.map.len()
    }

    pub(super) fn get(&self, name: &str) -> Option<&AnyDef> {
    pub(super) fn fingerprint_of(&self, name: &str) -> Option<Stamp> {
    pub(super) fn insert(&mut self, name: String, def: AnyDef) -> bool {
    pub(super) fn mark(&self) -> usize {
    pub(super) fn rollback(&mut self, mark: usize) {
/// What a decode shares: its mode, its keys and its tables.
pub(super) struct Share {
    pub(super) mode: Sharing,
    keyer: Keyer,
    pub(super) sections: Table<Section>,
    pub(super) sheets: Table<Sheet>,
    /// The bytes of the streams the entries hold.
    streams: u64,
    empty_sheet: Arc<Sheet>,
    empty_section: Arc<Section>,
}

/// A kind of unit: where its table is, what stands in for a copy a check does not keep, and how much stream its entries may hold.
pub(super) trait Unit: Sized {
    /// The most bytes of streams the entries hold between all kinds when a unit of this kind is entered.
    const STREAM_ROOM: u64;
    fn table(share: &mut Share) -> &mut Table<Self>;
    fn table_of(share: &Share) -> &Table<Self>;
    fn placeholder(share: &Share) -> Arc<Self>;
    /// A named unit of this kind, as a unit of either kind.
    fn named(def: Def<Self>) -> AnyDef;
    /// The unit of this kind that a name names, if it names one of this kind.
    fn of_kind(def: &AnyDef) -> Option<&Def<Self>>;
}

/// Where the stream of a unit goes: into the hashers that make its key, into a buffer, or against the bytes of a stream that was kept.
trait Sink {
    fn put(&mut self, bytes: &[u8]);
    /// The subtree says something that means what it means only where it stands in its part (a name it gives, or a `same` that names one): see [`walk`].
    fn relative(&mut self) {}
    /// Whether the rest of the stream is of no use (it has differed from the one it is compared with).
    fn done(&self) -> bool {
        false
    }
}

/// The key of a stream, and its length.
struct Hashing {
    a: DefaultHasher,
    b: DefaultHasher,
    len: u64,
    relative: bool,
/// A stream kept.
#[cfg(test)]
struct Recording(Vec<u8>);

#[cfg(test)]
struct Appending<'a>(&'a mut Vec<u8>);
/// A stream compared with one kept: it is the same if every byte is, and nothing more is said or left.
struct Comparing<'c> {
    rest: &'c [u8],
    same: bool,
impl Share {
    pub(super) fn new(mode: Sharing) -> Share {
        Share {
            mode,
            keyer: Keyer { a: RandomState::new(), b: RandomState::new(), collide: false },
            sections: Table::new(),
            sheets: Table::new(),
            streams: 0,
            empty_sheet: Arc::new(Sheet::default()),
            empty_section: Arc::new(Section::new("", None)),
        }
    }

    /// A share whose every unit has the one key: what a target whose hasher keys no one keeps secret can be made to have.
    #[cfg(test)]
    pub(super) fn colliding(mode: Sharing) -> Share {
    /// The key of the unit `root`, in the scope `sc` inside it.
    #[cfg(test)]
    pub(super) fn key(&self, root: &El, sc: &Scope<Ours>) -> u128 {
        self.keyer.key_len(root, sc).0
    }

    /// The key of the unit `root`, in the scope `sc` inside it, the bytes of its stream, and whether it is relative to its part.
    pub(super) fn key_len(&self, root: &El, sc: &Scope<Ours>) -> (u128, u64, bool) {
        self.keyer.key_len(root, sc)
    }

    /// The stream of the unit `root`, in the scope `sc` inside it, of `len` bytes (what [`Share::key_len`] said).
    #[cfg(test)]
    pub(super) fn stream(&self, root: &El, sc: &Scope<Ours>, len: u64) -> Box<[u8]> {

    /// The entry of the unit `root` in its table, if a unit with its key **and its stream** was read before.
    pub(super) fn find<T: Unit>(&self, key: u128, root: &El, sc: &Scope<Ours>) -> Option<&Slot<T>> {
        T::table_of(self).find(key, |stream| same_stream(root, sc, stream))
    }

    /// Whether a unit whose stream is `len` bytes can be entered: its key holds room for another unit, and the streams held are not past what this kind keeps.
    pub(super) fn has_room<T: Unit>(&self, key: u128, len: u64) -> bool {
        T::table_of(self).has_room(key) && self.streams.saturating_add(len) <= T::STREAM_ROOM
    }

    /// What entering a unit of kind `T` whose stream is `len` bytes makes in the table beyond the stream itself, in bytes (the room of a chunk it has to make): to be charged first.
    pub(super) fn chunk_slack<T: Unit>(&self, len: u64) -> u64 {
        let slack = usize::try_from(len).map_or(0, |len| T::table_of(self).chunk_slack(len));
        u64::try_from(slack).unwrap_or(u64::MAX)
    }

    /// Enters a unit read, whose stream of `len` bytes (what [`Share::key_len`] said) is made in the table from `root` in the scope `sc`: [`Share::has_room`] said it could be.
    pub(super) fn enter_walked<T: Unit>(&mut self, key: u128, len: u64, (root, sc): (&El, &Scope<Ours>), made: Made<T>) {
        let Ok(bytes) = usize::try_from(len) else { return };
        if T::table(self).put_with(key, bytes, made, |chunk| walk(root, sc, &mut Appending(chunk))) {
            self.streams = self.streams.saturating_add(len);
        }
    }

    /// Enters a unit read, whose stream is `entry.stream`.
    #[cfg(test)]
    pub(super) fn enter<T: Unit>(&mut self, key: u128, entry: Entry<T>) {

    /// The sheet of a shape that has none of its own: the one empty sheet, when a decode shares, and one made for it when it does not.
    pub(super) fn default_sheet(&self) -> Arc<Sheet> {
        match self.mode {
            Sharing::Off => Arc::new(Sheet::default()),
            Sharing::Keep | Sharing::Count => Arc::clone(&self.empty_sheet),
        }
    }
}

impl Unit for Sheet {
    const STREAM_ROOM: u64 = SHEET_STREAM_BYTES;
    fn table(share: &mut Share) -> &mut Table<Sheet> {
        &mut share.sheets
    }
    fn table_of(share: &Share) -> &Table<Sheet> {
        &share.sheets
    }
    fn placeholder(share: &Share) -> Arc<Sheet> {
        Arc::clone(&share.empty_sheet)
    }
    fn named(def: Def<Sheet>) -> AnyDef {
        AnyDef::Sheet(def)
    }
    fn of_kind(def: &AnyDef) -> Option<&Def<Sheet>> {
        match def {
            AnyDef::Sheet(d) => Some(d),
            AnyDef::Section(_) => None,
        }
    }
}

impl Unit for Section {
    const STREAM_ROOM: u64 = SECTION_STREAM_BYTES;
    fn table(share: &mut Share) -> &mut Table<Section> {
        &mut share.sections
    }
    fn table_of(share: &Share) -> &Table<Section> {
        &share.sections
    }
    fn placeholder(share: &Share) -> Arc<Section> {
        Arc::clone(&share.empty_section)
    }
    fn named(def: Def<Section>) -> AnyDef {
        AnyDef::Section(def)
    }
    fn of_kind(def: &AnyDef) -> Option<&Def<Section>> {
        match def {
            AnyDef::Section(d) => Some(d),
            AnyDef::Sheet(_) => None,
        }
    }
}

/// The two keys of a decode.
struct Keyer {
    a: RandomState,
    b: RandomState,
    /// Every unit has the one key (a test of what a collision does).
    collide: bool,
}

fn tag<S: Sink>(out: &mut S, tag: u8) {
    out.put(&[tag]);
}

/// A string, with its length before it, so that where one ends and the next begins is part of the stream.
fn text<S: Sink>(out: &mut S, mark: u8, text: &str) {
    tag(out, mark);
    out.put(&u64::try_from(text.len()).unwrap_or(u64::MAX).to_le_bytes());
    out.put(text.as_bytes());
}

/// An element's name and attributes, and the prefixes they use that are bound outside the element (an attribute with no prefix is in no namespace). **A name a unit
/// gives (`def`) and a `same` that names one mean what they mean where they stand in their part** (the part's names are the part's own, and the next part gives the
/// same names to other units), so a subtree that holds one is said to be relative to its part, and no unit of the table is the same as it.
fn open<'a, S: Sink>(out: &mut S, e: &'a El, prefixes: &mut BTreeSet<&'a str>) {
    let local = e.name.rsplit_once(':').map_or(e.name.as_str(), |(_, l)| l);
    if local == super::vocab::el::SAME
        || (local == super::vocab::el::LONG && e.attrs.iter().any(|(k, v)| k == super::vocab::at::N_LONG && v == super::vocab::at::DEF))
        || e.attrs.iter().any(|(k, _)| k == super::vocab::at::DEF || k.strip_suffix(super::vocab::at::B64_SUFFIX) == Some(super::vocab::at::DEF))
    {
        out.relative();
    }
    text(out, OPEN, &e.name);
    prefixes.insert(e.name.split_once(':').map_or("", |(p, _)| p));
    out.put(&u64::try_from(e.attrs.len()).unwrap_or(u64::MAX).to_le_bytes());
    for (k, v) in &e.attrs {
        text(out, ATTR, k);
        text(out, ATTR, v);
        if k != "xmlns"
            && !k.starts_with("xmlns:")
            && let Some((p, _)) = k.split_once(':')
            && p != "xml"
        {
            prefixes.insert(p);
        }
    }
}

/// The stream of `root`: its subtree, in order, and the namespace each prefix its names use is bound to in `sc`. Not recursive: the stack is at most as deep as the
/// tree, which the container holds to its ceiling.
fn walk<S: Sink>(root: &El, sc: &Scope<Ours>, out: &mut S) {
    // The prefixes the names of the subtree use, sorted and once each; "" is the default namespace, which a name with no prefix is in.
    let mut prefixes: BTreeSet<&str> = BTreeSet::new();
    open(out, root, &mut prefixes);
    let mut stack: Vec<(&El, usize)> = vec![(root, 0)];
    while let Some((e, at)) = stack.pop() {
        if out.done() {
            return;
        }
        let Some(node) = e.children.get(at) else {
            tag(out, CLOSE);
            continue;
        };
        stack.push((e, at + 1));
        match node {
            Node::El(child) => {
                open(out, child, &mut prefixes);
                stack.push((child, 0));
            }
            Node::Text(t) => text(out, TEXT, t),
            Node::CData(t) => text(out, CDATA, t),
            Node::Comment(t) => text(out, COMMENT, t),
            Node::Pi { target, data } => {
                text(out, PI_TARGET, target);
                text(out, PI_DATA, data);
            }
        }
    }
    for prefix in prefixes {
        text(out, PREFIX, prefix);
        match sc.bound(prefix) {
            Some(uri) => text(out, BOUND, &uri),
            None => tag(out, UNBOUND),
        }
    }
}

/// Whether the stream of `root` is `kept`, byte for byte.
fn same_stream(root: &El, sc: &Scope<Ours>, kept: &[u8]) -> bool {
    let mut out = Comparing { rest: kept, same: true };
    walk(root, sc, &mut out);
    out.same && out.rest.is_empty()
}

impl Keyer {
    /// The key of `root`, a hash of its stream, the stream's length, and whether the subtree is relative to its part (see [`open`]).
    fn key_len(&self, root: &El, sc: &Scope<Ours>) -> (u128, u64, bool) {
#[cfg(test)]
mod tests {
    use super::*;
        let kind =
            |name: &str| defs.get(name).map(|d| (<Sheet as Unit>::of_kind(d).map(|d| d.items), <Section as Unit>::of_kind(d).map(|d| d.items)));
            assert!(share.sheets.put(1, entry(i as u64, &[i as u8])), "{i}");
}

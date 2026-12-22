mod ext;
mod gauge;
mod kept;
mod kept_blobs;
mod save;
mod share;
mod stamp;
mod stream;
mod unitfp;
mod validation;
mod weigh;

pub use blobs::{MemBlobs, StampBucket, blob_extension, blob_path};
pub use data_sets::{encode_data_source, pack_cells, unpack_cells};
pub use decode::{
    DEF_ENTRY_BYTES, PartContext, check_decodes, check_decodes_from, decode, decode_data_source, decode_document_part, decode_from, decode_held,
    decode_master, decode_master_part, decode_page, decode_page_part, decode_shape, decode_sheet, decode_style, part_lists,
};
pub use encode::{encode, encode_held, encode_master, encode_master_by_name, encode_page, encode_shape, encode_sheet, encode_style};
pub use gauge::{Broken, SaveFigures, SaveGrowth, gauge_bytes_read, save_figures, save_growth};
pub use save::{
    PartRole, SaveCaps, SaveThreads, SavedBytes, SavedOwned, SavedPart, encode_for_save, grown_bytes_until, held_bytes, preflight, save_check,
    save_check_within, save_child_items, save_parts, save_parts_bytes, save_parts_owned, save_tree_items, written_len,
};
pub use stamp::{Digest, Stamp, StampCost, content_stamp, content_stamp_counted, stamp_of_bytes};
pub use weigh::{Added, Freed, Released, allocations_walked, grown, held_bytes_of, whole_walks};

/// The namespace every element of the codec is in (`diacraft_doc::DIACRAFT_URN`).
pub const URN: &str = diacraft_doc::DIACRAFT_URN;
/// The prefix the codec writes the namespace under. A reader never relies on it.
pub const PREFIX: &str = "diacraft";

/// What a node of a parsed formula costs the budget, in bytes.
pub const FORMULA_NODE_BYTES: u64 = 128;
/// The items [`Budget::for_open`] allows, summed over every part of the package: 64 million. **An item takes no memory of the budget's** (the bytes are charged apart,
/// and a tree is let go before the next part is read): this is the time a decode may take, at the 8 million items or so a second it makes, and the work of the
/// parse beside it. **A `same` and a unit that an equal one is the same as are charged the items of the unit they stand for**, so that a file of references is
/// charged what the file that says each unit in full would be (a diagram of 350,000 rectangles of 167 items is 58 million); what it takes in time is a pointer
/// for each, and the file's bytes bound that (a part is at most [`OPEN_PART_BYTES`]), so the figure is what the drawing would be and not what the open does.
pub const OPEN_ITEMS: u64 = 64_000_000;
/// The items one tree may have: 2 million, the limit [`open_limits`] reads each part at, and a child of the root of a part read as a stream. A decode holds one such tree at a time
/// ([`PartSource`]), and the document part's tree beside it, which is charged to the model's pool by what it is ([`Budget::reserve_tree`]). It is what is left of the address space
pub const OPEN_TREE_ITEMS: u64 = 2_000_000;
/// The items of the document part's tree that are in no one's charge: 256,000, a tree of 41 MB. A document part is held by the caller, as a tree, beside the model while the pages are
/// read; **what it has beyond this is taken from the model's pool** ([`Budget::reserve_tree`]) for as long as the decode runs, so that the tree and the model together never pass the
/// pool, and a document part of ordinary size costs the drawing nothing. A document part that is read as a stream holds none.
pub const OPEN_DOCUMENT_FREE_ITEMS: u64 = 256_000;
/// [`OPEN_TREE_ITEMS`] items is held in the pool of one tree; what it has beyond that is held back from the model's pool for as long as the child is held**
/// ([`Budget::reserve_child`], as [`Budget::reserve_tree`] does for the document part), so that a child the room of the model cannot hold beside it is refused in the words of the
/// pool, before its tree is made. A part read as a stream has as many children as it has bytes for.
pub const OPEN_ELEMENT_ITEMS: u64 = 4_000_000;
/// The XML items a part of a `.diacraft` may have **in all**: 12,000,000, the format's own limit (the spec's 6.1; 1.0 had 6,000,000, and 1.1 raised it so that a page of the
/// most the `.odg` reader opens is a part of the format). A writer does not write a part that passes it, however the part is made, and a part read as a stream is refused past it.
/// It is not the cap of a tree held whole, which is [`OPEN_TREE_ITEMS`], and not the container's cap of a tree for the other formats (`MAX_XML_NODES`, which the readers of those
/// keep): a part of this many items is read a child at a time and is never a tree.
/// The bytes of one **XML part** an open reads, inflated: 128 MiB. The part's bytes are held while it is parsed, beside the tree that is being made of them. A save
/// refuses a part past it ([`save_parts`]), and a package reader gives each XML entry this cap (a judge of the entry, which may be smaller than [`open_limits`]'s
/// 256 MiB, the cap of every entry: a picture is an entry too, and the blobs are held to their own pool).
pub const OPEN_PART_BYTES: u64 = 128 << 20;

/// The bytes of blobs [`Budget::for_open`] allows: 384 MiB.
pub const OPEN_BLOB_BYTES: u64 = 384 << 20;
/// The bytes of the model and of the blobs **together** that [`Budget::for_open`] allows: 1,344 MiB, the two pools. The blobs are at most [`OPEN_BLOB_BYTES`] of it and the model at most
/// all of it, so that a drawing with no pictures has a model of this much and one with 384 MiB of pictures has [`OPEN_MODEL_BYTES`] ([`Budget::with_lent_blobs`]).
pub const OPEN_POOL_BYTES: u64 = OPEN_MODEL_BYTES + OPEN_BLOB_BYTES;
/// What the model of a drawing may hold **as an edit leaves it**: 1.5 GiB. It is not the pool of an open (a file the open takes is at most [`OPEN_MODEL_BYTES`]): a
/// drawing another program's file made (the `.odg` reader makes 1.4 GB of 350,000 rectangles) is edited, and an edit of it makes a copy of what it changes. It fits the
/// address space with the blobs and what a process has (the constant below says so at compile time), which a model of more would not: that is what the engine's
/// `Session::edit_if` refuses an edit past (the session's held count, `held_bytes_of`). **It is not what a `.diacraft` save writes**, which is held to the open's pool and charged
/// more than this count: an edit of a drawing that saves so is judged by the save's own check besides ([`save_check`], the engine's `session/saveable.rs`).
pub const EDIT_MODEL_BYTES: u64 = 3 << 29;
/// The inflated bytes of a package an open reads, XML parts and blobs together: 512 MiB. Only one part is in memory at a time, so what the package holds in all is a
/// matter of time and not of memory; **the file is in memory**, as a slice, while the container reads it ([`OPEN_FILE_BYTES`]).
pub const OPEN_PACKAGE_BYTES: u64 = 512 << 20;
/// The bytes of the file an open reads, which the caller holds as a slice while the container reads it: the package's cap and 64 MiB (the most a file may be above what
/// it holds, which the spec's 6.4 says: the directory of the archive and the headers of its entries). The file of a package is no more than it, and a caller refuses a
/// larger one before it reads it.
pub const OPEN_FILE_BYTES: u64 = OPEN_PACKAGE_BYTES + (64 << 20);
/// What the budget is held to: 3,000,000 KiB, the address space the tests give a process that opens a hostile drawing (`ulimit -v 3000000`).
pub const ADDRESS_SPACE_BYTES: u64 = 3_000_000 << 10;

/// What a process may hold in the worst case that an open of a package at [`open_limits`] and the budget of [`Budget::for_open`] allow: **the file** (a slice, as the
/// container reads it: [`OPEN_FILE_BYTES`]), **the tree of one part, and the document part's tree up to what is in no one's charge** ([`OPEN_DOCUMENT_FREE_ITEMS`]; the rest of it is
/// in the model's pool), the bytes of that part twice (as inflated, and as the strings of its tree, which exceed the bytes a tree is counted at an item with), the blobs, the model
/// (and the document part's tree beyond what is free), and what a process has before it opens anything.
pub const OPEN_WORST_BYTES: u64 = OPEN_FILE_BYTES
    + OPEN_TREE_ITEMS * cost::TREE_ITEM_BYTES
    + OPEN_DOCUMENT_FREE_ITEMS * cost::TREE_ITEM_BYTES
    + 2 * OPEN_PART_BYTES
    + OPEN_BLOB_BYTES
    + OPEN_MODEL_BYTES
    + cost::BASE_BYTES;

/// What a process may hold in the worst case **while a drawing is saved a part at a time** ([`save_parts_bytes`]): the model of the drawing as it is held (the figure that
/// the save refuses a drawing past, [`OPEN_MODEL_BYTES`]), the tables of streams that the check of the save keeps ([`SECTION_STREAM_BYTES`]), the tree of the child in hand
/// at the most items a child may have ([`OPEN_ELEMENT_ITEMS`]), its strings (the bytes a part may be), the blobs, and what a process has. The caller's file is not held: the
/// parts are handed over as they are made. It is arithmetic and not only a measurement: the constants say at compile time that it fits.
pub const SAVE_WORST_BYTES: u64 =
    OPEN_MODEL_BYTES + SECTION_STREAM_BYTES + OPEN_ELEMENT_ITEMS * cost::TREE_ITEM_BYTES + OPEN_PART_BYTES + OPEN_BLOB_BYTES + cost::BASE_BYTES;
// A drawing of a larger model is saved with a tree of fewer items ([`save_tree_items`]): at the most a save holds (an edit's figure) it still has a million.
const _: () = assert!(
    (ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20 - EDIT_MODEL_BYTES - SECTION_STREAM_BYTES - OPEN_PART_BYTES - OPEN_BLOB_BYTES - cost::BASE_BYTES)
        / cost::TREE_ITEM_BYTES
        >= 1_000_000,
    "a save of the largest model has no room for a tree"
);

// The open budget is sized so that its pools and the one tree of the part being read fit under [`ADDRESS_SPACE_BYTES`] together, at their worst, with a twentieth of
// it to spare. A figure moved so that this fails does not compile.
const _: () = assert!(OPEN_WORST_BYTES <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20, "the open budget does not fit the address space");
const _: () = assert!(SAVE_WORST_BYTES <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20, "the save does not fit the address space");
const _: () = assert!(OPEN_BLOB_BYTES <= OPEN_PACKAGE_BYTES, "the blobs are a part of the package");
// What the model may hold as an edit leaves it, with the blobs and a process's own, fits the address space with a twentieth to spare.
const _: () = assert!(
    EDIT_MODEL_BYTES + OPEN_BLOB_BYTES + cost::BASE_BYTES <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20,
    "the model of an edited drawing does not fit the address space"
);
const _: () = assert!(OPEN_PART_BYTES <= OPEN_PACKAGE_BYTES, "a part is a part of the package");

/// The number of a blob: the order of its first use, from 0 (the document, then the pages, then the masters).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlobId(pub u32);

/// Where the encoder puts the byte strings of the model: it stores each distinct one once and numbers it. The numbering is the order of first
/// use, so that the same model always gets the same numbers.
pub trait BlobSink {
    /// Stores `bytes` (of media type `media_type`) unless an equal byte string is held already, and gives its number.
    fn put(&mut self, bytes: &Arc<[u8]>, media_type: &str) -> Result<BlobId, CodecError>;
}

/// Where the decoder finds the byte strings of the model.
pub trait BlobSource {
    /// The bytes of blob `id`, or `None` when they are lost (a damaged or missing entry): a lost blob is a note and a picture that is not shown
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>>;
}

/// Where a decode finds the trees of the parts a document part lists, **one at a time**: it asks for a part, reads it, lets the tree go, and then asks for the
/// next, so that the trees it holds at once are the document's and one part's, whatever the number of pages. A caller that reads a package gives
/// each part by parsing it when it is asked for, at limits whose depth and items it holds one tree to ([`open_limits`]) and with the part's bytes let go once the tree
pub trait PartSource {
    /// What a part is when it is given: the tree itself, or a reference to it.
    type Tree: std::borrow::Borrow<El>;

    /// The tree of the page part listed at `index` (counted from 0, in the order of the document part's list) under `name`. Asked once for each page, in order.
    fn page(&mut self, index: usize, name: &str) -> Result<Self::Tree, CodecError>;

    /// The tree of the master part listed at `index` under `name`. Asked once for each master, after every page.
    fn master(&mut self, index: usize, name: &str) -> Result<Self::Tree, CodecError>;

    /// How many pages and masters this source holds, when it holds them all: the lists are then checked against it before anything is read. `None` for a source
    /// that reads a part when it is asked.
    fn counts(&self) -> Option<(usize, usize)> {
        None
    }

    /// The bytes of the page part at `index`, **when the source holds the part as bytes and would have the decoder read it as a stream**: the decoder reads the root's
    /// start tag and then each child of the root, whole, one at a time, so that what it holds of the part is one child's tree and the part's bytes, and a page of any
    /// number of shapes is read (a page held as a tree is at most [`OPEN_TREE_ITEMS`] items). `Ok(None)`, the default, has the decoder ask for the tree
    /// ([`PartSource::page`]). A part's bytes are held to [`OPEN_PART_BYTES`], and what a stream refuses is said in the codec's words and not as the XML reader's classes.
    /// The bytes are let go once the part is read.
    fn page_bytes(&mut self, index: usize, name: &str) -> Result<Option<Cow<'_, [u8]>>, CodecError> {
        let _ = (index, name);
        Ok(None)
    }

    /// [`PartSource::page_bytes`] for the master part at `index`.
    fn master_bytes(&mut self, index: usize, name: &str) -> Result<Option<Cow<'_, [u8]>>, CodecError> {
        let _ = (index, name);
        Ok(None)
    }
}

/// The parts of a model as trees, in the order a package stores them: `pages` and `masters` each with the ID of its model object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded {
    /// The document part, with the lists naming the other parts and the blobs.
    pub document: El,
    /// Each page's part, in page order, with the page's `ID`.
    pub pages: Vec<(u32, El)>,
    /// Each master's part, in master order, with the master's `ID`.
    pub masters: Vec<(u32, El)>,
}

/// What a document part lists: the part of each page and of each master, in order, and each blob.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartLists {
    /// Each page's `ID` and the name of its part.
    pub pages: Vec<(u32, String)>,
    /// Each master's `ID` and the name of its part.
    pub masters: Vec<(u32, String)>,
    /// Each blob, in order of number.
    pub blobs: Vec<BlobRecord>,
}

/// One blob of the list in a document part: its number, the name of its entry, its media type, and what it holds (its size and the stamp of its
/// bytes), by which a reader knows a blob that lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlobRecord {
    pub id: BlobId,
    /// `blobs/<n>.<ext>` ([`blob_path`]).
    pub path: String,
    pub media_type: String,
    pub size: u64,
    pub stamp: Stamp,
}

/// What a decode lost or did not understand, for the note a person is shown. Each is counted by what it names, never listed by a name from the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeNote {
    /// A picture's bytes are lost (no entry, or one that does not match its record): the shape shows none. One for each blob.
    PictureLost { blob: BlobId },
    /// A theme's bytes are lost: the theme is left out.
    ThemeLost { part: String },
    /// A part's bytes are lost: the part is left out.
    PartLost { name: String },
    /// Elements and attributes the codec does not know, which no slot held, `count` of them.
    Unknown { count: u64 },
}

/// The container limits an open reads a package at, for the budget [`Budget::for_open`] makes: the package is [`OPEN_PACKAGE_BYTES`], an entry is the container's
/// 256 MiB (an XML part is held to [`OPEN_PART_BYTES`] besides, by the caller's judge of the entry), a tree is [`OPEN_TREE_ITEMS`] items, and as deep as the
/// container reads. **A caller reads one part at a time** ([`PartSource`]): it parses a part at these limits when the decode asks for it, and lets the part's bytes
/// go once the tree is made.
pub fn open_limits() -> Limits {
    let mut limits = Limits { max_package_bytes: OPEN_PACKAGE_BYTES, ..Limits::default() };
    limits.xml.max_nodes = usize::try_from(OPEN_TREE_ITEMS).unwrap_or(usize::MAX);
    // A part of the codec is as deep as 200 nested shapes and a kept element at its own cap of 200 levels beside them, which the container's default of 200
    // levels refuses: the open reads at the container's ceiling, the deepest the container reads at all.
    limits.xml.max_depth = diacraft_container::limits::XML_DEPTH_CEILING;
    limits
}


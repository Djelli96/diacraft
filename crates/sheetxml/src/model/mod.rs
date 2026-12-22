//! The whole-model codec: a [`Document`] as XML in DiaCraft's namespace, and back, so that `decode(encode(m)) == m` for every model the engine can
//! hold (the design's section 2).
//!
//! **What it makes.** [`encode`] gives the parts a `.diacraft` package stores as trees: the document part, one part for each page and one for
//! each master ([`Encoded`]). A fragment of the model has its own pair of functions ([`encode_shape`] and [`decode_shape`], [`encode_page`] and
//! [`decode_page`], and the rest), for the carriers inside a VSDX file or an `.odg`, and for `crates/odg/src/ext/body.rs`, whose shape layer this
//! module's was ported from. A picture or a theme or any other byte string the model holds is not in the XML: it goes to a [`BlobSink`], which
//! numbers it and stores it once, and the element names the [`BlobId`] (the design's 1.5).
//!
//! **The vocabulary** is [`vocab`]: one table of every element and attribute, with the default the decoder assumes when it is absent. Elements are
//! in `urn:app.diacraft:extension` under the prefix `diacraft`; a reader matches the namespace and never the prefix.
//!
//! **Exact.** What the codec reads back is what it was given, by value. The rules that make it so:
//!
//! * a typed field is an attribute, named after the field; a field equal to its stated default is not written;
//! * what the model has no field for ([`RawAttrs`], [`Passthrough`]) is data: `attr` and `kept` children, and a kept element is an `el` element
//!   holding its name as an attribute, never literal XML, so that its prefixes cannot clash with the codec's and a kept attribute cannot clash with
//!   a typed one;
//! * a string that holds a character XML 1.0 forbids is written in base64 (an attribute takes the suffix `-b64` on its name, a `txt`, `comment`,
//!   `pi` or `t` element a `b64="1"` flag), and a string longer than [`escape::ATTR_MAX_BYTES`] goes in a child element `s` of its own: the XML
//!   reader caps an attribute by the bytes as written, which escaping makes six times the value;
//! * text keeps every blank, and every run of characters is an element of its own where a bare text node would merge with its neighbour or vanish;
//! * a number is its shortest decimal text, `-0.0` is kept, and a value that is not finite is a named token ([`escape::f64_text`]);
//! * an absent value and an empty one stay apart, and so do an absent `extra` and an empty one;
//! * each object that has an extension slot ([`diacraft_doc::Ext`]) has one `ext` child for what the slot holds of ODF and of VSDX, and writes nothing
//!   for a slot that holds only defaults;
//! * **what a newer build wrote** (an attribute or an element this build's vocabulary does not have, or that is in another namespace) is kept in the
//!   object's `native` slot, and written back where it was, as the XML it was read as, with the namespace declarations its names use, so that the same
//!   or a newer build reads it as its own; a record that has no slot (a colour entry, a part, a relationship, a content-type row, a custom property, a
//!   definition, a held value) keeps its unknown content in its owner's native slot under `kind[key]` (NP7). **The key** is the record's identity where it
//!   has one of its own (a colour's index, a part's name, a relationship's source and ID, a shape's ID, a row's name or `IX`): never its position. Within a
//!   list that has none, **the ordinal within the owner's list is the key** (Call 24): the held values of one group (`held[fill.0]`, `held[fill.1]`), the
//!   paragraphs of a text (`paragraph[p]`), the runs of a paragraph (`run[p.r]`) and the held values of a style (`held-style[p.group.n]`), so that every
//!   value keeps what a newer build wrote on it. The place of an unknown element is the number
//!   of known children that came before it, and a write puts it after as many as it writes: a document read from a file that held a known child the codec
//!   does not write again (a theme whose bytes are lost, a second `sheet`, a default `props`) is written with the place closed up, and from that write on
//!   it is exact; the bytes of a second write are the first's.
//!
//! **Never crash.** A decode is charged to a [`Budget`] before it allocates: one item for each element and attribute, text by its bytes, a formula by its
//! nodes, a picture by the size its blob record states, each shape against the shape cap, and the depth of shapes before the shape is built. **What an object
//! costs is what it costs where it stands**: a map of cells allocates a leaf of eleven slots at its first cell, and a list of kept nodes room
//! for four at its first, so a place that holds one thing costs what a place of four does, and the decoder charges the nodes of each map and the room of each
//! list as it makes them ([`cost`]); the frame of an element that declares a namespace is charged before it is made, and an element declares at most
//! [`ns::MAX_PREFIXES_PER_ELEMENT`] prefixes. An encode counts the items of each part and refuses what the XML reader would refuse, so that no file is written
//! that cannot be opened. The trees the codec makes keep to the container's depth ceiling, and a kept element is copied with a stack of its own.
//!
//! **One budget for an open and for a save.** [`Budget::for_open`] is what a decode of a package may spend, and a save asks the same first: each part as written
//! within the part cap and the package cap ([`written_len`] counts the bytes the writer makes, without making them), and the parts decoded as an open decodes
//! them, within the same budget ([`check_decodes`], each page let go as it is read). A save that passes is a package an open takes. [`save_parts`] holds one
//! part's tree at a time and [`encode_for_save`] every part's, held to what one tree may have ([`OPEN_TREE_ITEMS`]); a decode asks its [`PartSource`] for one
//! part at a time, and lets the tree go before it asks for the next ([`decode_from`]).
//!
//! **Equal sheets and sections are one allocation** (`share`). A decode keeps one copy of each sheet and each section it reads and gives every later equal one that
//! copy, charged as a reference; a write makes its own copy of what it changes, as the model always has. **What an edit unshares is charged by the edit, not by the
//! open**: a drawing of a million shapes that hold one sheet is a sheet and a million pointers until each shape is edited, and the open charges what it holds.
//! The engine's edit path refuses an edit that would make the model held pass [`EDIT_MODEL_BYTES`], in words (`Session::edit_if`, counting with
//! [`held_bytes_of`]), and, for a drawing that saves as a `.diacraft` file, an edit that would leave one the save does not write ([`save_check`]); a save counts the model it holds, each allocation once, before it makes a tree. **A file says a shared sheet or section once**
//! (`same`, the vocabulary's 3.19): the encoder writes a unit that the model holds in more than one place of a part in full the first time, with a name, and as a
//! `same` that names it after, so that the file is what the model holds and the tree of a part is no more than that.
//!
//! **Capacity** (measured on beast, 2026-11-21; `tests/it/model_capacity.rs`, and the readers' own drawings in `crates/odg/tests/it/native_capacity.rs` and
//! `crates/vsdx/tests/it/native_capacity.rs`). The pools, the file and the one tree being read fit under 3 GB together (the constants say so at compile time,
//! [`OPEN_WORST_BYTES`]; a save's, [`SAVE_WORST_BYTES`], and the items of its trees come down as the model it holds grows, [`save_tree_items`]): **a tree of 2 million items, a model of
//! 960 MiB (with the document part's tree beyond 256,000 items in it), blobs of 384 MiB, a package of 512 MiB.** A page or a master is read and written **as a stream of the children
//! of its root** (`PartSource::page_bytes`, `save_parts_bytes`): what bounds it is the bytes of the part (128 MiB), a child (a shape and what it holds) of 4 million items (the first 2 million in the pool of one tree, and what is beyond held back from the model's pool while the child is held), and the format's own limit of 12,000,000 items for a part in all
//! ([`FORMAT_PART_ITEMS`], the spec's 6.1, which a writer does not pass and a reader refuses: a page of `.odg` rectangles that each have a sheet of their own is 121 items a shape, and the 76,000
//! of them that the reader opens are a page of 9.2 million); a part held whole is at most 2 million items. A file says a shared sheet or section **once** (`same`), by value as well as by address, and a decode shares what is
//! equal, so a drawing of shapes that hold one path holds one path. What an edit unshares is charged by the edit (the engine's `Session::edit_if`, which refuses an edit that would leave
//! more than [`EDIT_MODEL_BYTES`], 1.5 GiB), and an open counts what a file holds. **What binds is the pool of the model** (960 MiB, 1,344 MiB when the blobs are few), or the items a part may have: the figures are in `docs/gaps.md`, F31.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use diacraft_container::Limits;
use diacraft_container::xml::{El, XmlWriteError};

mod blobs;
pub(crate) mod byvalue;
mod comments;
pub mod cost;
mod data_sets;
mod decode;
mod encode;
pub mod escape;
pub mod vocab;
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use save::expected_bytes;
pub use share::{BUCKET_MAX, SECTION_STREAM_BYTES, SHARE_ENTRY_BYTES, SHARED_REF_BYTES, SHEET_STREAM_BYTES};
#[cfg(kani)]
pub(crate) use share::{chunk_for, stream_in};
    /// (the design's 1.5), never a refusal.
/// is made, and one that already holds the trees ([`decode`]) gives references to them.
/// formula at [`FORMULA_NODE_BYTES`] for each node of its parse, the figure the formula crate gives (a tree costs 128 bytes a node). An element that costs one
    sharing: bool,
    child_items: u64,
}

/// for a tree once the pools and the file are held ([`OPEN_WORST_BYTES`]). (It was 4 million until a later change, which made the room for a larger pool of the model.)
/// The items **one child of the root of a part read as a stream** may have, whatever room there is (a shape and what it holds, a connect, a sheet): 4,000,000, what a part
/// was held to before pages were streams, so that a group of tens of thousands of shapes or a path of hundreds of thousands of rows that fit then fit now. **A child of up to
pub const FORMAT_PART_ITEMS: u64 = 12_000_000;
/// The bytes of model [`Budget::for_open`] allows: 960 MiB (it was 640 MiB until a later change, when the tree of a part came down from 4 million items to 2 million and a part
/// was read a child at a time). It is what [`OPEN_WORST_BYTES`] leaves once the file, one tree, the parts' bytes, the blobs and what a process has are held.
pub const OPEN_MODEL_BYTES: u64 = 960 << 20;
    /// (the pools are sized as a sum that fits the address space, [`OPEN_WORST_BYTES`]), the blobs at most their own, and a drawing with no pictures has the whole for its model.
    /// This budget, with a pool of blobs of at most `bytes` ([`save_check_within`] asks with a smaller one).
    /// This budget, with `bytes` of the model's room that no charge may take ([`save_check`] leaves a margin of the open's pool so).
    /// passes it stays under [`ADDRESS_SPACE_BYTES`] with the tree of the part it is reading held beside the model it makes**, which the constants say at compile
    /// time ([`OPEN_WORST_BYTES`]) and the tests of `model_pools.rs` hold with every pool at its limit at once (a child under `ulimit -v 3000000`).
    /// * **Bytes: [`OPEN_MODEL_BYTES`]**, 960 MiB, and the room of the blobs' pool that the blobs have not spent ([`OPEN_POOL_BYTES`], 1,344 MiB between the two; at most 128 bytes for each byte
    /// [`OPEN_WORST_BYTES`] (2,911,096,832 bytes) at their worst, **all of which one file can reach**: a pool is not another's slack. A caller with less memory
    pub fn charge_text(&mut self, len: usize) -> Result<(), CodecError> {
        self.charge_bytes(cost::text_bytes(len))
    }

    /// Takes `n` bytes of the model: a price the decoder worked out ([`cost`]), or text already charged as [`Budget::charge_text`] charges it.

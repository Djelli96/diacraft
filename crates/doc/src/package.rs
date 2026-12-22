//! Format tags, the extension slot, and the package-level data the model holds beside its cells (the native-format design's §3).
//!
//! **Why this exists.** The model is the only record of a drawing that came from a foreign file, so everything that file holds and the model does not
//! rebuild from its own fields needs a home here, as data: each element, attribute, part and relationship. A construct goes to the first home that fits
//! (a cell, a held value beside stand-in cells, a typed slot, tagged kept data), and **each format's data is tagged** and sits beside the cells without
//! ever overriding them. These are plain data: no parsing, no I/O.
//!
//! **The tags.** The existing `raw` and `passthrough` fields (and [`crate::TextPart::Raw`]) stay the VSDX format's. ODF's kept markup and typed held values
//! are in the [`odf`](crate::odf) slot of each object, and what a newer DiaCraft wrote and this build does not know is in the `native` slot, which no writer
//! of either format emits. A part of the package is tagged by [`Format`].
//!
//! **One slot per object.** [`Ext`] is that one slot: a single pointer, null when nothing is held, so an object that carries none pays 8 bytes and a
//! clone takes one reference count. Its equality is by hand: **a slot holding only defaults equals an absent one**, so a reader that took the slot for a
//! write and added nothing cannot break `decode(encode(m)) == m`.
//!
//! **Which reader fills what, and which writer reads it** (§3.4): the VSDX reader fills [`Format::Vsdx`] parts, [`VsdxHeld`], the `vsdx` side of each
//! slot and the part names; the `.odg` reader fills [`Format::Odf`] parts and the `odf` data of each slot (`odf.rs`); fills [`Format::Native`]
//! parts and the `native` side. Each model writer writes its own format's data natively and sends the other's to its carrier.

use std::sync::Arc;

use crate::raw::{Passthrough, RawAttrs, RawElement, RawNode};
    /// An unknown-role part of a newer `.diacraft` (placement note 11, Call 19). Filled by and written back by it; no foreign
    /// Unknown content of a newer `.diacraft`: filled by the decoder, never written into either foreign format.
    pub native: Kept,
}

/// The extension slot of an object: one pointer, null when it holds nothing. See the module documentation.
///
/// `PartialEq` is by hand, and the one rule is: **the slot is equal to what it holds when that is not all defaults, and to an absent one when it is**.
/// [`Ext::get`], [`Ext::is_empty`] and [`Ext::tidy`] follow the same rule.
impl<T> Default for Ext<T> {
    fn default() -> Ext<T> {
        Ext(None)
    }
}

/// [`VsdxHeld::names_diacraft`] reads it back.
pub const DIACRAFT_APPLICATION: &str = "DiaCraft";
            RawNode::Element(e) if e.name.rsplit(':').next() == Some("Application") => {
                let text: String = e
                    .children
                    .iter()
                    .filter_map(|node| match node {
                        RawNode::Text(text) => Some(&**text),
                        _ => None,
                    })
                    .collect();
                Some(text.chars().take(64).collect())
            }
    pub fn names_diacraft(&self) -> bool {

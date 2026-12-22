//! What the model has no field for in an element the reader types, and holding it.
//!
//! The model holds an element's attributes, comments and unknown children where it has a place for them (`raw`, `Passthrough`, a typed field
//! that reproduces the text). An element the reader reads into a typed place with no field for the rest (`Colors`, `ColorEntry`, `Rel`,
//! `Shapes`, `Text`, `Connects`, a part's root, ...) used to drop a foreign attribute, a namespace declaration, a comment or a child, and to
//! count each under a class word. **Each is held** in the `vsdx` side of the extension slot of the object the element belongs to
//! (`Ext`, `ExtData::vsdx`), under the element's local name: a [`Kept`] of its foreign attributes (the declarations among them) and of its comments,
//! instructions, text and child elements, each after as many of the element's typed children as came before it (`Placed::after`, as everywhere else in
//! the model). A colour entry's key adds its `IX` (`ColorEntry/24`).
//!
//! **Which object owns which place.**
//!
//! | The element | Held on | Under the key |
//! |---|---|---|
//! | the document part's root, `Colors`, `ColorEntry`, `FaceNames`, `StyleSheets` | the document | `VisioDocument`, `Colors`, `ColorEntry/<IX>`, `FaceNames`, `StyleSheets` |
//! | the roots of the pages index and the masters index | the document | `Pages`, `Masters` |
//! | `FaceName` | the font's own slot | `FaceName` |
//! | the `Rel` of a page or master row | the page or master | `Rel` |
//! | the root of a page or master part, its `Shapes` and its `Connects` | the page or master | `PageContents` or `MasterContents`, `Shapes`, `Connects` |
//! | the `Shapes` of a group | the group's shape | `Shapes` |
//! | `Text` (its attributes: its parts are its comments and children) | the text | `Text` |
//! | the `Rel` of a `ForeignData` | the `ForeignData` | `Rel` |
//! | `Connect` (its attributes are its `raw`) | the connect | `Connect` |
//!
//! **What the file was spelt as, where the model holds a field and not the spelling** (lossless means the same content): a row of the pages index or the masters index that had no
//! `PageSheet` holds an entry `NoPageSheet` (empty: its presence says it), a document part that had no `FaceNames` holds `NoFaceNames` on the document, and a row of
//! the pages index that had no `Name` holds `NoName` (the model's name is then the `NameU`, and a writer writes no `Name` while it still is); a `ForeignData` whose text came
//! before its `Rel` holds `TextFirst`; a shape or a style whose own kept nodes and whose
//! sheet's kept nodes interleave holds `KeptOrder` (`order`: one letter for each, `S` for the element's and `H` for the sheet's, in the order of the file); a part in the namespace of 2011 holds its
//! `xmlns` in the entry of its root (the standard declaration is that of 2012). The property parts hold, in `VsdxHeld::props_rest`, an entry `coreProperties/{field}` or `Properties/{field}` for each
//! field element that has attributes or nodes beside its text (the entry of `created` and `modified` is held when empty too: a time with no `xsi:type`), `coreProperties/-title` for a core part with
//! no title, `{root}/-order` for fields that are not in the order a writer makes them in, and `-absent/{type}` (`core-properties`, `extended-properties`,
//! `custom-properties`) for a property part the package's relationships name and the package does not hold.
//!
//! A key can come up twice on one owner only for a colour entry whose `IX` is used twice: the entries are held in the order the file had them.
//!
//! **What is not held.** The standard declarations of a part's root (the default namespace of the vocabulary and `r` for the relationships namespace) are
//! not: every writer regenerates them. Blank text between elements is layout, as everywhere (`passthrough.rs`).
//!
//! **Charged before it is kept.** Every attribute, node and slot is taken from the read's pool before it is made, like everything the reader keeps
//! (`cost.rs`); a file past the pool is refused in words.
use crate::cost;
use crate::reader::Reader;

    fn interleaved(self) -> Option<String> {
        (self.seen.0 > 0 && self.seen.1 > 0).then_some(self.order)
    }
}
/// The container's parser makes a list of attributes with room for four at its first, so an element of one attribute holds the room of four, and a list of children
/// has room for what doubling left it: this is what the tree holds and not what an average item costs. No recursion.
/// The figures of one XML tree that [`XmlMetrics`] keeps the largest of: a pure function of the tree, so that they can be taken on another thread than the read's.
mod tests {
}

//! The limits of a read: each is checked before what it counts is stored, and none is a time.

use diacraft_container::limits::{MAX_XML_ATTR_BYTES, MAX_XML_DEPTH};
use diacraft_doc::{MAX_MASTERS, MAX_PAGES, MAX_STYLES};

/// The most bytes a file may hold.
pub const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;

/// What one item of the parsed tree may cost at the worst, with the strings counted apart: an element with one child holds a list with room for four.
/// The VSDX reader measured the same figure for the same parser.
pub(crate) const TREE_ITEM_BYTES: u64 = 368;

/// The limits a legacy XML drawing is read within. A file past one of the first group is refused whole. The last four
/// leave out one item, or cut one text, and the summary counts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The bytes of the file.
    pub input_bytes: usize,
    /// Elements, attributes, text runs and the rest of the XML tree.
    pub xml_items: usize,
    /// Nested elements.
    pub xml_depth: usize,
    /// The bytes of one attribute's value.
    pub attribute_bytes: usize,
    /// Cells, all sheets together.
    pub cells: usize,
    /// Shapes, all pages and masters together.
    pub shapes: usize,
    pub pages: usize,
    pub masters: usize,
    pub styles: usize,
    /// Nested groups.
    pub group_depth: usize,
    /// The bytes of memory the read may hold, the file included.
    pub memory: u64,
    /// Formula nodes that are parsed: a formula past them is kept as its text and its last value.
    pub formula_nodes: usize,
    /// Decoded bytes of one picture or icon.
    pub binary_bytes: usize,
    /// Decoded bytes of all pictures and icons.
    pub all_binary_bytes: usize,
    /// Characters of one shape's text, and bytes of one string value.
    pub text: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            input_bytes: MAX_FILE_BYTES,
            xml_items: 4_000_000,
            xml_depth: MAX_XML_DEPTH,
            attribute_bytes: MAX_XML_ATTR_BYTES,
            cells: 2_000_000,
            shapes: 500_000,
            pages: MAX_PAGES,
            masters: MAX_MASTERS,
            styles: MAX_STYLES,
            group_depth: 64,
            memory: u64::MAX,
            formula_nodes: 8_000_000,
            binary_bytes: 64 * 1024 * 1024,
            all_binary_bytes: 256 * 1024 * 1024,
            text: 1024 * 1024,
        }
    }
}

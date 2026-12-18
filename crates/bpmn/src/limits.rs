//! The limits of a read, each inside the range the specification gives it.
//!
//! A file past a limit is refused in words that name the limit, unless the row says that something is cut or left out and counted. No limit is a time.

/// Most bytes of a file, checked before it is read whole.
pub const MAX_FILE_BYTES: usize = 16 << 20;

/// Most levels of XML elements, the root's own counted.
pub(crate) const MAX_XML_DEPTH: usize = 128;

/// Most items of the XML tree: elements, attributes, runs of text and the rest.
pub(crate) const MAX_XML_ITEMS: usize = 1_000_000;

/// Most bytes of one attribute's value.
pub(crate) const MAX_ATTRIBUTE_BYTES: usize = 256 << 10;

/// Most `xmlns` declarations of one element, and of the whole file.
pub(crate) const MAX_DECLARATIONS_EACH: usize = 64;
pub(crate) const MAX_DECLARATIONS: usize = 65_536;

/// Most levels of sub-processes, one inside the next.
pub(crate) const MAX_SUB_PROCESS_DEPTH: usize = 32;

/// Most levels of lane sets, one inside the next.
pub(crate) const MAX_LANE_SET_DEPTH: usize = 16;

/// Most shapes drawn on all pages together, pools and lanes not counted.
pub const MAX_NODES: usize = 5_000;

/// Most connectors drawn on all pages together.
pub const MAX_LINKS: usize = 8_000;

/// Most lanes of one pool.
pub const MAX_LANES: usize = 128;

/// Most pools on all pages together.
pub const MAX_POOLS: usize = 256;

/// Most diagrams made into pages. The rest are left out and counted.
pub const MAX_PAGES: usize = 128;

/// Most waypoints of one edge. The path of an edge with more is left out and counted, and the edge is routed.
pub const MAX_WAYPOINTS_EACH: usize = 10_000;

/// Most waypoints of all edges.
pub(crate) const MAX_WAYPOINTS: usize = 200_000;

/// Most event definitions of one event, the ones it refers to counted.
pub(crate) const MAX_EVENT_DEFINITIONS: usize = 256;

/// Most characters of one text. A longer text is cut and counted.
pub const MAX_TEXT_CHARS: usize = 16_384;

/// Furthest a coordinate is from 0, and the largest width or height, in units of the diagram.
pub const MAX_COORDINATE: f64 = 1_000_000.0;

/// What an item of the XML tree and what is read of it take, in bytes.
pub(crate) const ITEM_BYTES: usize = 256;

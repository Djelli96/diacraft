//! The limits of a read, each inside the range the specification gives it.
//!
//! A file past a limit is refused in words that name the limit, unless the row says that something is cut or left out and counted. No limit is a time.

/// Most bytes of a file, checked before it is read whole.
pub const MAX_FILE_BYTES: usize = 16 << 20;

/// Most bytes of one name or string, after `+` joins its parts.
pub(crate) const MAX_ID_BYTES: usize = 1 << 20;

/// Most levels of subgraphs and braces inside the graph's own.
pub(crate) const MAX_DEPTH: usize = 24;

/// Most statements.
pub(crate) const MAX_STATEMENTS: usize = 65_536;

/// Most nodes.
pub const MAX_NODES: usize = 8_192;

/// Most edges, counted for a whole statement before any of its edges is made.
pub const MAX_EDGES: usize = 16_384;

/// Most attributes of one object, its own and the defaults it takes.
pub(crate) const MAX_ATTRIBUTES: usize = 128;

/// Most bytes of attribute text, every value counted once for each object that holds it.
pub(crate) const MAX_HELD_TEXT: usize = 128 << 20;

/// Most points of all the edges' paths, a path counted once for each edge that holds it.
pub const MAX_POINTS: usize = 1_000_000;

/// Most points of one edge's path. A longer one is left out and counted, and the edge is routed.
pub const MAX_POINTS_EACH: usize = 16_384;

/// Most steps of the walks that find the nodes of a subgraph an edge names, and of the merges of a `strict` graph. Only a file that names one large subgraph again and again comes
/// near it: the walks of any other are bounded by its statements.
pub(crate) const MAX_STEPS: usize = 64_000_000;

/// Most bytes the reader keeps beside the file, whatever it is allowed.
pub(crate) const MAX_MEMORY: usize = 512 << 20;

/// Most characters of a label's shown text. A longer label is cut and counted.
pub const MAX_LABEL_CHARS: usize = 8_192;

/// Most elements open at once in an HTML-like label. A deeper label is shown as its text without its tags.
pub(crate) const MAX_HTML_DEPTH: usize = 256;

/// Furthest a coordinate is from 0, in points.
pub(crate) const MAX_COORDINATE: f64 = 720_000.0;

/// Largest width, height, space or pad, in inches.
pub(crate) const MAX_INCHES: f64 = 10_000.0;

/// Largest font size and line width, in points.
pub(crate) const MAX_POINT_SIZE: f64 = 1_000.0;

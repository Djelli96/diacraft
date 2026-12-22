
/// The most connection points a shape may hold after a doubling: what a snap reads of one shape and what a connector end looks at.
pub const MAX_POINTS_PER_SHAPE: u32 = 256;

/// The most `Connection` rows of one shape that are read, counted over the shape, its master and the styles before any is merged.
/// The least and the most a call may ask the minimum distance between points to be, in paper inches (0.01 in to 2 in).
pub const MIN_MIN_GAP: f64 = 0.01;
pub const MAX_MIN_GAP: f64 = 2.0;

/// The minimum distance between points a doubling keeps when a call gives none, in paper inches: 3 mm.
pub const DEFAULT_MIN_GAP: f64 = 3.0 / 25.4;

pub const MAX_FOLLOW_STEPS: usize = 1_024;

/// The most steps of calc's budget a shape's path-form points may cost each time the shape's geometry or size changes: a tenth of calc's budget for one edit.
pub const MAX_FOLLOW_COST: u64 = 2_000_000;

/// The most `Connect` rows one call renumbers, over all its shapes. **The same number as the walk's own cap** ([`MAX_RENUMBERED_ENDS`]): the call's one counter is the walk's
/// (`ScanWork`), so the two cannot disagree about when a call has renumbered too many ends.
pub const MAX_REGLUED_ENDS: usize = MAX_RENUMBERED_ENDS;

/// The most rows one call writes, over all its shapes: each changed shape's whole own section counts (256 shapes of 256 points).
pub const MAX_ROWS_WRITTEN: usize = 65_536;

/// What a call does to the points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Double,
    Halve,
}

/// A call of [`change_points`].
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub ids: Vec<u32>,
    pub action: Action,
    /// One edge of the one shape named, by the number `shape.connection_edges` gives it.
    pub edge: Option<u32>,
    /// A place on the page in paper inches and how far from it an edge may be: the edge of the shapes named nearest it within that reach is the one changed.
    pub at: Option<((f64, f64), f64)>,
    /// The minimum distance between points a doubling keeps, in paper inches.
    pub min_gap: f64,
}

/// What a call did to one edge.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeChange {
    pub edge: u32,
    pub kind: EdgeKind,
    pub before: u32,
    pub after: u32,
    pub generation: u8,
}

/// An edge a doubling left as it was for want of room.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeSkipped {
    pub edge: u32,
    pub gap: f64,
    pub min_gap: f64,
}

/// What a call did to one shape.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeChange {
    pub id: u32,
    pub edges: Vec<EdgeChange>,
    pub skipped_edges: Vec<EdgeSkipped>,
    pub points_before: usize,
    pub points_after: usize,
    pub skipped: Option<String>,
}

/// An end of a connector that went to another point, or to the whole of the shape (`to` is `None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndReglued {
    pub connector: u32,
    pub begin: bool,
    pub shape: u32,
    pub from: u32,
    pub to: Option<u32>,
}

/// What [`change_points`] did.
#[derive(Clone, Debug)]
pub struct Answer {
    pub page: u32,
    pub action: Action,
    pub changed: bool,
    pub min_gap: f64,
    pub scale_note: Option<String>,
    pub shapes: Vec<ShapeChange>,
    pub reglued: Vec<EndReglued>,
    /// The formulas of other cells that named a row that moved or went and were written again (a connector's end cells and the marker are not counted).
    pub renumbered: usize,
    /// What reading the outlines cost.
    pub work: OutlineWork,
    /// What the walk of the page for references cost.
    pub scan: ScanWork,
    /// The most any shape's path-form points are charged, in calc's steps each time the shape is resized; at most [`MAX_FOLLOW_COST`].
    pub follow_cost: u64,
}

/// Everything read of one shape that a query tells and an edit works from.
struct Loaded {
    id: u32,
    at: ShapeRef,
    outline: Outline,
    rows: Vec<PointRow>,
    on: OnEdges,
    marker: Marker,
    added: HashMap<u32, u8>,
    /// Frame to paper inches on the page.
    map: Affine,
    /// The rows the section holds counted over the shape, its master and the styles before any was merged.
    held: usize,
}

impl Loaded {
    /// The generation of the point on row `index`: 0 for an original.
    fn generation(&self, index: u32) -> u8 {
        self.added.get(&index).copied().unwrap_or(0)
    }

    /// The generations of the points of edge `edge`, in their order along it.
    fn generations(&self, edge: usize) -> Vec<u8> {
        self.on.edges.get(edge).map_or_else(Vec::new, |points| points.iter().map(|p| self.generation(p.index)).collect())
    }
}

pub fn change_points(doc: &mut Document, page: u32, request: &Request) -> Result<Answer, Problem> {
    edit::run(doc, page, request)

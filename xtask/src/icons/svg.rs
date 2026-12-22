//! **It is a closed subset, and everything else is refused** in words: an `svg` element drawn with a round stroke and no fill, and `path` elements that
//! hold nothing but their data. No other element, attribute, transform, style, clip, fill, `use`, text, DTD or processing instruction is read, because
//! none of them could be turned into geometry without saying something the file does not say. **One fill is read**: a `path` filled with
//! the stroke's own colour (`fill="currentColor"`) whose whole outline, control points included, fits in a square as wide as the stroke. Its round stroke
//! covers its inside, so the outline alone draws what the file draws (a dot), and it is read as an outline. Any other fill is refused. The path data is the SVG grammar (all the commands, with
//! implicit repeats); elliptical arcs become cubic Beziers, which a resize of any proportion carries exactly.
//!
//! The input is hostile: its size, its XML nodes, its runs and rows and the size of every number are capped before anything is built, and no input makes
//! the reader panic, loop or recurse.

/// A point. In an [`Outline`] it is a share of the view box: x to the right from its left edge, y **up** from its bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    fn new(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    fn near(self, other: Pt) -> bool {
    fn mirrored(self, centre: Pt) -> Pt {
        Pt::new(2.0 * centre.x - self.x, 2.0 * centre.y - self.y)
    }
}
    fn points(self) -> [Option<Pt>; 3] {
struct Builder {
    runs: Vec<Run>,
    closed: Vec<bool>,
    fn push(&mut self, run: Run, closed: bool) -> Result<(), String> {
    fn row(&mut self) -> Result<(), String> {
    fn finish(self, view: ViewBox) -> Result<Vec<Run>, String> {
/// Where the pen is while the data of one `path` is read.
struct Pen {
    at: Pt,
    /// Where the current subpath started.
    start: Pt,
    /// The run being drawn: `None` after a close or before the first segment of a subpath.
    run: Option<Run>,
    /// Whether a moveto has drawn nothing yet.
    fresh: bool,
    /// The last control point of the command before, for `S` and `T`: a cubic's or a quadratic's.
    cubic: Option<Pt>,
    quad: Option<Pt>,
    fn add(&mut self, seg: Seg, builder: &mut Builder) -> Result<(), String> {
    fn end(&mut self, builder: &mut Builder, closed: bool) -> Result<(), String> {
    fn close(&mut self, builder: &mut Builder) -> Result<(), String> {
/// The text of one `d` attribute, read a byte at a time.
struct PathData<'a> {
    bytes: &'a [u8],
    next: usize,
}

impl<'a> PathData<'a> {
    fn new(text: &'a str) -> PathData<'a> {
    fn draw(mut self, builder: &mut Builder) -> Result<(), String> {

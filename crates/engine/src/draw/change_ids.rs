//! Change Shape gives each shape it changes a new `ID`, and what reached the old shape by its `ID` reaches the new one, in the same edit
//! (census answer (a) and (g), and the project rule for the rest until the census reads it).
//!
//! `change_shapes` (`draw/change.rs`) makes each change with the shape keeping its `ID`, and gives the new `ID`s in one step at the end ([`renumber`]): no evaluation in
//! between reads a reference to an `ID` that is gone, and the recalculation after the step works every cell out against the new `ID`s. Each thing that follows the `ID` is a
//! function of its own, so that a rule the census reads otherwise changes that function alone:
//!
//! * [`give_ids`]: each changed shape takes its new `ID` where it is (its place in the drawing order and its layers stay);
//! * [`page_formulas`]: **one walk of the page** rewrites each `Sheet.<old>!` of a formula of the page (every shape, its members, the page's sheet) to `Sheet.<new>!`, and each
//!   `Pages[<this page>]!Sheet.<old>!` too, by the text rules (`remap.rs`): the glue of a connector (`PAR(PNT(Sheet.<id>!Connections.X1,..))`,
//!   `_XFTRIGGER(Sheet.<id>!EventXFMod)`, a line glued to a line), the ties of containers, lists and callouts on both sides (`Relationships`, each call in its order), the
//!   fields and data graphics that read the shape, and the members that read their group. **A reference by name to a changed shape, `<old name>!`, names it by its new name**
//!   (census answer (c): `Rectangle!Width` became `Ellipse!Width`), where the name reached that shape: a name is looked for among the peers of the shape whose formula
//!   it is, by `NameU` or else `Name`, the first peer of the name winning ([`resolved_names`]). Text in a string or a quoted name, and a `Sheet.<id>`
//!   of another page, are kept. A name written as `Pages[<this page>]!<old name>!` follows too: the page it names is this one, and the name is looked for among the shapes of the
//!   page's top level. **The `<name>.<id>!` form** reaches the shape whose whole name it is, whatever its `ID`, else the shape of that name and `ID` (   calc `refs.rs` `peer_place`).
//!   It follows the changed shape it reached: as the new name when the shape took one, and, read by name and `ID`, with the new `ID` when the name
//!   stays. A name is written as it is where it reads bare, else in single quotes ([`name_text`]); **where what is written would read another shape** (another shape holds that name,
//!   or that name and new `ID` as its whole name), it is `Sheet.<new ID>` ([`Level::written`]). **A qualifier is read as the calculation reads it** (`diacraft_calc::shape_name_of`): the
//!   names of all its segments, joined by points, are the name, so `'Big disc.v2'`, `Big disc.v2` and `A.B.7` are told alike; the name before the last point and the digits after it are
//!   the name and `ID`. **An instance with no name of its own** is read by its master's stem and its `ID` (`Disc.7!`, R67 step 3) when no shape is read by the first two steps; its
//!   `Move::stem` is the stem it had, and what read it names it `Sheet.<new ID>` ([`InstanceScan`]);
//! * [`glue_rows`]: the page's `Connect` rows name the new `ID`s, as a connector's (`from_sheet`) or as the shape it is glued to (`to_sheet`);
//! * [`other_pages`]: a cell of every other page whose formula names a changed shape by `Pages[<the page>]!Sheet.<old>!` or by `Pages[<the page>]!<its name>!` (a shape of the
//!   page's top level) **is made the constant of the value it had** (census
//!   answer (c): the reference's formula became its literal value, with no reference and no error), as `remap::freeze_refs` makes a cell that names a shape that
//!   went (a cell with no cached value keeps its formula). The page is named as the calculation finds it (`calc/src/names.rs`): by `NameU` or `Name`, the first page with
//!   it, and a number by `NameU` alone. The document's sheet, the styles and the masters are not read (no rule says what becomes of them, and none of DiaCraft's own
//!   writes such a formula). A formula of the changed shape's own page that names its page by `Pages[..]`, by `Sheet.<id>` or by name, is rewritten with the rest of the page
//!   (not measured);
//! * [`comment_anchors`]: a comment on a changed shape is on the new one.
//! * [`follow_by_id`]: a shape a person renames keeps its `ID`, and every formula that read it by a name reads it by `Sheet.<ID>`.
//! * [`follow_names`]: the Org Chart's swaps keep the `ID`s ([`super::change::change_shapes_keeping_ids`]) and give an automatic name again: what named a position by its old name,
//!   on any page, names the new one (nothing is made a value: the `ID` is kept);
//! * [`Follow::cell`]: a cell read of the old shape before the change and written after the renumbering (its shape data, the cells the new master's `ReplaceCopyCells` names)
//!   names the changed shapes as the walk of the page would have made it ([`renumber`] hands it back).
//!
//! **What it costs.** One walk of each page whatever the number of shapes changed, one read of each level that holds a changed shape (its names), a test of each formula's text
//! before anything is read of it (`sheet.`, a `!` where a name changed, a `.<digits>!` where an `ID` did, and `pages[` on the other pages), a lookup for each reference found, one pass over the page's `Connect`
//! rows and one over the comments. A sheet, the list of rows and a chunk of comments are
//! copied only when something in them changes.

use std::collections::{HashMap, HashSet};
use super::remap::{cells, frozen, may_name_by_id, sheet_refs, splice, with_cells};
use super::{Problem, page_mut, shape_mut};
pub(super) struct Move {
    pub(super) at: ShapeRef,
    pub(super) was: u32,
    pub(super) now: u32,
    pub(super) name: Option<Arc<str>>,
    pub(super) stem: Option<Arc<str>>,
}

/// The stem of the master of a shape that has no name of its own (what `<stem>.<ID>!` reads it by); `None` for a shape with a name, or none of a master.
pub(super) fn stem_of(doc: &Document, shape: &Shape) -> Option<Arc<str>> {
/// What the changed shapes of page `page` are named by after [`renumber`], for a formula read before it and written after it.
pub(super) struct Follow {
    page: u32,
    map: HashMap<u32, u32>,
    names: PageNames,
    reached: Reached,
    pub(super) fn cell(&self, at: &ShapeRef, cell: &mut Cell) {
/// Gives the shapes `moves` names their new `ID`s, and makes everything listed in the module's documentation name them. `None` when there is nothing to give.
pub(super) fn renumber(doc: &mut Document, page: u32, moves: &[Move]) -> Result<Option<Follow>, Problem> {
pub(super) fn follow_names(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
pub(super) fn follow_by_id(doc: &mut Document, page: u32, moved: &Move, captured: Option<(Arc<str>, u32)>) -> Result<(), Problem> {
pub(super) fn next_free(doc: &Document, page: u32, floor: u32) -> Result<u32, Problem> {
    let highest = super::page_stats(doc, page).map_or(0, |(highest, _)| highest);
struct Level {
    /// By name alone, and so by a whole name `<name>.<number>`: each old name that reached a changed shape, and the name and the `ID` the shape has now.
    first: HashMap<Arc<str>, (Arc<str>, u32)>,
    /// By name and `ID`: a changed shape's old name and old `ID`, and the name and the `ID` it has now.
    by_id: HashMap<(Arc<str>, u32), (Arc<str>, u32)>,
    /// The names `<old name>.<old ID>` of changed shapes that were the whole name of a shape the change left alone, before any changed one: `<name>.<ID>!` read that shape.
    others: HashSet<Arc<str>>,
    /// For each name a rewritten qualifier may be written with, the `ID` after the change of the first shape that holds it then.
    after: HashMap<Arc<str>, u32>,
    /// By the master's stem and the `ID`: each changed shape that has no name of its own and that `<stem>.<ID>` reached, and the `ID` it has now.
    instances: HashMap<(Arc<str>, u32), u32>,
    /// Whether a changed shape has another name than it had, and whether one has another `ID`: noted as each is added.
    renames: bool,
    renumbers: bool,
    /// A changed shape is named by `Sheet.<ID>`, whatever its name (a person's rename).
    by_sheet_id: bool,
    /// Whole names that read another shape before the change and that a changed shape takes: the `ID` of the shape each read.
    captured: HashMap<Arc<str>, u32>,
    fn add(&mut self, old: Arc<str>, was: u32, now: Arc<str>, id: u32, alone: bool) {
    fn add_instance(&mut self, stem: Arc<str>, was: u32, id: u32) {
    fn may_be_named_in(&self, source: &str) -> bool {
    fn reaches(&self, qualifier: &Qualifier) -> bool {
    fn read<'l>(&'l self, qualifier: &Qualifier) -> Option<Read<'l>> {
    fn written(&self, now: &str, new: u32) -> String {
    fn captured_by(&self, qualifier: &Qualifier) -> Option<u32> {
struct Read<'l> {
    /// The name it was read by: the shape's name, which is the whole of a `<name>.<number>` that is one.
    by: String,
    /// The `ID` the qualifier gave after the name, where the shape was read by both.
    was: Option<u32>,
    /// The name the shape has now (`None` for one with no name of its own) and the `ID` it has now.
    now: Option<&'l Arc<str>>,
    new: u32,
}

struct InstanceScan<'d> {
    first: HashMap<(Arc<str>, u32), u32>,
    fn new(doc: &'d Document, named: &Changed, instances: &[Instance]) -> Self {
    fn note(&mut self, place: u32, shape: &Shape) {
    fn finish(self, mut instances: Vec<Instance>, level: &mut Level) {
            #[cfg(test)]
            super::NODES_WALKED.with(|c| c.set(c.get().saturating_add(1)));
// ---------------------------------------------------------------------------------------------------------------------------- formulas

/// The pages by the names a formula's `Pages[..]` finds them by (`calc/src/names.rs` `page_named`): by `NameU` or `Name`, and by `NameU` alone for a number.
/// Whether the text of a formula holds `needle` (lower-case ASCII) in any case.
pub(super) fn holds(source: &str, needle: &[u8]) -> bool {
/// The formula of page `page` with each reference by name to a changed shape, `<old name>!`, naming it by the name it has now (census answer (c)): a name of
/// Sheets of a page that change: each by the path of its shape (`None` for the page's own sheet), and the sheet it becomes.
pub(super) type Rewrites = Vec<(Option<Vec<u32>>, Arc<Sheet>)>;

/// The sheets of page `on` that change ([`Rewrites`]), found in one walk of it.
pub(super) fn walk(doc: &Document, on: u32, mut rewrite: impl FnMut(Option<&[u32]>, &Arc<Sheet>) -> Option<Arc<Sheet>>) -> Result<Rewrites, Problem> {
        #[cfg(test)]
        super::NODES_WALKED.with(|c| c.set(c.get().saturating_add(1)));
/// The cells of every other page whose formulas name a changed shape through `Pages[..]` are made the constants of their values (census answer (c)), one walk
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn names(pages: &[(u32, &str, Option<&str>)]) -> PageNames {
    fn level(changed: &[(&str, u32, &str, u32)]) -> Level {
        assert_eq!(
            on("Pages[Page-1]!Sheet.3!Width").as_deref(),
            Some("Pages[Page-1]!Sheet.9!Width"),
            "a formula of the page that names its own page"
        );
        let reader =
            shape_with(9, r#" NameU="Reader" Name="Reader" Type="Shape""#, &frame(r#"<Cell N="Width" V="2" F="Pages[Page-1]!Disc.7!Width"/>"#));
}

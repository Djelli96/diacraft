//! **Relationship ids in the markup a shape keeps whole**. A `ForeignData` on a shape whose `Type` is not `Foreign` is not read: it is
//! kept as an unknown element of the shape (`Shape::passthrough`), and its `Rel` still names, by its `r:id`, a row of the relationships of the part the shape is in. A part that a save makes
//! for a page that had none (`page_rows.rs`: a copy of a page) must have that row as it has the rows of the `ForeignData`s that were read, or the copy names a row that is not there and shows
//! nothing. **Any relationship id in a shape's kept markup is such a name**, so each gets its row, whatever element holds it.
//!
//! **What is a relationship id.** An attribute whose local name is `id` and whose prefix is bound to the relationships namespace where it is written: by the nearest declaration of the
//! prefix (on the kept element or on one inside it on the way down, on the shape and the groups around it, on the root of the part as the page keeps it), and, for `r` with none, by the root
//! the writer makes, which binds `r` to it (`model::root_attrs`). The spelling is the file's: a file may bind another prefix to the namespace, and `r` to something else.
//!
//! **Costs** (the security scan). The declarations in force are a chain of [`Frame`]s, each holding only what its element declares and a pointer to the frame around it:
//! an element that declares nothing shares its parent's frame, and an element's frame is made when the walk takes it, so the walk's stack holds a pointer for each element waiting and never
//! a list of the declarations in force (a wide element under deep declarations copied them for each child). What a frame holds is the model's own text, shared. A prefix is looked up in at
//! most [`MAX_LOOKUP`] declarations, the innermost. In a kept node, at most [`MAX_TRIES_PER_NODE`] attributes that may be ids are looked up and at most [`MAX_IDS_PER_NODE`] ids get rows,
//! and the walk of the node ends there; a kept `ForeignData`'s own `Rel` is looked at first, so it is never past them. Each element, attribute and declaration looked at and each entry copied is counted (`work::kept_steps`, `work::kept_entries_copied`). A kept element
//! is written again only where the part gives one of its ids another, every attribute of that id at once, to the depth a part is read to.
pub(super) const MAX_LOOKUP: usize = 64;

/// The most attributes of one kept node that may be relationship ids (`p:id`) that are looked up: past them the walk of the node ends (a labelled choice, four times the ids that get rows).
pub(super) const MAX_TRIES_PER_NODE: usize = 4 * MAX_IDS_PER_NODE;

pub(super) struct Frame {
    own: Vec<(Arc<str>, Arc<str>)>,
    parent: Option<Rc<Frame>>,
}

/// What a prefix is bound to.
enum Bound<'a> {
    To(&'a str),
    /// No declaration of it is among the [`MAX_LOOKUP`] innermost.
    Undeclared,
    pub(super) fn enter(parent: &Rc<Frame>, attrs: &RawAttrs) -> Rc<Frame> {
    fn bound(&self, prefix: &str) -> Bound<'_> {
/// The ids found in one kept node, and what its walk has spent.
struct Found<'k> {
    at: usize,
    seen: HashSet<&'k str>,
    tries: usize,
    fn look(&mut self, attrs: &'k RawAttrs, frame: &Frame, out: &mut Vec<KeptId>) -> bool {
mod tests {
    use super::*;

    fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
}

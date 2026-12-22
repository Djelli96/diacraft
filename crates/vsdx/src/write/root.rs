//! The root style of a model written from nothing.
//!
//! A drawing the program made (a new one, one read from an `.odg`, one read from a `.diacraft` file) is written with a root style, style 0, that states what the renderer assumes where no cell
//! on a shape's way says: the whole of it for a new drawing (`diacraft_doc::Document::new_blank`), and for the other models **the cells whose absence a reader of a file reads as another value
//! than the assumed one** (`diacraft_doc::root_text`, [`Scope::Reading`]): a paragraph with no `HorzAlign` is centred here and is left-aligned for the reference application, which takes the
//! default of the cell's kind, 0, where the root holds nothing. A root that holds a cell is never changed, and a section it deletes is not brought back.
//!
//! **What is left alone.** A model that came from a VSDX package ([`came_from_a_package`]) holds the file's own root, which the writer does not touch, as a save into the file does not: whatever
//! that root lacks, the file lacked, and a drawing that reads centred here and left-aligned there is a matter of how the file is read, not of what is written. A drawing made from a built-in
//! template holds a package too, and its root states every cell already. A save into a file (`original` given) never reaches this module.
//!
//! **The model given back is the caller's.** The cells are added to the file and not to the model the caller keeps (the model handed back by the save is what the file reads as, and the baseline of
//! the next save into it): the caller's own drawing is not changed by a save, and if the baseline held cells the caller's drawing lacks, the next save into the file would take them out as an edit.
//! [`Stated::give_back`] puts the caller's root into the model handed back, as the skeleton puts the caller's font table (`write::run`): the root of the file is the writer's, and not an edit.
/// file. (The test is `diacraft_doc::root_text::came_from_a_vsdx_package`, which the text rows of a save across use too.)
pub(super) fn came_from_a_package(doc: &Document) -> bool {
/// A model with its root completed, and the root as the caller had it.
pub(super) struct Stated {
/// The model to write for `doc`, with its root completed to [`Scope::Reading`], or `None` when `doc` came from a package, has no style 0, or holds every cell already.
pub(super) fn stated(doc: &Document) -> Option<Stated> {
impl Stated {
    /// Puts the root the caller had in `read_back`, the model the file reads as, in place of the file's completed one.
    pub(super) fn give_back(&self, read_back: &mut Document) {
